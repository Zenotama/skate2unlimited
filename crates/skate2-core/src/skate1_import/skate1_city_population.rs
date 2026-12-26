//! Convert Skate 1's ambient character and vehicle recipes for the stock loader.

use super::Result;
use crate::skate1_import::{skate1_mesh, skate1_pack, skate1_rig, skate1_texture};
use skate2_formats::{
    big::BigEntryKey,
    material::{
        MaterialChannel, MaterialChannelValue, R_MATERIAL_DATA_TYPE_ID, RenderMaterialData,
    },
    mount::MountedBig,
    recipe::{
        CHARACTER_RECIPE_VERSION, CharacterAssetKind, CharacterRecipe, CharacterShaderParameter,
    },
    render::{R_MODEL_DATA_TYPE_ID, RenderModelData},
    rw4::Arena,
};
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
};

const AMBIENT_TEXTURE_DOMAIN: u64 = 0xa514_0000_0000_0000;
const VEHICLE_FLAT_NORMAL: u64 = AMBIENT_TEXTURE_DOMAIN | 1;

fn recipe_v4(bytes: &[u8]) -> Result<CharacterRecipe> {
    let end = bytes.len().checked_sub(4).ok_or("Short Skate 1 recipe")?;
    if end < 4
        || bytes[..4] != 4u32.to_be_bytes()
        || u32::from_be_bytes(bytes[end..].try_into()?) as usize != end
    {
        return Err("Invalid Skate 1 recipe header or footer".into());
    }
    // CharacterSchema::Pack in Skate 1 ends immediately after the last LOD.
    // Version 7 adds a customization flag, alignment and a new size footer.
    let mut modern = bytes[..end].to_vec();
    modern[..4].copy_from_slice(&CHARACTER_RECIPE_VERSION.to_be_bytes());
    modern.resize((end + 1).next_multiple_of(4), 0);
    modern.extend(u32::try_from(modern.len())?.to_be_bytes());
    Ok(CharacterRecipe::parse(&modern)?)
}

fn remap_material_textures(
    bytes: &mut [u8],
    textures: &HashMap<u64, u64>,
    coverage: &HashMap<u64, u64>,
    vehicle: bool,
) -> Result<()> {
    let resources = Arena::split_file_resources(bytes)?;
    let arena = Arena::parse(&resources)?;
    for entry in arena
        .dictionary
        .iter()
        .filter(|e| e.type_id == R_MATERIAL_DATA_TYPE_ID)
    {
        let object = arena
            .object_bytes(&resources, entry)
            .ok_or("Ambient material bounds")?;
        let data = RenderMaterialData::parse(object)?;
        let relative = u32::from_be_bytes(object[12..16].try_into()?) as usize;
        let base = resources
            .iter()
            .take(entry.resource_index)
            .map(Vec::len)
            .sum::<usize>()
            + entry.object_range.start;
        for (index, channel) in data.channels.iter().enumerate() {
            let MaterialChannelValue::Raster { guid, .. } = channel.value else {
                continue;
            };
            let id = match channel.shader_input.as_str() {
                "alpha" => coverage.get(&guid).or_else(|| textures.get(&guid)),
                "normal" if vehicle => textures.get(&guid).or(Some(&VEHICLE_FLAT_NORMAL)),
                _ => textures.get(&guid),
            };
            let Some(id) = id else {
                continue;
            };
            let start = base + relative + index * 32 + 16;
            bytes[start..start + 8].copy_from_slice(&id.to_be_bytes());
        }
    }
    Ok(())
}

fn write_vehicle_channels(object: &[u8], fallback: &[CharacterShaderParameter]) -> Result<Vec<u8>> {
    let data = RenderMaterialData::parse(object)?;
    let mut rows = Vec::new();
    let mut out = object[..data.channels_offset as usize].to_vec();
    for (index, material) in data.materials.iter().copied().enumerate() {
        let start = rows.len();
        rows.extend_from_slice(data.channels_for(material));
        for name in ["diffuse", "environment", "normal"] {
            if rows[start..].iter().any(|channel| {
                channel.shader_input == name
                    && matches!(channel.value, MaterialChannelValue::Raster { .. })
            }) {
                continue;
            }
            let guid = fallback
                .iter()
                .find(|param| param.channel_name == name)
                .map(|param| param.asset_id)
                .or_else(|| (name == "normal").then_some(VEHICLE_FLAT_NORMAL))
                .ok_or_else(|| {
                    format!("Vehicle LOD has no {name} texture in the source material or recipe")
                })?;
            rows.push(MaterialChannel {
                shader_input: name.into(),
                flags: 0,
                image_channel: 0,
                value: MaterialChannelValue::Raster {
                    guid,
                    stream_name: format!("0x{guid:016x}"),
                    serialized_stream_pointer: 0,
                },
            });
        }
        let at = data.materials_offset as usize + index * 12;
        out[at..at + 4].copy_from_slice(&u32::try_from(rows.len() - start)?.to_be_bytes());
        out[at + 8..at + 12]
            .copy_from_slice(&(data.channels_offset + u32::try_from(start * 32)?).to_be_bytes());
    }
    out[4..8].copy_from_slice(&u32::try_from(rows.len())?.to_be_bytes());
    let strings = out.len() + rows.len() * 32;
    out[16..20].copy_from_slice(&u32::try_from(strings)?.to_be_bytes());
    out.resize(strings, 0);
    let add_string = |out: &mut Vec<u8>, value: &str| -> Result<[u8; 4]> {
        if value.is_empty() {
            return Ok([0; 4]);
        }
        let at = u32::try_from(out.len())?.to_be_bytes();
        out.extend(value.as_bytes());
        out.push(0);
        Ok(at)
    };
    for (index, channel) in rows.iter().enumerate() {
        let at = data.channels_offset as usize + index * 32;
        let name = add_string(&mut out, &channel.shader_input)?;
        out[at..at + 4].copy_from_slice(&name);
        out[at + 4..at + 6].copy_from_slice(&channel.flags.to_be_bytes());
        out[at + 6..at + 8].copy_from_slice(&channel.image_channel.to_be_bytes());
        match &channel.value {
            MaterialChannelValue::ScalarConstant(values) => {
                for (target, value) in out[at + 16..at + 32].chunks_exact_mut(4).zip(values) {
                    target.copy_from_slice(&value.to_be_bytes());
                }
            }
            MaterialChannelValue::Raster {
                guid,
                stream_name,
                serialized_stream_pointer,
            } => {
                let name = add_string(&mut out, stream_name)?;
                out[at + 16..at + 24].copy_from_slice(&guid.to_be_bytes());
                out[at + 24..at + 28].copy_from_slice(&name);
                out[at + 28..at + 32].copy_from_slice(&serialized_stream_pointer.to_be_bytes());
            }
        }
    }
    RenderMaterialData::parse(&out)?;
    Ok(out)
}

fn bind_vehicle_geometry(bytes: &[u8], fallback: &[CharacterShaderParameter]) -> Result<Vec<u8>> {
    let mut resources = Arena::split_file_resources(bytes)?;
    let arena = Arena::parse(&resources)?;
    let mut updates = Vec::new();
    for (index, entry) in arena
        .dictionary
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.type_id == R_MATERIAL_DATA_TYPE_ID)
    {
        let object = arena
            .object_bytes(&resources, entry)
            .ok_or("Vehicle material bounds")?;
        updates.push((
            index,
            write_vehicle_channels(object, fallback)?,
            entry.type_id,
        ));
    }
    skate1_mesh::replace_objects(&mut resources, &arena, updates)?;
    Ok(resources.into_iter().flatten().collect())
}

fn vehicle_texture_path(id: u64) -> String {
    format!(r"data\content\vehicle\texture\0x{id:016x}.rx2")
}

pub(super) fn prepare(source: &Path, stock: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
    let ambient = MountedBig::open(source.join("data/content/livingworld.big"), false)?;
    let mut files = BTreeMap::new();
    let mut rosters = BTreeMap::<&str, Vec<String>>::new();
    let mut native_binds = BTreeMap::new();
    let target = skate1_rig::pedestrian_target(stock)?;
    let vehicle_target = skate1_rig::Target::default();
    let normal_source = 0x0000_3c16_03e3_874b;
    let normal_path = format!(r"data\content\vehicle\texture\0x{normal_source:016x}.rx2");
    let mut normal =
        skate1_texture::convert(&ambient.read_path(&normal_path)?, "flat_normal", None)?;
    skate1_pack::remap_guids(
        &mut normal,
        &HashMap::from([(normal_source, VEHICLE_FLAT_NORMAL)]),
    )?;
    files.insert(
        format!(r"data\content\vehicle\texture\0x{VEHICLE_FLAT_NORMAL:016x}.rx2"),
        normal,
    );
    for entry in &ambient.archive().entries {
        let BigEntryKey::Name(path) = &entry.key else {
            continue;
        };
        let path = path.to_ascii_lowercase();
        let Some(path) = path.strip_suffix(".recipe") else {
            continue;
        };
        let (directory, name) = path
            .rsplit_once('\\')
            .ok_or("Ambient recipe name has no directory")?;
        let namespace = match directory {
            r"data\content\recipe\livingworld" => "livingworld",
            r"data\content\recipe\vehicle" => "vehicle",
            _ => continue,
        };
        let mut recipe = recipe_v4(&ambient.read_entry(entry)?)?;
        let vehicle = namespace == "vehicle";
        let mut vehicle_spec = HashMap::new();
        if vehicle {
            for model in recipe
                .components
                .iter_mut()
                .flat_map(|component| &mut component.models)
            {
                // The semi's LOD0 shipped with a Pipeline Missing Material
                // sentinel. Its nearest authored LOD supplies the same atlas.
                let donor = model
                    .lods
                    .iter()
                    .filter(|lod| !lod.material_instances.is_empty())
                    .min_by_key(|lod| lod.level)
                    .ok_or("Vehicle has no authored material")?
                    .material_instances
                    .clone();
                for lod in &mut model.lods {
                    if lod.material_instances.is_empty() {
                        lod.material_instances.clone_from(&donor);
                    }
                    for material in lod
                        .material_instances
                        .iter()
                        .flat_map(|instance| &instance.materials)
                    {
                        let param = |name| {
                            material
                                .shader_parameters
                                .iter()
                                .find(|parameter| parameter.channel_name == name)
                                .map(|parameter| parameter.asset_id)
                        };
                        if let Some(diffuse) = param("diffuse") {
                            let exact_mask = param("specular");
                            let mask = vehicle_spec.entry(diffuse).or_insert(exact_mask);
                            if exact_mask.is_some() {
                                *mask = exact_mask;
                            }
                        }
                    }
                }
            }
        }
        let source_requests = recipe.asset_requests(namespace);
        recipe.schema_name = format!("s1_{}", recipe.schema_name);
        let texture_id = |id| {
            AMBIENT_TEXTURE_DOMAIN
                | (skate1_pack::id("ambient-texture", id) & 0x0000_ffff_ffff_fffe)
        };
        let textures: HashMap<_, _> = source_requests
            .iter()
            .filter(|r| r.kind == CharacterAssetKind::Texture)
            .map(|request| (request.source_asset_id, texture_id(request.source_asset_id)))
            .collect();
        let mut coverage = HashMap::new();
        for part in &mut recipe.components {
            for model in &mut part.models {
                for lod in &mut model.lods {
                    for param in lod
                        .material_instances
                        .iter_mut()
                        .flat_map(|i| &mut i.materials)
                        .flat_map(|m| &mut m.shader_parameters)
                    {
                        if part.name.eq_ignore_ascii_case("hair")
                            && matches!(
                                param.channel_name.as_str(),
                                "transparency" | "transparent" | "alpha"
                            )
                        {
                            let source = param.asset_id;
                            param.asset_id = skate1_pack::id("ambient-hair-coverage", source);
                            param.channel_name = "alpha".into();
                            coverage.insert(source, param.asset_id);
                        } else {
                            param.asset_id = texture_id(param.asset_id);
                        }
                    }
                }
            }
        }
        let vehicle_bindings: HashMap<_, _> = if vehicle {
            recipe
                .components
                .iter()
                .flat_map(|component| &component.models)
                .flat_map(|model| &model.lods)
                .map(|lod| {
                    (
                        lod.arena_asset_id,
                        lod.material_instances
                            .iter()
                            .flat_map(|instance| &instance.materials)
                            .flat_map(|material| &material.shader_parameters)
                            .cloned()
                            .collect::<Vec<_>>(),
                    )
                })
                .collect()
        } else {
            HashMap::new()
        };
        for (source, owned) in source_requests.iter().zip(recipe.asset_requests(namespace)) {
            if files.contains_key(&owned.entry_path) {
                continue;
            }
            let mut bytes = ambient
                .read_path(&source.entry_path)
                .map_err(|err| format!("{name}: {}: {err}", source.entry_path))?;
            match source.kind {
                CharacterAssetKind::Geometry => {
                    let schema = recipe.schema_name.to_ascii_lowercase();
                    if !vehicle
                        && !native_binds.contains_key(&schema)
                        && let Some(bind) = original_body_bind(&bytes)?
                    {
                        native_binds.insert(schema, bind);
                    }
                    let (rig, mode) = if vehicle {
                        (&vehicle_target, "Vehicle")
                    } else {
                        (&target, "Pedestrian")
                    };
                    bytes = skate1_mesh::convert(&bytes, rig, mode)
                        .map_err(|err| format!("{name}: {}: {err}", source.entry_path))?;
                    let hair = source
                        .entry_path
                        .split('\\')
                        .nth_back(1)
                        .is_some_and(|part| part.eq_ignore_ascii_case("hair"));
                    let empty = HashMap::new();
                    remap_material_textures(
                        &mut bytes,
                        &textures,
                        if hair { &coverage } else { &empty },
                        vehicle,
                    )?;
                    if let Some(bindings) = vehicle_bindings.get(&source.source_asset_id) {
                        bytes = bind_vehicle_geometry(&bytes, bindings)
                            .map_err(|err| format!("{}: {err}", source.entry_path))?;
                    }
                }
                CharacterAssetKind::Texture => {
                    if coverage.get(&source.source_asset_id) == Some(&owned.source_asset_id) {
                        bytes = skate1_texture::convert(&bytes, "alpha", None)?;
                    }
                    if let Some(mask) = vehicle_spec.get(&source.source_asset_id) {
                        // Stock vehicle shaders read specular strength from diffuse alpha.
                        // Skate 1's opaque albedo and its separate specular atlas are distinct.
                        let mask = mask
                            .map(|id| ambient.read_path(&vehicle_texture_path(id)))
                            .transpose()?;
                        bytes = skate1_texture::convert(&bytes, "diffuse", mask.as_deref())?;
                    }
                    skate1_pack::remap_guids(
                        &mut bytes,
                        &HashMap::from([(source.source_asset_id, owned.source_asset_id)]),
                    )?;
                }
            }
            files.insert(owned.entry_path, bytes);
        }
        if vehicle {
            // The geometry binds this raster for LODs without a source normal map.
            for material in recipe
                .components
                .iter_mut()
                .flat_map(|part| &mut part.models)
                .flat_map(|model| &mut model.lods)
                .flat_map(|lod| &mut lod.material_instances)
                .flat_map(|instance| &mut instance.materials)
            {
                material.shader_parameters.push(CharacterShaderParameter {
                    channel_name: "skate1NeutralNormal".into(),
                    asset_id: VEHICLE_FLAT_NORMAL,
                });
            }
        }
        let name = format!("s1_{name}");
        let encoded = recipe.encode()?;
        CharacterRecipe::parse(&encoded)?;
        files.insert(
            format!(r"data\content\recipe\{namespace}\{name}.recipe"),
            encoded,
        );
        rosters.entry(namespace).or_default().push(name);
    }
    println!(
        "Skate city population: {} pedestrian recipes, {} traffic recipes",
        rosters["livingworld"].len(),
        rosters["vehicle"].len()
    );
    files.insert(
        r"data\skate1\population.json".into(),
        serde_json::to_vec(&rosters)?,
    );
    files.insert(
        r"data\skate1\animation\pedestrian_binds.json".into(),
        serde_json::to_vec(&native_binds)?,
    );
    Ok(files)
}

fn original_body_bind(bytes: &[u8]) -> Result<Option<BTreeMap<String, [f32; 16]>>> {
    let resources = Arena::split_file_resources(bytes)?;
    let arena = Arena::parse(&resources)?;
    for entry in arena
        .dictionary
        .iter()
        .filter(|entry| entry.type_id == R_MODEL_DATA_TYPE_ID)
    {
        let model = RenderModelData::parse(
            arena
                .object_bytes(&resources, entry)
                .ok_or("Skate 1 body model")?,
        )?;
        let has = |required| {
            model
                .bone_names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(required))
        };
        if !has("hips") || !has("lefthand") || !has("righthand") {
            continue;
        }
        return Ok(Some(
            model
                .bone_names
                .into_iter()
                .map(|name| name.to_ascii_lowercase())
                .zip(model.inverse_bind_pose)
                .collect(),
        ));
    }
    Ok(None)
}
