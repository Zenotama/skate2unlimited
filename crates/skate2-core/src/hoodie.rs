//! Fitted linings follow the last T-shirt unless a separate undershirt is pinned.
use skate2_formats::{
    cac_parts::{CacPart, CacPartDb, SLOT_NAMES},
    recipe::{CharacterRecipe, CharacterCustomizations, customizations::Colour},
    skater_profile::CacPartId,
};

const OUTER: usize = 23;
const REQUIRED_INNER: usize = 21;
const CATEGORY: u32 = 51;

fn part(db: &CacPartDb, slot: usize, id: CacPartId) -> Option<&CacPart> {
    db.find(slot as u8, id.model, id.material)
}

pub(crate) fn is_hoodie(db: &CacPartDb, p: &CacPart) -> bool {
    db.attribute(p, CATEGORY).ok() == Some("hoody")
}

pub(crate) fn is_shirt(db: &CacPartDb, p: &CacPart) -> bool {
    matches!(db.attribute(p, CATEGORY).ok(), Some("tshirt" | "ls_tshirt"))
}

pub(crate) fn has_fitted_lining(db: &CacPartDb, p: &CacPart) -> bool {
    p.attributes[REQUIRED_INNER] != u16::MAX
        && matches!(db.attribute(p, CATEGORY).ok(), Some("hoody" | "buttonshirt" | "jacket"))
}

/// A closed variant can roll up only if its wear-style family also
/// contains an open coat. Plain hoodies and short sleeves have no controls.
pub(crate) fn supports_sleeves(db: &CacPartDb, part: &CacPart) -> bool {
    if part.slot != OUTER as u8
        || !matches!(db.attribute(part, CATEGORY).ok(), Some("hoody" | "buttonshirt" | "jacket"))
        || db.attribute(part, 38).unwrap_or("").contains("shortsleeve")
    {
        return false;
    }
    let group = crate::ui::edit_skater::wear_style_group(part);
    has_fitted_lining(db, part)
        || group != u16::MAX && db.parts_in_slot(part.slot).any(|other| {
            other.attributes[13] == part.attributes[13]
                && crate::ui::edit_skater::wear_style_group(other) == group
                && matches!(other.used_in_game, 0 | u8::MAX)
                && has_fitted_lining(db, other)
        })
}

fn shirt_key(male: bool) -> i32 {
    if male { -3320 } else { -3321 }
}

fn shirt_note(key: i32, shirt: CacPartId) -> Colour {
    let encode = |id: u64| [id as u32, (id >> 32) as u32, 0];
    Colour {
        key,
        // The renderer searches by asset ID before it checks the colour's use.
        model_id: u64::MAX,
        material_id: u64::MAX,
        base_rgb_bits: encode(shirt.model),
        highlight_rgb_bits: encode(shirt.material),
    }
}

fn noted_shirt(colour: &Colour) -> CacPartId {
    if colour.model_id == u64::MAX && colour.material_id == u64::MAX {
        let decode = |bits: [u32; 3]| u64::from(bits[0]) | (u64::from(bits[1]) << 32);
        CacPartId {
            model: decode(colour.base_rgb_bits),
            material: decode(colour.highlight_rgb_bits),
        }
    } else {
        CacPartId {
            model: colour.model_id,
            material: colour.material_id,
        }
    }
}

pub(crate) fn shirt_texture(db: &CacPartDb, shirt: CacPartId) -> Option<u64> {
    db.master
        .components
        .iter()
        .find(|c| c.name == SLOT_NAMES[OUTER])?
        .models
        .iter()
        .find(|m| m.asset_id == shirt.model)?
        .lods
        .iter()
        .min_by_key(|l| l.level)?
        .material_instances
        .iter()
        .flat_map(|i| &i.materials)
        .find(|m| m.asset_id == shirt.material)?
        .shader_parameters
        .iter()
        .find(|p| p.channel_name == "diffuse")
        .map(|p| p.asset_id)
}


pub(crate) fn is_shirt_note(colour: &Colour) -> bool {
    matches!(colour.key, -3320 | -3321 | -3322 | -3323)
}

// A second note keeps the automatic last-tee history intact when a layer is pinned.
// An explicit invalid part asks for bare skin behind the open panels.
pub(crate) fn pinned(custom: &CharacterCustomizations) -> Option<CacPartId> {
    custom.colours.iter().find(|c| c.key == shirt_key(custom.is_male) - 2).map(noted_shirt)
}

pub(crate) fn pin(custom: &mut CharacterCustomizations, id: Option<CacPartId>) {
    let key = shirt_key(custom.is_male) - 2;
    custom.colours.retain(|c| c.key != key);
    if let Some(id) = id {
        custom.colours.push(shirt_note(key, id));
        custom.colour_capacity = custom.colour_capacity.max(custom.colours.len() as u32);
    }
}

// Capture the final Apply Color / native shirt colour before the top slot
// is rebound to a coat. Reuse the history row so a full save needs no space.
pub(crate) fn remember_colour(custom: &mut CharacterCustomizations, shirt: CacPartId) {
    let key = shirt_key(custom.is_male);
    let mut note = shirt_note(key, shirt);
    if let Some(colour) = custom.colours.iter()
        .filter(|c| matches!(c.key, 9 | 13) && c.model_id == shirt.model && c.material_id == shirt.material)
        .max_by_key(|c| c.key)
    {
        note = colour.clone();
        note.key = key;
    }
    if let Some(old) = custom.colours.iter_mut().find(|c| c.key == key) {
        *old = note;
    } else {
        custom.colours.push(note);
        custom.colour_capacity = custom.colour_capacity.max(custom.colours.len() as u32);
    }
}

pub(crate) const LINING_COLOUR: i32 = -3324;

pub(crate) fn remember_shirt(db: &CacPartDb, custom: &mut CharacterCustomizations, chosen: CacPartId) {
    if part(db, OUTER, chosen).is_some_and(|p| is_shirt(db, p)) {
        pin(custom, None);
        remember_colour(custom, chosen);
    }
}

// The Hoodie ASI reads its save records before composing the character recipe.
pub(crate) fn bare_lining(db: &CacPartDb, custom: &CharacterCustomizations) -> bool {
    if !crate::ui::components::Component::Layering.enabled() { return false; }
    let key = shirt_key(custom.is_male);
    let shirt = pinned(custom).or_else(|| custom.colours.iter().find(|c| c.key == key).map(noted_shirt));
    !shirt.is_some_and(|id| part(db, OUTER, id).is_some_and(|p| is_shirt(db, p))
        && shirt_texture(db, id).is_some())
}

pub(crate) fn take_lining_texture(
    db: &CacPartDb,
    parts: &[CacPartId; 26],
    custom: &mut CharacterCustomizations,
) -> Option<u64> {
    let key = shirt_key(custom.is_male);
    let shirt = pinned(custom).or_else(|| custom.colours.iter().find(|c| c.key == key).map(noted_shirt));
    let saved = custom.colours.iter().find(|c| c.key == key && c.model_id != u64::MAX
        && Some(noted_shirt(c)) == shirt).cloned();
    custom.colours.retain(|colour| !is_shirt_note(colour) && colour.key != LINING_COLOUR);
    if !crate::ui::components::Component::Layering.enabled() { return None; }
    if !part(db, OUTER, parts[OUTER]).is_some_and(|p| has_fitted_lining(db, p)) {
        return None;
    }
    let shirt = shirt.filter(|&shirt| part(db, OUTER, shirt).is_some_and(|p| is_shirt(db, p)))?;
    let texture = shirt_texture(db, shirt)?;
    if let Some(mut dye) = saved {
        dye.key = LINING_COLOUR;
        dye.model_id = u64::MAX;
        dye.material_id = u64::MAX;
        custom.colours.push(dye);
    }
    Some(texture)
}

pub(crate) fn transfer_shirt(recipe: &mut CharacterRecipe, texture: u64) {
    for channel in recipe.components.iter_mut()
        .filter(|c| c.name == SLOT_NAMES[22])
        .flat_map(|c| &mut c.models)
        .flat_map(|m| &mut m.lods)
        .flat_map(|l| &mut l.material_instances)
        .flat_map(|i| &mut i.materials)
        .flat_map(|m| &mut m.shader_parameters)
        .filter(|p| p.channel_name == "diffuse")
    {
        channel.asset_id = texture;
    }
}
