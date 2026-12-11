//! Optional October sound replacements and the existing two-toggle save format.
use std::{fs, io, path::PathBuf, sync::{Mutex, OnceLock, atomic::{AtomicBool, Ordering}}};

static MENU_ENABLED: AtomicBool = AtomicBool::new(false);

pub const PACK: &str = "Beta Audio.big";

fn path() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT").map_or_else(|| PathBuf::from("saves"), PathBuf::from)
        .join("skate2-beta-audio.txt")
}

pub fn archive_path() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("custom").join(PACK))
}

pub fn installed() -> bool {
    archive_path().is_some_and(|path| path.is_file())
}

fn preferences() -> &'static Mutex<[bool; 2]> {
    static VALUES: OnceLock<Mutex<[bool; 2]>> = OnceLock::new();
    VALUES.get_or_init(|| {
        let text = fs::read_to_string(path()).unwrap_or_default();
        let mut fields = text.split_ascii_whitespace().map(|s| s.parse::<u8>().unwrap_or(0) != 0);
        let choices = [fields.next().unwrap_or(false), fields.next().unwrap_or(false)];
        MENU_ENABLED.store(choices[0], Ordering::Relaxed);
        Mutex::new(choices)
    })
}

pub fn menu_enabled() -> bool {
    MENU_ENABLED.load(Ordering::Relaxed)
}

pub fn choices() -> [bool; 2] {
    *preferences().lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(crate) fn toggle(world: bool) -> io::Result<[bool; 2]> {
    let mut saved = preferences().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut next = *saved;
    next[usize::from(world)] ^= true;
    let path = path();
    let temporary = path.with_extension("tmp");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&temporary, format!("{} {}\n", u8::from(next[0]), u8::from(next[1])))?;
    fs::rename(temporary, path)?;
    *saved = next;
    MENU_ENABLED.store(next[0], Ordering::Relaxed);
    Ok(next)
}
