//! PC port addition: Physics Settings and Weather Settings as the game follows them at once.
//! Options publishes the rows here; the simulation, renderer and mixer read one atomic word, so
//! a mode that is off costs nothing beyond that read.
pub use skate2_formats::skater_profile::{Difficulty, PcGameplayModes, PhysicsMode, RAIN_VOLUME_STEPS, Weather};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// The modes packed a byte each: physics, difficulty, weather, then rain volume with the
/// snow cover and puddle physics flags in its two high bits.
static MODES: AtomicU32 = AtomicU32::new(pack(PcGameplayModes {
    physics: PhysicsMode::Skate2,
    difficulty: Difficulty::Normal,
    weather: Weather::Vanilla,
    rain_volume: RAIN_VOLUME_STEPS,
    puddle_physics: false,
    instant_snow_cover: false,
    online_speed: false,
    shuv_bounce: false,
}));
/// Online Speed, beside the packed word (whose bits are all in use).
static ONLINE_SPEED: AtomicBool = AtomicBool::new(false);
/// Pre-patch Shuvit Bounce, beside the packed word. Off (TU3's selection) until Options
/// publishes the profile's rows, and in tests, which never publish.
static SHUV_BOUNCE: AtomicBool = AtomicBool::new(false);

pub(super) const fn physics_choices(linked: bool) -> &'static [PhysicsMode] {
    use PhysicsMode::{Skate2, Skate2Plus, Skate3};
    match (crate::plus::AVAILABLE, linked) {
        (false, false) => &[Skate2],
        (false, true) => &[Skate2, Skate3],
        (true, false) => &[Skate2, Skate2Plus],
        (true, true) => &[Skate2, Skate2Plus, Skate3],
    }
}

/// Keep the stored preference intact when its simulation is unavailable.
pub(super) const fn effective_physics(mode: PhysicsMode, linked: bool) -> PhysicsMode {
    match mode {
        PhysicsMode::Skate2Plus if !crate::plus::AVAILABLE => PhysicsMode::Skate2,
        PhysicsMode::Skate3 if !linked => PhysicsMode::Skate2,
        _ => mode,
    }
}

const fn pack(modes: PcGameplayModes) -> u32 {
    effective_physics(modes.physics, true) as u32 | (modes.difficulty as u32) << 8 | (modes.weather as u32) << 16 | (modes.rain_volume as u32) << 24
        | (modes.instant_snow_cover as u32) << 30 | (modes.puddle_physics as u32) << 31
}

/// The rows' values, which the game follows from the next frame.
pub fn publish(mut modes: PcGameplayModes) {
    // Weather variants are parked. Ignore legacy saved selections without
    // rewriting the profile. Explicit diagnostic runs can still exercise them.
    if diagnostic_weather().is_none() {modes.weather=Weather::Vanilla;}
    if let Some((weather, 0)) = diagnostic_weather() {
        modes.weather = weather;
    }
    if let Some((physics, difficulty)) = diagnostic_physics() {
        modes.physics = physics;
        modes.difficulty = difficulty.unwrap_or(modes.difficulty);
    }
    if let Some(shuv_bounce) = diagnostic_shuv_bounce() {
        modes.shuv_bounce = shuv_bounce;
    }
    if cfg!(not(test)) {
        MODES.store(pack(modes), Ordering::Relaxed);
        ONLINE_SPEED.store(modes.online_speed, Ordering::Relaxed);
        SHUV_BOUNCE.store(modes.shuv_bounce, Ordering::Relaxed);
    }
}

/// `SKATE2_DIAGNOSTIC_WEATHER=<weather>[@<tick>]` (a Weather Settings label, spaces optional):
/// that weather from boot, or picked live once that many simulation ticks have completed.
fn diagnostic_weather() -> Option<(Weather, u32)> {
    static PICK: std::sync::OnceLock<Option<(Weather, u32)>> = std::sync::OnceLock::new();
    *PICK.get_or_init(|| {
        use crate::ui::options::Labelled;
        let text = std::env::var("SKATE2_DIAGNOSTIC_WEATHER").ok()?;
        let (name, tick) = text.split_once('@').map_or((text.as_str(), Some(0)), |(name, tick)| (name, tick.parse().ok()));
        let compact = |label: &str| label.replace(' ', "").to_ascii_lowercase();
        let weather = Weather::ALL.into_iter().find(|weather| compact(weather.label()) == compact(name))?;
        Some((weather, tick?))
    })
}

/// `SKATE2_DIAGNOSTIC_PHYSICS=<physics>[:<difficulty>]` (Physics Settings labels, spaces
/// optional): those picks from boot.
fn diagnostic_physics() -> Option<(PhysicsMode, Option<Difficulty>)> {
    static PICK: std::sync::OnceLock<Option<(PhysicsMode, Option<Difficulty>)>> = std::sync::OnceLock::new();
    *PICK.get_or_init(|| {
        use crate::ui::options::Labelled;
        let text = std::env::var("SKATE2_DIAGNOSTIC_PHYSICS").ok()?;
        let compact = |label: &str| label.replace(' ', "").to_ascii_lowercase();
        let (physics, difficulty) = text.split_once(':').map_or((text.as_str(), None), |(p, d)| (p, Some(d)));
        let physics = physics_choices(true).iter().copied().find(|mode| compact(mode.label()) == compact(physics))?;
        let difficulty = difficulty.and_then(|name| {
            [Difficulty::Easy, Difficulty::Normal, Difficulty::Hardcore, Difficulty::Motorized]
                .into_iter()
                .find(|difficulty| compact(difficulty.label()) == compact(name))
        });
        Some((physics, difficulty))
    })
}

/// `SKATE2_DIAGNOSTIC_SHUV_BOUNCE=on|off`: Pre-patch Shuvit Bounce from boot, whatever the
/// profile holds.
fn diagnostic_shuv_bounce() -> Option<bool> {
    static PICK: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
    *PICK.get_or_init(|| match std::env::var("SKATE2_DIAGNOSTIC_SHUV_BOUNCE").ok()?.trim().to_ascii_lowercase().as_str() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    })
}

/// With each completed simulation tick: a live diagnostic weather pick reaching its tick.
pub fn diagnostic_tick(tick: u32) {
    if let Some((weather, at)) = diagnostic_weather()
        && at > 0
        && tick == at
    {
        publish(PcGameplayModes { weather, ..current() });
    }
}

/// The rows as last published.
#[must_use]
pub fn current() -> PcGameplayModes {
    let word = MODES.load(Ordering::Relaxed);
    let byte = |shift: u32| (word >> shift) as u8;
    PcGameplayModes {
        physics: match byte(0) { 1 => PhysicsMode::Skate3, 3 => PhysicsMode::Skate2Plus, _ => PhysicsMode::Skate2 },
        difficulty: match byte(8) {
            0 => Difficulty::Easy,
            2 => Difficulty::Hardcore,
            3 => Difficulty::Motorized,
            _ => Difficulty::Normal,
        },
        weather: Weather::from_byte(byte(16)).unwrap_or_default(),
        rain_volume: (byte(24) & 0x3F).min(RAIN_VOLUME_STEPS),
        puddle_physics: word >> 31 != 0,
        instant_snow_cover: word & (1 << 30) != 0,
        online_speed: ONLINE_SPEED.load(Ordering::Relaxed),
        shuv_bounce: SHUV_BOUNCE.load(Ordering::Relaxed),
    }
}

/// The physics the local skater plays with: Skate 3's only while Skate 3 data is linked.
#[must_use]
pub fn physics() -> PhysicsMode {
    let mode = current().physics;
    effective_physics(mode, mode != PhysicsMode::Skate3 || crate::skate3::is_linked())
}

/// Skate 3's difficulty, which applies with Skate 3's physics.
#[must_use]
pub fn difficulty() -> Difficulty {
    current().difficulty
}

/// The sky over the city.
#[must_use]
pub fn weather() -> Weather {
    let mode=current().weather;
    let front=match mode {
        Weather::Dynamic => weather_front().into(),
        Weather::PassingStorm => [storm_progress();2],
        _ => [0.;2],
    };
    resolved_weather(mode,front)
}

/// Resolve a sampled front without changing the local gameplay settings.
pub fn resolved_weather(mode:Weather,front:[f32;2])->Weather {
    // A dry seasonal preset only changes the world foliage shader.
    if matches!(mode, Weather::Spring | Weather::Autumn) {return Weather::Vanilla}
    if mode==Weather::Dynamic {
        let [cloud, rain] = front;
        return match rain {
            r if r >= 0.76 => Weather::Storm,
            r if r >= 0.39 => Weather::Rain,
            r if r > 0.015 => Weather::Drizzle,
            _ if cloud >= 0.42 => Weather::AfterRain,
            _ => Weather::Vanilla,
        };
    }
    if mode==Weather::PassingStorm {
        match front[0]{
            v if v<0.10 => Weather::AfterRain,
            v if v<0.40 => Weather::Drizzle,
            v if v<0.78 => Weather::Rain,
            _=>Weather::Storm,
        }
    }else{mode}
}

/// Continuous cover and precipitation. The two periods drift so consecutive
/// fronts peak at different strengths. Clear intervals keep dry physics.
pub fn weather_front() -> (f32, f32) {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let secs = START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64();
    front_at(secs)
}
fn front_at(secs: f64) -> (f32,f32) {
    let phase = secs * std::f64::consts::TAU;
    let cover = (0.52 - 0.41 * (phase/537. + 1.04).cos() + 0.12 * (phase/1793.).sin()) as f32;
    let wet = ((cover - 0.51) / 0.47).clamp(0.,1.);
    (cover.clamp(0.06,1.),wet*wet*(3.-2.*wet))
}

/// One five-minute front. Simulation, audio and GPU read the same phase.
pub fn storm_progress()->f32 {
    static CLOCK:std::sync::OnceLock<std::time::Instant>=std::sync::OnceLock::new();
    let t=CLOCK.get_or_init(std::time::Instant::now).elapsed().as_secs_f64();
    (0.5-0.5*(std::f64::consts::TAU*t/300.).cos()) as f32
}

/// The Skate 3 physics player's settings: all of Skate 3 at the picked difficulty, or none of it
/// (Skate 2) when Skate 2 physics is picked or no Skate 3 data is linked.
#[must_use]
pub fn skate3_settings() -> crate::ui::gameplay::GameplaySettings {
    use crate::ui::gameplay::{Difficulty as Tuning, GameplaySettings};
    if physics() != PhysicsMode::Skate3 {
        return GameplaySettings::default();
    }
    let difficulty = match difficulty() {
        Difficulty::Easy => Tuning::Easy,
        Difficulty::Normal => Tuning::Normal,
        Difficulty::Hardcore => Tuning::Hardcore,
        Difficulty::Motorized => Tuning::Motorized,
    };
    GameplaySettings { skate3: true, difficulty, airtime_slow_motion: false }
}

/// Puddle Physics is on.
#[must_use]
pub fn puddle_physics() -> bool {
    current().puddle_physics
}

/// Online Speed is picked: offline and online games run at the original online lockstep's usual
/// pace, without slow motion, as `OnlineNetwork::UpdateInputRate` 0x8278e4b8 kept a connected
/// game between 61 and 62 Hz. Each player's own setting paces their game; the other players'
/// skaters play out at their senders' pace, and a round at its pacing players'.
#[must_use]
pub fn online_speed() -> bool {
    ONLINE_SPEED.load(Ordering::Relaxed)
}

/// Pre-patch Shuvit Bounce is picked: the Skate 3 player's KnownAir selects as Skate 3 1.0 did
/// (`0x82D5FF10`), without the two dismount bails TU3 added, so getting off the board just
/// before landing (a 360 shove-it into a grab, Y late) bounces the skater up instead of bailing.
#[must_use]
pub fn shuv_bounce() -> bool {
    SHUV_BOUNCE.load(Ordering::Relaxed)
}

/// The rain's loudness as a fraction of the sound effects' volume.
#[must_use]
pub fn rain_volume() -> f32 {
    f32::from(current().rain_volume) / f32::from(RAIN_VOLUME_STEPS)
}

impl crate::ui::options::Labelled for PhysicsMode {
    fn label(self) -> &'static str {
        match self {
            Self::Skate2 => "Skate 2",
            Self::Skate2Plus => "Skate 2 Plus",
            Self::Skate3 => "Skate 3",
        }
    }
}
impl crate::ui::options::Labelled for Difficulty {
    fn label(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Normal => "Normal",
            Self::Hardcore => "Hardcore",
            Self::Motorized => "Motorized",
        }
    }
}
impl crate::ui::options::Labelled for Weather {
    fn label(self) -> &'static str {
        match self {
            Self::Vanilla => "Vanilla",
            Self::Drizzle => "Drizzle",
            Self::Rain => "Rain",
            Self::Storm => "Storm",
            Self::AfterRain => "After Rain",
            Self::Snow => "Snow",
            Self::Fog => "Coastal Fog",
            Self::PassingStorm => "Passing Storm",
            Self::Dynamic => "Dynamic",
            Self::Spring => "Spring",
            Self::Autumn => "Autumn",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paused_plus_uses_stock_physics_and_has_no_extra_tricks() {
        let modes = PcGameplayModes { physics: PhysicsMode::Skate2Plus, ..PcGameplayModes::default() };
        assert_eq!(pack(modes), pack(PcGameplayModes::default()));
        assert_eq!(physics_choices(false), &[PhysicsMode::Skate2]);
        assert_eq!(physics_choices(true), &[PhysicsMode::Skate2, PhysicsMode::Skate3]);
        assert!(crate::plus::Trick::REGISTERED.is_empty());
        assert!(crate::plus::Trick::from_id(crate::plus::FIRST as i32).is_none());
    }

    #[test]
    fn modes_pack_and_unpack() {
        let modes = PcGameplayModes { physics: PhysicsMode::Skate3, difficulty: Difficulty::Motorized, weather: Weather::Storm, rain_volume: 4, puddle_physics: true, instant_snow_cover: true, online_speed: true, shuv_bounce: true };
        let word = pack(modes);
        assert_eq!(word & 0xff, 1);
        assert_eq!(word >> 8 & 0xff, 3);
        assert_eq!(word >> 16 & 0xff, 3);
        assert_eq!(word >> 24 & 0x3f, 4);
        assert_eq!(word >> 30 & 1, 1);
        assert_eq!(word >> 31, 1);
    }
}
