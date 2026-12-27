//! Shared full skaters. Only the active appearance travels between slots.
//! Ownership, other models in the closet, and the profile stay with the player.
use super::{
    CacPartDb, CacPartId, CacRecord, CharacterCustomizations, GestureSet, PcGestureSettings,
    PcSkate3Style, RecordResult, record_ops,
};
use crate::body_scale::Scales;
use std::{fs, io::Read, path::Path};

pub(super) struct Extra {
    pub scales: Scales,
    pub size: [u8; 2],
    pub style: PcSkate3Style,
    pub gestures: PcGestureSettings,
}

pub(super) fn save(path: &Path, record: &CacRecord, extra: Extra) -> RecordResult<()> {
    let mut bytes = b"SKR2".to_vec();
    for v in extra.scales.values() {
        bytes.extend(v.to_le_bytes());
    }
    bytes.extend(extra.size);
    let style = extra.style;
    for v in [style.style, style.posture]
        .into_iter()
        .chain(style.tuning_bits)
        .chain(extra.gestures.skate3)
    {
        bytes.extend(v.to_le_bytes());
    }
    extra.gestures.validate()?;
    bytes.push(match extra.gestures.selected {
        GestureSet::Skate2 => 0,
        GestureSet::Skate3 => 1,
        GestureSet::Unlimited => 3,
    });
    bytes.extend(extra.gestures.unlimited);
    // Use the native validated record codec without retaining another skater's
    // inventory, inactive outfits, or stale cached recipe.
    let mut active = record.clone();
    active.owned_parts.iter_mut().for_each(Vec::clear);
    active.rebuild_unused_owned_slots(CacPartId::invalid())?;
    active.data.recipe.clear();
    active.closet_and_customizations = vec![0; 16];
    active.closet_and_customizations[..4].copy_from_slice(&1u32.to_be_bytes());
    active.replace_customizations(record.customizations_bytes()?)?;
    bytes.extend(active.encode()?);
    if bytes.len() > 1_048_576 {
        return Err("slot too large".into());
    }
    fs::create_dir_all(path.parent().ok_or("skater directory")?)?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, bytes)?;
    fs::rename(temp, path)?;
    Ok(())
}

pub(super) fn load(
    path: &Path,
    record: &mut CacRecord,
    db: &CacPartDb,
    vault: &super::Arc<super::AttributeRuntimeVault>,
    available: &[bool],
    unlocked: bool,
    female3: bool,
) -> RecordResult<Extra> {
    if fs::metadata(path)?.len() > 1_048_576 {
        return Err("invalid slot length".into());
    }
    let file = fs::read(path)?;
    let extended = file.starts_with(b"SKR2");
    let mut src = file.strip_prefix(if extended { b"SKR2" } else { b"SKR1" }).ok_or("unknown skater version")?;
    let mut values = [0; 10];
    let mut size = [0; 2];
    for value in &mut values {
        let mut b = [0; 2];
        src.read_exact(&mut b)?;
        *value = u16::from_le_bytes(b);
    }
    let scales = Scales::checked(values).ok_or("invalid proportions")?;
    src.read_exact(&mut size)?;
    if size.iter().any(|&step| step > crate::board_size::LAST) {
        return Err("invalid dimensions".into());
    }
    let mut fields = [0; 8];
    for v in &mut fields {
        let mut b = [0; 4];
        src.read_exact(&mut b)?;
        *v = u32::from_le_bytes(b);
    }
    let [style, posture, a, b, up, down, left, right] = fields;
    let style = PcSkate3Style {
        style,
        posture,
        tuning_bits: [a, b],
    };
    style.validate()?;
    let mut set = [0];
    src.read_exact(&mut set)?;
    let selected = match set[0] {
        0 => GestureSet::Skate2,
        1 => GestureSet::Skate3,
        3 if extended => GestureSet::Unlimited,
        _ => return Err("invalid gesture set".into()),
    };
    let mut unlimited = PcGestureSettings::default().unlimited;
    if extended {
        src.read_exact(&mut unlimited)?;
    }
    let gestures = PcGestureSettings {
        unlimited,
        selected,
        skate3: [up, down, left, right],
    };
    gestures.validate()?;
    let mut next = CacRecord::parse(src)?;
    let custom = next.customizations_bytes()?.to_vec();
    let (saved, len) = CharacterCustomizations::parse_prefix(&custom)?;
    if saved.is_male != next.data.is_male
        || len != custom.len()
        || saved.morph_bits.len() != 21
        || saved
            .morph_bits
            .iter()
            .any(|&v| !f32::from_bits(v).is_finite())
        || next
            .data
            .tuning_bits
            .iter()
            .any(|&v| !(0.0..=1.0).contains(&f32::from_bits(v)))
    {
        return Err("invalid skater".into());
    }
    if crate::female_model::wearing(&next) && !female3 {
        return Err("missing outfit item".into());
    }
    // Compare against the target model's own closet. A profile can already
    // have an imported part (e.g. hair) wearing the native default fallback.
    // Returning to that model must behave exactly like a normal model switch.
    // Work on a copy so even a failed validation cannot change the preview.
    let mut baseline = record.clone();
    if baseline.data.is_male != next.data.is_male {
        record_ops::switch_gender(&mut baseline, db, vault)?;
    }
    let target = &baseline;
    for (slot, &id) in next.installed_parts.iter().enumerate() {
        if id == target.installed_parts[slot] || id == CacPartId::invalid() {
            continue;
        }
        let index = db
            .slot_range(slot as u8)
            .find(|&i| {
                let part = &db.parts[i];
                part.model_id == id.model && part.material_id == id.material
            })
            .ok_or("missing outfit item")?;
        let part = &db.parts[index];
        if !available.is_empty()
            && !available.get(index).copied().unwrap_or(false)
            && part.skinned == 0
            && part.default == 0
        {
            return Err("outfit item unavailable".into());
        }
        if !unlocked
            && !record.owned_parts[slot].contains(&id)
            && part.skinned == 0
            && part.default == 0
            && part.cost.cast_signed() > 0
        {
            return Err("outfit requires an unowned item".into());
        }
    }
    // Local artwork stays in the skater's own slots. Never silently equip
    // an empty graphic, or remove a previously equipped one on a failed load.
    if !saved.stamps.is_empty() {
        for (slot, image) in crate::custom_graphics::loaded_slots().iter().enumerate() {
            if image.is_none()
                && saved
                    .stamps
                    .iter()
                    .any(|stamp| crate::custom_graphics::references_slot(stamp, slot))
            {
                return Err("missing artwork".into());
            }
        }
    }
    if let Some(id) = crate::hoodie::pinned(&saved).filter(|id| *id != CacPartId::invalid()) {
        let i = db
            .slot_range(23)
            .find(|&i| {
                let p = &db.parts[i];
                p.model_id == id.model && p.material_id == id.material
            })
            .ok_or("missing undershirt")?;
        if !available.get(i).copied().unwrap_or(false)
            || (!unlocked
                && db.parts[i].cost.cast_signed() > 0
                && !record.owned_parts[23].contains(&id)
                && target.installed_parts[23] != id)
        {
            return Err("outfit undershirt unavailable".into());
        }
    }

    let original = baseline;
    next.owned_parts = original.owned_parts;
    next.rebuild_unused_owned_slots(CacPartId::invalid())?;
    next.closet_and_customizations = original.closet_and_customizations;
    next.replace_customizations(&custom)?;
    let active = usize::from(!next.data.is_male);
    record_ops::store_outfit(&mut next, active)?;
    next.encode()?;
    *record = next;
    Ok(Extra {
        scales,
        size,
        style,
        gestures,
    })
}
pub(super) fn load_status(error: &dyn std::error::Error) -> &'static str {
    match error.to_string().as_str() {
        "missing artwork" => "Missing artwork",
        "outfit requires an unowned item" => "Not owned",
        "missing outfit item"
        | "missing undershirt"
        | "outfit item unavailable"
        | "outfit undershirt unavailable" => "Missing item",
        _ => "Unavailable",
    }
}

type Favorites = std::collections::BTreeSet<(u8, u64, u64)>;
pub(super) fn favorites() -> Favorites {
    let file = crate::unlimited_animations::settings_root().join("favorite-items.txt");
    fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            Some((
                words.next()?.parse().ok()?,
                words.next()?.parse().ok()?,
                words.next()?.parse().ok()?,
            ))
        })
        .collect()
}
pub(super) fn save_favorites(items: &Favorites) -> std::io::Result<()> {
    use std::fmt::Write;
    let mut text = String::new();
    for (slot, model, material) in items {
        let _ = writeln!(text, "{slot} {model} {material}");
    }
    crate::unlimited_animations::write_settings("favorite-items.txt", &text)
}
