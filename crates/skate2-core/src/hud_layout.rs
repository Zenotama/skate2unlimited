//! Studio's per-module transforms live outside the legacy anchor selectors.
//! Coordinates measure progress across the space left after sizing a module.
use super::{Preferences, Setting, current, save_root};
use crate::ui::pause_menu::PauseMenuInput;
use std::{
    fs, io,
    sync::{OnceLock, RwLock},
};

use Setting::*;
pub const KEYS: [Setting; 12] = [
    TrickPosition,
    GoalPosition,
    TimerPosition,
    RadarPosition,
    PhonePosition,
    ClockPosition,
    BarPosition,
    HelperPosition,
    EventsPosition,
    BailScorePosition,
    PulsePosition,
    LobbyStyle,
];
pub const LABELS: [&str; 12] = [
    "Trick HUD",
    "Challenges",
    "Timer",
    "Navigation",
    "Phone",
    "Clock",
    "Session bar",
    "Revert helper",
    "Event log",
    "Bail score",
    "Bail monitor",
    "Lobby roster",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub x: u16,
    pub y: u16,
    pub scale: u16,
}
impl Placement {
    pub fn anchored(slot: usize) -> Self {
        let idx = slot.clamp(1, 9) - 1;
        Self {
            x: [0, 500, 1000][idx % 3],
            y: [0, 500, 1000][idx / 3],
            scale: 100,
        }
    }
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout(pub [Option<Placement>; KEYS.len()]);
impl Layout {
    pub fn get(self, key: Setting) -> Option<Placement> {
        self.0[KEYS.iter().position(|&k| k == key)?]
    }
    fn encode(self) -> String {
        let mut out = String::new();
        for (i, entry) in self.0.iter().enumerate() {
            if let Some(p) = entry {
                out.push_str(&format!("{i} {} {} {}\n", p.x, p.y, p.scale));
            }
        }
        out
    }
    fn decode(text: &str) -> Option<Self> {
        let mut layout = Self::default();
        for line in text.lines() {
            let mut fields = line.split_whitespace();
            let i = fields.next()?.parse::<usize>().ok()?;
            let p = Placement {
                x: fields.next()?.parse().ok()?,
                y: fields.next()?.parse().ok()?,
                scale: fields.next()?.parse().ok()?,
            };
            if fields.next().is_some()
                || p.x > 1000
                || p.y > 1000
                || !(40..=200).contains(&p.scale)
                || layout.0.get_mut(i)?.replace(p).is_some()
            {
                return None;
            }
        }
        Some(layout)
    }
    fn save(self) -> io::Result<()> {
        store("skate2-hud-layout.txt", &self.encode())?;
        *live()
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = self;
        Ok(())
    }
}
fn store(file: &str, data: &str) -> io::Result<()> {
    let root = save_root();
    fs::create_dir_all(&root)?;
    let path = root.join(file);
    let pending = path.with_extension("pending");
    fs::write(&pending, data)?;
    fs::rename(pending, path)
}
fn live() -> &'static RwLock<Layout> {
    static LIVE: OnceLock<RwLock<Layout>> = OnceLock::new();
    LIVE.get_or_init(|| {
        RwLock::new(
            fs::read_to_string(save_root().join("skate2-hud-layout.txt"))
                .ok()
                .and_then(|s| Layout::decode(&s))
                .unwrap_or_default(),
        )
    })
}
pub fn layout() -> Layout {
    *live()
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
pub fn slot(prefs: Preferences, key: Setting) -> usize {
    let legacy = if key == LobbyStyle { GoalPosition } else { key };
    match prefs.index(legacy) {
        0 => match key {
            PhonePosition | EventsPosition => 1,
            RadarPosition if prefs.index(MinimapStyle) == 1 => 2,
            ClockPosition | RadarPosition => 3,
            TimerPosition if prefs.index(TimerStyle) == 0 => 2,
            BarPosition | HelperPosition | TimerPosition => 8,
            TrickPosition | BailScorePosition => 7,
            _ => 9,
        },
        n => n,
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Editor {
    pub index: usize,
    pub draft: Layout,
    pub error: bool,
    held: [bool; 2],
}
impl Editor {
    pub fn position(self, prefs: Preferences) -> Placement {
        self.draft.0[self.index]
            .unwrap_or_else(|| Placement::anchored(slot(prefs, KEYS[self.index])))
    }
    fn update(&mut self, input: PauseMenuInput) -> bool {
        if input.cancel {
            return true;
        }
        if input.select {
            self.error = self.draft.save().is_err();
            return !self.error;
        }
        let next = input.bumpers[1] && !self.held[1];
        let prev = input.bumpers[0] && !self.held[0];
        self.held = input.bumpers;
        if next != prev {
            self.index = (self.index + if next { 1 } else { KEYS.len() - 1 }) % KEYS.len();
        }
        if input.misc {
            self.draft.0[self.index] = None;
            return false;
        }
        if input.option {
            self.draft = Layout::default();
            return false;
        }
        let drift = |v: f32| {
            if v.abs() > 0.26 {
                (v * 6.).round() as i16
            } else {
                0
            }
        };
        let dx = drift(input.morph_axis) + i16::from(input.dpad_right) - i16::from(input.dpad_left);
        let dy = drift(-input.left_stick_y) + i16::from(input.dpad_down) - i16::from(input.dpad_up);
        let dz = i16::from(input.triggers[1] > 0.35 || input.right_shift)
            - i16::from(input.triggers[0] > 0.35 || input.left_shift);
        if (dx, dy, dz) != (0, 0, 0) {
            let mut p = self.position(current());
            p.x = p.x.saturating_add_signed(dx).min(1000);
            p.y = p.y.saturating_add_signed(dy).min(1000);
            p.scale = p.scale.saturating_add_signed(dz).clamp(40, 200);
            self.draft.0[self.index] = Some(p);
        }
        false
    }
}

const FIELDS: &[Setting] = &[
    ScreenEdges,
    RevertPop,
    Backdrop,
    Palette,
    Type,
    Symbols,
    Anchor,
    Opacity,
    Scale,
    MapIcons,
    MinimapStyle,
    SongOrder,
    Sidekick,
    ClockFormat,
    CompassStyle,
    Location,
    Case,
    TrickPosition,
    GoalPosition,
    PulsePosition,
    BailScorePosition,
    RadarPosition,
    PhonePosition,
    BarPosition,
    HelperPosition,
    EventsPosition,
    ClockPosition,
    Windows,
    WindowWidth,
    HudScale,
    TrickStyle,
    Animation,
    MotionSpeed,
    RoundFade,
    RowStyle,
    TimerPosition,
    MenuSounds,
    TrickAccent,
    ChallengeStyle,
    TimerStyle,
    PhoneStyle,
    MeatStyle,
    BarStyle,
    ClockStyle,
    EventsStyle,
    HelperStyle,
    PanelPalette,
    BarLayout,
    OwnedStyle,
    KilledStyle,
    NewMap,
    TrailStyle,
    MenuText,
    LobbyStyle,
    Visibility,
    OnlineStyle,
    MenuLayout,
];
const VERSION: &str = "S2U-HUD-1";
fn profile(slot: usize) -> String {
    format!("hud-presets/slot-{}.hud", slot + 1)
}
fn encode(title: &str, prefs: Preferences, layout: Layout) -> String {
    let mut out = format!("{VERSION}\n{title}\n");
    for &key in FIELDS {
        out.push_str(&format!(
            "{}={}\n",
            key.file(),
            key.choices()[prefs.index(key)].0
        ));
    }
    out.push_str("[layout]\n");
    out.push_str(&layout.encode());
    out
}
fn decode(text: &str, mut prefs: Preferences) -> Option<(&str, Preferences, Layout)> {
    let (header, coords) = text.split_once("[layout]\n")?;
    let mut lines = header.lines();
    if lines.next()? != VERSION {
        return None;
    }
    let title = lines.next()?;
    if title.trim().is_empty() || title.len() > 16 || !title.bytes().all(|c| CHARS.contains(&c)) {
        return None;
    }
    for &key in FIELDS {
        // Profiles written before Studio gained layouts end after OnlineStyle.
        if key == MenuLayout && lines.clone().next().is_none() {
            prefs.0[key as usize] = 0;
            continue;
        }
        let (file, value) = lines.next()?.split_once('=')?;
        if file != key.file() {
            return None;
        }
        prefs.0[key as usize] = key.choices().iter().position(|v| v.0 == value)?;
    }
    if lines.next().is_some() {
        return None;
    }
    Some((title, prefs, Layout::decode(coords)?))
}

fn read_profile(slot: usize) -> io::Result<String> {
    let path = save_root().join(profile(slot));
    if path.metadata()?.len() > 16384 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(fs::read_to_string(path)?.replace("\r\n", "\n"))
}
fn load_profile(slot: usize) -> io::Result<()> {
    let data = read_profile(slot)?;
    let (_, next, layout) = decode(&data, current()).ok_or(io::ErrorKind::InvalidData)?;
    let mut live = super::preferences()
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut changed = Vec::new();
    let save =
        |prefs: Preferences, key: Setting| store(key.file(), key.choices()[prefs.index(key)].0);
    let result = (|| {
        for &key in FIELDS {
            if live.index(key) != next.index(key) {
                save(next, key)?;
                changed.push(key);
            }
        }
        layout.save()
    })();
    if result.is_err() {
        for key in changed {
            let _ = save(*live, key);
        }
    } else {
        *live = next;
    }
    result
}
const CHARS: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_";
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Library {
    pub selected: usize,
    pub slots: [[u8; 16]; 8],
    pub naming: bool,
    pub cursor: usize,
    pub draft: [u8; 16],
    pub note: &'static str,
}
impl Library {
    fn open() -> Self {
        let mut result = Self::default();
        for (i, name) in result.slots.iter_mut().enumerate() {
            if let Ok(s) = read_profile(i) {
                let title = decode(&s, current()).map_or("INVALID", |v| v.0);
                name[..title.len()].copy_from_slice(title.as_bytes());
            }
        }
        result
    }
    pub fn name(bytes: &[u8]) -> &str {
        std::str::from_utf8(bytes)
            .unwrap_or("")
            .trim_end_matches('\0')
    }
    fn update(&mut self, input: PauseMenuInput) -> bool {
        if input.cancel {
            if !self.naming {
                return true;
            }
            self.naming = false;
            self.note = "";
            return false;
        }
        let i = self.selected;
        if self.naming {
            if input.left {
                self.cursor = self.cursor.saturating_sub(1);
            }
            if input.right {
                self.cursor = (self.cursor + 1).min(15);
            }
            if input.up != input.down {
                let idx = CHARS
                    .iter()
                    .position(|&c| c == self.draft[self.cursor])
                    .unwrap_or(0);
                self.draft[self.cursor] =
                    CHARS[(idx + if input.up { 1 } else { CHARS.len() - 1 }) % CHARS.len()];
            }
            if input.misc {
                self.draft = [b' '; 16];
                self.cursor = 0;
            }
            if input.select {
                let title = Self::name(&self.draft).trim().to_owned();
                if title.is_empty() {
                    self.note = "Choose a name";
                    return false;
                }
                if fs::create_dir_all(save_root().join("hud-presets"))
                    .and_then(|()| store(&profile(i), &encode(&title, current(), layout())))
                    .is_ok()
                {
                    *self = Self::open();
                    self.selected = i;
                    self.note = "Preset saved";
                } else {
                    self.note = "Save failed";
                }
            }
        } else if input.up != input.down {
            self.selected = (i + if input.up { 7 } else { 1 }) % 8;
            self.note = "";
        } else if input.misc {
            let mut title = Self::name(&self.slots[i]).to_owned();
            if title.is_empty() {
                title = format!("MIX {}", i + 1);
            }
            self.draft = [b' '; 16];
            self.draft[..title.len()].copy_from_slice(title.as_bytes());
            self.cursor = 0;
            self.naming = true;
            self.note = "";
        } else if input.select {
            self.note = if load_profile(i).is_ok() {
                "Preset loaded"
            } else {
                "No valid preset in this slot"
            };
        } else if input.option {
            let result = read_profile(i).and_then(|data| {
                let (title, _, _) = decode(&data, current()).ok_or(io::ErrorKind::InvalidData)?;
                fs::create_dir_all(save_root().join("hud-exports"))?;
                store(&format!("hud-exports/{}-{title}.hud", i + 1), &data)
            });
            self.note = if result.is_ok() {
                "Exported to saves / hud-exports"
            } else {
                "Nothing exported"
            };
        }
        false
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workspace {
    Edit(Editor),
    Presets(Library),
}
impl Workspace {
    pub fn open(editor: bool) -> Self {
        if editor {
            Self::Edit(Editor {
                draft: layout(),
                ..Editor::default()
            })
        } else {
            Self::Presets(Library::open())
        }
    }
    pub fn close_after(&mut self, input: PauseMenuInput) -> bool {
        match self {
            Self::Edit(e) => e.update(input),
            Self::Presets(p) => p.update(input),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_layouts_ignore_but_preserve_the_classic_anchor() {
        let mut prefs = Preferences::default();
        for (anchor, slot) in [3,5,0,1,2,4,6,7,8].into_iter().enumerate() {
            prefs.0[Anchor as usize] = anchor;
            for (i, fixed) in [0,6,8,5,3].into_iter().enumerate() {
                prefs.0[MenuLayout as usize] = i+1;
                assert_eq!(prefs.menu_slot(), fixed);
                assert_eq!(prefs.right(), fixed%3 == 2);
            }
            prefs.0[MenuLayout as usize] = 0;
            assert_eq!(prefs.menu_slot(),slot);
        }
    }

    #[test]
    fn magazine_moves_between_printed_rows_and_skips_disabled_items() {
        let mut prefs = Preferences::default();
        prefs.0[MenuLayout as usize] = 5;
        assert_eq!(prefs.hub_target(0, 5, 0, 1, |_| true), 3);
        assert_eq!(prefs.hub_target(2, 5, 0, 1, |_| true), 4);
        assert_eq!(prefs.hub_target(4, 5, 0, -1, |_| true), 1);
        assert_eq!(prefs.hub_target(4, 5, 1, 0, |_| true), 0);
        assert_eq!(prefs.hub_target(0, 7, 0, 1, |i| i != 3), 4);
        assert_eq!(prefs.hub_target(0, 7, 0, -1, |_| true), 6);
        assert_eq!(prefs.hub_target(0, 7, 0, 1, |_| false), 0);
        assert_eq!(prefs.hub_target(1, 2, -1, 0, |_| true), 0);
        for layout in 1..=4 {
            prefs.0[MenuLayout as usize] = layout;
            assert_eq!(prefs.hub_target(0, 5, -1, 0, |i| i != 4), 3);
            assert_eq!(prefs.hub_target(0, 5, 0, 1, |_| true), 1);
        }
    }

    #[test]
    fn artwork_layouts_survive_preset_round_trip() {
        for (index, key) in [(4, "chrome"), (5, "magazine")] {
            let mut prefs = Preferences::default();
            prefs.0[MenuLayout as usize] = index;
            let data = encode("ART", prefs, Layout::default());
            assert!(data.contains(&format!("skate2-menu-layout.txt={key}\n")));
            let restored = decode(&data, Preferences::default()).unwrap().1;
            assert_eq!(restored.studio_layout(), index as usize);
            assert!(restored.horizontal_hub());
        }
    }

    #[test]
    fn layout_presets_restore_and_legacy_profiles_select_classic() {
        let mut prefs = Preferences::default();
        prefs.0[MenuLayout as usize] = 1;
        let data = encode("RAIL", prefs, Layout::default());
        assert!(decode(&data, Preferences::default()).unwrap().1.horizontal_hub());
        let legacy = data.replace("skate2-menu-layout.txt=rail\n", "");
        assert_eq!(decode(&legacy, prefs).unwrap().1.studio_layout(), 0);
        for package in 1..Menus.choices().len() {
            prefs.0[Menus as usize] = package;
            assert_eq!(prefs.effective().studio_layout(), 0);
        }
    }
    #[test]
    fn portable_profile_contains_every_placement_without_changing_gameplay() {
        let mut layout = Layout::default();
        for (i, v) in layout.0.iter_mut().enumerate() {
            *v = Some(Placement {
                x: i as u16 * 37,
                y: 0,
                scale: 200,
            });
        }
        let prefs = Preferences::default();
        let mut local = prefs;
        local.0[Startup as usize] = 1;
        let data = encode("SUNSET", prefs, layout);
        let (title, restored, placements) = decode(&data, local).unwrap();
        assert_eq!(placements, layout);
        assert_eq!(title, "SUNSET");
        assert_eq!(restored, local);
        assert!(decode(&data.replace("SUNSET", "../file"), local).is_none());
        assert!(decode(&data.replace(" 200\n", " 201\n"), local).is_none());
        assert!(decode(&format!("{data}0 1 2 100\n"), local).is_none());
    }
}
