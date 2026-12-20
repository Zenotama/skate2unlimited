//! Hair choices from the editor's loaded Skate 2 and optional Skate 3 catalog.

use skate2_formats::{
    cac_parts::{CacPart, CacPartDb},
    skater_profile::CacPartId,
};

pub(crate) const SLOT: usize = 2;
const GENDER: usize = 13;
const HAIR_TYPE: usize = 16;
const HAIR_STYLE: usize = 17;
const MODEL_NAME: usize = 27;
const LONG_LOOSE: [CacPartId; 2] = [
    CacPartId {
        model: 0x98ae_0f78_b8a8_27c8,
        material: 0x0000_3103_03e3_87e5,
    },
    CacPartId {
        model: 0xaa17_8c9f_71f8_5c64,
        material: 0x0000_730d_03e3_87e5,
    },
];

pub(crate) fn is_long_loose(part: &CacPart) -> bool {
    LONG_LOOSE.contains(&id(part))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Variant {
    Normal,
    Hat,
}

impl Variant {
    pub fn of(db: &CacPartDb, part: &CacPart) -> Option<Self> {
        match field(db, part, HAIR_TYPE) {
            "full" => Some(Self::Normal),
            "hat" => Some(Self::Hat),
            _ => None,
        }
    }
}

pub(crate) struct HairCatalog<'a> {
    pub db: &'a CacPartDb,
    pub available: &'a [bool],
    pub skate3: bool,
    pub skate3_female: bool,
}

impl HairCatalog<'_> {
    pub(crate) fn parts(&self, variant: Variant) -> impl Iterator<Item = &CacPart> {
        self.db
            .slot_range(SLOT as u8)
            .filter_map(move |index| {
                let p = &self.db.parts[index];
                ((!is_long_loose(p)
                    && self.available.get(index) == Some(&true)
                    && p.slot == SLOT as u8)
                    && self.db.is_skate3(index) == self.skate3
                    && (!self.skate3
                        || if self.skate3_female {
                            self.db.attribute(p, 15).is_ok_and(|gender| gender != "male")
                        } else {
                            crate::skate3::fits_skate2_head(self.db, p)
                        })
                    && Variant::of(self.db, p) == Some(variant))
                .then_some(p)
            })
            .chain(LONG_LOOSE.into_iter().filter_map(move |id| {
                let part = self.db.find(SLOT as u8, id.model, id.material)?;
                (!self.skate3 && Variant::of(self.db, part) == Some(variant)).then_some(part)
            }))
    }

    pub fn step(&self, current: CacPartId, variant: Variant, forward: bool) -> Option<CacPartId> {
        let mut parts: Vec<_> = self.parts(variant).collect();
        parts.sort_by_key(|p| {
            (
                style_name(self.db, p),
                field(self.db, p, GENDER),
                p.model_id,
                p.material_id,
            )
        });
        let mut choices = Vec::with_capacity(parts.len() + 1);
        if variant == Variant::Normal && !self.skate3 {
            choices.push(CacPartId::invalid());
        }
        choices.extend(parts.into_iter().map(id));
        let last = choices.len().checked_sub(1)?;
        let position = choices.iter().position(|p| *p == current);
        let next = match (position, forward) {
            (Some(n), true) if n < last => n + 1,
            (Some(n), false) if n > 0 => n - 1,
            (_, true) => 0,
            (_, false) => last,
        };
        Some(choices[next])
    }

    pub fn counterpart(&self, current: CacPartId, variant: Variant) -> Option<CacPartId> {
        let part = self.db.find(SLOT as u8, current.model, current.material)?;
        // Keep the selected style's own gender and origin when matching its alternative model.
        // Ordinary browsing includes models of both genders.
        if self
            .db
            .is_skate3_part(SLOT as u8, current.model, current.material)
            != self.skate3
        {
            return None;
        }
        let gender = part.attributes[GENDER];
        let model = model_family(field(self.db, part, MODEL_NAME));
        let style = field(self.db, part, HAIR_STYLE);
        let candidates = self
            .parts(variant)
            .filter(|p| p.attributes[GENDER] == gender);
        candidates
            .filter_map(|p| {
                let same_model = !model.is_empty()
                    && model.eq_ignore_ascii_case(model_family(field(self.db, p, MODEL_NAME)));
                let same_style =
                    !style.is_empty() && style.eq_ignore_ascii_case(field(self.db, p, HAIR_STYLE));
                (same_model || same_style)
                    .then_some(((same_model, p.material_id == part.material_id), p))
            })
            .max_by_key(|(score, _)| *score)
            .map(|(_, p)| id(p))
    }
}

pub(crate) fn model_label(db: &CacPartDb, part: &CacPart) -> String {
    let model = style_name(db, part);
    let mut name = String::from("#");
    for word in model.split(['_', ' ']).filter(|word| !word.is_empty()) {
        if name.len() > 1 {
            name.push(' ');
        }
        let mut letters = word.chars();
        if let Some(first) = letters.next() {
            name.extend(first.to_uppercase());
            name.extend(letters);
        }
    }
    name
}

pub(crate) fn id(part: &CacPart) -> CacPartId {
    CacPartId {
        model: part.model_id,
        material: part.material_id,
    }
}

fn field<'a>(db: &'a CacPartDb, part: &CacPart, number: usize) -> &'a str {
    db.string(part.attributes[number]).unwrap_or_default()
}

fn style_name<'a>(db: &'a CacPartDb, part: &CacPart) -> &'a str {
    if is_long_loose(part) {
        return "long loose";
    }
    let style = field(db, part, HAIR_STYLE);
    if !style.is_empty() {
        return style;
    }
    let model = model_family(field(db, part, MODEL_NAME));
    let prefix = model
        .strip_prefix("female_")
        .or_else(|| model.strip_prefix("male_"))
        .unwrap_or(model);
    prefix.strip_prefix("hair_").unwrap_or(prefix)
}

fn model_family(model: &str) -> &str {
    model.strip_suffix("_hat").unwrap_or(model)
}
