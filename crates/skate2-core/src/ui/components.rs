//! Optional presentation features. Saved switches leave the individual presets alone.
use std::{
    io,
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Persisted bit positions. The first four are from the original byte-sized file.
#[repr(u8)]
pub enum Component {
    Themes,
    Travel,
    Sidekick,
    Music,
    TrouserMotion,
    ChainMotion,
    PantsDrop,
    DeckWear,
    PublicSpots,
    MapFlight,
    TimeFlight,
    LoadingCover,
    Skate1Music,
    Skate3Music,
    Skater,
    Wardrobe,
    ShirtFits,
    Layering,
    HoodHats,
    Camera,
    Startup,
    Map,
    DeckBreak,
    Animated,
    PhoneSound,
    NodeArrows,
    Spot,
    Lap,
    BestTrick,
    Jam,
    OneUp,
    Skate,
    Race,
    Meat,
    Sound,
}
impl Component {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Sound => "Sound Mods",
            Self::Skater => "Skater Effects",
            Self::Wardrobe => "Clothing Mods",
            Self::ShirtFits => "Shirt Fitment",
            Self::Layering => "Shirt Layering",
            Self::HoodHats => "Hats Under Hoods",
            Self::Camera => "Camera Mods",
            Self::Startup => "Menu & Startup Mods",
            Self::Map => "Map Overrides",
            Self::DeckBreak => "Board Breakage",
            Self::Animated => "Animated Graphics",
            Self::PhoneSound => "Sidekick Sounds",
            Self::NodeArrows => "World Arrows",
            Self::Spot => "Spot Battle",
            Self::Lap => "Lap",
            Self::BestTrick => "Best Trick",
            Self::Jam => "Jam",
            Self::OneUp => "1-Up",
            Self::Skate => "S.K.A.T.E.",
            Self::Race => "Death Race",
            Self::Meat => "Hall of Meat",
            Self::Themes => "UI Themes",
            Self::Travel => "Travel Camera",
            Self::Sidekick => "Sidekick Prop",
            Self::Music => "Disc Music",
            Self::TrouserMotion => "Baggy Pants Physics",
            Self::ChainMotion => "Chain Physics",
            Self::PantsDrop => "Pants Drop",
            Self::DeckWear => "Board Scuffs",
            Self::PublicSpots => "Online Challenge Nodes",
            Self::MapFlight => "Map Travel Camera",
            Self::TimeFlight => "Time Travel Camera",
            Self::LoadingCover => "Travel Cover",
            Self::Skate1Music => "Skate 1 Music",
            Self::Skate3Music => "Skate 3 Music",
        }
    }
    pub const fn hint(self) -> &'static str {
        match self {
            Self::Sound => "Control imported soundtracks and Reda without changing audio levels.",
            Self::Skater => "Control local effects without changing your outfit.",
            Self::Wardrobe => "Changes apply when the skater is rebuilt in Edit Skater.",
            Self::ShirtFits => "Allow cropped, long and tucked fits on the next skater rebuild.",
            Self::Layering => "Use your chosen shirt under open coats on the next rebuild.",
            Self::HoodHats => "Show equipped hats under hoodies on the next rebuild.",
            Self::Camera => "Use your saved camera controls and idle modes.",
            Self::Startup => "Off restores the original start menu and pause behavior.",
            Self::Map => "Use saved city settings. Re-enter the city for roster and gate changes.",
            Self::DeckBreak => "Allow impacts and the break shortcut to snap the deck.",
            Self::Animated => "Off freezes moving artwork on a still frame.",
            Self::PhoneSound => "Play the handset opening and closing sounds.",
            Self::NodeArrows => "Draw markers above nearby online events.",
            Self::Spot => "Include Spot Battle locations.",
            Self::Lap => "Include Lap locations.",
            Self::BestTrick => "Include Best Trick locations.",
            Self::Jam => "Include Jam locations.",
            Self::OneUp => "Include 1-Up locations.",
            Self::Skate => "Include S.K.A.T.E. locations.",
            Self::Race => "Include Death Race locations.",
            Self::Meat => "Include Hall of Meat locations.",
            Self::Themes => "Off restores the original interface and keeps your layout.",
            Self::Travel => "Off uses a fade on the next trip.",
            Self::Sidekick => "Show the phone in hand. The LB menu stays available.",
            Self::Music => "Include music from linked games. Link new discs before launch.",
            Self::TrouserMotion => "Animate loose denim without changing waist height or cuffs.",
            Self::ChainMotion => "Let jewellery swing as skaters move.",
            Self::PantsDrop => "Allow the stick shortcut and random drops on minor bails.",
            Self::DeckWear => "Show accumulated scratches without changing board damage.",
            Self::PublicSpots => "Show join arrows and prompts in full-city online freeskate.",
            Self::MapFlight => "Use your saved camera on map trips.",
            Self::TimeFlight => "Use your saved camera when switching cities.",
            Self::LoadingCover => "Show your chosen loading effect during camera travel.",
            Self::Skate1Music | Self::Skate3Music => {
                "Include this soundtrack in Music Player and All Songs when linked."
            }
        }
    }
    pub const fn parent(self) -> Option<Self> {
        use Component::*;
        match self {
            TrouserMotion | ChainMotion | DeckWear | DeckBreak | PantsDrop | Animated => {
                Some(Skater)
            }
            Layering | ShirtFits | HoodHats => Some(Wardrobe),
            MapFlight | TimeFlight | LoadingCover => Some(Travel),
            PhoneSound => Some(Sidekick),
            Music => Some(Sound),
            Skate1Music | Skate3Music => Some(Music),
            NodeArrows | Spot | Lap | BestTrick | Jam | OneUp | Skate | Race | Meat => {
                Some(PublicSpots)
            }
            _ => None,
        }
    }

    pub fn enabled(self) -> bool {
        current().enabled(self)
    }
}
const FILE: &str = "unlimited-components.txt";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Disabled(u64);
impl Disabled {
    pub fn soundtracks(self) -> [bool; 2] {
        use Component::*;
        [Skate1Music, Skate3Music].map(|c| self.enabled(c))
    }
    pub fn enabled(self, c: Component) -> bool {
        self.selected(c) && c.parent().is_none_or(|parent| self.enabled(parent))
    }
    pub fn selected(self, c: Component) -> bool {
        self.0 & (1 << c as u8) == 0
    }
}
fn state() -> &'static AtomicU64 {
    static VALUE: OnceLock<AtomicU64> = OnceLock::new();
    VALUE.get_or_init(|| {
        let text = std::fs::read_to_string(crate::unlimited_animations::settings_root().join(FILE))
            .unwrap_or_default();
        AtomicU64::new(text.trim().parse().unwrap_or(0))
    })
}
pub fn current() -> Disabled {
    Disabled(state().load(Ordering::Relaxed))
}
pub fn toggle(c: Component) -> io::Result<Disabled> {
    let bits = current().0 ^ (1 << c as u8);
    crate::unlimited_animations::write_settings(FILE, &bits.to_string())?;
    state().store(bits, Ordering::Relaxed);
    Ok(Disabled(bits))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_overrides_preserve_high_bits_and_local_choices() {
        use Component::*;
        let bits = (1_u64 << Sound as u8) | (1_u64 << Meat as u8);
        let flags = Disabled(bits);
        assert!(bits > u64::from(u32::MAX));
        assert!(!flags.enabled(Meat) && flags.enabled(Spot));
        assert!(flags.selected(Music) && flags.selected(Skate1Music));
        assert_eq!(flags.soundtracks(), [false, false]);
        assert_eq!(
            Disabled(bits ^ (1 << Sound as u8)).soundtracks(),
            [true, true]
        );
    }
    #[test]
    fn legacy_flags_and_parent_switches_keep_child_choices() {
        use Component::*;
        let old = Disabled(15);
        assert!(!old.enabled(Themes) && !old.enabled(Sidekick));
        assert!(old.selected(MapFlight) && old.selected(Skate3Music));
        assert!(!old.enabled(MapFlight) && !old.enabled(Skate3Music));
        let flags = Disabled(1 << PublicSpots as u8);
        assert!(!flags.enabled(Meat) && flags.selected(Meat));
        assert!(Disabled(1 << Meat as u8).enabled(Spot));
        let child = 1 << Skate1Music as u8;
        assert_eq!(Disabled(child).soundtracks(), [false, true]);
        assert_eq!(Disabled(child | 8).soundtracks(), [false, false]);
        assert_eq!(Disabled::default().soundtracks(), [true, true]);
    }
}
