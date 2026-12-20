//! Camera preferences do not change map availability or simulation.
use std::{
    io,
    sync::{OnceLock, RwLock},
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Full,
    Quick,
    Fade,
}

impl Style {
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "Full Flight",
            Self::Quick => "Quick Flight",
            Self::Fade => "Original Fade",
        }
    }
    fn next(self, forward: bool) -> Self {
        match (self, forward) {
            (Self::Full, true) | (Self::Fade, false) => Self::Quick,
            (Self::Quick, true) | (Self::Full, false) => Self::Fade,
            _ => Self::Full,
        }
    }
}

fn path() -> std::path::PathBuf {
    crate::unlimited_animations::settings_root().join("travel-camera.txt")
}
fn state() -> &'static RwLock<Style> {
    static MODE: OnceLock<RwLock<Style>> = OnceLock::new();
    MODE.get_or_init(|| {
        let file = std::fs::read_to_string(path()).unwrap_or_default();
        RwLock::new(
            [Style::Quick, Style::Fade]
                .into_iter()
                .find(|m| m.label() == file.trim())
                .unwrap_or_default(),
        )
    })
}
pub fn current() -> Style {
    *state().read().unwrap()
}
pub fn adjust(forward: bool) -> io::Result<Style> {
    let mut saved = state().write().unwrap();
    let mode = saved.next(forward);
    let file = path();
    std::fs::create_dir_all(file.parent().unwrap())?;
    let temp = file.with_extension("tmp");
    std::fs::write(&temp, mode.label())?;
    std::fs::rename(temp, file)?;
    *saved = mode;
    Ok(mode)
}

#[test]
fn reversible_travel_choices() {
    for mode in [Style::Full, Style::Quick, Style::Fade] {
        assert_eq!(mode.next(true).next(false), mode);
        assert_eq!(mode.next(true).next(true).next(true), mode);
    }
}
