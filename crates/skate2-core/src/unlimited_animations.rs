//! October animation-bank substitutions from Animations.asi.
use std::{
    fs, io,
    path::PathBuf,
    sync::{OnceLock, atomic::{AtomicU8, Ordering::Relaxed}},
};

use skate2_formats::{andale::{AndaleDatabase, PackedFastString}, mount::MountedBig};

mod banks;
pub(crate) mod face_preview;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const BANKS: [&str; 5] = [
    "data/anim/OffBoard.abin",
    "data/anim/cac_edit_male.abin",
    "data/anim/cac_edit_female.abin",
    "data/anim/faces/CAC_male.abin",
    "data/anim/faces/CAC_female.abin",
];
const IDLE: u8 = 1;
const FACE: u8 = 2;
const OFFBOARD: u8 = 4;
const BANK_SETTINGS: &str = "skate2-animation-banks.txt";
const OFFBOARD_SETTINGS: &str = "skate2-beta-offboard.txt";
const PUSH_SETTINGS: &str = "skate2-animation-styles.txt";
const STYLES: [(&str, &[u8]); 10] = [
    ("#Standard", b"Default"),
    ("#Loose", b"Loose"),
    ("#Aggressive", b"Aggressive"),
    ("#Mark Gonzales", b"MarkGonzales"),
    ("#Jason Dill", b"JasonDill"),
    ("#Jerry Hsu", b"JerryHsu"),
    ("#Mike Carroll", b"MikeCarroll"),
    ("#PJ Ladd", b"PJLadd"),
    ("#Rob Dyrdek", b"RobDyrdek"),
    ("#Danny Way", b"DannyWay"),
];
static PACK: OnceLock<Option<MountedBig>> = OnceLock::new();
static MERGED: [OnceLock<Option<Vec<u8>>>; BANKS.len()] = [const { OnceLock::new() }; BANKS.len()];
static ALIASES: OnceLock<banks::OffboardAliases> = OnceLock::new();
static PED_TAUNT: OnceLock<Option<Vec<u8>>> = OnceLock::new();

fn settings_root() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT").map_or_else(|| PathBuf::from("saves"), PathBuf::from)
}

fn write_settings(name: &str, value: &str) -> io::Result<()> {
    let root = settings_root();
    fs::create_dir_all(&root)?;
    let path = root.join(name);
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, value)?;
    fs::rename(temporary, path)
}

fn custom() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("custom"))
}

pub(crate) fn pack() -> Option<&'static MountedBig> {
    PACK.get_or_init(|| {
        let path = custom()?.join("Animations.big");
        if !path.is_file() {
            return None;
        }
        MountedBig::open(path, false).inspect_err(|error| eprintln!("Animations: {error}")).ok()
    }).as_ref()
}

pub(crate) fn installed() -> bool {
    pack().is_some()
}

fn settings() -> &'static AtomicU8 {
    static CHOICES: OnceLock<AtomicU8> = OnceLock::new();
    CHOICES.get_or_init(|| {
        let root = settings_root();
        let text = fs::read_to_string(root.join(BANK_SETTINGS)).unwrap_or_default();
        let mut bits = text.split_ascii_whitespace().filter_map(|s| s.parse::<u8>().ok());
        let idle = bits.next().unwrap_or(1) != 0;
        let face = bits.next().unwrap_or(1) != 0;
        let offboard = fs::read_to_string(root.join(OFFBOARD_SETTINGS)).map_or(true, |s| s.trim() != "0");
        AtomicU8::new(u8::from(idle) | (u8::from(face) << 1) | (u8::from(offboard) << 2))
    })
}

pub(crate) fn enabled(face: bool) -> bool {
    installed() && settings().load(Relaxed) & if face { FACE } else { IDLE } != 0
}

pub(crate) fn toggle(face: bool) -> io::Result<()> {
    let next = settings().load(Relaxed) ^ if face { FACE } else { IDLE };
    write_settings(BANK_SETTINGS, &format!("{} {}\n", next & IDLE, u8::from(next & FACE != 0)))?;
    settings().store(next, Relaxed);
    Ok(())
}

pub(crate) fn offboard_enabled() -> bool {
    installed() && settings().load(Relaxed) & OFFBOARD != 0
}

pub(crate) fn toggle_offboard() -> io::Result<()> {
    let next = settings().load(Relaxed) ^ OFFBOARD;
    write_settings(OFFBOARD_SETTINGS, if next & OFFBOARD == 0 { "0\n" } else { "1\n" })?;
    settings().store(next, Relaxed);
    Ok(())
}

pub(crate) fn push_styles() -> [u8; 2] {
    let text = fs::read_to_string(settings_root().join(PUSH_SETTINGS)).unwrap_or_default();
    let mut fields = text.split_ascii_whitespace().map(|s| s.parse::<u8>().ok().filter(|s| usize::from(*s) < STYLES.len()).unwrap_or(0));
    [fields.next().unwrap_or(0), fields.next().unwrap_or(0)]
}

pub(crate) fn save_styles([male, female]: [u8; 2]) -> io::Result<()> {
    write_settings(PUSH_SETTINGS, &format!("{male} {female}\n"))
}

fn style(stored: u32, selected: u8) -> usize {
    let chosen = if stored == 1 && selected > 2 { selected } else { stored.min(2) as u8 };
    usize::from(chosen)
}

pub(crate) fn runtime_style(stored: u32, male: bool) -> u32 {
    style(stored, push_styles()[usize::from(!male)]) as u32
}

pub(crate) fn pro_style_name(style: u32) -> Option<&'static [u8]> {
    (3..10).contains(&style).then(|| STYLES[style as usize].1)
}

pub(crate) fn displayed_push_style(stored: u32, selected: u8) -> usize {
    match style(stored, selected) {
        0 | 2 => 9,
        1 => 6,
        value => value,
    }
}

pub(crate) fn push_style_label(stored: u32, selected: u8) -> &'static str {
    STYLES[displayed_push_style(stored, selected)].0
}

pub(crate) fn step_push_style(stored: u32, selected: u8, forward: bool) -> u8 {
    let index = displayed_push_style(stored, selected) - 3;
    3 + ((index + if forward { 1 } else { 6 }) % 7) as u8
}

pub(crate) fn fixed_face_frame(maximum: usize, id: u32) -> u32 {
    if maximum == 89 && id < 59 && enabled(true) { id + 30 } else { id }
}

pub(crate) fn stream_face_limit(maximum: usize) -> usize {
    if maximum == 89 {
        if enabled(true) { 59 } else { 30 }
    } else {
        maximum
    }
}

pub(crate) fn offboard_alias(name: &PackedFastString<6>) -> Option<PackedFastString<6>> {
    if !offboard_enabled() {
        return None;
    }
    Some(PackedFastString { words: *ALIASES.get()?.get(&name.words)? })
}

fn merge(pack: &MountedBig, path: &str, stock: &[u8], bank: usize) -> Result<Vec<u8>> {
    let retail = AndaleDatabase::parse(stock)?;
    let data = pack.read_path(if bank >= 3 { "data/anim/faces/player.abin" } else { path })?;
    let prototype = AndaleDatabase::parse(&data)?;
    let bytes = match bank {
        0 => {
            let (bytes, aliases) = banks::live_offboard(stock, &retail, &data, &prototype)?;
            let _ = ALIASES.set(aliases);
            bytes
        }
        1 | 2 => banks::editor(stock, &retail, &data, &prototype)?,
        _ => banks::live_face(stock, &retail, &prototype, prototype.clips.first().ok_or("missing face clip")?)?,
    };
    AndaleDatabase::parse(&bytes)?;
    Ok(bytes)
}

/// Replace only the targeted Andale assets. The retargeted beta offboard trees
/// share a single loaded bank with their retail names, so the switch stays live.
pub(crate) fn bank(path: &str, stock: Vec<u8>) -> Vec<u8> {
    let canonical = path.replace('\\', "/");
    if canonical.eq_ignore_ascii_case("data/anim/PedestrianSkeletonPres.abin") {
        return PED_TAUNT.get_or_init(|| {
            let archive = MountedBig::open(custom()?.join("Beta Pedestrians.big"), false).ok()?;
            let record = archive.read_path("data/beta_pedestrians/taunt.clip").ok()?;
            banks::restore_pedestrian_taunt(&stock, &record)
                .inspect_err(|error| eprintln!("Beta Pedestrians: {error}")).ok()
        }).clone().unwrap_or(stock);
    }
    let Some(index) = BANKS.iter().position(|name| canonical.eq_ignore_ascii_case(name)) else { return stock };
    if matches!(index, 1 | 2) && !enabled(false) {
        return stock;
    }
    let Some(pack) = pack() else { return stock };
    MERGED[index].get_or_init(|| {
        merge(pack, BANKS[index], &stock, index).inspect_err(|error| eprintln!("Animations: {path}: {error}")).ok()
    }).clone().unwrap_or(stock)
}
