//! The same v1 look carries a CE created-skater profile. Its "without 1"
//! list must be complete: CE replaces every select if Skate 2 is absent.
use super::{ce_fit, ce_picture, loaded_slots, sharing};
use crate::character::CharacterScene;
use crate::unlimited_tattoos::{self, placement::Placement};
use base64::prelude::{BASE64_STANDARD, Engine as _};
use skate2_formats::{
    cac_parts::{CacPart, CacPartDb, DATABASE_PATH, SLOT_NAMES},
    mount::MountSet,
    recipe::{CharacterRecipe, customizations::TextureStamp},
};
use std::fmt::Write;

pub(crate) struct Look {
    pub recipe: Vec<u8>,
    pub items: Vec<(u64, Vec<u8>)>,
}

fn attr<'a>(db: &'a CacPartDb, p: &CacPart, i: usize) -> &'a str {
    db.string(p.attributes[i]).unwrap_or("")
}

fn alternative<'a>(
    db: &'a CacPartDb,
    slot: u8,
    male: bool,
    source: &CacPartDb,
    original: &CacPart,
) -> Option<&'a CacPart> {
    let gender = if male { "male" } else { "female" };
    let mut best = None;
    let mut rank = 0;
    for p in db.parts_in_slot(slot) {
        let field = |i| attr(db, p, i);
        if matches!(field(13), "male" | "female") && field(13) != gender {
            continue;
        }
        if slot == 23 && (p.skinned == 1) != (original.skinned == 1) {
            continue;
        }
        if slot == 2 && field(16) == "hat" && attr(source, original, 16) != "hat" {
            continue;
        }
        if slot == 15 && field(22) != attr(source, original, 22) {
            continue;
        }
        let mut score = 1 + u32::from(p.default == 1);
        if slot == 2
            && attr(source, original, 17) == "straight wavy"
            && field(17) == "straight long"
        {
            score += 60;
        }
        if slot == 15
            && field(27) == "denim_straight_leg_pants_male"
            && attr(source, original, 27).contains("straight_leg")
        {
            score += 60;
        }
        for (i, weight) in [
            (27, 100),
            (26, 70),
            (17, 45),
            (16, 7),
            (23, 6),
            (34, 5),
            (35, 4),
            (25, 3),
        ] {
            if !field(i).is_empty() && field(i) == attr(source, original, i) {
                score += weight;
            }
        }
        if score > rank {
            rank = score;
            best = Some(p);
        }
    }
    best
}

fn selects(
    recipe: &CharacterRecipe,
    db: &CacPartDb,
    native: &CacPartDb,
    scene: &CharacterScene,
    items: &mut Vec<(u64, Vec<u8>)>,
) -> Option<String> {
    let custom = recipe.customizations.as_ref()?;
    let mut text = format!("male\t{}\n", u8::from(custom.is_male));
    let mut fallback = String::new();
    let mut head = false;
    let mut torso = false;
    let mut pants = false;
    for part in &recipe.components {
        let slot = SLOT_NAMES.iter().position(|&name| name == part.name)? as u8;
        let m = part.models.first()?;
        let model = m.asset_id;
        let mat = m
            .lods
            .first()?
            .material_instances
            .first()?
            .materials
            .first()?
            .asset_id;
        let name = &part.name;
        let local = native
            .find(slot, model, mat)
            .or_else(|| native.parts_in_slot(slot).find(|p| p.model_id == model));
        let (mut marked, mut material, other) = if let Some(original) = local {
            let other = alternative(db, slot, custom.is_male, native, original);
            (
                (model & 0x0000_ffff_ffff_ffff) | 0x5332_0000_0000_0000,
                original.material_id,
                other,
            )
        } else if let Some(p) = db.find(slot, model, mat) {
            (model, mat, Some(p))
        } else if matches!(slot, 3 | 5 | 15 | 23 | 1 | 0) {
            return None;
        } else {
            continue;
        };
        let mut style = None;
        if slot == 15
            && let Some(p) = other
            && let Some((key, bytes)) = ce_fit::build(scene, p.model_id)
        {
            marked = key;
            material = p.material_id;
            style = Some(key);
            items.push((key, bytes));
        }
        writeln!(text, "select\t{name}\t{marked:016x}\t{material:016x}").ok()?;
        if let Some(p) = other {
            head |= slot == 3;
            torso |= slot == 23;
            pants |= slot == 15;
            writeln!(
                fallback,
                "without\t1\t{name}\t{:016x}\t{:016x}",
                style.unwrap_or(p.model_id),
                p.material_id
            )
            .ok()?;
        } else if matches!(slot, 0 | 1 | 5 | 9) {
            return None;
        }
        if let Some(tint) = custom
            .colours
            .iter()
            .find(|c| c.model_id == model && c.key >= 0)
        {
            let rgb = |bits: [u32; 3]| {
                bits.map(|v| format!("{:.5}", f32::from_bits(v).clamp(0., 1.)))
                    .join(",")
            };
            writeln!(
                text,
                "tint\t{name}\t{}\t{}",
                rgb(tint.base_rgb_bits),
                rgb(tint.highlight_rgb_bits)
            )
            .ok()?;
        }
    }
    text.push_str(&fallback);
    (head && torso && pants).then_some(text)
}

// CE uses rotation in radians, inverse scale and offsets on a two-zone chart.
fn socket(zone: u8, male: bool) -> Option<(&'static str, u8, [f32; 3])> {
    let leg = if male { 0.17 } else { 0.19 };
    Some(match zone % unlimited_tattoos::LAYER {
        0 => ("Arm", 1, [7., 0.234, -0.15]),
        1 => ("Arm", 1, [7., -0.234, -0.15]),
        2 => ("OuterTorso", 1, [5., 0.25, 0.25]),
        3 => ("OuterTorso", 1, [5., -0.25, 0.30]),
        4 => ("Leg", 2, [10., leg, -0.35]),
        5 => ("Leg", 2, [10., -leg, -0.35]),
        _ => return None,
    })
}

fn profile(
    recipe: &mut CharacterRecipe,
    mounts: &MountSet,
    scene: &CharacterScene,
) -> Option<Vec<(u64, Vec<u8>)>> {
    let custom = recipe.customizations.as_ref()?;
    let slots = loaded_slots();
    let mut decals = String::new();
    let mut items = Vec::new();
    for stamp in &custom.stamps {
        let Some(index) = unlimited_tattoos::local_slot(stamp) else {
            continue;
        };
        let Some((mut name, zone, [zoom, x, y])) = socket(stamp.key - 0x80, custom.is_male) else {
            continue;
        };
        if zone == 1
            && recipe.components.iter().any(|p| p.name == "OuterTorso")
            && !recipe.components.iter().any(|p| p.name == "Arm")
        {
            name = "OuterTorso";
        }
        if !recipe.components.iter().any(|p| p.name == name) {
            continue;
        }
        let Some(image) = slots[index].as_ref() else {
            continue;
        };
        let Some(gif) = image.gif.as_deref() else {
            continue;
        };
        if !sharing::matches_local(custom, index, image) {
            continue;
        }
        let Ok((key, file, data)) = ce_picture::picture(gif) else {
            continue;
        };
        if !items.iter().any(|(id, _)| *id == key) {
            if items
                .iter()
                .map(|(_, b): &(u64, Vec<u8>)| b.len())
                .sum::<usize>()
                + data.len()
                > skate2_net::ce_items::MAX_MANIFEST_BYTES as usize
            {
                break;
            }
            items.push((key, data));
        }
        let pos = Placement::read(&stamp.path);
        let rot = f32::from(pos.angle).to_radians();
        let scale = zoom * 100. / f32::from(pos.scale);
        let x = x - f32::from(pos.x) * 0.0004;
        let y = y - f32::from(pos.y) * 0.0004;
        writeln!(decals,"stamp_png\t{name}\t0\t{rot:.5}\t{scale:.5}\t{x:.5}\t{y:.5}\t{zone}\tlocal-png:{file}\t1").ok()?;
    }
    if items.is_empty() && ce_fit::waist(scene).is_none() {
        return None;
    }
    let game = crate::skate3::linked()?;
    let db = game.clothing.as_deref()?;
    let native = CacPartDb::parse(&mounts.read_path(DATABASE_PATH).ok()?).ok()?;
    let mut text = selects(recipe, db, &native, scene, &mut items)?;
    if items.is_empty() {
        return None;
    }
    text.push_str(&decals);
    let mut bytes = b"S3\x01\x02".to_vec();
    bytes.extend_from_slice(&u16::try_from(text.len()).ok()?.to_be_bytes());
    bytes.extend_from_slice(text.as_bytes());
    let custom = recipe.customizations.as_mut()?;
    custom.stamps.push(TextureStamp {
        key: 0,
        path: format!("S3LOOK1:{}", BASE64_STANDARD.encode(bytes)),
        model_id: 0,
        material_id: 0,
        stamp_material_id: 0,
        user_generated: true,
    });
    custom.stamp_capacity = custom.stamp_capacity.max(custom.stamps.len() as u32);
    Some(items)
}

/// Keep the canonical v1 palette and rig untouched. Only the length-delimited
/// CAC field changes. Never inspect incoming remote player data here.
pub(crate) fn annotate(plain: &[u8], mounts: &MountSet, scene: &CharacterScene) -> Option<Look> {
    if std::env::var_os("SKATE2_NO_CE_ITEMS").is_some() {
        return None;
    }
    let mut cursor = plain.strip_prefix(&[1u8][..])?;
    fn take_len(buf: &mut &[u8]) -> Option<usize> {
        let (n, b) = buf.split_at_checked(8)?;
        *buf = b;
        usize::try_from(u64::from_be_bytes(n.try_into().ok()?)).ok()
    }
    if take_len(&mut cursor)? != 1 {
        return None;
    }
    let category = take_len(&mut cursor)?;
    if cursor.get(..category)? != b"createacharacter" {
        return None;
    }
    cursor = &cursor[category..];
    let prefix = plain.len() - cursor.len();
    let len = take_len(&mut cursor)?;
    let (body, rest) = cursor.split_at_checked(len)?;
    let mut recipe = CharacterRecipe::parse(body).ok()?;
    let items = profile(&mut recipe, mounts, scene)?;
    let body = recipe.encode().ok()?;
    let mut out = plain[..prefix].to_vec();
    out.extend_from_slice(&(body.len() as u64).to_be_bytes());
    out.extend(body);
    out.extend(rest);
    if out.len() > skate2_net::protocol::MAX_RECIPE {
        return None;
    }
    Some(Look { recipe: out, items })
}
