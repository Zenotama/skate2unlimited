//! Optional presentation features. Saved switches leave the individual presets alone.
use std::{
    io,
    sync::{
        OnceLock,
        atomic::{AtomicU8, Ordering},
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Component {
    Themes,
    Travel,
    Sidekick,
    Music,
}
impl Component {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Themes => "UI Themes",
            Self::Travel => "Travel Camera",
            Self::Sidekick => "Sidekick Prop",
            Self::Music => "Disc Music (Restart)",
        }
    }
    pub fn enabled(self) -> bool {
        current().enabled(self)
    }
}
const FILE: &str = "unlimited-components.txt";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Disabled(u8);
impl Disabled {
    pub fn enabled(self, c: Component) -> bool {
        self.0 & (1 << c as u8) == 0
    }
}
fn state() -> &'static AtomicU8 {
    static VALUE: OnceLock<AtomicU8> = OnceLock::new();
    VALUE.get_or_init(|| {
        let text = std::fs::read_to_string(crate::unlimited_animations::settings_root().join(FILE))
            .unwrap_or_default();
        AtomicU8::new(text.trim().parse().unwrap_or(0))
    })
}
pub fn current() -> Disabled {
    Disabled(state().load(Ordering::Relaxed))
}
pub fn toggle(c: Component) -> io::Result<Disabled> {
    let bits = current().0 ^ (1 << c as u8);
    crate::unlimited_animations::write_settings(FILE, &bits.to_string())?;
    state().store(bits, Ordering::Relaxed);
    Ok(Disabled(bits))
}
