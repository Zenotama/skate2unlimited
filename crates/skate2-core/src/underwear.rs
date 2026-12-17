//! Keep the saved None identifier and retail thigh-down compatibility.
//! During base mesh inspection the render recipe omits this placeholder.
use skate2_formats::{
    cac_parts::{CacPartDb, DATABASE_PATH},
    mount::MountSet,
    recipe::{CharacterModel, CharacterRecipe},
};
use std::sync::OnceLock;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub(crate) const MODEL: u64 = 0xf380_396e_64d9_5b22;
const RETRO_SHORTS: u64 = 0x8ad9_f5b7_b499_2261;
const GREY: u64 = 0x0000_5b18_03e3_87e5;
const SLOT: u8 = 15;

// Keep existing saves and the None row on the same part ID.
pub(crate) fn underwear_part() -> skate2_formats::skater_profile::CacPartId {
    skate2_formats::skater_profile::CacPartId {
        model: MODEL,
        material: GREY,
    }
}

pub(crate) fn add_catalog_item(db: &mut CacPartDb) -> Result<()> {
    if db.find(SLOT, MODEL, GREY).is_some() {
        return Ok(());
    }
    let mut part = db
        .find(SLOT, RETRO_SHORTS, GREY)
        .ok_or("Retro Shorts part missing")?
        .clone();
    let mut model = db
        .master
        .components
        .iter()
        .find(|component| component.name == "Pants")
        .and_then(|component| {
            component
                .models
                .iter()
                .find(|model| model.asset_id == RETRO_SHORTS)
        })
        .ok_or("Retro Shorts model missing")?
        .clone();
    model.asset_id = MODEL;
    part.model_id = MODEL;
    part.cost = 0;
    part.default = 0;
    part.colourizable = 0;
    part.logoable = 0;
    for index in [7, 37, 41] {
        part.attributes[index] = u16::MAX;
    }
    db.insert_local_part(part, model)?;
    Ok(())
}

// Leave the experimental liner available in source while inspecting stock
// body sections. The catalog and saved customizations stay reversible.
pub(crate) const FITTED_LINER: bool = false;

fn without_liner(recipe: &CharacterRecipe) -> Option<CharacterRecipe> {
    let placeholder = |model: &CharacterModel| model.asset_id == MODEL;
    if !recipe.components.iter().any(|part| {
        part.name == "Pants" && part.models.iter().any(placeholder)
    }) {
        return None;
    }
    let mut bare = recipe.clone();
    for part in bare.components.iter_mut().filter(|part| part.name == "Pants") {
        part.models.retain(|model| !placeholder(model));
    }
    Some(bare)
}

/// Only the render copy may change. Preserve leg selection and component indices.
pub(crate) fn layered(
    mounts: &MountSet,
    recipe: &CharacterRecipe,
) -> Result<Option<CharacterRecipe>> {
    if !FITTED_LINER {
        return Ok(without_liner(recipe));
    }
    if !recipe.customizations.as_ref().is_some_and(|c| c.is_male) {
        return Ok(None);
    }
    let Some(index) = recipe.components.iter().position(|c| c.name == "Pants") else {
        return Ok(None);
    };
    let models = &recipe.components[index].models;
    if models.len() != 1 || crate::pants_fit::Fit::of(models[0].asset_id).is_none() {
        return Ok(None);
    }
    // Stock part metadata never changes on an outfit switch. Geometry is
    // still loaded through the normal per-body morph and preview caches.
    static LINER: OnceLock<CharacterModel> = OnceLock::new();
    let liner = if let Some(model) = LINER.get() {
        model
    } else {
        let db = CacPartDb::parse(&mounts.read_path(DATABASE_PATH)?)?;
        let mut model = db
            .master
            .components
            .iter()
            .find(|c| c.name == "Pants")
            .and_then(|c| c.models.iter().find(|m| m.asset_id == RETRO_SHORTS))
            .ok_or("missing boxer base model")?
            .clone();
        model.asset_id = MODEL;
        for lod in &mut model.lods {
            for instance in &mut lod.material_instances {
                let selected = instance
                    .materials
                    .iter()
                    .find(|m| m.asset_id == GREY)
                    .or_else(|| instance.materials.iter().min_by_key(|m| m.asset_id))
                    .cloned();
                instance.materials = selected.into_iter().collect();
            }
        }
        LINER.get_or_init(|| model)
    };
    let mut layered = recipe.clone();
    layered.components[index].models.push(liner.clone());
    Ok(Some(layered))
}

/// Retire only the old UV island. Preserve vertex and draw numbering for
/// blend shapes, skin palettes, cloth and belt geometry. Cargo LOD 2 shares
/// the last edge with the denim, so classify complete triangles only.
pub(crate) fn fit_layers(scene: &mut crate::character::CharacterScene) -> Result<()> {
    use skate2_formats::render::{
        NativeVertexAttributeValues as Values, PRIMITIVE_TYPE_TRIANGLE_LIST, VertexSemantic,
    };
    for part in scene.components.iter_mut().filter(|c| c.name == "Pants") {
        if !part.models.iter().any(|m| m.asset_id == MODEL) {
            continue;
        }
        for model in &mut part.models {
            if model.asset_id == MODEL {
                for (level, lod) in model.lods.iter_mut().enumerate() {
                    crate::boxer_mesh::install(lod, level)?;
                }
                continue;
            }
            if crate::pants_fit::Fit::of(model.asset_id).is_none() {
                continue;
            }
            for lod in &mut model.lods {
                for mesh in &mut lod.arena.meshes {
                    let g = &mut mesh.geometry;
                    let Some(attr) = g
                        .attributes
                        .iter()
                        .find(|a| a.semantic == VertexSemantic::TextureCoordinate(0))
                    else {
                        continue;
                    };
                    let lining = |i: usize| match &attr.values {
                        Values::Float2(v) => v.get(i).is_some_and(|uv| uv[1] < 0.097),
                        Values::Float4(v) => v.get(i).is_some_and(|uv| uv[1] < 0.097),
                        _ => false,
                    };
                    for draw in &g.draws {
                        if draw.primitive_type != PRIMITIVE_TYPE_TRIANGLE_LIST {
                            continue;
                        }
                        let start = draw.start_index as usize;
                        for face in
                            g.indices[start..start + draw.index_count as usize].chunks_exact_mut(3)
                        {
                            if face.iter().all(|&i| {
                                lining((i64::from(i) + i64::from(draw.base_vertex_index)) as usize)
                            }) {
                                let first = face[0];
                                face.fill(first);
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
