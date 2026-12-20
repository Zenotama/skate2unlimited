//! Independent camera choices for map jumps and Time Travel.
use std::{
    io,
    sync::{OnceLock, RwLock},
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Full,
    Quick,
    Dust,
    Fade,
}
const ALL: [Style; 4] = [
    Style::Full,
    Style::Quick,
    Style::Dust,
    Style::Fade,
];
const NAMES: [&str; 4] = ["Full Flight", "Quick Flight", "Dust", "Off"];
const COVERS: [&str; 4] = ["Blur", "Pixelate", "Black", "None"];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings([usize; 3]);
impl Settings {
    pub fn mode(self, time: bool) -> Style {
        ALL[self.0[usize::from(time)]]
    }
    pub fn cover(self) -> usize {
        self.0[2]
    }
    fn parse(file: &str) -> Self {
        let mut lines = file.lines().map(str::trim);
        let parse = |s: &str| {
            if s == "Original Fade" {
                3
            } else {
                NAMES.iter().position(|&v| v == s).unwrap_or_default()
            }
        };
        let map = parse(lines.next().unwrap_or_default());
        let time = lines.next().map_or(map, parse);
        let cover = lines
            .next()
            .and_then(|v| COVERS.iter().position(|&x| x == v))
            .unwrap_or_default();
        Self([map, time, cover])
    }
    pub fn label(self, index: usize) -> &'static str {
        if index == 2 {
            COVERS[self.0[index]]
        } else {
            NAMES[self.0[index]]
        }
    }
    fn step(&mut self, index: usize, forward: bool) {
        let n = if index == 2 { COVERS.len() } else { ALL.len() };
        self.0[index] = (self.0[index] + if forward { 1 } else { n - 1 }) % n;
    }
}
fn path() -> std::path::PathBuf {
    crate::unlimited_animations::settings_root().join("travel-camera.txt")
}
fn state() -> &'static RwLock<Settings> {
    static MODE: OnceLock<RwLock<Settings>> = OnceLock::new();
    MODE.get_or_init(|| {
        RwLock::new(Settings::parse(
            &std::fs::read_to_string(path()).unwrap_or_default(),
        ))
    })
}
pub fn current() -> Settings {
    *state().read().unwrap()
}
pub fn adjust(index: usize, forward: bool) -> io::Result<Settings> {
    let mut saved = state().write().unwrap();
    let mut next = *saved;
    next.step(index, forward);
    let file = path();
    std::fs::create_dir_all(file.parent().unwrap())?;
    let temp = file.with_extension("tmp");
    std::fs::write(
        &temp,
        [next.label(0), next.label(1), next.label(2)].join("\n"),
    )?;
    std::fs::rename(temp, file)?;
    *saved = next;
    Ok(next)
}
#[test]
fn legacy_and_independent_choices() {
    let old = Settings::parse("Launch\nDust\nNight Sky");
    assert_eq!(old.mode(false), Style::Full);
    assert_eq!(old.mode(true), Style::Dust);
    assert_eq!(old.label(2), "Blur");
    let mut s = Settings::parse("Original Fade");
    assert_eq!(s.mode(true), Style::Fade);
    for i in 0..3 {
        let prev = s;
        s.step(i, true);
        s.step(i, false);
        assert_eq!(s, prev);
    }
    s.step(1, true);
    assert_eq!((s.mode(false), s.mode(true)), (Style::Fade, Style::Full));
}
