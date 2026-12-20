//! Unlimited category snapshots. The native two-outfit closet belongs to gender switching.
use super::{CacPartDb, CacPartId, CacRecord, CharacterCustomizations, RecordResult, record_ops};
use std::{fs, io::Read, path::Path};

use super::EditSkaterMenu;
use crate::body_scale::Scales;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Body,
    Outfit,
    Board,
}
pub(super) enum Extra {
    Body(Scales),
    Board([u8; 2], [u32; 2], [u32; 2]),
    Outfit,
}
impl Kind {
    pub(super) fn from_menu(menu: EditSkaterMenu) -> Self {
        match menu {
            EditSkaterMenu::BodyPresets => Self::Body,
            EditSkaterMenu::BoardPresets => Self::Board,
            _ => Self::Outfit,
        }
    }
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Body => "body",
            Self::Board => "board",
            Self::Outfit => "outfit",
        }
    }
    fn magic(self) -> &'static [u8; 4] {
        match self {
            Self::Body => b"BDY1",
            Self::Board => b"BRD1",
            Self::Outfit => b"FIT2",
        }
    }
    fn slots(self, legacy: bool) -> &'static [usize] {
        match self {
            Self::Body => &[2, 3, 9, 14],
            Self::Board => &[11, 12, 13],
            Self::Outfit if legacy => &[5, 6, 15, 16, 17, 18, 19, 20, 21, 22, 23, 25],
            Self::Outfit => &[5, 6, 7, 15, 16, 17, 18, 19, 20, 21, 22, 23, 25],
        }
    }
    fn zones(self) -> &'static [usize] {
        match self {
            Self::Body => &[1, 2, 3, 4, 5, 6, 7, 8],
            Self::Board => &[11],
            Self::Outfit => &[0, 9, 10],
        }
    }
    fn colour(self, c: &skate2_formats::recipe::customizations::Colour) -> bool {
        match self {
            Self::Body => (1..=8).contains(&c.key) || crate::appearance_finish::face_marker(c),
            Self::Board => {
                c.key == 11
                    || c.key == record_ops::GRIP_FILTER as i32
                    || crate::appearance_finish::board_marker(c)
            }
            Self::Outfit => garment(c),
        }
    }
    fn stamp(self, key: u8) -> bool {
        match self {
            Self::Body => false,
            Self::Board => key == 2,
            Self::Outfit => key <= 1,
        }
    }
}

fn garment(c: &skate2_formats::recipe::customizations::Colour) -> bool {
    matches!(c.key, 0 | 9 | 10 | 12..=14)
        || crate::pants_fit::is_marker(c)
        || crate::hoodie::is_shirt_note(c)
        || crate::belts::is_marker(c)
        || crate::appearance_finish::clothing_marker(c)
}

pub(super) fn save(
    path: &Path,
    record: &CacRecord,
    kind: Kind,
    scales: Scales,
    tuning: [u32; 2],
) -> RecordResult<()> {
    let mut bytes = kind.magic().to_vec();
    match kind {
        Kind::Body => {
            for v in scales.values() {
                bytes.extend(v.to_le_bytes());
            }
        }
        Kind::Board => {
            bytes.extend(crate::board_size::current());
            for value in record.data.tuning_bits.into_iter().chain(tuning) {
                bytes.extend(value.to_le_bytes());
            }
        }
        Kind::Outfit => {}
    }
    for &slot in kind.slots(false) {
        let id = record.installed_parts[slot];
        bytes.extend(id.model.to_le_bytes());
        bytes.extend(id.material.to_le_bytes());
    }
    for &zone in kind.zones() {
        bytes.extend(record.colour_ids[zone].to_le_bytes());
    }
    let mut custom = CharacterCustomizations::parse_prefix(record.customizations_bytes()?)?.0;
    custom.colours.retain(|item| kind.colour(item));
    custom.stamps.retain(|s| kind.stamp(s.key));
    custom.embedded.clear();
    if kind != Kind::Body {
        custom.morph_bits.clear();
    }
    bytes.extend(custom.encode()?);
    if bytes.len() > 65536 {
        return Err("preset too large".into());
    }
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
    kind: Kind,
) -> RecordResult<Extra> {
    if fs::metadata(path)?.len() > 65536 {
        return Err("invalid outfit length".into());
    }
    let bytes = fs::read(path)?;
    let legacy = kind == Kind::Outfit && bytes.starts_with(b"FIT1");
    let mut src = bytes
        .strip_prefix(if legacy { b"FIT1" } else { kind.magic() })
        .ok_or("unknown preset version")?;
    let extra = match kind {
        Kind::Outfit => Extra::Outfit,
        Kind::Body => {
            let mut values = [0; 10];
            for value in &mut values {
                let mut raw = [0; 2];
                src.read_exact(&mut raw)?;
                *value = u16::from_le_bytes(raw);
            }
            Extra::Body(Scales::checked(values).ok_or("invalid proportions")?)
        }
        Kind::Board => {
            let mut size = [0; 2];
            src.read_exact(&mut size)?;
            if size.iter().any(|&step| step > crate::board_size::LAST) {
                return Err("invalid dimensions".into());
            }
            let mut tuning = [0; 4];
            for value in &mut tuning {
                let mut raw = [0; 4];
                src.read_exact(&mut raw)?;
                *value = u32::from_le_bytes(raw);
                if !(0.0..=1.0).contains(&f32::from_bits(*value)) {
                    return Err("invalid tuning".into());
                }
            }
            Extra::Board(size, [tuning[0], tuning[1]], [tuning[2], tuning[3]])
        }
    };
    let mut next = record.clone();
    let mut word = || -> std::io::Result<u64> {
        let mut bytes = [0; 8];
        src.read_exact(&mut bytes)?;
        Ok(u64::from_le_bytes(bytes))
    };
    for &slot in kind.slots(legacy) {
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
            if kind != Kind::Body
                && !available.is_empty()
                && !available.get(entry).copied().unwrap_or(false)
            {
                return Err("outfit item unavailable".into());
            }
            if kind != Kind::Body
                && !unlocked
                && !record.owned_parts[slot].contains(&id)
                && part.skinned == 0
                && part.default == 0
            {
                return Err("outfit requires an unowned item".into());
            }
            record_ops::wear_part(&mut next, db, part)?;
        }
    }
    for &zone in kind.zones() {
        next.colour_ids[zone] = word()?;
    }
    let (saved, len) = CharacterCustomizations::parse_prefix(src)?;
    if saved.is_male != record.data.is_male || len != src.len() {
        return Err("invalid outfit".into());
    }
    // Local artwork stays in the skater's own slots. Never silently equip
    // an empty graphic, or remove a previously equipped one on a failed load.
    if !legacy && !saved.stamps.is_empty() {
        for (slot, image) in crate::custom_graphics::loaded_slots().iter().enumerate() {
            if image.is_none()
                && saved.stamps.iter().any(|stamp| {
                    kind.stamp(stamp.key) && crate::custom_graphics::references_slot(stamp, slot)
                })
            {
                return Err("missing artwork".into());
            }
        }
    }
    if kind == Kind::Outfit
        && let Some(id) = crate::hoodie::pinned(&saved).filter(|id| *id != CacPartId::invalid())
    {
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
                && record.installed_parts[23] != id)
        {
            return Err("outfit undershirt unavailable".into());
        }
    }
    let mut current = CharacterCustomizations::parse_prefix(next.customizations_bytes()?)?.0;
    if kind == Kind::Body {
        if saved.morph_bits.len() != current.morph_bits.len()
            || saved
                .morph_bits
                .iter()
                .any(|&v| !f32::from_bits(v).is_finite())
        {
            return Err("incompatible face morphs".into());
        }
        current.morph_bits = saved.morph_bits;
    }
    if !legacy {
        current.stamps.retain(|s| !kind.stamp(s.key));
        current
            .stamps
            .extend(saved.stamps.into_iter().filter(|s| kind.stamp(s.key)));
        current.stamp_capacity = current.stamp_capacity.max(current.stamps.len() as u32);
    }
    current.colours.retain(|c| !kind.colour(c));
    current
        .colours
        .extend(saved.colours.into_iter().filter(|c| kind.colour(c)));
    current.colour_capacity = current.colour_capacity.max(current.colours.len() as u32);
    next.replace_customizations(&current.encode()?)?;
    next.encode()?;
    *record = next;
    Ok(extra)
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

#[test]
fn preset_scopes_do_not_overlap() {
    for (a, b) in [
        (Kind::Body, Kind::Outfit),
        (Kind::Body, Kind::Board),
        (Kind::Outfit, Kind::Board),
    ] {
        assert!(a.slots(false).iter().all(|v| !b.slots(false).contains(v)));
        assert!(a.zones().iter().all(|v| !b.zones().contains(v)));
        assert!((0..=u8::MAX).all(|key| !a.stamp(key) || !b.stamp(key)));
    }
    assert!(
        [Kind::Body, Kind::Board, Kind::Outfit]
            .iter()
            .all(|kind| !kind.slots(false).contains(&24))
    );
    assert_eq!(Kind::Outfit.slots(true).len(), 12);
    assert!(
        Kind::Outfit
            .slots(true)
            .iter()
            .all(|v| Kind::Outfit.slots(false).contains(v))
    );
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
