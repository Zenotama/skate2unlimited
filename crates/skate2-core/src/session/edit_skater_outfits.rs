//! Unlimited clothing-only snapshots. The native two-outfit closet belongs to gender switching.
use super::{CacPartDb, CacPartId, CacRecord, CharacterCustomizations, RecordResult, record_ops};
use std::{fs, io::Read, path::Path};

const SLOTS: [usize; 12] = [5, 6, 15, 16, 17, 18, 19, 20, 21, 22, 23, 25];
const ZONES: [usize; 3] = [0, 9, 10];

fn garment(c: &skate2_formats::recipe::customizations::Colour) -> bool {
    matches!(c.key, 0 | 9 | 10 | 12..=14)
        || crate::pants_fit::is_marker(c)
        || crate::hoodie::is_shirt_note(c)
        || crate::belts::is_marker(c)
        || crate::appearance_finish::clothing_marker(c)
}

pub(super) fn save(path: &Path, record: &CacRecord) -> RecordResult<()> {
    let mut bytes = b"FIT1".to_vec();
    for slot in SLOTS {
        let id = record.installed_parts[slot];
        bytes.extend(id.model.to_le_bytes());
        bytes.extend(id.material.to_le_bytes());
    }
    for zone in ZONES {
        bytes.extend(record.colour_ids[zone].to_le_bytes());
    }
    let mut custom = CharacterCustomizations::parse_prefix(record.customizations_bytes()?)?.0;
    custom.colours.retain(garment);
    custom.stamps.clear();
    custom.embedded.clear();
    custom.morph_bits.clear();
    bytes.extend(custom.encode()?);
    fs::create_dir_all(path.parent().ok_or("outfit directory")?)?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, bytes)?;
    fs::rename(temp, path)?;
    Ok(())
}

pub(super) fn load(
    path: &Path,
    record: &mut CacRecord,
    db: &CacPartDb,
    available: &[bool],
    unlocked: bool,
) -> RecordResult<()> {
    if fs::metadata(path)?.len() > 65536 {
        return Err("invalid outfit length".into());
    }
    let bytes = fs::read(path)?;
    let mut src = bytes
        .strip_prefix(b"FIT1")
        .ok_or("unknown outfit version")?;
    let mut next = record.clone();
    let mut word = || -> std::io::Result<u64> {
        let mut bytes = [0; 8];
        src.read_exact(&mut bytes)?;
        Ok(u64::from_le_bytes(bytes))
    };
    for slot in SLOTS {
        let id = CacPartId {
            model: word()?,
            material: word()?,
        };
        if id == record.installed_parts[slot] {
            continue;
        }
        if id == CacPartId::invalid() {
            record_ops::remove_part(&mut next, db, record, slot as u8)?;
        } else {
            let part = db
                .find(slot as u8, id.model, id.material)
                .ok_or("missing outfit item")?;
            let entry = db
                .slot_range(slot as u8)
                .find(|&i| std::ptr::eq(&db.parts[i], part))
                .ok_or("item vanished")?;
            if !available.is_empty() && !available.get(entry).copied().unwrap_or(false) {
                return Err("outfit item unavailable".into());
            }
            if !unlocked
                && !record.owned_parts[slot].contains(&id)
                && part.skinned == 0
                && part.default == 0
            {
                return Err("outfit requires an unowned item".into());
            }
            record_ops::wear_part(&mut next, db, part)?;
        }
    }
    for zone in ZONES {
        next.colour_ids[zone] = word()?;
    }
    let (saved, len) = CharacterCustomizations::parse_prefix(src)?;
    if saved.is_male != record.data.is_male || len != src.len() {
        return Err("invalid outfit".into());
    }
    if let Some(id) = crate::hoodie::pinned(&saved).filter(|id| *id != CacPartId::invalid()) {
        let i = db.slot_range(23).find(|&i| {
            let p = &db.parts[i];
            p.model_id == id.model && p.material_id == id.material
        }).ok_or("missing undershirt")?;
        if !available.get(i).copied().unwrap_or(false)
            || (!unlocked && db.parts[i].cost.cast_signed() > 0
                && !record.owned_parts[23].contains(&id) && record.installed_parts[23] != id)
        {
            return Err("outfit undershirt unavailable".into());
        }
    }
    let mut current = CharacterCustomizations::parse_prefix(next.customizations_bytes()?)?.0;
    current.colours.retain(|c| !garment(c));
    current
        .colours
        .extend(saved.colours.into_iter().filter(garment));
    current.colour_capacity = current.colour_capacity.max(current.colours.len() as u32);
    next.replace_customizations(&current.encode()?)?;
    next.encode()?;
    *record = next;
    Ok(())
}
