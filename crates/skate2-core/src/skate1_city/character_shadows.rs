//! Sample the original sun-space heights for the native character palette.
use super::Result;
use skate2_formats::mount::MountedBig;
use std::{
    collections::HashMap,
    ops::Range,
    sync::{Mutex, OnceLock},
};

use super::heightmap::{DepthMap, project};

const MARKER: u32 = 0x5331_484d;
const WIDTH: usize = 12;
const HEIGHT: usize = 16;
const SAMPLE: f32 = 0.2;
type Mask = [u32; 6];

struct Maps {
    bytes: Vec<u8>,
    entries: Vec<Range<usize>>,
}

type Cache = HashMap<[i32; 3], ([f32; 2], Mask)>;
static MAPS: OnceLock<Maps> = OnceLock::new();
static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();

fn load(archive: &MountedBig) -> Result<Maps> {
    let bytes = archive.read_path(r"data\skate1\shadow_heights.bin")?;
    if !bytes.starts_with(b"S1HM") {
        return Err("Invalid Skate 1 character shadow archive".into());
    }
    let mut cursor = 4;
    let mut entries = Vec::new();
    while cursor < bytes.len() {
        let length = u32::from_le_bytes(
            bytes
                .get(cursor..cursor + 4)
                .ok_or("Shadow map header")?
                .try_into()?,
        ) as usize;
        cursor += 4;
        let range = cursor..cursor.checked_add(length).ok_or("Shadow map offset")?;
        DepthMap::parse(bytes.get(range.clone()).ok_or("Shadow map extent")?)?;
        cursor = range.end;
        entries.push(range);
    }
    Ok(Maps { bytes, entries })
}

pub(super) fn mount(archive: &MountedBig) {
    if archive
        .archive()
        .find_name(r"data\skate1\shadow_heights.bin")
        .is_none()
    {
        return;
    }
    match load(archive) {
        Ok(maps) => {
            if std::env::var_os("SKATE2_TRACE_SKATE1_CITY").is_some() {
                eprintln!(
                    "Skate 1 San Vanelona: loaded {} character shadow height maps",
                    maps.entries.len()
                );
            }
            let _ = MAPS.set(maps);
        }
        Err(error) => eprintln!("Skate 1 San Vanelona: character shadow maps: {error}"),
    }
}

fn sample(maps: &Maps, point: [f32; 2], height: f32) -> Option<([f32; 2], Mask)> {
    let mut origin = None;
    let mut mask = [0u32; 6];
    for entry in &maps.entries {
        let map = DepthMap::parse(&maps.bytes[entry.clone()]).ok()?;
        if !map.covers(point, 1.6) {
            continue;
        }
        // With floored tile origins the grid is shared, as in FillShadowOLD.
        let world_origin = map.origin();
        let cell_origin: [f32; 2] = std::array::from_fn(|axis| {
            ((point[axis] - world_origin[axis]) / SAMPLE).floor() * SAMPLE + world_origin[axis]
        });
        let base =
            *origin.get_or_insert([cell_origin[0] - 6.0 * SAMPLE, cell_origin[1] - 8.0 * SAMPLE]);
        for index in 0..WIDTH * HEIGHT {
            let p = [
                base[0] + (index % WIDTH) as f32 * SAMPLE + SAMPLE / 2.0,
                base[1] + (index / WIDTH) as f32 * SAMPLE + SAMPLE / 2.0,
            ];
            if map
                .depth(p)
                .ok()
                .flatten()
                .is_some_and(|depth| depth > height)
            {
                mask[index / 32] |= 1 << (index % 32);
            }
        }
    }
    origin.map(|origin| (origin, mask))
}


pub fn palette_mask(rows: &[[f32; 4]], actor_root: Option<[f32; 3]>) -> Option<[u32; 12]> {
    if !super::active() || rows.len() < 3 {
        return None;
    }
    let maps = MAPS.get()?;
    let mut center = [0.0; 3];
    let count = (rows.len() / 3) as f32;
    for matrix in rows.chunks_exact(3) {
        for axis in 0..3 {
            center[axis] += matrix[axis][3] / count;
        }
    }
    if center.iter().any(|x| !x.is_finite()) { return None; }
    // The ASI matched the palette center to a live actor within 1.5 m.
    // The native renderer already knows which actor owns the palette.
    let root = actor_root.filter(|root| {
        root.iter().zip(center).map(|(a, b)| (a - b) * (a - b)).sum::<f32>() < 2.25
    });
    center = root.unwrap_or(center);
    center[1] += 0.9;
    let point = project(center);
    let key = [
        (point[0] / SAMPLE).floor() as i32,
        (point[1] / SAMPLE).floor() as i32,
        (center[1] * 20.0).round() as i32,
    ];
    let mut cache = CACHE.get_or_init(Mutex::default).lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if cache.len() > 384 { cache.clear(); }
    let (origin, mask) = if let Some(value) = cache.get(&key) { *value } else {
        let value = sample(maps, point, center[1])?;
        cache.insert(key, value);
        value
    };
    let mut result = [0; 12];
    result[..6].copy_from_slice(&mask);
    result[6] = origin[0].to_bits();
    result[7] = origin[1].to_bits();
    result[11] = MARKER;
    if root.is_some() {
        static TRACED: OnceLock<()> = OnceLock::new();
        TRACED.get_or_init(|| {
            if std::env::var_os("SKATE2_TRACE_SKATE1_CITY").is_some() {
                let shade = mask.into_iter().map(u32::count_ones).sum::<u32>();
                eprintln!("Skate 1 San Vanelona: applied character shadow at actor root {center:?}, {shade}/192 texels shaded");
            }
        });
    }
    Some(result)
}

pub(super) fn reset() {
    if let Some(cache) = CACHE.get() {
        cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clear();
    }
}
