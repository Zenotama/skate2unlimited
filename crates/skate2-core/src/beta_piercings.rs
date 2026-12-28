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
const PLACEMENTS: [&str; 27] = [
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
    "leftconch_",
    "rightconch_",
    "leftinnerbrow_",
    "rightinnerbrow_",
    "lefthighnostril_",
    "righthighnostril_",
    "philtrum_",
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
            O::LeftConch => 20,
            O::RightConch => 21,
            O::LeftInnerBrow => 22,
            O::RightInnerBrow => 23,
            O::LeftHighNostril => 24,
            O::RightHighNostril => 25,
            O::Philtrum => 26,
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

    pub(crate) fn key(self, male: bool) -> i32 {
        if self.0 < LEGACY_PLACEMENT_COUNT {
            FIRST_KEY - if male { 0 } else { 8 } - self.0 as i32
        } else if self.0 < 14 {
            let index = (self.0 - LEGACY_PLACEMENT_COUNT) as i32;
            FIRST_EXPANSION_KEY - if male { 0 } else { 8 } - index
        } else {
            if self.0 >= 20 {
                return -3600 - if male { 0 } else { 8 } - (self.0 - 20) as i32;
            }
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

    pub(crate) fn saved(self, db: &CacPartDb, custom: &CharacterCustomizations) -> Option<CacPartId> {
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
            .map_or_else(|| Gauge { stretch: if choice.is_some_and(|id| GaugeEar::from_model(id.model).is_some()) { 0. } else { 0.5 }, tunnel: false }, Gauge::from_marker);
        let finish = current.map(Finish::read).unwrap_or_default();
        custom.colours.retain(|colour| colour.key != key);
        if let Some(id) = choice {
            let mut marker = Colour {
                key,
                model_id: id.model,
                material_id: id.material,
                base_rgb_bits: [gauge.stretch.to_bits(), 0, 0],
                highlight_rgb_bits: [u32::from(gauge.tunnel), 0, 0],
            };
            finish.write(&mut marker);
            custom.colours.push(marker);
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
        if ExpandedPlacement::from_model(model).is_some_and(ExpandedPlacement::septum) {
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

    pub(crate) fn model(self, colours: &[Colour], male: bool) -> Option<u64> {
        Some(colours[self.marker(colours, male)?].model_id)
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
    // Legacy saves store the extension of a 9.1 mm sleeve, not a slider
    // fraction. Keep their dimensions, including the former 24.115 mm cap.
    const MAX_EXTENSION: f32 = (50.8 / 9.1 - 1.) / 1.65;

    pub(crate) fn limit(model: u64) -> f32 {
        if GaugeEar::from_model(model).is_some() { Self::MAX_EXTENSION } else { 1. }
    }

    pub(crate) fn slider(self, model: u64) -> i32 {
        (100. * self.stretch / Self::limit(model)).round() as i32
    }

    pub(crate) fn adjust(&mut self, model: u64, delta: f32) -> bool {
        let max = Self::limit(model);
        self.stretch = (self.stretch + delta * max).clamp(0., max);
        self.stretch <= 0. || self.stretch >= max
    }

    pub(crate) fn from_marker(colour: &Colour) -> Self {
        let stretch = f32::from_bits(colour.base_rgb_bits[0]);
        Self { stretch: if stretch.is_finite() { stretch.clamp(0., Self::limit(colour.model_id)) } else { 0. }, tunnel: colour.highlight_rgb_bits[0] == 1 }
    }

    pub(crate) fn shader(self, center: [f32; 3]) -> [f32; 4] {
        let mode = if self.tunnel { -1. } else { 1. };
        [center[0], center[1], center[2], mode * (1. + self.stretch)]
    }
}

/// Store the finish in the unused channels of the existing per-site marker.
/// Channel zero in each triplet remains the legacy size and tunnel setting.
#[derive(Clone, Copy)]
pub(crate) struct Finish {
    pub(crate) material: usize,
    pub(crate) rgb: [f32; 3],
}

impl Default for Finish {
    fn default() -> Self { Self { material: 0, rgb: [0.18, 0.36, 0.85] } }
}

impl Finish {
    pub(crate) const NAMES: [&str; 4] = ["#Steel", "#Silver", "#Gold", "#Plastic"];

    pub(crate) fn read(marker: &Colour) -> Self {
        let [_, tag, r] = marker.base_rgb_bits;
        let [_, g, b] = marker.highlight_rgb_bits;
        let material = match tag {
            1..=4 => tag as usize - 1,
            _ => return Self::default(),
        };
        Self { material, rgb: [r,g,b].map(|v| {
            let value = f32::from_bits(v);
            if value.is_finite() { value.clamp(0., 1.) } else { 0. }
        }) }
    }

    pub(crate) fn write(self, marker: &mut Colour) {
        marker.base_rgb_bits[1] = 1 + self.material as u32;
        let [r,g,b] = self.rgb.map(f32::to_bits);
        marker.base_rgb_bits[2] = r;
        marker.highlight_rgb_bits[1..].copy_from_slice(&[g,b]);
    }

    pub(crate) fn shader(self) -> [f32; 4] {
        match self.material {
            0 => [0.38, 0.44, 0.51, -11.],
            1 => [0.86, 0.88, 0.91, -11.],
            2 => [1., 0.56, 0.13, -11.],
            _ => {
                let [r,g,b] = self.rgb.map(|v| v*v);
                [r,g,b,-12.]
            }
        }
    }
}

pub(crate) fn worn_marker(colours: &[Colour], male: bool, model: u64) -> Option<&Colour> {
    colours.iter().find(|c| c.model_id == model && is_marker(c)
        && (0..PLACEMENTS.len()).any(|i| Placement(i).key(male) == c.key))
}

pub(crate) fn is_marker(colour: &Colour) -> bool {
    (-3614..=-3608).contains(&colour.key) || (-3606..=-3600).contains(&colour.key)
        || (FIRST_KEY - 6..=FIRST_KEY).contains(&colour.key)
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
    (0..PLACEMENTS.len()).map(Placement)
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
    LeftConch,
    RightConch,
    LeftInnerBrow,
    RightInnerBrow,
    LeftHighNostril,
    RightHighNostril,
    Philtrum,
    LeftLobeHoop,
    RightLobeHoop,
    SeptumRing,
    SeptumPincher,
    LipBottomMiddle,
}

impl ExpandedPlacement {
    pub(crate) const ALL: [Self; 21] = [
        Self::Bridge, Self::Septum, Self::LipBottomLeft, Self::LipBottomRight,
        Self::LipTopLeft, Self::LipTopRight,
        Self::LeftHelix, Self::RightHelix, Self::LeftTragus, Self::RightTragus,
        Self::LeftSecondLobe, Self::RightSecondLobe,
        Self::LeftConch, Self::RightConch, Self::LeftInnerBrow, Self::RightInnerBrow,
        Self::LeftHighNostril, Self::RightHighNostril, Self::Philtrum,
        Self::SeptumRing, Self::SeptumPincher,
    ];
    pub(crate) fn septum(self) -> bool {
        matches!(self, Self::Septum | Self::SeptumRing | Self::SeptumPincher)
    }
    pub(crate) const ANCHOR_COUNT: usize = 24;
    pub(crate) fn anchor_index(self, opposite_bridge_stud: bool) -> usize {
        if self == Self::LipBottomMiddle {return 23;}
        if self.septum() { return 1; }
        // Both styles pierce the same point on the moving lobe.
        if self == Self::LeftLobeHoop { return Self::LeftPlug.anchor_index(false); }
        if self == Self::RightLobeHoop { return Self::RightPlug.anchor_index(false); }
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
        // October wardrobe leftear_lobe_hoop and rightear_lobe_hoop.
        // The right donor can be authored on the left side of the head.
        match model {
            0xc0bb149e803c94d2 | 0x8e81305ad50b725d | 0xaad85ddd86982612 |
            0x912a675143156c42 | 0x9597f384dd6afef2 | 0xc6ca2aa08c324287 => return Some(Self::LipBottomMiddle),
            0x891c_be45_b0ca_ee60 | 0xc235_aef4_032b_93e5 => return Some(Self::LeftLobeHoop),
            0xc431_19a7_b1dc_edcd | 0x83cc_114e_7b59_e7e1 => return Some(Self::RightLobeHoop),
            _ => {}
        }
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
        if self.septum() { return format!("septum_{}", style.to_ascii_lowercase()); }
        format!("{}{}", PLACEMENTS[self as usize - if self as u8 >= Self::LeftConch as u8 { 2 } else { 0 }], style.to_ascii_lowercase())
    }

    pub(crate) fn style_from_donor(self, name: &str) -> Option<&'static str> {
        match self {
            Self::Bridge => (name == "leftear_lobe_stud").then_some("Studs"),
            Self::SeptumRing => (name == "rightear_lobe_horshoe").then_some("Ring"),
            Self::SeptumPincher => (name == "rightear_lobe_horshoe").then_some("Pincher"),
            Self::Septum => (name == "rightear_lobe_horshoe").then_some("Horseshoe"),
            Self::SammyEyebrow | Self::LeftPlug | Self::RightPlug
            | Self::LeftLobeHoop | Self::RightLobeHoop => None,
            Self::LeftInnerBrow | Self::RightInnerBrow | Self::LeftHighNostril
            | Self::RightHighNostril | Self::Philtrum | Self::LeftConch | Self::RightConch =>
                (name == "leftear_lobe_stud").then_some("Stud"),
            Self::LeftHelix | Self::RightHelix | Self::LeftSecondLobe | Self::RightSecondLobe => match name {
                "leftear_lobe_hoop" => Some("Hoop"),
                "leftear_lobe_horshoe" => Some("Horseshoe"),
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

#[cfg(test)]
mod gauge_tests {
    use super::{Gauge, GaugeEar};

    #[test]
    fn saved_extension_survives_and_only_ear_sleeves_reach_two_inches() {
        let mut saved = Gauge { stretch: 1., tunnel: true };
        for id in [0xeb44_00af_b729_5e58, 0xb309_454d_bb42_ae89] {
            assert!(GaugeEar::from_model(id).is_some());
            assert_eq!(saved.slider(id), 36);
            assert!(!saved.adjust(id, 0.));
            assert_eq!(saved.stretch, 1.);
            let mut max = saved;
            assert!(max.adjust(id, 1.));
            assert!((9.1 * (1. + 1.65 * max.stretch) - 50.8).abs() < 0.0001);
            assert_eq!(max.slider(id), 100);
            assert!(max.adjust(id, -1.));
            assert_eq!(max.slider(id), 0);
        }
        assert_eq!(Gauge::limit(0), 1.);
    }
}
