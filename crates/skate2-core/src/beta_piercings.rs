//! Independent piercing placements in the October wardrobe.
//! Keep the ASI's reserved customization keys so existing saves retain their piercings.
use crate::ui::edit_skater::EditSkaterOption;
use skate2_formats::{
    cac_parts::{CacPart, CacPartDb},
    recipe::{CharacterCustomizations, customizations::Colour},
    skater_profile::{CacPartId, CacRecord},
};

pub(crate) const SLOT: u8 = 24;
const FIRST_KEY: i32 = -3360;
const PLACEMENTS: [&str; 20] = [
    "leftear_",
    "rightear_",
    "leftbrow_",
    "rightbrow_",
    "leftnostril_",
    "rightnostril_",
    "midlip_",
    "bridge_",
    "septum_",
    "liplowerleft_",
    "liplowerright_",
    "lipupperleft_",
    "lipupperright_",
    "mouthgear_",
    "lefthelix_",
    "righthelix_",
    "lefttragus_",
    "righttragus_",
    "leftsecondlobe_",
    "rightsecondlobe_",
];

const FIRST_EXPANSION_KEY: i32 = -3376;
const FIRST_EAR_KEY: i32 = -3448;
const LEGACY_PLACEMENT_COUNT: usize = 7;

#[path = "beta_piercing_fit.rs"]
mod fitting;
pub(crate) use fitting::{PiercingAnchors, fit_expanded};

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
            O::PiercingsLipBottomMiddle => 6,
            O::PiercingsBridge => 7,
            O::PiercingsSeptum => 8,
            O::PiercingsLipBottomLeft => 9,
            O::PiercingsLipBottomRight => 10,
            O::PiercingsLipTopLeft => 11,
            O::PiercingsLipTopRight => 12,
            O::MouthAccessories => 13,
            O::LeftHelix => 14,
            O::RightHelix => 15,
            O::LeftTragus => 16,
            O::RightTragus => 17,
            O::LeftSecondLobe => 18,
            O::RightSecondLobe => 19,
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
        if self.0 < LEGACY_PLACEMENT_COUNT {
            FIRST_KEY - if male { 0 } else { 8 } - self.0 as i32
        } else if self.0 < 14 {
            let index = (self.0 - LEGACY_PLACEMENT_COUNT) as i32;
            FIRST_EXPANSION_KEY - if male { 0 } else { 8 } - index
        } else {
            FIRST_EAR_KEY - if male { 0 } else { 8 } - (self.0 - 14) as i32
        }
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
        let current = custom.colours.iter().find(|colour| colour.key == key);
        let gauge = choice.filter(|id| GaugeEar::adjustment(id.model).is_some())
            .and_then(|id| current.filter(|colour| colour.model_id == id.model))
            .map_or_else(|| Gauge { stretch: if self.0 == 8 { 0.5 } else { 0. }, tunnel: false }, Gauge::from_marker);
        custom.colours.retain(|colour| colour.key != key);
        if let Some(id) = choice {
            custom.colours.push(Colour {
                key,
                model_id: id.model,
                material_id: id.material,
                base_rgb_bits: [gauge.stretch.to_bits(), 0, 0],
                highlight_rgb_bits: [u32::from(gauge.tunnel), 0, 0],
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum GaugeEar {
    Left,
    Right,
    Septum = 8,
}

impl GaugeEar {
    pub(crate) const BOTH: [Self; 2] = [Self::Left, Self::Right];

    pub(crate) fn from_model(model: u64) -> Option<Self> {
        match model {
            0xeb44_00af_b729_5e58 | 0xbc73_c266_bf2b_6899 => Some(Self::Left),
            0xb309_454d_bb42_ae89 | 0xb59a_248e_e49f_27a7 => Some(Self::Right),
            _ => None,
        }
    }

    pub(crate) fn from_placement(placement: Placement) -> Option<Self> {
        if placement.0 == 8 { Some(Self::Septum) } else { Self::BOTH.get(placement.0).copied() }
    }

    pub(crate) fn adjustment(model: u64) -> Option<Self> {
        if ExpandedPlacement::from_model(model) == Some(ExpandedPlacement::Septum) {
            Some(Self::Septum)
        } else {
            Self::from_model(model)
        }
    }

    pub(crate) fn placement(self) -> ExpandedPlacement {
        match self {
            Self::Left => ExpandedPlacement::LeftPlug,
            Self::Right => ExpandedPlacement::RightPlug,
            Self::Septum => ExpandedPlacement::Septum,
        }
    }

    fn marker(self, colours: &[Colour], male: bool) -> Option<usize> {
        let key = Placement(self as usize).key(male);
        colours.iter().position(|colour| colour.key == key && Self::adjustment(colour.model_id) == Some(self))
    }

    pub(crate) fn read(self, colours: &[Colour], male: bool) -> Gauge {
        self.marker(colours, male).map_or_else(Gauge::default, |index| Gauge::from_marker(&colours[index]))
    }

    pub(crate) fn write(self, custom: &mut CharacterCustomizations, gauge: Gauge) -> bool {
        let Some(index) = self.marker(&custom.colours, custom.is_male) else { return false; };
        let colour = &mut custom.colours[index];
        if Gauge::from_marker(colour) == gauge { return false; }
        colour.base_rgb_bits[0] = gauge.stretch.to_bits();
        colour.highlight_rgb_bits[0] = u32::from(gauge.tunnel);
        true
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct Gauge {
    pub(crate) stretch: f32,
    pub(crate) tunnel: bool,
}

impl Gauge {
    fn from_marker(colour: &Colour) -> Self {
        let stretch = f32::from_bits(colour.base_rgb_bits[0]);
        Self { stretch: if stretch.is_finite() { stretch.clamp(0., 1.) } else { 0. }, tunnel: colour.highlight_rgb_bits[0] == 1 }
    }

    pub(crate) fn shader(self, center: [f32; 3]) -> [f32; 4] {
        let mode = if self.tunnel { -1. } else { 1. };
        [center[0], center[1], center[2], mode * (1. + self.stretch)]
    }
}

pub(crate) fn is_marker(colour: &Colour) -> bool {
    (FIRST_KEY - 6..=FIRST_KEY).contains(&colour.key)
        || (FIRST_KEY - 14..=FIRST_KEY - 8).contains(&colour.key)
        || (FIRST_EXPANSION_KEY - 6..=FIRST_EXPANSION_KEY).contains(&colour.key)
        || (FIRST_EXPANSION_KEY - 14..=FIRST_EXPANSION_KEY - 8).contains(&colour.key)
        || (FIRST_EAR_KEY - 5..=FIRST_EAR_KEY).contains(&colour.key)
        || (FIRST_EAR_KEY - 13..=FIRST_EAR_KEY - 8).contains(&colour.key)
}

pub(crate) fn saved_models<'a>(
    db: &'a CacPartDb,
    custom: &'a CharacterCustomizations,
) -> impl Iterator<Item = (Placement, CacPartId)> + 'a {
    // Retain the saved keys for compatibility but never equip retired second lobes.
    (0..PLACEMENTS.len()).filter(|i| !matches!(*i, 18 | 19)).map(Placement)
        .filter_map(|placement| placement.saved(db, custom).map(|id| (placement, id)))
}

/// New placements reuse the October meshes in the existing wardrobe archive.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum ExpandedPlacement {
    Bridge = 7,
    Septum,
    LipBottomLeft,
    LipBottomRight,
    LipTopLeft,
    LipTopRight,
    SammyEyebrow,
    LeftHelix,
    RightHelix,
    LeftTragus,
    RightTragus,
    LeftSecondLobe,
    RightSecondLobe,
    LeftPlug,
    RightPlug,
}

impl ExpandedPlacement {
    pub(crate) const ALL: [Self; 12] = [
        Self::Bridge, Self::Septum, Self::LipBottomLeft, Self::LipBottomRight,
        Self::LipTopLeft, Self::LipTopRight,
        Self::LeftHelix, Self::RightHelix, Self::LeftTragus, Self::RightTragus,
        Self::LeftSecondLobe, Self::RightSecondLobe,
    ];
    pub(crate) const ANCHOR_COUNT: usize = 16;
    pub(crate) fn anchor_index(self, opposite_bridge_stud: bool) -> usize {
        if self == Self::Bridge && opposite_bridge_stud {
            return 7;
        }
        usize::from(self as u8 - Self::Bridge as u8) + usize::from(self as u8 >= Self::LeftHelix as u8)
    }
    // Reserve a namespace for Unlimited's generated model IDs. The final four
    // bytes distinguish the donor models, including the male and female versions.
    const NAMESPACE: u64 = 0x5032_5500_0000_0000;

    pub(crate) fn model_id(self, donor: u64) -> u64 {
        let id = skate2_formats::hash::rw_hash32_string(&format!("{donor:016x}"));
        Self::NAMESPACE | (u64::from(self as u8) << 32) | u64::from(id)
    }

    pub(crate) fn from_model(model: u64) -> Option<Self> {
        if let Some(ear) = GaugeEar::from_model(model) {
            return Some(ear.placement());
        }
        if matches!(model, crate::npc_accessories::SAMMY_PIERCING | crate::npc_accessories::SAMMY_S3_PIERCING) {
            return Some(Self::SammyEyebrow);
        }
        if model & 0xffff_ff00_0000_0000 != Self::NAMESPACE {
            return None;
        }
        Self::ALL.into_iter().find(|placement| u64::from(*placement as u8) == (model >> 32) & 0xff)
    }

    pub(crate) fn model_name(self, style: &str) -> String {
        format!("{}{}", PLACEMENTS[self as usize], style.to_ascii_lowercase())
    }

    pub(crate) fn style_from_donor(self, name: &str) -> Option<&'static str> {
        match self {
            Self::Bridge => (name == "leftear_lobe_stud").then_some("Studs"),
            Self::Septum => (name == "rightear_lobe_horshoe").then_some("Horseshoe"),
            Self::SammyEyebrow | Self::LeftPlug | Self::RightPlug => None,
            Self::LeftHelix | Self::RightHelix | Self::LeftSecondLobe | Self::RightSecondLobe => match name {
                "leftear_lobe_hoop" => Some("Hoop"),
                "leftear_lobe_stud" => Some("Stud"),
                _ => None,
            },
            Self::LeftTragus | Self::RightTragus => (name == "leftear_lobe_stud").then_some("Stud"),
            _ => match name {
                "midlip_hoop" => Some("Hoop"),
                "midlip_stud" => Some("Stud"),
                "midlip_horseshoe" => Some("Horseshoe"),
                _ => None,
            },
        }
    }
}
