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
    pub manifest: String,
    pub tattoos: Vec<(u8, bool)>,
    pub items: Vec<(u64, Vec<u8>)>,
}

fn attr<'a>(db: &'a CacPartDb, p: &CacPart, i: usize) -> &'a str {
    db.string(p.attributes[i]).unwrap_or("")
}

// Skate 2 describes an exposed leg as "knee down" or "thigh down".
// CE omits " down" on both the shorts and the matching leg mesh.
fn leg_cut(value: &str) -> &str {
    match value {
        "knee down" => "knee",
        "thigh down" => "thigh",
        other => other,
    }
}

fn alternative<'a>(
    db: &'a CacPartDb,
    slot: u8,
    male: bool,
    source: &CacPartDb,
    original: &CacPart,
    retail: usize,
) -> Option<&'a CacPart> {
    // Hair can be worn across catalogs. Match the worn model's cut
    // before considering a different style from the body's catalog.
    let gender = match (slot, attr(source,original,13)) {
        (2, hair @ ("female" | "male")) => hair,
        _ if male => "male",
        _ => "female",
    };
    let colourway = matches!(slot, 5 | 13)
        .then(|| super::ce_palette::colourway(original.material_id))
        .flatten();
    let mut best = None;
    let mut rank = 0;
    for p in db.parts_in_slot(slot).take(retail) {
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
        if slot == 15 && leg_cut(field(22)) != leg_cut(attr(source, original, 22)) {
            continue;
        }
        // A matching skin material can appear on wrist-only hands, even
        // when the actual shirt needs the entire forearm and elbow.
        let mut score = 1 + u32::from(p.default == 1);
        // A material name can refer to another build. Keep the limb
        // opening first, then skin tone and body type ahead of fabric IDs.
        if matches!(slot,0 | 1) {
            if field(35) == attr(source, original, 35) {score += 300;}
            if field(34) == attr(source, original, 34) {score += 175;}
            if slot == 1 && field(33) == attr(source, original, 33) { score += 90; }
        }
        if slot == 1 && leg_cut(field(23)) == leg_cut(attr(source, original, 23)) {
            score += 1000;
        }
        if slot == 0 && field(2) == attr(source, original, 2) {
            score += 1000;
        }
        if slot == 23 && field(1) == attr(source, original, 1) {
            score += 120;
            if p.material_id == original.material_id {
                score += 160;
            }
            if field(27).starts_with("shortsleeve_tshirt") && attr(source, original, 27).starts_with("shortsleeve_tshirt") {
                score += 60;
            }
        }
        if slot == 3 {
            for i in [8, 9, 12, 14, 15] {
                if !field(i).is_empty() && field(i) == attr(source, original, i) {
                    score += 6;
                }
            }
            if field(35) == attr(source, original, 35) {
                score += 50;
            }
        }
        if colourway == Some(p.material_id) {
            score += 155;
        }
        if slot == 2 && field(17) == attr(source,original,17) && field(16) == attr(source,original,16) {
            score += 180;
        }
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

// The gameplay shader hides the legs under full-length denim. CE draws
// the entire Leg component even inside a replacement mesh, and transfers
// its own skin weights. Use the covered cut that leaves just the ankle
// (or the sock when present). Keep the original if a matching cut is absent.
fn covered_leg<'a>(db: &'a CacPartDb, source: &CacPartDb, leg: &CacPart, expose_calf: bool, retail: usize) -> Option<&'a CacPart> {
    let socked = !matches!(attr(source, leg, 33), "" | "none");
    // An ankle-only cut would expose empty space under a raised cuff or shorts.
    if expose_calf {
        return db.parts_in_slot(1).take(retail).filter(|p| {
            matches!(attr(db,p,23), "knee" | "knee down")
                && attr(db,p,13)==attr(source,leg,13)
                && attr(db,p,35)==attr(source,leg,35)
                && (attr(db,p,33)==attr(source,leg,33)
                    || (!socked && matches!(attr(db,p,33), "" | "none")))
        }).max_by_key(|p| attr(db,p,34)==attr(source,leg,34));
    }
    db.parts_in_slot(1).take(retail).filter(|p| {
        attr(db, p, 23) == "legs_tight"
            && attr(db, p, 35) == attr(source, leg, 35)
            && if socked {
                attr(db, p, 27) == "legs_tight_socked"
            } else {
                attr(db, p, 13) == attr(source, leg, 13) && matches!(attr(db, p, 33), "" | "none")
            }
    }).max_by_key(|p| attr(db, p, 34) == attr(source, leg, 34))
}

// CE's marquee_repeats.hpp excludes mike__bag_mike and mike_prop__bag_mike
// from Skate 2. A missing foreign ID would switch the *whole* profile to
// unmounted mode. Use the retained Skate 3 mike_prop mesh and its LOD0
// material on both paths. No archive data is transferred.
fn mike_bag(model: u64) -> Option<(u64, u64)> {
    matches!(model, 0xb81f_b9e3_de0d_a891 | 0xa839_98b0_8103_9f99)
        .then_some((0x534d_98b0_8103_9f99, 0x0000_0596_03e3_8817))
}

fn selects(
    recipe: &CharacterRecipe,
    game: &crate::skate3::Skate3Data,
    native: &CacPartDb,
    scene: &CharacterScene,
    items: &mut Vec<(u64, Vec<u8>)>,
) -> Option<String> {
    let db = game.clothing.as_deref()?;
    let disc = &game.retail_clothing_counts;
    let custom = recipe.customizations.as_ref()?;
    let mut text = format!("male\t{}\n", u8::from(custom.is_male));
    let mut fallback = String::new();
    let mut head = None;
    let mut torso = false;
    let mut pants = false;
    // Unlimited layers full legs under shorts for local cloth motion.
    // CE has no corresponding skin mask. Read the opening from the
    // garment even when no custom fit (belt, cuff or waist) is active.
    let knee_shorts = recipe.components.iter()
        .find(|c| c.name == "Pants")
        .and_then(|c| c.models.first())
        .and_then(|m| native.parts_in_slot(15).find(|p| p.model_id == m.asset_id))
        .is_some_and(|p| leg_cut(attr(native, p, 22)) == "knee");
    let covers_thigh = ce_fit::waist(scene).is_some_and(|(id, _)| {
        !crate::pants_fit::is_shorts(id)
    });
    for part in &recipe.components {
        let slot = SLOT_NAMES.iter().position(|&name| name == part.name)? as u8;
        let retail = disc[usize::from(slot)];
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
            let other = alternative(db, slot, custom.is_male, native, original, retail);
            (
                (model & 0x0000_ffff_ffff_ffff) | 0x5332_0000_0000_0000,
                original.material_id,
                other,
            )
        } else if let Some((index, p)) = db.parts_in_slot(slot).enumerate()
            .find(|(_, p)| p.model_id == model && p.material_id == mat)
        {
            // The linked catalogue also holds DLC and local beta
            // models. A CE puppet drops the entire torso on an unknown
            // ID, even when Skate 2 is mounted. Match a retail cut for
            // both lists and keep the original sleeve opening.
            if index < retail {
                (model, mat, Some(p))
            } else if let Some(dst) = alternative(db, slot, custom.is_male, db, p, retail) {
                (dst.model_id, dst.material_id, Some(dst))
            } else if matches!(slot, 0 | 1 | 3 | 5 | 15 | 23) {
                return None;
            } else {
                continue;
            }
        } else if matches!(slot, 3 | 5 | 15 | 23 | 1 | 0) {
            return None;
        } else {
            continue;
        };
        let other = if slot == 1 && (knee_shorts || covers_thigh)
            && let Some(leg) = local.and_then(|p| {
                covered_leg(db, native, p, knee_shorts || crate::pants_cuffs::levels(scene) != [0; 2], retail)
            })
        {
            marked = leg.model_id;
            material = leg.material_id;
            Some(leg)
        } else {
            other
        };
        // CE loads the picture for foreign tops but their imported mesh
        // may not carry a print UV stream. Prefer the installed printable
        // counterpart of the same cut, even with Skate 2 mounted.
        if slot == 23
            && custom
                .stamps
                .iter()
                .any(|s| s.key == 1 && s.model_id == model)
            && let (Some(src), Some(dst)) = (local, other)
            && attr(db, dst, 27).contains("stampable")
            && attr(native, src, 1) == attr(db, dst, 1)
        {
            marked = dst.model_id;
            material = dst.material_id;
        }
        // The imported bare model lacks CE's upper body decal channel.
        // Use the matching native skinned torso for upper-body artwork.
        if slot == 23 && !recipe.components.iter().any(|p| p.name == "Arm")
            && let (Some(src), Some(dst)) = (local, other)
            && attr(native, src, 29).contains("wholetorso")
            && attr(db, dst, 29) == attr(native, src, 29)
            && custom.stamps.iter().any(|s| unlimited_tattoos::local_slot(s).is_some()
                && (s.key - 0x80) % unlimited_tattoos::LAYER <= 3)
        {
            marked = dst.model_id;
            material = dst.material_id;
        }
        // The two foreign arms overlap in the original UV set. Use the
        // native CE islands on both peers for a tattooed limb.
        if matches!(slot, 0 | 1)
            && let Some(dst) = other
            && custom.stamps.iter().any(|s| {
                unlimited_tattoos::local_slot(s).is_some()
                    && matches!(
                        (slot, (s.key - 0x80) % unlimited_tattoos::LAYER),
                        (0, 0 | 1) | (1, 4 | 5)
                    )
            })
        {
            marked = dst.model_id;
            material = dst.material_id;
        }
        let mut fitted = None;
        if name == "SkateBoard"
            && let Some(p) = other
            && let Some((key, bytes)) = super::ce_board::build(scene, p.model_id)
        {
            marked = p.model_id;
            material = key;
            fitted = Some(key);
            items.push((key, bytes));
        }
        if slot == 15
            && let Some(p) = other
            && let Some((key, bytes)) = ce_fit::build(scene, p.model_id)
        {
            marked = p.model_id;
            material = key;
            fitted = Some(key);
            items.push((key, bytes));
        }
        writeln!(text, "select\t{name}\t{marked:016x}\t{material:016x}").ok()?;
        if let Some(p) = other {
            if slot == 3 { head = Some(p.model_id); }
            torso |= slot == 23;
            pants |= slot == 15;
            writeln!(
                fallback,
                "without\t1\t{name}\t{:016x}\t{:016x}",
                p.model_id,
                fitted.unwrap_or(p.material_id)
            )
            .ok()?;
        } else if matches!(slot, 0 | 1 | 5 | 9) {
            return None;
        }
        if !(name == "SkateBoard" && fitted.is_some())
            && let Some(tint) = custom
                .colours
                .iter()
                .find(|c| c.model_id == model && c.key >= 0)
        {
            let name = if slot == 11 && tint.key == crate::character::grip_surface::COLOUR_KEY {
                "GripColour"
            } else {
                name
            };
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
    // The v1 portable recipe omits marquee equipment. Resolve the worn
    // prop from the local scene without adding a foreign mesh to v1.
    if !text.lines().any(|line| line.starts_with("select\tEquipment\t"))
        && let Some(bag) = scene.components.iter().find(|p| p.name == "Equipment")
            .and_then(|p| p.models.first())
        && let Some((model, material)) = mike_bag(bag.asset_id)
    {
        writeln!(text, "select\tEquipment\t{model:016x}\t{material:016x}").ok()?;
        writeln!(fallback, "without\t1\tEquipment\t{model:016x}\t{material:016x}").ok()?;
    }
    let head = head?;
    // A custom CE piercing borrows the CE head skeleton even when the
    // displayed face comes from the mounted Skate 2 catalogue.
    if !text.lines().any(|line| line.starts_with("select\tPiercings\t"))
        && let Some((id, data)) = super::ce_ear::build(scene, head)
        && include(items, (id, String::new(), data)).is_some()
    {
        writeln!(text, "select\tPiercings\t{head:016x}\t{id:016x}").ok()?;
        writeln!(fallback, "without\t1\tPiercings\t{head:016x}\t{id:016x}").ok()?;
    }
    text.push_str(&fallback);
    (torso && pants).then_some(text)
}

// CE uses rotation in radians, inverse scale and offsets on a two-zone chart.
fn socket(zone: u8, male: bool) -> Option<(&'static str, u8, [f32; 3])> {
    let leg = if male { 0.17 } else { 0.19 };
    Some(match zone % unlimited_tattoos::LAYER {
        0 => ("Arm", 1, [5., 0.234, -0.15]),
        1 => ("Arm", 1, [5., -0.234, -0.15]),
        2 => ("OuterTorso", 1, [5., 0.25, 0.25]),
        3 => ("OuterTorso", 1, [5., -0.25, 0.30]),
        4 => ("Leg", 2, [10., leg, -0.35]),
        5 => ("Leg", 2, [10., -leg, -0.35]),
        _ => return None,
    })
}

type Items = Vec<(u64, Vec<u8>)>;

fn include(items: &mut Items, (key, file, data): (u64, String, Vec<u8>)) -> Option<String> {
    if !items.iter().any(|(id, _)| *id == key) {
        let used = items.iter().map(|(_, b)| b.len()).sum::<usize>();
        if items.len() >= skate2_net::ce_items::MAX_MANIFEST_ITEMS
            || used + data.len() > skate2_net::ce_items::MAX_MANIFEST_BYTES as usize
        {
            return None;
        }
        items.push((key, data));
    }
    Some(file)
}

fn prints(recipe: &CharacterRecipe, mounts: &MountSet, items: &mut Items, decals: &mut String) {
    let Some(custom) = recipe.customizations.as_ref() else {
        return;
    };
    let mut slots = loaded_slots();
    // An unselected gallery slot must never get into the outgoing manifest.
    for (index, slot) in slots.iter_mut().enumerate() {
        if !custom
            .stamps
            .iter()
            .any(|s| s.key <= 2 && super::references_slot(s, index))
            || slot
                .as_ref()
                .is_some_and(|image| !sharing::matches_local(custom, index, image))
        {
            *slot = None;
        }
    }
    let Some((_, prepared)) = super::placement::prepare(recipe, mounts, &slots) else {
        return;
    };
    for decal in prepared {
        let (name, zone) = match decal.key {
            0 => ("Hat", 4),
            1 => ("OuterTorso", 0),
            2 => ("SkateBoard", 3),
            _ => continue,
        };
        let Some(stamp) = custom.stamps.iter().find(|s| s.key == decal.key) else {
            continue;
        };
        if !recipe
            .components
            .iter()
            .any(|p| p.name == name && p.models.iter().any(|m| m.asset_id == stamp.model_id))
        {
            continue;
        }
        let mut image = decal.render();
        if !image.pixels.iter().any(|p| p[3] != 0) {
            continue;
        }
        // Native wide decks use a 2048x1024 paint canvas. CE caps an
        // individual map at 1024. Keep the same normalized UV coordinates.
        if image.width == 2048 && image.height == 1024 {
            let mut pixels = Vec::with_capacity(1024 * 512);
            for row in image.pixels.chunks_exact(4096) {
                for x in (0..2048).step_by(2) {
                    pixels.push(std::array::from_fn(|i| {
                        ([x, x + 1, x + 2048, x + 2049]
                            .map(|j| row[j][i] as u16)
                            .iter()
                            .sum::<u16>()
                            / 4) as u8
                    }));
                }
            }
            image = super::Image {
                width: 1024,
                height: 512,
                pixels,
                gif: None,
            };
        }
        if let Some(file) = ce_picture::still(&image).and_then(|p| include(items, p)) {
            // Paint the composite once: rotations, flips, opacity and all
            // eight shirt layers are already in their target UV quadrants.
            let _ = writeln!(
                decals,
                "stamp_png\t{name}\t0\t0\t1\t0\t0\t{zone}\tlocal-png:{file}\t1"
            );
        }
    }
}

fn profile(
    recipe: &mut CharacterRecipe,
    mounts: &MountSet,
    scene: &CharacterScene,
) -> Option<(Items, String, Vec<(u8, bool)>)> {
    let mut tattoos = Vec::new();
    let custom = recipe.customizations.as_ref()?;
    let slots = loaded_slots();
    let mut decals = String::new();
    let mut items = Vec::new();
    let game = crate::skate3::linked()?;
    let native = CacPartDb::parse(&mounts.read_path(DATABASE_PATH).ok()?).ok()?;
    let mut text = selects(recipe, &game, &native, scene, &mut items)?;
    // Decal preparation can sample a thumbnail when a stamp is material-only.
    // Expand in a working copy, keeping the transmitted recipe compact.
    let mut printable = recipe.clone();
    super::unpack_online(printable.customizations.as_mut()?);
    prints(&printable, mounts, &mut items, &mut decals);
    // CE animates the last stamp on each body part. Keep the existing
    // order among stills and among animations, with motion last.
    let mut ink: Vec<_> = custom.stamps.iter().filter_map(|stamp| {
        let index = unlimited_tattoos::local_slot(stamp)?;
        let image = slots[index].as_ref()?;
        sharing::matches_local(custom, index, image).then_some((stamp, image))
    }).collect();
    ink.sort_by_key(|(_, image)| image.gif.is_some());
    for (stamp, image) in ink {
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
        let pos = Placement::read(&stamp.path);
        let region = (stamp.key - 0x80) % unlimited_tattoos::LAYER;
        let chart = matches!((name, region), ("Arm" | "OuterTorso", 0 | 1) | ("OuterTorso", 2) | ("Leg", 4 | 5)).then_some(
            super::ce_ink::Chart {
                zone: region,
                pose: pos,
            },
        );
        let picture = image
            .gif
            .as_deref()
            .and_then(|gif| ce_picture::projected(gif, chart).ok())
            .or_else(|| {
                if let Some(chart) = chart {
                    ce_picture::still(&chart.render(image.as_ref().clone(), 256)?)
                } else {
                    ce_picture::still(image)
                }
            });
        let Some(file) = picture.and_then(|p| include(&mut items, p)) else {
            continue;
        };
        tattoos.push((stamp.key, file.ends_with(".gif")));
        if let Some(chart) = chart {
            let [scale, x, y] = chart.transform();
            writeln!(
                decals,
                "stamp_png\t{name}\t0\t0\t{scale:.6}\t{x:.6}\t{y:.6}\t{zone}\tlocal-png:{file}\t1"
            )
            .ok()?;
            continue;
        }
        let rot = f32::from(pos.angle).to_radians();
        let scale = zoom * 100. / f32::from(pos.scale);
        let x = x - f32::from(pos.x) * 0.0004;
        let y = y - f32::from(pos.y) * 0.0004;
        writeln!(decals,"stamp_png\t{name}\t0\t{rot:.5}\t{scale:.5}\t{x:.5}\t{y:.5}\t{zone}\tlocal-png:{file}\t1").ok()?;
    }
    text.push_str(&decals);
    if std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
        eprintln!(
            "online: CE outfit {} items {} bytes\n{text}",
            items.len(),
            items.iter().map(|i| i.1.len()).sum::<usize>()
        );
    }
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
    Some((items, text, tattoos))
}

/// Keep the canonical v1 palette and rig untouched. Only the length-delimited
/// CAC field changes. Never inspect incoming remote player data here.
pub(crate) fn annotate(plain: &[u8], mounts: &MountSet, scene: &CharacterScene) -> Option<Look> {
    if std::env::var_os("SKATE2_NO_CE_ITEMS").is_some() {
        return None;
    }
    let (prefix, mut recipe, rest) = local_recipe(plain)?;
    let (items, manifest, tattoos) = profile(&mut recipe, mounts, scene)?;
    let body = recipe.encode().ok()?;
    let mut out = plain[..prefix].to_vec();
    out.extend_from_slice(&(body.len() as u64).to_be_bytes());
    out.extend(body);
    out.extend(rest);
    Some(Look { recipe: out, items, manifest, tattoos })
}

pub(crate) fn local_recipe(plain: &[u8]) -> Option<(usize, CharacterRecipe, &[u8])> {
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
    Some((prefix, CharacterRecipe::parse(body).ok()?, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorts_and_exposed_legs_match_across_catalogues() {
        assert_eq!(leg_cut("knee down"), leg_cut("knee"));
        assert_eq!(leg_cut("thigh down"), leg_cut("thigh"));
        assert_ne!(leg_cut("knee down"), leg_cut("thigh"));
        assert_ne!(leg_cut(""), leg_cut("knee"));
        assert_eq!(leg_cut("legs_tight"), "legs_tight");
    }

    #[test]
    fn backpack_uses_the_retained_marquee_prop() {
        let native = Some((0x534d_98b0_8103_9f99, 0x0000_0596_03e3_8817));
        assert_eq!(mike_bag(0xb81f_b9e3_de0d_a891), native);
        assert_eq!(mike_bag(0xa839_98b0_8103_9f99), native);
        assert_eq!(mike_bag(0xbc36_024e_704b_62be), None);
    }

    #[test]
    fn reuse_content_even_at_the_manifest_limit() {
        let mut items: Items = (0..skate2_net::ce_items::MAX_MANIFEST_ITEMS)
            .map(|i| (i as u64, vec![0]))
            .collect();
        let len = items.len();
        assert_eq!(
            include(&mut items, (1, "same.png".into(), vec![0])).as_deref(),
            Some("same.png")
        );
        assert!(include(&mut items, (u64::MAX, "other.png".into(), vec![1])).is_none());
        assert_eq!(items.len(), len);
    }
}
