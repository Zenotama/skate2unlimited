//! Unlimited injury presentation. Master off restores native recovery and HUD,
//! retaining the player's individual choices for the next time it is enabled.
use std::{
    io,
    path::PathBuf,
    sync::{
        OnceLock,
        atomic::{AtomicU32, Ordering},
    },
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Setting {
    Master,
    Blood,
    Breaks,
    Dismember,
    Split,
    Head,
    Eyes,
    Tissue,
    Shoes,
    Hats,
    Glasses,
    Passive,
    Overlay,
    Score,
    Recovery,
    Persistent,
}
use Setting::*;
pub const ALL: [Setting; 16] = [
    Master, Blood, Breaks, Dismember, Split, Head, Eyes, Tissue, Shoes, Hats, Glasses, Passive,
    Overlay, Score, Recovery, Persistent,
];
impl Setting {
    pub const fn title(self) -> &'static str {
        match self {
            Master => "Gore",
            Blood => "Blood and Stains",
            Breaks => "Broken Limb Physics",
            Dismember => "Dismemberment",
            Split => "Torso Separation",
            Head => "Head Injuries",
            Eyes => "Eye Injuries",
            Tissue => "Organ Effects",
            Shoes => "Loose Shoes",
            Hats => "Loose Hats",
            Glasses => "Loose Glasses",
            Passive => "Fatal Bails",
            Overlay => "Hall of Meat FX",
            Score => "Hall of Meat Scoring",
            Recovery => "Auto-Respawn",
            Persistent => "Persistent Limb Loss",
        }
    }
    fn bit(self) -> u32 {
        1 << self as u8
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences(u32);
impl Default for Preferences {
    fn default() -> Self {
        Self((1 << Overlay as u8) - 1)
    }
}
impl Preferences {
    pub fn available(self, s: Setting) -> bool {
        s == Master
            || self.0 & Master.bit() != 0
                && match s {
                    Split | Persistent => self.0 & Dismember.bit() != 0,
                    Eyes => self.0 & Head.bit() != 0,
                    _ => true,
                }
    }
    pub fn on(self, s: Setting) -> bool {
        if self.0 & Master.bit() == 0 {
            return matches!(s, Overlay | Score | Recovery);
        }
        self.available(s) && self.0 & s.bit() != 0
    }
    pub fn label(self, s: Setting) -> &'static str {
        if !self.available(s) && !self.on(s) {
            "Disabled"
        } else if self.on(s) {
            "On"
        } else {
            "Off"
        }
    }
    fn parse(text: &str) -> Self {
        let mut p = Self::default();
        for line in text.lines() {
            if let Some((key, v)) = line.split_once('=')
                && let Some(s) = ALL.into_iter().find(|s| s.title() == key.trim())
            {
                match v.trim() {
                    "1" => p.0 |= s.bit(),
                    "0" => p.0 &= !s.bit(),
                    _ => {}
                }
            }
        }
        p
    }
    fn encode(self) -> String {
        ALL.into_iter()
            .map(|s| format!("{}={}\n", s.title(), u8::from(self.0 & s.bit() != 0)))
            .collect()
    }
}
fn path() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT")
        .map_or_else(|| PathBuf::from("saves"), PathBuf::from)
        .join("skate2-gore.txt")
}
fn state() -> &'static AtomicU32 {
    static FLAGS: OnceLock<AtomicU32> = OnceLock::new();
    FLAGS.get_or_init(|| {
        AtomicU32::new(
            std::fs::read_to_string(path())
                .map_or_else(|_| Preferences::default(), |s| Preferences::parse(&s))
                .0,
        )
    })
}
pub fn current() -> Preferences {
    Preferences(state().load(Ordering::Relaxed))
}
pub fn on(s: Setting) -> bool {
    current().on(s)
}
pub fn adjust(s: Setting) -> io::Result<Preferences> {
    let mut p = current();
    if p.available(s) {
        p.0 ^= s.bit();
        let file = path();
        std::fs::create_dir_all(file.parent().unwrap())?;
        let tmp = file.with_extension("tmp");
        std::fs::write(&tmp, p.encode())?;
        std::fs::rename(tmp, file)?;
        state().store(p.0, Ordering::Relaxed);
    }
    Ok(p)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn master_off_restores_original_behaviour_and_preserves_switches() {
        let p = Preferences::parse("Loose Hats=0\nGore=0\n");
        for s in ALL {
            assert_eq!(p.on(s), matches!(s, Recovery | Score | Overlay));
        }
        let mut restored = Preferences::parse(&p.encode());
        restored.0 |= Master.bit();
        assert!(!restored.on(Hats) && restored.on(Glasses) && !restored.on(Recovery));
    }
    #[test]
    fn children_follow_their_parent() {
        let p = Preferences::parse("Dismemberment=0\nHead Injuries=0\n");
        assert!(!p.on(Split) && !p.on(Eyes) && p.on(Blood));
    }
}
/// Local height shared by the cut, pelvis solver and wound anchors.
pub fn split_height(style: u8) -> f32 {
    match style {
        1 => 0.975,
        5 => 1.075,
        6 => 1.146,
        7 => 1.216,
        _ => 1.011,
    }
}
