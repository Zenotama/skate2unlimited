//! Shared display calibration. Keep per-machine settings out of career saves.
use std::{
    io,
    path::PathBuf,
    sync::{
        OnceLock, RwLock,
        atomic::{AtomicU16, Ordering},
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Output,
    White,
    Peak,
    Highlights,
    Shadows,
}
impl Control {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Output => "HDR Output",
            Self::White => "Paper White",
            Self::Peak => "Peak Brightness",
            Self::Highlights => "Highlights",
            Self::Shadows => "Shadow Detail",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    pub white: u16,
    pub peak: u16,
    pub highlights: u16,
    pub shadows: i16,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            white: 180,
            peak: 0,
            highlights: 100,
            shadows: 0,
        }
    }
}

impl Settings {
    pub fn label(self, control: Control, detected: u16) -> String {
        match control {
            Control::Output if !self.enabled => "Off".into(),
            Control::Output if detected == 0 => "Auto (SDR)".into(),
            Control::Output => "Auto (HDR)".into(),
            Control::White => format!("{} nits", self.white),
            Control::Peak if self.peak == 0 && detected != 0 => format!("Auto ({detected})"),
            Control::Peak if self.peak == 0 => "Auto".into(),
            Control::Peak => format!("{} nits", self.peak),
            Control::Highlights => format!("{}%", self.highlights),
            Control::Shadows => format!("{:+}", self.shadows),
        }
    }

    fn step(&mut self, control: Control, right: bool) {
        let delta = if right { 1_i16 } else { -1 };
        match control {
            Control::Output => self.enabled = !self.enabled,
            Control::White => {
                self.white = self.white.saturating_add_signed(delta * 10).clamp(80, 350)
            }
            Control::Peak => {
                self.peak = match (self.peak, right) {
                    (0, false) => 4000,
                    (0, true) => 250,
                    (250, false) | (4000, true) => 0,
                    (n, _) => n.saturating_add_signed(delta * 25),
                };
            }
            Control::Highlights => {
                self.highlights = self.highlights.saturating_add_signed(delta * 5).min(150)
            }
            Control::Shadows => self.shadows = (self.shadows + delta).clamp(-10, 10),
        }
    }

    fn encode(self) -> String {
        format!(
            "{} {} {} {} {}\n",
            u8::from(self.enabled),
            self.white,
            self.peak,
            self.highlights,
            self.shadows
        )
    }
    fn decode(s: &str) -> Option<Self> {
        let mut fields = s.split_whitespace();
        let enabled = match fields.next()? {
            "1" => true,
            "0" => false,
            _ => return None,
        };
        let white = fields.next()?.parse().ok()?;
        let peak = fields.next()?.parse().ok()?;
        let highlights = fields.next()?.parse().ok()?;
        let shadows = fields.next()?.parse().ok()?;
        ((80..=350).contains(&white)
            && (peak == 0 || ((250..=4000).contains(&peak) && peak % 25 == 0))
            && highlights <= 150
            && (-10..=10).contains(&shadows))
        .then_some(Self {
            enabled,
            white,
            peak,
            highlights,
            shadows,
        })
    }
}

fn path() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT")
        .map_or_else(|| PathBuf::from("saves"), PathBuf::from)
        .join("skate2-hdr.txt")
}

static DISPLAY: AtomicU16 = AtomicU16::new(0);
pub fn report_peak(nits: u16) {
    DISPLAY.store(nits, Ordering::Relaxed);
}
pub fn detected_peak() -> u16 {
    DISPLAY.load(Ordering::Relaxed)
}

fn shared() -> &'static RwLock<Settings> {
    static STATE: OnceLock<RwLock<Settings>> = OnceLock::new();
    STATE.get_or_init(|| {
        RwLock::new(
            std::fs::read_to_string(path())
                .ok()
                .and_then(|s| Settings::decode(&s))
                .unwrap_or_default(),
        )
    })
}
pub fn current() -> Settings {
    *shared().read().unwrap()
}
pub fn adjust(control: Control, right: bool, reset: bool) -> io::Result<Settings> {
    let mut state = shared().write().unwrap();
    let mut next = *state;
    if reset {
        next = Settings::default();
    } else {
        next.step(control, right);
    }
    if next != *state {
        let file = path();
        std::fs::create_dir_all(file.parent().unwrap())?;
        std::fs::write(file, next.encode())?;
        *state = next;
    }
    Ok(next)
}

#[test]
fn bounds_and_restore() {
    let mut s = Settings::default();
    s.step(Control::Peak, false);
    assert_eq!(s.peak, 4000);
    s.step(Control::Peak, true);
    assert_eq!(s.peak, 0);
    s.step(Control::Peak, true);
    assert_eq!(s.peak, 250);
    for _ in 0..60 {
        s.step(Control::White, false);
        s.step(Control::Highlights, true);
        s.step(Control::Shadows, false);
    }
    assert_eq!((s.white, s.highlights, s.shadows), (80, 150, -10));
    assert_eq!(Settings::decode(&s.encode()), Some(s));
    assert_eq!(Settings::decode("1 200 260 100 0"), None);
    assert_eq!(Settings::decode("1 200 500 200 0"), None);
}
