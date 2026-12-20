//! Skate 3's retail female appearance and the inactive female outfit.
use crate::{attribute_runtime::AttributeRuntimeVault, edit_skater_record as record_ops};
use skate2_formats::{
    cac_parts::CacPartDb,
    recipe::CharacterRecipe,
    skater_profile::{CacPartId, CacRecord},
};
use std::sync::Arc;

pub(crate) const HEAD: u64 = 0xf2fd_b9aa_8ec6_271c;
pub(crate) const EYES: u64 = 0xdbe5_ecdf_58eb_9a5a;
pub(crate) const OUTFIT_SIZE: usize = 17_060;
const FEMALE_OUTFIT: std::ops::Range<usize> = 16 + OUTFIT_SIZE..16 + OUTFIT_SIZE * 2;

pub(crate) fn wearing(record: &CacRecord) -> bool {
    !record.data.is_male && record.installed_parts[3].model == HEAD
}

pub(crate) fn recipe_uses_skate3(recipe: &CharacterRecipe) -> bool {
    recipe.components.iter().any(|part| {
        part.name == "Rostral" && part.models.iter().any(|model| model.asset_id == HEAD)
    })
}

pub(crate) fn morph_vault() -> Result<Arc<AttributeRuntimeVault>, String> {
    crate::skate3::linked()
        .ok_or("Skate 3 female model requires linked Skate 3 data")?
        .female_morph_vault()
}

pub(crate) fn available(db: &CacPartDb) -> bool {
    db.parts_in_slot(3).any(|part| part.model_id == HEAD)
        && db.parts_in_slot(9).any(|part| part.model_id == EYES)
        && morph_vault().is_ok()
        && retail_recipe().is_ok()
}

fn retail_recipe() -> record_ops::RecordResult<CharacterRecipe> {
    let data =
        crate::skate3::linked().ok_or("Skate 3 female model requires linked Skate 3 data")?;
    let bytes = data
        .mounts
        .read_path("data/cacrecipes/SavedRecipeFallbackFemale.bin")?;
    let recipe = CharacterRecipe::parse_skate3_fallback(&bytes)?;
    if !recipe_uses_skate3(&recipe)
        || recipe
            .customizations
            .as_ref()
            .is_none_or(|custom| custom.is_male || custom.morph_bits.len() != 19)
    {
        return Err("Skate 3 retail female fallback has unexpected appearance data".into());
    }
    Ok(recipe)
}

fn retail_record(
    db: &CacPartDb,
    vault: &Arc<AttributeRuntimeVault>,
) -> record_ops::RecordResult<CacRecord> {
    let recipe = retail_recipe()?;
    let mut parts = record_ops::default_parts(db, false);
    // Clothing and the face come from the shipped outfit; the board still uses Skate 2 parts.
    for (slot, id) in parts
        .iter_mut()
        .enumerate()
        .filter(|(slot, _)| !matches!(*slot, 11..=13))
    {
        *id = CacPartId::invalid();
        if let Some(model) = recipe
            .components
            .iter()
            .find(|part| part.name == skate2_formats::cac_parts::SLOT_NAMES[slot])
            .and_then(|part| part.models.first())
            && let Some(material) = model
                .lods
                .iter()
                .min_by_key(|lod| lod.level)
                .and_then(|lod| lod.material_instances.first())
                .and_then(|instance| instance.materials.first())
        {
            *id = CacPartId {
                model: model.asset_id,
                material: material.asset_id,
            };
        }
    }
    let mut record = record_ops::fresh_record_with_parts(db, vault, false, parts)?;
    let mut custom = skate2_formats::recipe::CharacterCustomizations::parse_prefix(
        record.customizations_bytes()?,
    )?
    .0;
    let retail = recipe
        .customizations
        .ok_or("Skate 3 female fallback has no customizations")?;
    for colour in &mut custom.colours {
        if let Some(authored) = retail
            .colours
            .iter()
            .find(|authored| authored.key == colour.key)
        {
            colour.base_rgb_bits = authored.base_rgb_bits;
            colour.highlight_rgb_bits = authored.highlight_rgb_bits;
        }
    }
    // Version six saves slimness before size. The runtime Vault numbers size first.
    custom.morph_bits[..19].copy_from_slice(&retail.morph_bits);
    custom.morph_bits.swap(0, 1);
    custom.morph_bits[19..].fill(0);
    record.replace_customizations(&custom.encode()?)?;
    Ok(record)
}

/// The native outfit format already holds face parts, skin, morphs and clothing.
/// Keep the other selection in a PC save leaf and leave the male outfit in its native slot.
pub(crate) fn swap(
    record: &mut CacRecord,
    other: &mut Option<Vec<u8>>,
    db: &CacPartDb,
    vault: &Arc<AttributeRuntimeVault>,
) -> record_ops::RecordResult<()> {
    let next_skate3 = !wearing(record);
    let mut next = record.clone();
    record_ops::store_outfit(&mut next, 1)?;
    let outgoing = read_outfit(&next)?;
    if let Some(saved) = other.as_ref() {
        record_ops::restore_outfit(&mut next, saved)?;
    } else {
        let mut defaults = if next_skate3 {
            retail_record(db, vault)?
        } else {
            record_ops::fresh_record(db, vault, false)?
        };
        record_ops::store_outfit(&mut defaults, 1)?;
        record_ops::restore_outfit(&mut next, &read_outfit(&defaults)?)?;
    }
    if next.data.is_male || wearing(&next) != next_skate3 {
        return Err("inactive female outfit does not match its model".into());
    }
    next.data.stance = record.data.stance;
    next.data.style = record.data.style;
    record_ops::store_outfit(&mut next, 1)?;
    *record = next;
    *other = Some(outgoing);
    Ok(())
}

pub(crate) fn read_outfit(record: &CacRecord) -> record_ops::RecordResult<Vec<u8>> {
    Ok(record
        .closet_and_customizations
        .get(FEMALE_OUTFIT)
        .ok_or("female CAC outfit absent")?
        .to_vec())
}
