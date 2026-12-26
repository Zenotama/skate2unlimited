//! Read the authored world-to-object shadow depths from the Skate terrain stream.
use super::Result;
use sha2::{Digest, Sha256};
use skate2_formats::{host_path, refpack, rw4::Arena, stream::CollectionPayload};
use std::{
    collections::{BTreeMap, HashSet},
    io::{Read, Seek, SeekFrom},
    path::Path,
};

const DEPTH_MAP: u32 = 0x00eb_0017;

fn word(bytes: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_be_bytes(
        bytes
            .get(at..at + 4)
            .ok_or("Truncated Skate 1 depth map")?
            .try_into()?,
    ))
}

use crate::skate1_city::heightmap::DepthMap;

fn visit_world(
    source: &Path,
    selected: Option<&HashSet<u64>>,
    mut visit: impl FnMut(&Arena, &[Vec<u8>; 5]) -> Result<()>,
) -> Result<()> {
    let root = source.join("data/content/world/stream");
    let map = host_path::read(&root.join("BAM.xsm"))?;
    let rows = map.get(32..).ok_or("Skate 1 world collection table")?;
    let mut stream = host_path::open(&root.join("BAM.xsf"))?;
    for row in rows.chunks_exact(40) {
        let id = u64::from_be_bytes(row[..8].try_into()?);
        if selected.is_some_and(|selected| !selected.contains(&id)) {
            continue;
        }
        let mut bytes = vec![0; word(row, 20)? as usize];
        stream.seek(SeekFrom::Start(u64::from(word(row, 16)?)))?;
        stream.read_exact(&mut bytes)?;
        for asset in CollectionPayload::parse(&bytes, word(row, 24)?)?.assets {
            let decoded = refpack::decompress(&bytes[asset.data_range])?;
            let resources = Arena::split_file_resources(&decoded)?;
            visit(&Arena::parse(&resources)?, &resources)?;
        }
    }
    Ok(())
}

pub(crate) fn surface_resources(source: &Path) -> Result<(Vec<u8>, Vec<u8>)> {
    use skate2_formats::{
        attrib::string_hash64 as hash, material::R_MATERIAL_DATA_TYPE_ID, mount::MountSet,
    };
    let mut mounts = MountSet::new();
    mounts.set_loose_root(source);
    let vault = crate::skate1_import::attrib_db::AttribDb::load(&mounts, &["data/db/skater.vlt"])?;
    let string = |bytes: &[u8], offset| -> Result<String> {
        let value = bytes.get(offset..).ok_or("Skate 1 material name offset")?;
        Ok(
            std::str::from_utf8(value.split(|byte| *byte == 0).next().unwrap_or_default())?
                .to_owned(),
        )
    };
    let mut details = BTreeMap::<(u64, u64), Option<f32>>::new();
    let mut shadow_maps = b"S1HM".to_vec();
    let mut shadow_hashes = HashSet::new();
    let mut reflective_channels = BTreeMap::<(String, String), (usize, usize, String)>::new();
    let mut fresnel = BTreeMap::new();
    let audit_materials = std::env::var_os("SKATE2_AUDIT_SKATE1_GLASS").is_some();
    visit_world(source, None, |arena, resources| {
        for entry in arena
            .dictionary
            .iter()
            .filter(|entry| entry.type_id == DEPTH_MAP)
        {
            let raw = arena
                .object_bytes(resources, entry)
                .ok_or("Missing Skate 1 shadow height map")?;
            DepthMap::parse(raw)?;
            if shadow_hashes.insert(Sha256::digest(raw)) {
                shadow_maps.extend(u32::try_from(raw.len())?.to_le_bytes());
                shadow_maps.extend_from_slice(raw);
            }
        }
        for entry in arena
            .dictionary
            .iter()
            .filter(|entry| entry.type_id == R_MATERIAL_DATA_TYPE_ID)
        {
            let raw = arena
                .object_bytes(resources, entry)
                .ok_or("Missing native material object")?;
            let table = word(raw, 8)? as usize;
            for i in 0..word(raw, 0)? as usize {
                let row = table + i * 12;
                let start = word(raw, row + 8)? as usize;
                let (mut diffuse, mut detail, mut shader) = (0, 0, String::new());
                let mut audited = Vec::new();
                for j in 0..word(raw, row)? as usize {
                    let channel = start + j * 24;
                    let name = string(raw, word(raw, channel)? as usize)?;
                    if audit_materials {
                        let id = u64::from_be_bytes(raw[channel + 8..channel + 16].try_into()?);
                        let tag = word(raw, channel + 4)? as usize;
                        audited.push((name.clone(), id, string(raw, tag).unwrap_or_default()));
                    }
                    match name.as_str() {
                        "diffuse" => {
                            diffuse = u64::from_be_bytes(raw[channel + 8..channel + 16].try_into()?)
                        }
                        "detail" => {
                            detail = u64::from_be_bytes(raw[channel + 8..channel + 16].try_into()?)
                        }
                        "AttribulatorMaterialName" => {
                            shader = string(raw, word(raw, channel + 4)? as usize)?
                        }
                        _ => {}
                    }
                }
                let stem = shader.strip_prefix("model_").unwrap_or(&shader);
                let family = stem
                    .strip_prefix('p')
                    .and_then(|s| s.split_at_checked(2))
                    .filter(|(prefix, _)| prefix.bytes().all(|c| c.is_ascii_digit()))
                    .map_or(stem, |(_, family)| family);
                if audit_materials && family.contains("environment") {
                    fresnel.entry(stem.to_owned()).or_insert_with(|| {
                        [
                            "fresnel_exponent",
                            "spec_power",
                            "spec_tint",
                            "spec_multiplier",
                            "spec_shadow_mintapermax",
                        ]
                        .map(|name| {
                            [stem, family].into_iter().find_map(|label| {
                                let attr = vault.attribute(
                                    hash("material_model"),
                                    hash(label),
                                    hash(name),
                                )?;
                                let data = attr.value_bytes(0)?;
                                Some(
                                    data.chunks_exact(4)
                                        .take(4)
                                        .map(|chunk| f32::from_be_bytes(chunk.try_into().unwrap()))
                                        .collect::<Vec<_>>(),
                                )
                            })
                        })
                    });
                    for (name, id, tag) in audited {
                        let row = reflective_channels
                            .entry((family.to_owned(), name))
                            .or_default();
                        row.0 += 1;
                        if id != 0 {
                            row.1 += 1;
                            row.2 = format!("{id:016x} {tag}");
                        }
                    }
                }
                if diffuse == 0 || detail == 0 {
                    continue;
                }
                let scale = if matches!(
                    family,
                    "detaillightmap"
                        | "detailnormallightmap"
                        | "detailspeclightmap"
                        | "stencildetaillightmap"
                ) {
                    [stem, &shader, family].into_iter().find_map(|label| {
                        let attr = vault.attribute(
                            hash("material_model"),
                            hash(label),
                            hash("normal_map_multiplier"),
                        )?;
                        let value =
                            f32::from_be_bytes(attr.value_bytes(0)?.get(..4)?.try_into().ok()?);
                        (value.is_finite() && value > 0.0).then_some(value)
                    })
                } else {
                    None
                };
                let guid = |texture| {
                    crate::skate1_import::skate1_world_pack::id("texture", texture) & !(1u64 << 62)
                };
                details
                    .entry((guid(diffuse), guid(detail)))
                    .and_modify(|old| {
                        if *old != scale {
                            *old = None;
                        }
                    })
                    .or_insert(scale);
            }
        }
        Ok(())
    })?;
    for ((shader, channel), (count, nonzero, sample)) in reflective_channels {
        println!("{shader} {channel}: {count}, {nonzero} nonzero, {sample}");
    }
    for (shader, values) in fresnel {
        println!("{shader}: {values:?}");
    }
    let mut bytes = Vec::new();
    for ((diffuse, detail), scale) in details {
        if let Some(scale) = scale {
            bytes.extend(diffuse.to_le_bytes());
            bytes.extend(detail.to_le_bytes());
            bytes.extend(scale.to_le_bytes());
        }
    }
    println!(
        "Skate 1 San Vanelona: {} authored detail-normal bindings",
        bytes.len() / 20
    );
    println!(
        "Skate 1 San Vanelona: {} original shadow height maps ({} bytes)",
        shadow_hashes.len(),
        shadow_maps.len()
    );
    Ok((bytes, shadow_maps))
}
