//! Unlimited's color and finish settings use reserved CAC color entries.
use crate::ui::edit_skater::EditSkaterOption as Row;
use skate2_formats::recipe::customizations::{CharacterCustomizations, Colour};

const FIRST_KEY: i32 = -3420;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Finish {
    Iris,
    Freckles,
    Scar,
    Eyeliner,
    FacePaint,
    Rails,
    GripStyle,
    Bolts,
    SecondIris, Brows, Blush, LipTint, BoltHead, FrontLeft, FrontRight, RearLeft, RearRight, GripArt,
    DeckShape, Stubble = 23, UndershirtTint, DeckWear,
    Zipper, LeftSleeve, RightSleeve, EyeShadow, Moustache, Goatee, Sideburns, ChainLayer, ShirtFit,
    WheelArt, TruckArt, HatArt,
    RowHair, RowBeard, RowLength, RowSocial, RowUp, RowDown, RowLeft, RowRight, RowHat,
    RowWear0, RowWear1, RowWear2, RowWear3, RowWear4, RowWear5, RowWear6, RowWear7, RowWear8, RowWear9, RowWear10, RowWear11, RowWear12, RowWear13, RowWear14, RowWear15, RowWear16, RowWear17, RowWear18, RowWear19,
}

pub(crate) const FACE: [Finish; 4] = [Finish::Freckles, Finish::Scar, Finish::Eyeliner, Finish::FacePaint];
pub(crate) const GRIP_STYLES: [&str; 16] = ["Plain", "Center Stripe", "Split Grip", "Checkerboard", "Diamond Cutout", "Lightning Cutout", "Twin Pinstripes", "Chevron", "Fishbone", "Sunburst",
    "Rail Cuts", "Sine Wave", "Crosshatch", "Bullseye", "Racing Slashes", "Offset Dots"];

impl Finish {
    pub(crate) fn for_row(row: Row) -> Option<Self> {
        Some(match row {
            Row::SecondIris => Self::SecondIris,
            Row::Brows => Self::Brows,
            Row::Blush => Self::Blush,
            Row::LipTint => Self::LipTint,
            Row::FrontLeftWheel => Self::FrontLeft,
            Row::FrontRightWheel => Self::FrontRight,
            Row::RearLeftWheel => Self::RearLeft,
            Row::RearRightWheel => Self::RearRight,
            Row::DeckShape => Self::DeckShape,
            Row::UndershirtTint => Self::UndershirtTint,
            Row::Zipper => Self::Zipper,
            Row::LeftSleeve => Self::LeftSleeve,
            Row::RightSleeve => Self::RightSleeve,
            Row::EyeShadow => Self::EyeShadow,
            Row::Moustache => Self::Moustache,
            Row::Goatee => Self::Goatee,
            Row::ChainLayer => Self::ChainLayer,
            Row::ShirtFit => Self::ShirtFit,
            Row::Sideburns => Self::Sideburns,
            Row::DeckWear => Self::DeckWear,
            Row::Stubble => Self::Stubble,
            Row::GripArt => Self::GripArt,
            Row::WheelArt => Self::WheelArt,
            Row::TruckArt => Self::TruckArt,
            Row::HatArt => Self::HatArt,
            Row::BoltHead => Self::BoltHead,
            Row::EyesColour => Self::Iris,
            Row::Freckles => Self::Freckles,
            Row::FaceScar => Self::Scar,
            Row::Eyeliner => Self::Eyeliner,
            Row::FacePaint => Self::FacePaint,
            Row::PlyColour => Self::Rails,
            Row::BoltColour => Self::Bolts,
            Row::GripPattern => Self::GripStyle,
            _ => return None,
        })
    }

    fn key(self, male: bool) -> i32 {
        // The first 16 extended keys are full. Keep the existing female offsets stable.
        if self as u8 >= Self::Zipper as u8 { return -3550 - 2 * i32::from(self as u8 - Self::Zipper as u8) - i32::from(!male); }
        if self == Self::DeckWear { return if male { -3542 } else { -3543 }; }
        if self == Self::UndershirtTint { return if male { -3540 } else { -3541 }; }
        if self as u8 > Self::Bolts as u8 { return -3490-i32::from(self as u8)-16*i32::from(!male); }
        FIRST_KEY - i32::from(self as u8) - if male { 0 } else { 8 }
    }

    pub(crate) fn default_colour(self) -> [f32; 3] {
        match self {
            Self::SecondIris => [0.28,0.55,0.68],
            Self::Blush => [0.78,0.34,0.29],
            Self::LipTint => [0.55,0.11,0.19],
            Self::Brows => [0.13,0.09,0.06],
            Self::BoltHead => [0.;3],
            Self::Iris => [0.40, 0.32, 0.23],
            Self::Freckles => [0.36, 0.20, 0.13],
            Self::Scar => [0.69, 0.38, 0.35],
            Self::Eyeliner => [0.09, 0.07, 0.08],
            Self::FacePaint => [0.81, 0.18, 0.14],
            Self::Rails => [0.72, 0.52, 0.32],
            Self::FrontLeft | Self::FrontRight | Self::RearLeft | Self::RearRight | Self::Bolts => [0.55; 3],
            Self::UndershirtTint => [0.23,0.44,0.77],
            Self::ShirtFit | Self::ChainLayer | Self::DeckWear | Self::Zipper | Self::LeftSleeve | Self::RightSleeve => [0.;3],
            Self::EyeShadow => [0.24,0.14,0.18],
            Self::Goatee | Self::Moustache | Self::Sideburns => [0.15,0.10,0.08],
            Self::Stubble => [0.15,0.10,0.08],
            Self::DeckShape | Self::GripArt | Self::GripStyle | Self::WheelArt | Self::TruckArt | Self::HatArt | Self::RowHair | Self::RowBeard | Self::RowLength | Self::RowSocial | Self::RowUp | Self::RowDown | Self::RowLeft | Self::RowRight | Self::RowHat => [0.0; 3],
            Self::RowWear0 | Self::RowWear1 | Self::RowWear2 | Self::RowWear3 | Self::RowWear4 | Self::RowWear5 | Self::RowWear6 | Self::RowWear7 | Self::RowWear8 | Self::RowWear9 | Self::RowWear10 | Self::RowWear11 | Self::RowWear12 | Self::RowWear13 | Self::RowWear14 | Self::RowWear15 | Self::RowWear16 | Self::RowWear17 | Self::RowWear18 | Self::RowWear19 => [0.; 3],
        }
    }

    pub(crate) fn read(self, colours: &[Colour], male: bool) -> ([f32; 3], u8) {
        let Some(entry) = colours.iter().find(|colour| colour.key == self.key(male)) else {
            return (self.default_colour(), 0);
        };
        let max = if self as u8 >= Self::RowHair as u8 {254} else if self == Self::DeckWear {5} else if self == Self::GripStyle { GRIP_STYLES.len() as u8 - 1 } else if self==Self::GripArt {16} else if matches!(self, Self::WheelArt | Self::TruckArt | Self::HatArt) {8} else { 4 };
        let step = (entry.highlight_rgb_bits[0] as u8).min(max);
        let step = match self {
            Self::Scar => 0,
            Self::ShirtFit => step.min(3),
            Self::ChainLayer | Self::Freckles => step.min(1),
            Self::FacePaint if step > 0 => 4,
            _ => step,
        };
        (entry.base_rgb_bits.map(|v| f32::from_bits(v).clamp(0.0, 1.0)), step)
    }

    // A single bounded preference, scoped to the selected tee cut. A
    // zero material keeps it distinct from actual garment colour swatches.
    pub(crate) fn shirt_fit(colours: &[Colour], male: bool, model: u64, raised: bool) -> u8 {
        let key = Self::ShirtFit.key(male);
        if !colours.iter().any(|c| c.key == key && c.model_id == model) { return 0; }
        match Self::ShirtFit.read(colours, male).1 {
            3 if !raised => 0,
            step => step,
        }
    }

    pub(crate) fn set_shirt_fit(custom: &mut CharacterCustomizations, model: u64, step: u8) {
        let key = Self::ShirtFit.key(custom.is_male);
        custom.colours.retain(|c| c.key != key);
        if step != 0 {
            Self::ShirtFit.write(custom, [0.; 3], step);
            if let Some(entry) = custom.colours.last_mut() { entry.model_id = model; }
        }
    }

    pub(crate) fn write(self, custom: &mut CharacterCustomizations, colour: [f32; 3], step: u8) {
        let key = self.key(custom.is_male);
        let entry = Colour {
            key,
            model_id: 0,
            material_id: 0,
            base_rgb_bits: colour.map(|v| v.clamp(0.0, 1.0).to_bits()),
            highlight_rgb_bits: [u32::from(step), 0, 0],
        };
        if let Some(existing) = custom.colours.iter_mut().find(|colour| colour.key == key) {
            *existing = entry;
        } else {
            custom.colours.push(entry);
        }
        custom.colour_capacity = custom.colour_capacity.max(custom.colours.len() as u32);
    }

    pub(crate) fn material(self,colours:&[Colour],male:bool)->[u8;4] {
        let Some(c)=colours.iter().find(|v|v.key==self.key(male)) else {return [0;4]};
        c.highlight_rgb_bits[1].to_le_bytes()
    }
    pub(crate) fn write_material(self,custom:&mut CharacterCustomizations,indices:[u8;4]){
        let key=self.key(custom.is_male);
        if let Some(c)=custom.colours.iter_mut().find(|v|v.key==key) {
            c.highlight_rgb_bits[1]=u32::from_le_bytes(indices);
        }
    }
    pub(crate) fn shader(self, colours: &[Colour], male: bool) -> [f32; 4] {
        let (rgb, step) = self.read(colours, male);
        let [r, g, b] = rgb.map(|v| v * v);
        [r, g, b, f32::from(step) / 4.0]
    }
}

pub(crate) fn is_marker(colour: &Colour) -> bool {
    [true, false].into_iter().any(|male| (Finish::RowWear19.key(false)..=Finish::Zipper.key(true)).contains(&colour.key) || colour.key == Finish::DeckWear.key(male) || colour.key == Finish::UndershirtTint.key(male) || (Finish::Stubble.key(male)..=Finish::SecondIris.key(male)).contains(&colour.key) || (Finish::Bolts.key(male)..=Finish::Iris.key(male)).contains(&colour.key))
}

pub(crate) fn outer_fit(c: &Colour) -> bool {
    (Finish::RightSleeve.key(false)..=Finish::Zipper.key(true)).contains(&c.key)
}

pub(crate) fn board_marker(c: &Colour) -> bool {
    use Finish::*;
    [Rails, GripStyle, Bolts, BoltHead, FrontLeft, FrontRight, RearLeft, RearRight, GripArt, WheelArt, TruckArt, DeckShape, DeckWear]
        .into_iter().any(|f| [true, false].into_iter().any(|male| c.key == f.key(male)))
}

pub(crate) fn face_marker(c: &Colour) -> bool {
    use Finish::*;
    [Iris, Freckles, Scar, Eyeliner, FacePaint, SecondIris, Brows, Blush, LipTint, Stubble,
        EyeShadow, Moustache, Goatee, Sideburns, RowHair, RowBeard, RowLength, RowSocial, RowUp, RowDown, RowLeft, RowRight, RowHat,
        RowWear2, RowWear3, RowWear4, RowWear5, RowWear6, RowWear7, RowWear8, RowWear9, RowWear10, RowWear11, RowWear12, RowWear13, RowWear14, RowWear15, RowWear16, RowWear17, RowWear18]
        .into_iter().any(|f| [true, false].into_iter().any(|male| c.key == f.key(male)))
}

pub(crate) fn clothing_marker(c: &Colour) -> bool {
    [true,false].into_iter().any(|male| outer_fit(c) || c.key == Finish::RowWear19.key(male) || c.key == Finish::RowWear0.key(male) || c.key == Finish::RowWear1.key(male) || c.key == Finish::HatArt.key(male) || c.key == Finish::ShirtFit.key(male) || c.key == Finish::ChainLayer.key(male) || c.key == Finish::UndershirtTint.key(male))
}
