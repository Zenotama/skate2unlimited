//! Fitted imports share one skinned draw in the local character pass.
#[path = "stilwater_fit.rs"]
pub(super) mod fit;
use super::*;
pub(crate) use fit::Hem;
use skate2_core::stilwater::{Style, pack};

#[derive(Default)]
pub(crate) struct Social {
    last: u8,
    started: Option<(u32, usize)>,
}

impl Social {
    pub(crate) fn update(
        &mut self,
        tick: u32,
        style: Style,
        palette: &CharacterPalette,
    ) -> RenderResult<Option<CharacterPalette>> {
        let buttons = skate2_core::stilwater::direction();
        let edge = buttons & !self.last;
        self.last = buttons;
        let Some(set) = style.social else {
            self.started = None;
            return Ok(None);
        };
        if edge.count_ones() == 1 {
            let id = set[edge.trailing_zeros() as usize];
            self.started = Some((tick, id));
            if std::env::var_os("SKATE2_TRACE_DRAWN_SKATER").is_some() {
                eprintln!(
                    "Stilwater gesture {} at {tick}",
                    skate2_core::stilwater::SOCIAL[id]
                );
            }
        }
        let Some((start, id)) = self.started else {
            return Ok(None);
        };
        let seconds = tick.wrapping_sub(start) as f32 / 60.;
        let result = animate(palette, id, seconds, false)?;
        if result.is_none() {
            self.started = None;
        }
        Ok(result)
    }
}

pub(crate) fn animate(
    palette: &CharacterPalette,
    id: usize,
    seconds: f32,
    preview: bool,
) -> RenderResult<Option<CharacterPalette>> {
    let Some(pack) = pack() else { return Ok(None) };
    // Sample one donor time unit per 60 Hz gameplay tick. The editor
    // uses the same elapsed seconds even if the render rate changes.
    let duration = (pack.clips[id + 4].len() - 1) as f32 / 60.;
    let t = if preview {
        seconds % (duration + 0.45)
    } else {
        seconds
    };
    if t >= duration {
        return Ok(None);
    }
    let Some(source) = palette.skater_pose() else {
        return Ok(None);
    };
    let Ok(mut skin) = <[pose::Matrix; pose::BONES]>::try_from(source) else {
        return Ok(None);
    };
    let Ok(bind) = palette
        .skinning()
        .hierarchy_inverse_bind_pose
        .as_ref()
        .try_into()
    else {
        return Ok(None);
    };
    let Some(world) = palette.world_transform() else {
        return Ok(None);
    };
    if !pose::taxi::social(&mut skin, bind, &world, id, t / duration) {
        return Ok(None);
    }
    Ok(Some(palette.with_skater_body_pose(&skin)?))
}

pub(crate) fn replaces(style: Style, name: &str) -> bool {
    match name {
        // Native hair is already fitted by CASAssembler for slot 18.
        "Hair" => style.hair != 0,
        "Hat" => style.wear[0] != 0,
        "FacialHair" | "Facial Hair" | "Beard" => style.beard != 0,
        _ => false,
    }
}

pub(crate) fn draw(
    renderer: &GpuRenderer,
    scene: &mut crate::gpu_renderer::GpuScene,
    camera: &CameraRelativeClip,
    palette: &CharacterPalette,
    mut style: Style,
    ghost: CharacterGhostState,
) -> RenderResult<Style> {
    let Some(pack) = pack() else {
        scene.hair_piece = None;
        return Ok(Style::default());
    };
    if style.hair as usize > pack.hair.len() {
        style.hair = 0;
    }
    if style.beard as usize > pack.beard.len() {
        style.beard = 0;
    }
    for (i, id) in style.wear.iter_mut().enumerate() {
        if pack
            .wear
            .get(i)
            .is_none_or(|choices| *id as usize > choices.len())
        {
            *id = 0;
        }
    }
    if style.hair == 0 && style.beard == 0 && style.wear == [0; 20] {
        scene.hair_piece = None;
        return Ok(style);
    }
    let (Some(world), Some(skin), Some(surfaces)) = (
        palette.world_transform(),
        palette.skater_pose(),
        surfaces(pack),
    ) else {
        scene.hair_piece = None;
        return Ok(Style::default());
    };
    if skin.len() != pose::BONES
        || palette.skinning().hierarchy_inverse_bind_pose.len() != pose::BONES
    {
        scene.hair_piece = None;
        return Ok(Style::default());
    }
    let mut matrices: Vec<_> = skin.iter().map(|m| pose::multiply(&world, m)).collect();
    if style.wear[1] != 0 {
        scene.hem.advance(palette, &mut matrices);
    }
    let rows: Vec<_> = matrices
        .iter()
        .flat_map(|m| (0..3).map(move |i| [m[i], m[i + 4], m[i + 8], m[i + 12]]))
        .collect();
    let draw = CharacterPoseRows {
        living_world: None,
        rows: &rows,
        shadow_root: None,
        world_to_clip: &camera.clip_from_camera,
        camera_origin: camera.camera,
        source_generation: 0,
        ropa_vertex_params_x: None,
        ghost,
    };
    // Include morphed positions in the cache key, including live face edits.
    let signature = palette
        .scene()
        .components
        .iter()
        .filter(|c| {
            c.name == "Rostral"
                || (style.hat && c.name == "Hat")
                || (style.wear[19] != 0 && c.name == "Pants")
        })
        .flat_map(|c| &c.models)
        .flat_map(|m| m.lods.first())
        .flat_map(|lod| &lod.arena.meshes)
        .flat_map(|mesh| &mesh.geometry.positions)
        .flatten()
        .fold(0u64, |h, v| h.rotate_left(7) ^ u64::from(v.to_bits()));
    if let Some(obj) = scene
        .hair_piece
        .as_mut()
        .filter(|_| scene.hair_style == style && scene.hair_signature == signature)
    {
        renderer.update_character_object(obj, &draw)?;
        obj.hidden = false;
    } else {
        let [r, g, b] = style.tint.map(|v| v.sqrt().max(0.05) * 208.);
        let mut colour = vec![0; 1024 * 1024 * 4];
        let mut alpha = vec![255; 1024 * 1024 * 4];
        let mut uv = Vec::new();
        let n = pack.hair.len();
        let start = if style.hat { n + pack.beard.len() } else { 0 };
        for (slot, base, layer) in [(style.hair, start, 0), (style.beard, n, 1)] {
            if slot == 0 {
                continue;
            }
            let surface = &surfaces[base + slot as usize - 1];
            uv.extend(
                surface
                    .uv
                    .iter()
                    .map(|&[u, v]| [u * 0.5, (v + layer as f32) * 0.25]),
            );
            for (i, la) in surface.pixels.chunks_exact(2).enumerate() {
                let p = 4 * (i % 512 + (i / 512 + layer * 256) * 1024);
                let k = 0.22 + la[0] as f32 / 196.;
                colour[p..p + 4].copy_from_slice(&[
                    (b * k) as u8,
                    (g * k) as u8,
                    (r * k) as u8,
                    255,
                ]);
                alpha[p..p + 4].fill(la[1]);
            }
        }
        if style.wear.iter().any(|&v| v != 0) {
            paint_wear(
                style,
                pack,
                &surfaces[2 * n + pack.beard.len()..],
                &mut colour,
                &mut alpha,
            );
        }
        let geometry = model::hair(style, pack, &uv, palette);
        let tex = renderer.upload_native_texture(&atlas(colour))?;
        let mask = renderer.upload_native_texture(&atlas(alpha))?;
        scene.hair_piece = Some(renderer.create_character_object(
            &geometry,
            matrices.len() as u16,
            CharacterShaderFamily::Hair,
            &draw,
            &tex,
            Some(&mask),
        )?);
        scene.hair_style = style;
        scene.hair_signature = signature;
        if std::env::var_os("SKATE2_TRACE_DRAWN_SKATER").is_some() {
            eprintln!(
                "Stilwater head {style:?} face={signature} vertices={}",
                geometry.positions.len()
            );
        }
    }
    Ok(style)
}

fn paint_wear(
    style: Style,
    pack: &skate2_core::stilwater::Pack,
    tiles: &[Surface],
    colour: &mut [u8],
    alpha: &mut [u8],
) {
    use skate2_core::stilwater::{METALS, material};
    let selected = |site: usize| {
        let slot = usize::from(style.wear[site]).checked_sub(1)?;
        let mesh = pack.wear.get(site)?.get(slot)?;
        Some(material(site, mesh, style.materials[site]))
    };
    let mut paint = |x: usize, y: usize, [r, g, b]: [u8; 3], k: f32| {
        let p = 4 * (y * 1024 + x);
        colour[p..p + 4].copy_from_slice(&[
            (b as f32 * k) as u8,
            (g as f32 * k) as u8,
            (r as f32 * k) as u8,
            255,
        ]);
    };
    // Crown and brim use the same source map with independent dye.
    for (i, (site, tile, channel)) in [
        (0, 0, 0),
        (0, 1, 2),
        (1, 2, 0),
        (1, 3, 1),
        (1, 4, 2),
        (0, 0, 1),
    ]
    .into_iter()
    .enumerate()
    {
        let Some(mat) = selected(site) else { continue };
        let second = site == 0
            && style.wear[0] == 2
            && tiles.len() == 8 + 3 * pack.wear.get(19).map_or(0, Vec::len);
        let tile = if second {
            tiles.len() - 3
                + match i {
                    0 => 0,
                    1 => 1,
                    _ => 2,
                }
        } else {
            tile
        };
        let channel = if second {
            match i {
                0 => 0,
                1 => 1,
                _ => 2,
            }
        } else {
            channel
        };
        for (j, la) in tiles[tile].pixels.chunks_exact(2).enumerate() {
            let x = 512 + (i % 2) * 256 + j % 256;
            let y = i / 2 * 256 + j / 256;
            paint(x, y, mat.rgb(channel), 0.42 + la[0] as f32 / 270.);
            if i == (if second { 5 } else { 1 }) {
                let p = 4 * (y * 1024 + x);
                alpha[p..p + 4].fill(la[1]);
            }
        }
    }
    for site in 2..19 {
        if let Some(mat) = selected(site) {
            paint(1000 + site, 1023, METALS[mat.metal() as usize].1, 1.);
        }
    }
    if let Some(mat) = selected(19) {
        let slot = 4 + style.wear[19] as usize;
        let tile = &tiles[slot];
        let maps = tiles.get(slot + pack.wear[19].len());
        let [primary, secondary, accent] = [0, 1, 2].map(|i| mat.rgb(i));
        for (j, mask) in tile.pixels.chunks_exact(2).enumerate() {
            let green = if mat.count > 1 {
                mask[1] as f32 / 255.
            } else {
                0.
            };
            let red = if mat.count > 2 {
                (mask[0] as f32 / 255.).min(1. - green)
            } else {
                0.
            };
            let leather = std::array::from_fn(|i| {
                (primary[i] as f32 * (1. - red - green)
                    + secondary[i] as f32 * green
                    + accent[i] as f32 * red)
                    .round() as u8
            });
            let buckle = if !mat.metals.is_empty() {
                METALS[mat.metal() as usize].1
            } else if mat.count == 3 {
                accent
            } else {
                secondary
            };
            let light = |i| maps.map_or(1., |pair| 0.38 + f32::from(pair.pixels[i]) / 246.);
            paint(j % 256, 512 + j / 256, leather, light(j));
            paint(256 + j % 256, 512 + j / 256, buckle, light(j + 65536));
            if let Some(masks) = tiles.get(slot + 2 * pack.wear[19].len()) {
                for layer in 0..2 {
                    let p = 4 * ((512 + j / 256) * 1024 + layer * 256 + j % 256);
                    alpha[p..p + 4].fill(masks.pixels[j + layer * 65536]);
                }
            }
        }
    }
}

struct Surface {
    uv: Vec<[f32; 2]>,
    pixels: Vec<u8>,
}
fn surfaces(pack: &skate2_core::stilwater::Pack) -> Option<&'static [Surface]> {
    static DATA: OnceLock<Option<Vec<Surface>>> = OnceLock::new();
    DATA.get_or_init(|| {
        use std::io::Read;
        let path = std::env::var_os("SKATE2_STILWATER")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                Some(
                    std::env::current_exe()
                        .ok()?
                        .parent()?
                        .join("custom/Stilwater.bin"),
                )
            })?;
        let mut file =
            std::io::BufReader::new(std::fs::File::open(path.with_extension("tex")).ok()?);
        let mut header = [0; 8];
        file.read_exact(&mut header).ok()?;
        let separate_hat = &header == b"STILUV04";
        let detailed = separate_hat || &header == b"STILUV03";
        if !detailed && &header != b"STILUV02" {
            return None;
        }
        let mut result = Vec::new();
        for m in pack.hair.iter().chain(&pack.beard).chain(&pack.hat) {
            let mut bytes = [0; 4];
            file.read_exact(&mut bytes).ok()?;
            if m.vertices.len() != u32::from_le_bytes(bytes) as usize {
                return None;
            }
            let mut uv = Vec::new();
            for _ in &m.vertices {
                file.read_exact(&mut bytes).ok()?;
                uv.push([
                    u16::from_le_bytes([bytes[0], bytes[1]]) as f32 / 65535.,
                    u16::from_le_bytes([bytes[2], bytes[3]]) as f32 / 65535.,
                ]);
            }
            let mut pixels = vec![0; 512 * 256 * 2];
            file.read_exact(&mut pixels).ok()?;
            result.push(Surface { uv, pixels });
        }
        if !pack.wear.is_empty() {
            let extra = if separate_hat { 3 } else { 0 };
            for _ in 0..5
                + extra
                + (if detailed { 3 } else { 2 }) * pack.wear.get(19).map_or(0, Vec::len)
            {
                let mut pixels = vec![0; 256 * 256 * 2];
                file.read_exact(&mut pixels).ok()?;
                result.push(Surface {
                    uv: Vec::new(),
                    pixels,
                });
            }
        }
        Some(result)
    })
    .as_deref()
}

fn atlas(data: Vec<u8>) -> NativeTexture {
    let mut texture = crate::render_inspection::solid_texture("Stilwater", [0; 4]);
    let level = &mut texture.linear_levels[0];
    texture.width = 1024;
    texture.height = 1024;
    level.width = 1024;
    level.width_in_blocks = 1024;
    level.height = 1024;
    level.height_in_blocks = 1024;
    level.row_pitch = 4096;
    level.data = data;
    texture.encoded_data.clear();
    texture
}
