//! Native editor state for the seven placements in the October wardrobe companion.
//! Keep the ASI's reserved customization keys so existing saves retain their piercings.
use crate::ui::edit_skater::EditSkaterOption;
use skate2_formats::{
    cac_parts::{CacPart, CacPartDb},
    recipe::{CharacterCustomizations, customizations::Colour},
    skater_profile::{CacPartId, CacRecord},
};

pub(crate) const SLOT: u8 = 24;
const FIRST_KEY: i32 = -3360;
const PLACEMENTS: [&str; 7] = [
    "leftear_",
    "rightear_",
    "leftbrow_",
    "rightbrow_",
    "leftnostril_",
    "rightnostril_",
    "midlip_",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Placement(usize);

impl Placement {
    pub(crate) fn from_option(option: EditSkaterOption) -> Option<Self> {
        use EditSkaterOption as O;
        Some(Self(match option {
            O::PiercingsLE => 0,
            O::PiercingsRE => 1,
            O::PiercingsLB => 2,
            O::PiercingsRB => 3,
            O::PiercingsLN => 4,
            O::PiercingsRN => 5,
            O::PiercingsLip => 6,
            _ => return None,
        }))
    }

    pub(crate) fn authored(db: &CacPartDb, part: &CacPart) -> Option<Self> {
        if part.slot != SLOT {
            return None;
        }
        let model = db.attribute(part, 38).ok()?;
        PLACEMENTS.iter().position(|prefix| model.starts_with(prefix)).map(Self)
    }

    fn key(self, male: bool) -> i32 {
        FIRST_KEY - if male { 0 } else { 8 } - self.0 as i32
    }

    pub(crate) fn installed(
        self,
        db: &CacPartDb,
        record: &CacRecord,
    ) -> Result<CacPartId, Box<dyn std::error::Error>> {
        let custom = CharacterCustomizations::parse_prefix(record.customizations_bytes()?)?.0;
        let legacy = record.installed_parts[usize::from(SLOT)];
        let legacy = db.find(SLOT, legacy.model, legacy.material)
            .filter(|part| Self::authored(db, part) == Some(self))
            .map_or_else(CacPartId::invalid, |_| legacy);
        Ok(self.saved(db, &custom).unwrap_or(legacy))
    }

    fn saved(self, db: &CacPartDb, custom: &CharacterCustomizations) -> Option<CacPartId> {
        let marker = custom.colours.iter().find(|colour| colour.key == self.key(custom.is_male))?;
        let part = db.find(SLOT, marker.model_id, marker.material_id)?;
        (Self::authored(db, part) == Some(self)).then_some(CacPartId {
            model: marker.model_id,
            material: marker.material_id,
        })
    }

    pub(crate) fn apply(
        self,
        db: &CacPartDb,
        record: &mut CacRecord,
        choice: Option<CacPartId>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut custom = CharacterCustomizations::parse_prefix(record.customizations_bytes()?)?.0;
        let key = self.key(record.data.is_male);
        let before = custom.colours.len();
        custom.colours.retain(|colour| colour.key != key);
        if let Some(id) = choice {
            custom.colours.push(Colour {
                key,
                model_id: id.model,
                material_id: id.material,
                base_rgb_bits: [0; 3],
                highlight_rgb_bits: [0; 3],
            });
        }
        if custom.colours.len() > before {
            custom.colour_capacity = custom.colour_capacity.saturating_add(1);
        } else if custom.colours.len() < before {
            custom.colour_capacity = custom.colour_capacity.saturating_sub(1);
        }
        custom.colour_capacity = custom.colour_capacity.max(custom.colours.len() as u32);
        record.replace_customizations(&custom.encode()?)?;
        // An ASI save can carry its most recently equipped model in the original single slot.
        // Clear it only for this placement so replacing or removing it cannot reveal it again.
        let legacy = &mut record.installed_parts[usize::from(SLOT)];
        if db.find(SLOT, legacy.model, legacy.material)
            .and_then(|part| Self::authored(db, part)) == Some(self)
        {
            *legacy = CacPartId::invalid();
        }
        Ok(())
    }
}

pub(crate) fn is_marker(colour: &Colour) -> bool {
    (FIRST_KEY - 6..=FIRST_KEY).contains(&colour.key)
        || (FIRST_KEY - 14..=FIRST_KEY - 8).contains(&colour.key)
}

pub(crate) fn saved_models<'a>(
    db: &'a CacPartDb,
    custom: &'a CharacterCustomizations,
) -> impl Iterator<Item = (Placement, CacPartId)> + 'a {
    (0..PLACEMENTS.len()).map(Placement)
        .filter_map(|placement| placement.saved(db, custom).map(|id| (placement, id)))
}
