//! The HUD mod's independent layout, radar, menu and widescreen preferences.
use std::{io, path::PathBuf, sync::{OnceLock, RwLock}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Layout,
    Map,
    Menu,
    ScreenEdges,
    RevertPop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Skate2,
    Compact,
    Skate1,
    Skate3,
    Minimalist,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Map {
    Skate2,
    Skate1,
    Square,
    Skate3,
}

const LAYOUTS: [Layout; 5] = [
    Layout::Skate2, Layout::Compact, Layout::Skate1, Layout::Skate3, Layout::Minimalist,
];
const MAPS: [Map; 4] = [Map::Skate2, Map::Skate1, Map::Square, Map::Skate3];

impl Setting {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Layout => "HUD Layout",
            Self::Map => "Map Style",
            Self::Menu => "Menu Theme",
            Self::ScreenEdges => "HUD at Screen Edges",
            Self::RevertPop => "Revert Pop Helper",
        }
    }

    fn choices(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Layout => &[
                ("skate2", "Skate 2"), ("compact", "Compact"), ("skate1", "Skate 1"),
                ("skate3", "Skate 3"), ("minimalist", "Minimalist"),
            ],
            Self::Map => &[
                ("layout", "Follow Layout"), ("skate2", "Skate 2 Radar"), ("skate1", "Skate 1 Map"),
                ("square", "Square Map"), ("skate3", "Skate 3 Radar"),
            ],
            Self::Menu => &[("layout", "Follow Layout"), ("original", "Original"), ("minimalist", "Minimalist")],
            Self::ScreenEdges => &[("off", "Off"), ("on", "On")],
            Self::RevertPop => &[("on", "On"), ("off", "Off")],
        }
    }

    fn file(self) -> &'static str {
        match self {
            Self::Layout => "skate2-hud-layout.txt",
            Self::Map => "skate2-hud-map-style.txt",
            Self::Menu => "skate2-menu-theme.txt",
            Self::ScreenEdges => "skate2-hud-screen-edges.txt",
            Self::RevertPop => "skate2-revert-pop.txt",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences([usize; 5]);

impl Preferences {
    pub fn layout(self) -> Layout {
        LAYOUTS[self.0[Setting::Layout as usize]]
    }

    pub fn map(self) -> Map {
        let choice = self.0[Setting::Map as usize];
        if choice > 0 {
            MAPS[choice - 1]
        } else {
            match self.layout() {
                Layout::Skate1 => Map::Skate1,
                Layout::Skate3 => Map::Skate3,
                Layout::Minimalist => Map::Square,
                _ => Map::Skate2,
            }
        }
    }

    pub fn minimalist_menu(self) -> bool {
        match self.0[Setting::Menu as usize] {
            0 => self.layout() == Layout::Minimalist,
            2 => true,
            _ => false,
        }
    }

    pub fn screen_edges(self) -> bool {
        self.0[Setting::ScreenEdges as usize] != 0
    }

    pub fn revert_pop(self) -> bool {
        self.0[Setting::RevertPop as usize] == 0
    }

    pub fn label(self, setting: Setting) -> &'static str {
        setting.choices()[self.0[setting as usize]].1
    }
}

pub fn installed() -> bool {
    static INSTALLED: OnceLock<bool> = OnceLock::new();
    *INSTALLED.get_or_init(|| {
        std::env::current_exe().ok().is_some_and(|path| path.with_file_name("custom").join("HUD.big").is_file())
    })
}

fn save_root() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT").map_or_else(|| PathBuf::from("saves"), PathBuf::from)
}

fn preferences() -> &'static RwLock<Preferences> {
    static CURRENT: OnceLock<RwLock<Preferences>> = OnceLock::new();
    CURRENT.get_or_init(|| {
        let root = save_root();
        let settings = [Setting::Layout, Setting::Map, Setting::Menu, Setting::ScreenEdges, Setting::RevertPop];
        RwLock::new(Preferences(settings.map(|setting| {
            std::fs::read_to_string(root.join(setting.file())).ok()
                .and_then(|saved| {
                    let key = match (setting, saved.trim()) {
                        (Setting::Layout, "skate1-radar") => "skate1",
                        (_, key) => key,
                    };
                    setting.choices().iter().position(|&(choice, _)| choice == key)
                })
                .unwrap_or(0)
        })))
    })
}

pub fn current() -> Preferences {
    *preferences().read().unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(crate) fn adjust(setting: Setting, forward: bool) -> io::Result<()> {
    let mut current = preferences().write().unwrap_or_else(std::sync::PoisonError::into_inner);
    let index = setting as usize;
    let choices = setting.choices();
    let next = (current.0[index] + if forward { 1 } else { choices.len() - 1 }) % choices.len();
    let root = save_root();
    std::fs::create_dir_all(&root)?;
    std::fs::write(root.join(setting.file()), format!("{}\n", choices[next].0))?;
    current.0[index] = next;
    Ok(())
}
