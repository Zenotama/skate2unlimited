//! Use the last equipped T-shirt’s diffuse texture on fitted linings.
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

fn is_shirt(db: &CacPartDb, p: &CacPart) -> bool {
    matches!(db.attribute(p, CATEGORY).ok(), Some("tshirt" | "ls_tshirt"))
}

pub(crate) fn has_fitted_lining(db: &CacPartDb, p: &CacPart) -> bool {
    p.attributes[REQUIRED_INNER] != u16::MAX
        && matches!(db.attribute(p, CATEGORY).ok(), Some("hoody" | "buttonshirt" | "jacket"))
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

fn shirt_texture(db: &CacPartDb, shirt: CacPartId) -> Option<u64> {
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
    matches!(colour.key, -3320 | -3321)
}

pub(crate) fn remember_shirt(db: &CacPartDb, custom: &mut CharacterCustomizations, chosen: CacPartId) {
    let key = shirt_key(custom.is_male);
    if part(db, OUTER, chosen).is_some_and(|p| is_shirt(db, p)) {
        let note = shirt_note(key, chosen);
        if let Some(old) = custom.colours.iter_mut().find(|c| c.key == key) {
            *old = note;
        } else {
            custom.colours.push(note);
            custom.colour_capacity = custom.colour_capacity.max(custom.colours.len() as u32);
        }
    }
}

// The Hoodie ASI reads its save records before composing the character recipe.
pub(crate) fn take_lining_texture(
    db: &CacPartDb,
    parts: &[CacPartId; 26],
    custom: &mut CharacterCustomizations,
) -> Option<u64> {
    let key = shirt_key(custom.is_male);
    let shirt = custom.colours.iter().find(|c| c.key == key).map(noted_shirt);
    custom.colours.retain(|colour| !is_shirt_note(colour));
    if !part(db, OUTER, parts[OUTER]).is_some_and(|p| has_fitted_lining(db, p)) {
        return None;
    }
    let shirt = shirt.filter(|&shirt| part(db, OUTER, shirt).is_some_and(|p| is_shirt(db, p)))?;
    shirt_texture(db, shirt)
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
