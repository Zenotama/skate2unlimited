//! Preferences shared by the options screen and renderer.
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{OnceLock, RwLock},
};

const SAVE: &str = "SkateLighting.txt";
pub const RETAIL: u8 = 1;
pub const BETA: u8 = 2;
pub const NEUTRAL: u8 = 3;
const GAMES: &[&str] = &["Skate 1", "Skate 2", "Skate 3 Beta"];
const SOURCE: &[&str] = &["From Lighting", "Skate 1", "Skate 2", "Skate 3 Beta"];
const BLOOM: &[&str] = &["From Lighting", "Skate 2", "Skate 3 Beta"];
const EXPOSURE: &[&str] = &["From Lighting", "Skate 2", "Skate 3 Beta", "Fixed"];
const GRADE: &[&str] = &[
    "From Lighting",
    "Skate 1 - Financial District",
    "Skate 2",
    "Skate 3 Beta",
    "Neutral",
    "Skate 1 - Danny",
    "Skate 1 - Old Town",
    "Skate 1 - Outskirts",
    "Skate 1 - Park",
    "Skate 1 - Plan B",
    "Skate 1 - Suburbs",
    "Skate 1 - Urban Rez",
    "Skate 1 - X Games",
];
const VIGNETTE: &[&str] = &["Game Default", "Off", "Subtle", "Strong"];
const WORLD_LIGHTING: &[&str] = &["Default", "Skate 1", "Skate 2", "Skate 3", "Off"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Setting {
    Preset,
    SunSource,
    Azimuth,
    Elevation,
    Ambient,
    SkySource,
    SkyBrightness,
    FogSource,
    FogDensity,
    FogDistance,
    ExposureMode,
    ExposureTarget,
    FixedExposure,
    BloomSource,
    BloomStrength,
    BloomThreshold,
    BloomColor,
    GradeSource,
    Saturation,
    Contrast,
    Vignette,
    FisheyeStrength,
    WorldLighting,
}

#[derive(Clone, Copy)]
enum Control {
    Select(&'static [&'static str]),
    Range {
        min: i16,
        max: i16,
        step: i16,
        suffix: &'static str,
    },
}

struct Field {
    key: &'static str,
    label: &'static str,
    control: Control,
    default: i16,
}

const fn choose(
    key: &'static str,
    label: &'static str,
    choices: &'static [&'static str],
    default: i16,
) -> Field {
    Field {
        key,
        label,
        control: Control::Select(choices),
        default,
    }
}
const fn range(
    key: &'static str,
    label: &'static str,
    min: i16,
    max: i16,
    step: i16,
    default: i16,
    suffix: &'static str,
) -> Field {
    Field {
        key,
        label,
        control: Control::Range {
            min,
            max,
            step,
            suffix,
        },
        default,
    }
}

const FIELDS: &[Field] = &[
    choose("preset", "Lighting Preset", GAMES, 1),
    choose("sun", "Sun Source", SOURCE, 0),
    range("azimuth", "Sun Rotation", -180, 180, 15, 0, " deg"),
    range("elevation", "Sun Height", -30, 30, 5, 0, " deg"),
    range("ambient", "Ambient Strength", 25, 200, 5, 100, "%"),
    choose("sky", "Sky Source", SOURCE, 0),
    range("sky_brightness", "Sky Brightness", 25, 200, 5, 100, "%"),
    choose("fog", "Fog Source", SOURCE, 0),
    range("fog_density", "Fog Density", 0, 200, 10, 100, "%"),
    range("fog_distance", "Fog Distance", 25, 200, 5, 100, "%"),
    choose("exposure", "Exposure Mode", EXPOSURE, 0),
    range(
        "exposure_target",
        "Auto Exposure Target",
        25,
        200,
        5,
        100,
        "%",
    ),
    range("fixed_exposure", "Fixed Exposure", 25, 200, 5, 100, "%"),
    choose("bloom", "Bloom Profile", BLOOM, 0),
    range("bloom_strength", "Glow Strength", 0, 200, 10, 100, "%"),
    range("bloom_threshold", "Highlight Threshold", -40, 40, 5, 0, "%"),
    range("bloom_color", "Glow Saturation", 0, 200, 10, 100, "%"),
    choose("grade", "Color Grade", GRADE, 0),
    range("saturation", "Saturation", 0, 200, 10, 100, "%"),
    range("contrast", "Contrast", 25, 175, 5, 100, "%"),
    choose("vignette", "Vignette", VIGNETTE, 0),
    range("fisheye_strength", "Fisheye Strength", 0, 150, 10, 100, "%"),
    choose("world_lighting", "World Lighting", WORLD_LIGHTING, 0),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Preferences([i16; FIELDS.len()]);

const DEFAULT: Preferences = {
    let mut values = [0; FIELDS.len()];
    let mut i = 0;
    while i < FIELDS.len() {
        values[i] = FIELDS[i].default;
        i += 1;
    }
    Preferences(values)
};

fn save_root() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT").map_or_else(|| PathBuf::from("saves"), PathBuf::from)
}

fn current_owner() -> &'static RwLock<Preferences> {
    static CURRENT: OnceLock<RwLock<Preferences>> = OnceLock::new();
    CURRENT.get_or_init(|| RwLock::new(load()))
}

pub fn companion() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("custom").join("SkateLighting.big"))
}

pub fn available() -> bool {
    companion().as_deref().is_some_and(Path::is_file)
}

impl Setting {
    fn field(self) -> &'static Field {
        &FIELDS[self as usize]
    }

    pub fn label(self) -> &'static str {
        self.field().label
    }

    pub fn value(self, prefs: Preferences) -> String {
        let value = prefs.get(self);
        match self.field().control {
            Control::Select(options) => options[value as usize].into(),
            Control::Range { suffix, .. } => match self {
                Self::Azimuth | Self::Elevation | Self::BloomThreshold if value > 0 => {
                    format!("+{value}{suffix}")
                }
                Self::BloomStrength | Self::FogDensity if value == 0 => "Off".into(),
                _ => format!("{value}{suffix}"),
            },
        }
    }
}

impl Preferences {
    pub fn get(self, item: Setting) -> i16 {
        self.0[item as usize]
    }

    pub fn factor(self, item: Setting) -> f32 {
        f32::from(self.get(item)) / 100.0
    }

    pub fn preset(self) -> u8 {
        self.get(Setting::Preset) as u8
    }

    pub fn source(self, item: Setting) -> u8 {
        match self.get(item) {
            0 => self.preset(),
            source => (source - 1) as u8,
        }
    }

    pub fn is_beta(self, item: Setting) -> bool {
        match self.get(item) {
            0 => self.preset() == BETA,
            2 => true,
            _ => false,
        }
    }

    pub fn fixed(self) -> bool {
        self.get(Setting::ExposureMode) == 3
    }
}

pub fn current() -> Preferences {
    *current_owner().read().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn publish(preferences: Preferences) {
    *current_owner().write().unwrap_or_else(std::sync::PoisonError::into_inner) = preferences;
}

fn load() -> Preferences {
    let file = fs::read_to_string(save_root().join(SAVE)).unwrap_or_default();
    let mut lines = file.lines();
    let mut preferences = DEFAULT;
    // Keep the first line compatible with the first release of SkateLighting.
    if let Some(value) = lines
        .next()
        .and_then(|line| line.split_whitespace().next())
        .and_then(|value| value.parse::<i16>().ok())
    {
        if (0..GAMES.len() as i16).contains(&value) {
            preferences.0[Setting::Preset as usize] = value;
        }
    }
    for line in lines {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let Some(index) = FIELDS.iter().position(|field| field.key == key) else {
            continue;
        };
        let Ok(value) = value.parse::<i16>() else {
            continue;
        };
        preferences.0[index] = match FIELDS[index].control {
            Control::Select(options) => value.clamp(0, options.len() as i16 - 1),
            Control::Range { min, max, .. } => value.clamp(min, max),
        };
    }
    preferences
}

fn save(preferences: Preferences) -> io::Result<()> {
    use std::fmt::Write;
    let root = save_root();
    fs::create_dir_all(&root)?;
    let path = root.join(SAVE);
    let temporary = path.with_extension("tmp");
    let mut text = format!("{} 0\n", preferences.preset());
    for (field, value) in FIELDS.iter().zip(preferences.0).skip(1) {
        writeln!(text, "{}={value}", field.key).unwrap();
    }
    fs::write(&temporary, text)?;
    fs::rename(temporary, path)
}

pub fn adjust(item: Setting, forward: bool) -> bool {
    let mut prefs = current();
    if matches!(item, Setting::ExposureTarget) && prefs.fixed()
        || matches!(item, Setting::FixedExposure) && !prefs.fixed()
    {
        return false;
    }
    let direction = if forward { 1 } else { -1 };
    let previous = prefs.get(item);
    let value = match item.field().control {
        Control::Select(options) => (previous + direction).rem_euclid(options.len() as i16),
        Control::Range { min, max, step, .. } => (previous + direction * step).clamp(min, max),
    };
    if previous == value {
        return false;
    }
    prefs.0[item as usize] = value;
    commit(prefs);
    true
}

pub fn reset(settings: impl Iterator<Item = Setting>) -> bool {
    let mut prefs = current();
    let previous = prefs;
    for item in settings {
        prefs.0[item as usize] = item.field().default;
    }
    if prefs == previous {
        return false;
    }
    commit(prefs);
    true
}

fn commit(prefs: Preferences) {
    if let Err(error) = save(prefs) {
        eprintln!("SkateLighting: could not save effects preferences: {error}");
    } else {
        publish(prefs);
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section { Lighting, Atmosphere, Exposure, Bloom, Grade, Lens }

impl Section {
    pub const ALL: [Self; 6] = [Self::Lighting, Self::Atmosphere, Self::Exposure, Self::Bloom, Self::Grade, Self::Lens];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Lighting => "Lighting",
            Self::Atmosphere => "Sky & Fog",
            Self::Exposure => "Exposure",
            Self::Bloom => "Bloom",
            Self::Grade => "Color Grading",
            Self::Lens => "Lens Effects",
        }
    }

    pub const fn settings(self) -> &'static [Setting] {
        use Setting as S;
        match self {
            Self::Lighting => &[S::Preset, S::SunSource, S::Azimuth, S::Elevation, S::Ambient, S::WorldLighting],
            Self::Atmosphere => &[S::SkySource, S::SkyBrightness, S::FogSource, S::FogDensity, S::FogDistance],
            Self::Exposure => &[S::ExposureMode, S::ExposureTarget, S::FixedExposure],
            Self::Bloom => &[S::BloomSource, S::BloomStrength, S::BloomThreshold, S::BloomColor],
            Self::Grade => &[S::GradeSource, S::Saturation, S::Contrast],
            Self::Lens => &[S::Vignette, S::FisheyeStrength],
        }
    }
}
