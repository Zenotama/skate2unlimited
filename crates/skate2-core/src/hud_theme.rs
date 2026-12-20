//! Widescreen HUD placement and the optional Revert Pop Helper.
use std::{io, path::PathBuf, sync::{OnceLock, RwLock}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    ScreenEdges,
    RevertPop,
    Studio,
    Menus,
    Backdrop,
    Palette,
    Type,
    Symbols,
    Anchor,
    Opacity,
    Scale,

}

impl Setting {
    pub const fn title(self) -> &'static str {
        match self {
            Self::ScreenEdges => "HUD at Screen Edges",
            Self::RevertPop => "Revert Pop Helper",
            Self::Studio => "Backdrop",
            Self::Symbols => "Button Icons",
            Self::Type => "Menu Font",
            Self::Palette => "Menu Palette",
            Self::Backdrop => "Main Menu Scene",
            Self::Anchor => "Menu Anchor",
            Self::Opacity => "Panel Opacity",
            Self::Scale => "UI Scale",
            Self::Menus => "Menu Style",
        }
    }

    fn choices(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::ScreenEdges => &[("off", "Off"), ("on", "On")],
            Self::Studio => &[("room", "Pete's"), ("studio", "Studio")],
            Self::Symbols => &[("round","Round"),("square","Square"),("original","Original")],
            Self::Type => &[("clean","Clean"),("bold","Bold")],
            Self::Palette => &[("lime","Lime"),("ice","Ice"),("ember","Ember"),("mono","Mono")],
            Self::Backdrop => &[("random","Random"),("base","Skate 2"),("extra","Imported & DLC")],
            Self::Anchor => &[("left","Left"),("right","Right")],
            Self::Opacity => &[("85","85%"),("95","95%"),("100","100%"),("35","35%"),("50","50%"),("65","65%"),("75","75%")],
            Self::Scale => &[("100","100%"),("105","105%"),("110","110%"),("115","115%"),("120","120%"),("75","75%"),("80","80%"),("85","85%"),("90","90%"),("95","95%")],
            Self::Menus => &[("studio","Studio"),("original","Original")],
            Self::RevertPop => &[("on", "On"), ("off", "Off")],
        }
    }

    fn file(self) -> &'static str {
        match self {
            Self::ScreenEdges => "skate2-hud-screen-edges.txt",
            Self::RevertPop => "skate2-revert-pop.txt",
            Self::Studio => "skate2-studio.txt",
            Self::Symbols => "skate2-menu-symbols.txt",
            Self::Type => "skate2-menu-type.txt",
            Self::Palette => "skate2-menu-palette.txt",
            Self::Backdrop => "skate2-menu-backdrop.txt",
            Self::Anchor => "skate2-menu-anchor.txt",
            Self::Opacity => "skate2-menu-opacity.txt",
            Self::Scale => "skate2-menu-scale.txt",
            Self::Menus => "skate2-menu-menus.txt",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences([usize; 11]);

impl Preferences {
    pub fn index(self,s:Setting)->usize{self.0[s as usize]}
    pub fn menus(self)->bool{self.index(Setting::Menus)==0}
    pub fn right(self) -> bool {self.menus() && self.index(Setting::Anchor)==1}
    fn percent(self, setting: Setting) -> f32 {
        setting.choices()[self.index(setting)].0.parse::<f32>().unwrap_or(100.) * 0.01
    }
    pub fn scale(self) -> f32 {self.percent(Setting::Scale)}
    pub fn opacity(self) -> f32 {self.percent(Setting::Opacity)}
    pub fn studio(self) -> bool { self.0[Setting::Studio as usize] != 0 }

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

fn save_root() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT").map_or_else(|| PathBuf::from("saves"), PathBuf::from)
}

fn preferences() -> &'static RwLock<Preferences> {
    static CURRENT: OnceLock<RwLock<Preferences>> = OnceLock::new();
    CURRENT.get_or_init(|| {
        let root = save_root();
        let settings = [Setting::ScreenEdges, Setting::RevertPop, Setting::Studio, Setting::Menus, Setting::Backdrop, Setting::Palette, Setting::Type, Setting::Symbols, Setting::Anchor, Setting::Opacity, Setting::Scale];
        RwLock::new(Preferences(settings.map(|setting| {
            std::fs::read_to_string(root.join(setting.file())).ok()
                .and_then(|saved| {
                    setting.choices().iter().position(|&(choice, _)| choice == saved.trim())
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
