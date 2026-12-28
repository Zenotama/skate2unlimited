//! Per-city settings using the previous mod's keys.
use std::{collections::BTreeMap, io, path::PathBuf, sync::{OnceLock, RwLock}};

type Settings = BTreeMap<String, u8>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Pedestrians,
    Traffic,
    Gates,
    PositionalAmbience,
    FollowCamera,
    Lens,
    Exposure,
    PedestrianRoster,
    TrafficRoster,
}

impl Setting {
    fn key(self) -> &'static str {
        match self {
            Self::Pedestrians => "pedestrians",
            Self::Traffic => "traffic",
            Self::Gates => "gates",
            Self::PositionalAmbience => "positioned_sounds",
            Self::FollowCamera => "follow_camera",
            Self::Lens => "camera",
            Self::Exposure => "exposure",
            Self::PedestrianRoster => "pedestrian_roster",
            Self::TrafficRoster => "traffic_roster",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Pedestrians => "Pedestrian Density",
            Self::Traffic => "Traffic Density",
            Self::Gates => "Gate Access (Re-enter City)",
            Self::PositionalAmbience => "Skate 1 Positional Ambience",
            Self::FollowCamera => "Skate 1 Follow Camera",
            Self::Lens => "Skate 1 Camera Effects",
            Self::Exposure => "Skate 1 Adaptive Exposure",
            Self::PedestrianRoster => "Pedestrian Roster",
            Self::TrafficRoster => "Traffic Roster",
        }
    }

    fn choices(self) -> &'static [&'static str] {
        match self {
            Self::Pedestrians | Self::Traffic => &["Use Game Setting", "Off", "Low", "Medium", "High"],
            Self::Gates => &["Open", "Closed"],
            Self::PositionalAmbience | Self::Lens | Self::Exposure => &["On", "Off"],
            Self::FollowCamera => &["Skate 1", "Skate 2"],
            Self::PedestrianRoster | Self::TrafficRoster => &["Skate 2", "Skate 1", "Mixed"],
        }
    }

}

const ALL: [Setting; 9] = [
    Setting::Pedestrians, Setting::Traffic, Setting::Gates, Setting::PositionalAmbience,
    Setting::FollowCamera, Setting::Lens, Setting::Exposure, Setting::PedestrianRoster,
    Setting::TrafficRoster,
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences([u8; ALL.len()]);

impl Preferences {
    fn from_settings(settings: &Settings) -> Self {
        Self(ALL.map(|setting| selected(settings, setting)))
    }

    pub fn label(self, setting: Setting) -> &'static str {
        setting.choices()[usize::from(self.0[setting as usize])]
    }
}

pub(crate) fn current() -> Preferences {
    Preferences::from_settings(&values().read().unwrap_or_else(std::sync::PoisonError::into_inner))
}

fn path() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT")
        .map_or_else(|| PathBuf::from("saves"), PathBuf::from)
        .join("skate1-city-settings.txt")
}

fn values() -> &'static RwLock<Settings> {
    static VALUES: OnceLock<RwLock<Settings>> = OnceLock::new();
    VALUES.get_or_init(|| {
        let text = std::fs::read_to_string(path()).unwrap_or_default();
        RwLock::new(text.lines().filter_map(|line| {
            let (key, val) = line.split_once('=')?;
            Some((key.to_owned(), val.parse().ok()?))
        }).collect())
    })
}

fn selected(settings: &Settings, setting: Setting) -> u8 {
    settings.get(setting.key()).copied()
        .filter(|&index| usize::from(index) < setting.choices().len())
        .unwrap_or_else(|| {
            // Keep the native link's camera and grade unless the player opts in.
            u8::from(crate::skate1::is_linked() && matches!(setting,
                Setting::PedestrianRoster | Setting::TrafficRoster | Setting::FollowCamera
                | Setting::Exposure | Setting::Lens))
        })
}

pub(super) fn value(setting: Setting) -> u8 {
    use crate::ui::components::Component;
    match setting {
        Setting::Lens | Setting::FollowCamera if !Component::Camera.enabled() => return 1,
        Setting::Pedestrians | Setting::Traffic | Setting::Gates | Setting::PedestrianRoster
        | Setting::TrafficRoster if !Component::Map.enabled() => return selected(&Settings::default(), setting),
        _ => {}
    }
    selected(&values().read().unwrap_or_else(std::sync::PoisonError::into_inner), setting)
}

pub(crate) fn adjust(setting: Setting, forward: bool) -> io::Result<Preferences> {
    let mut current = values().write().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut updated = current.clone();
    let len = setting.choices().len();
    let next = (usize::from(selected(&updated, setting)) + if forward { 1 } else { len - 1 }) % len;
    updated.insert(setting.key().to_owned(), next as u8);
    let text: String = updated.iter().map(|(key, value)| format!("{key}={value}\n")).collect();
    let file = path();
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&file, text)?;
    let preferences = Preferences::from_settings(&updated);
    *current = updated;
    drop(current);
    if setting == Setting::Gates && !super::active() && !crate::skate1::active() {
        super::gates::apply_outside_city();
    }
    Ok(preferences)
}

pub(crate) fn positional_ambience() -> bool {
    value(Setting::PositionalAmbience) == 0
}

pub(crate) fn census_minimum(layer: usize, region: u64, vanilla_slider: f32) -> u32 {
    scaled_minimum(layer, super::population::minimum(layer, region), vanilla_slider)
}

pub(crate) fn native_roster(layer: usize) -> u8 {
    value(if layer == 2 { Setting::PedestrianRoster } else { Setting::TrafficRoster })
}

pub(crate) fn scaled_minimum(layer: usize, count: u32, vanilla_slider: f32) -> u32 {
    let (setting, budget) = if layer == 2 { (Setting::Pedestrians, 12) } else { (Setting::Traffic, 15) };
    match value(setting) {
        1 => 0,
        2 => count.min(budget).div_ceil(3),
        3 => count.min(budget).div_ceil(2),
        4 => count,
        _ => (count as f32 * vanilla_slider) as u32,
    }
}
