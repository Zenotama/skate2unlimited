//! Optional presentation features. Saved switches leave the individual presets alone.
use std::{
    io,
    sync::{
        OnceLock,
        atomic::{AtomicU32, Ordering},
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
}
impl Component {
    pub const fn title(self) -> &'static str {
        match self {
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
    pub fn enabled(self) -> bool {
        current().enabled(self)
    }
}
const FILE: &str = "unlimited-components.txt";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Disabled(u32);
impl Disabled {
    pub fn soundtracks(self) -> [bool; 2] {
        use Component::*;
        [Skate1Music, Skate3Music].map(|c| self.enabled(Music) && self.enabled(c))
    }
    pub fn enabled(self, c: Component) -> bool {
        self.0 & (1 << c as u8) == 0
    }
}
fn state() -> &'static AtomicU32 {
    static VALUE: OnceLock<AtomicU32> = OnceLock::new();
    VALUE.get_or_init(|| {
        let text = std::fs::read_to_string(crate::unlimited_animations::settings_root().join(FILE))
            .unwrap_or_default();
        AtomicU32::new(text.trim().parse().unwrap_or(0))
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
    fn legacy_flags_and_parent_switches_keep_child_choices() {
        use Component::*;
        let old = Disabled(15);
        assert!(!old.enabled(Themes) && !old.enabled(Sidekick));
        assert!(old.enabled(MapFlight) && old.enabled(Skate3Music));
        let child = 1 << Skate1Music as u8;
        assert_eq!(Disabled(child).soundtracks(), [false, true]);
        assert_eq!(Disabled(child | 8).soundtracks(), [false, false]);
        assert_eq!(Disabled::default().soundtracks(), [true, true]);
    }
}
