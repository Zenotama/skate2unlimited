//! Keep the saved None identifier and retail thigh-down compatibility.
//! None draws the same boxer shell as supported pants, with the legs exposed.
use skate2_formats::{
    cac_parts::{CacPartDb, DATABASE_PATH},
    mount::MountSet,
    recipe::{CharacterModel, CharacterRecipe},
};
use std::sync::OnceLock;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub(crate) const MODEL: u64 = 0xf380_396e_64d9_5b22;
pub(crate) const RETRO_SHORTS: u64 = 0x8ad9_f5b7_b499_2261;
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

// Use the same thigh-down family as No Pants. The original recipe can have
// no legs at all, or a knee-down cut selected for the saved cuff rolls.
pub(crate) fn supply_legs(db: &CacPartDb, recipe: &mut CharacterRecipe) -> Option<()> {
    use skate2_formats::{recipe::CharacterComponent, skater_profile::CacPartId};
    let custom = recipe.customizations.as_ref()?;
    let parts = |slot: u8| {
        recipe.components.iter()
            .filter(move |c| c.name == skate2_formats::cac_parts::SLOT_NAMES[slot as usize])
            .flat_map(|c| &c.models)
            .filter_map(move |m| db.parts_in_slot(slot).find(|p| p.model_id == m.asset_id
                && m.lods.iter().flat_map(|l| &l.material_instances)
                    .flat_map(|i| &i.materials).any(|mat| mat.asset_id == p.material_id)))
    };
    let tone = [1, 0, 3, 18, 22, 23].into_iter().flat_map(parts)
        .map(|p| p.attributes[35]).find(|&v| v != u16::MAX)?;
    let sock = parts(17).next().map(|p| p.attributes[36]);
    let bare = db.parts_in_slot(15).find(|p| p.model_id == RETRO_SHORTS)?;
    let leg = db.parts_in_slot(1).find(|p| {
        p.attributes[13] == bare.attributes[13] && p.attributes[23] == bare.attributes[22]
            && p.attributes[35] == tone && match sock {
                Some(style) if style != u16::MAX => p.attributes[33] == style,
                _ => p.attributes[33] == u16::MAX || db.string(p.attributes[33]).ok() == Some("none"),
            }
    })?;
    let id = CacPartId { model: leg.model_id, material: leg.material_id };
    let master = db.master.components.iter().find(|c| c.name == "Leg")?;
    let mut colours = custom.clone();
    for colour in colours.colours.iter_mut().filter(|c| c.key == 4) {
        colour.model_id = id.model;
        colour.material_id = id.material;
    }
    let model = crate::edit_skater_character::compose_model(db, master, id, &colours).ok()?;
    let component = CharacterComponent { name: master.name.clone(), models: vec![model] };
    if let Some(existing) = recipe.components.iter_mut().find(|c| c.name == "Leg") {
        *existing = component;
    } else {
        recipe.components.push(component);
    }
    Some(())
}

pub(crate) fn full_legs(scene: &crate::character::CharacterScene) -> bool {
    scene.components.iter().any(|c| c.name == "Pants" && c.models.len() > 1
        && c.models.iter().any(|m| m.asset_id == MODEL))
        && scene.components.iter().any(|c| c.name == "Leg" && c.models.iter().any(|m|
            matches!(m.asset_id, 0xea16_e87d_e687_cf17 | 0x98cc_67af_fcfd_4e88 | 0x85a7_38ba_7ae9_c3e2)))
}

/// Only the mounted render copy may change. Preserve the saved recipe.
pub(crate) fn layered(
    mounts: &MountSet,
    recipe: &CharacterRecipe,
) -> Result<Option<CharacterRecipe>> {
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
    static PARTS: OnceLock<CacPartDb> = OnceLock::new();
    if PARTS.get().is_none() {
        let _ = PARTS.set(CacPartDb::parse(&mounts.read_path(DATABASE_PATH)?)?);
    }
    let db = PARTS.get().ok_or("retail part table missing")?;
    static LINER: OnceLock<CharacterModel> = OnceLock::new();
    let liner = if let Some(model) = LINER.get() {
        model
    } else {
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
    let _ = supply_legs(db, &mut layered);
    Ok(Some(layered))
}

/// Retire only the old UV island. Preserve vertex and draw numbering for
/// blend shapes, skin palettes, cloth and belt geometry. Cargo LOD 2 shares
/// the last edge with the denim, so classify complete triangles only.
pub(crate) fn fit_layers(
    mounts: &MountSet,
    scene: &mut crate::character::CharacterScene,
) -> Result<()> {
    use skate2_formats::render::{
        NativeVertexAttributeValues as Values, PRIMITIVE_TYPE_TRIANGLE_LIST, VertexSemantic,
    };
    for part in scene.components.iter_mut().filter(|c| c.name == "Pants") {
        if !part.models.iter().any(|m| m.asset_id == MODEL) {
            continue;
        }
        let band = crate::boxer_mesh::Band::load(mounts)?;
        for model in &mut part.models {
            if model.asset_id == MODEL {
                for (level, lod) in model.lods.iter_mut().enumerate() {
                    crate::boxer_mesh::install(lod, level, band)?;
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
