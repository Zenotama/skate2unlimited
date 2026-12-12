//! October contest callouts carried over from the companion mod.
use crate::challenge::system::{Field, Message};
use serde_json::Value;
use skate2_formats::{attrib::string_hash64, mount::MountedBig};
use std::{collections::BTreeMap, path::Path, sync::{Arc, OnceLock}};

const ARCHIVE: &str = "Beta Trick Callouts.big";
const LOCAL: usize = 0;
const TICKS_PER_SECOND: u32 = 60;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Grab, Grind, Flip, Air }

impl Kind {
    fn fits(self, round: i32) -> bool {
        match round {
            0 | 14 => true,
            1 | 10 => self == Self::Grab,
            2 | 7 | 16 => self == Self::Grind,
            3 => self == Self::Flip,
            15 => self != Self::Grind,
            _ => false,
        }
    }
}

struct Trick {
    label: String,
    kind: Kind,
    keys: Vec<u64>,
    voice: Vec<String>,
}

impl Trick {
    fn voice(&self, host: i32) -> Option<&str> {
        let index = usize::from(host == 36 && self.voice.len() == 2);
        self.voice.get(index).map(String::as_str)
    }
}

struct Settings {
    chance: u32,
    frequency: usize,
    first_second: u32,
    last_second: u32,
    score: u32,
    randomize: bool,
    while_behind: bool,
    announcer: i32,
    callouts: Vec<String>,
}

struct Pack {
    archive: MountedBig,
    rounds: BTreeMap<String, BTreeMap<usize, Settings>>,
    tricks: BTreeMap<String, Trick>,
    voices: BTreeMap<String, Arc<[f32]>>,
    results: BTreeMap<String, String>,
}

impl Pack {
    fn open(path: &Path) -> Result<Self> {
        let archive = MountedBig::open(path, false)?;
        let manifest: BTreeMap<String, BTreeMap<usize, Value>> = serde_json::from_slice(&archive.read_path("rounds.json")?)?;
        let mut rounds = BTreeMap::new();
        for (contest, entries) in manifest {
            let mut values = BTreeMap::new();
            for (number, round) in entries {
                let field = |name: &str| round[name].as_u64().and_then(|value| u32::try_from(value).ok()).ok_or("invalid round number field");
                values.insert(number, Settings {
                    chance: field("chance")?, frequency: field("frequency")? as usize,
                    first_second: field("first_second")?, last_second: field("last_second")?, score: field("score")?,
                    randomize: round["randomize"].as_bool().ok_or("missing callout ordering")?,
                    while_behind: round["while_behind"].as_bool().ok_or("missing callout standing rule")?,
                    announcer: i32::try_from(field("announcer")?)?,
                    callouts: serde_json::from_value(round["callouts"].clone())?,
                });
            }
            rounds.insert(contest, values);
        }
        let manifest: BTreeMap<String, Value> = serde_json::from_slice(&archive.read_path("tricks.json")?)?;
        let mut tricks = BTreeMap::new();
        for (key, trick) in manifest {
            let kind = match trick["kind"].as_str() {
                Some("grab") => Kind::Grab,
                Some("grind") => Kind::Grind,
                Some("flip") => Kind::Flip,
                Some("air") => Kind::Air,
                _ => return Err("unknown callout trick kind".into()),
            };
            let names: Vec<String> = serde_json::from_value(trick["names"].clone())?;
            let mut keys: Vec<u64> = serde_json::from_value(trick["keys"].clone())?;
            keys.extend(names.iter().map(|name| string_hash64(name)));
            let voice: Vec<String> = serde_json::from_value(trick["voice"].clone())?;
            if keys.is_empty() || voice.is_empty() {
                return Err("callout lacks scoring keys or voice".into());
            }
            let label = trick["label"].as_str().ok_or("missing callout label")?.to_owned();
            tricks.insert(key, Trick { label, kind, keys, voice });
        }
        let results: BTreeMap<String, String> = serde_json::from_slice(&archive.read_path("results.json")?)?;
        let mut voices = BTreeMap::new();
        for voice in tricks.values().flat_map(|trick| &trick.voice).chain(results.values()) {
            if !voices.contains_key(voice) {
                let bytes = archive.read_path(&format!("voice/{voice}.pcm"))?;
                if bytes.is_empty() || bytes.len() % 4 != 0 || bytes.len() > 48000 * 4 * 16 {
                    return Err("invalid callout audio".into());
                }
                let pcm = bytes.chunks_exact(2)
                    .map(|sample| f32::from(i16::from_le_bytes([sample[0], sample[1]])) * (0.5 / 32_768.0))
                    .collect();
                voices.insert(voice.clone(), pcm);
            }
        }
        for round in rounds.values().flat_map(BTreeMap::values) {
            if !(1..=100).contains(&round.chance)
                || !(1..=6).contains(&round.frequency)
                || round.first_second > round.last_second || round.last_second > 600
                || round.callouts.iter().any(|name| !tricks.contains_key(name))
            {
                return Err("invalid callout round".into());
            }
        }
        Ok(Self { archive, rounds, tricks, voices, results })
    }
}

static PACK: OnceLock<Pack> = OnceLock::new();

pub fn load(custom: &Path) {
    let path = custom.join(ARCHIVE);
    if path.is_file() && PACK.get().is_none() {
        match Pack::open(&path) {
            Ok(pack) => { let _ = PACK.set(pack); }
            Err(error) => eprintln!("Beta Trick Callouts: {error}"),
        }
    }
}

pub fn archive() -> Option<&'static MountedBig> {
    PACK.get().map(|pack| &pack.archive)
}

fn trace() -> bool {
    static TRACE: OnceLock<bool> = OnceLock::new();
    *TRACE.get_or_init(|| std::env::var_os("SKATE2_TRACE_BETA_CALLOUTS").is_some())
}

fn voice(name: &str) -> Option<Arc<[f32]>> {
    PACK.get()?.voices.get(name).map(Arc::clone)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub label: &'static str,
    pub won: Option<bool>,
}

struct ActiveRound {
    started: u32,
    settings: &'static Settings,
    upcoming: Vec<u32>,
    available: Vec<&'static Trick>,
    scheduled: usize,
    offered: usize,
    active: Option<ActiveTrick>,
    seen_trick: [bool; 8],
}

struct ActiveTrick {
    trick: &'static Trick,
    result: Option<(bool, u32)>,
}

#[derive(Default)]
pub struct Career {
    activity: u64,
    round: usize,
    variant: i32,
    leading: bool,
    live: Option<ActiveRound>,
    seed: u64,
    voice: Option<Arc<[f32]>>,
}

impl Career {
    fn start(&mut self, tick: u32, pack: &'static Pack) {
        let Some((name, settings)) = pack.rounds.iter()
            .find(|(name, _)| string_hash64(name) == self.activity)
            .and_then(|(name, rounds)| rounds.get(&self.round).map(|settings| (name, settings)))
        else { return };
        let available: Vec<_> = settings.callouts.iter()
            .filter_map(|name| pack.tricks.get(name))
            .filter(|trick| trick.kind.fits(self.variant))
            .collect();
        if available.is_empty() { return; }
        self.seed ^= self.activity ^ u64::from(tick) ^ (self.round as u64).rotate_left(32);
        let window = (settings.last_second - settings.first_second) as usize + 1;
        let mut upcoming = (0..settings.frequency).map(|_| {
            (settings.first_second + choose(&mut self.seed, window) as u32) * TICKS_PER_SECOND
        }).collect::<Vec<_>>();
        upcoming.sort_unstable();
        if trace() {
            eprintln!("Beta Trick Callouts: {name} round {}, variant {}, {} eligible, timers {upcoming:?}",
                      self.round, self.variant, available.len());
        }
        self.live = Some(ActiveRound {
            started: tick, settings, upcoming, available, scheduled: 0, offered: 0,
            active: None, seen_trick: [false; 8],
        });
    }

    fn advance(&mut self, tick: u32) {
        let Some(round) = self.live.as_mut() else { return };
        if round.active.as_ref().and_then(|active| active.result)
            .is_some_and(|(_, won)| tick.wrapping_sub(won) >= 3 * TICKS_PER_SECOND)
        {
            round.active = None;
        }
        let elapsed = tick.wrapping_sub(round.started);
        while round.upcoming.get(round.scheduled).is_some_and(|&at| elapsed >= at) {
            round.scheduled += 1;
            self.voice = round.offer(self.leading, &mut self.seed, "timer").or(self.voice.take());
        }
    }
}

fn choose(seed: &mut u64, len: usize) -> usize {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*seed >> 32) as usize) % len
}

impl ActiveRound {
    fn offer(&mut self, leading: bool, seed: &mut u64, trigger: &str) -> Option<Arc<[f32]>> {
        if leading == self.settings.while_behind || self.offered >= self.settings.frequency
            || self.active.is_some() || self.available.is_empty()
            || choose(seed, 100) >= self.settings.chance as usize
        { return None; }
        let index = if self.settings.randomize { choose(seed, self.available.len()) } else { 0 };
        let trick = self.available.remove(index);
        self.active = Some(ActiveTrick { trick, result: None });
        self.seen_trick.fill(false);
        self.offered += 1;
        if trace() { eprintln!("Beta Trick Callouts: {trigger} triggered {}", trick.label); }
        trick.voice(self.settings.announcer).and_then(voice)
    }
}

impl Career {
    pub fn view(&self) -> Option<View> {
        let active = self.live.as_ref()?.active.as_ref()?;
        Some(View { label: &active.trick.label, won: active.result.map(|(won, _)| won) })
    }

    pub fn take_voice(&mut self) -> Option<Arc<[f32]>> {
        self.voice.take()
    }

    pub fn rank(&mut self, player: i32, rank: i32) {
        if player == LOCAL as i32 && rank >= 0 && self.round != 0 {
            self.leading = rank <= 1;
        }
    }

    pub fn variant(&mut self, variant: i32) {
        if variant >= 0 && self.round != 0 {
            self.variant = variant;
        }
    }

    pub fn update(&mut self, tick: u32, playing: bool) {
        if playing {
            self.advance(tick);
        } else if self.activity != 0 {
            *self = Self::default();
        }
    }

    pub fn handle(&mut self, activity: u64, handler: u64, tick: u32, after: bool) {
        let Some(pack) = PACK.get() else { return };
        match (handler, after) {
            (0x243a_1b34_758a_91fb | 0x62bb_a5c4_67f3_0179, false) => {
                if pack.rounds.keys().any(|name| string_hash64(name) == activity) {
                    *self = Self { activity, leading: true, variant: -1, ..Self::default() };
                }
            }
            (0x6fdb_2bfe_54ba_96fd, false) if self.activity == activity => {
                self.round += 1;
                self.variant = -1;
                self.leading = true;
                self.live = None;
            }
            (0xcfdf_cf78_d946_048c, true) if self.activity == activity => self.start(tick, pack),
            (0x0e7c_28bc_5557_866c, false) if self.activity == activity => self.live = None,
            _ => {}
        }
    }

    pub fn receive(&mut self, message: &Message, tick: u32) {
        if self.activity == 0 {
            return;
        }
        use crate::challenge::keys::hash32;
        if message.kind == hash32("cMsgAbandonChallenge") {
            *self = Self::default();
            return;
        }
        let Some(round) = self.live.as_mut() else { return };
        let get = |name| message.fields.as_ref()?.iter().find(|(key, _)| *key == name).map(|(_, value)| value);
        let Some(&Field::Number(player)) = get("PlayerID") else { return };
        if !(0.0..8.0).contains(&player) {
            return;
        }
        let player = player as usize;
        if message.kind == hash32("cMsgTrickComplete") {
            if let Some(Field::Key(key)) = get("TrickAttribKey")
                && round.active.as_ref().is_some_and(|active| active.result.is_none() && active.trick.keys.contains(key))
            {
                round.seen_trick[player] = true;
                if trace() { eprintln!("Beta Trick Callouts: matched trick {key:#018x} (player {player}, tick {tick})"); }
            }
        } else if message.kind == hash32("cMsgSequenceComplete") {
            let matched = std::mem::take(&mut round.seen_trick[player]);
            let clean = !matches!(get("Wipedout"), Some(Field::Bool(true)))
                && !matches!(get("UsedSessionMarker"), Some(Field::Bool(true)));
            if matched && trace() {
                eprintln!("Beta Trick Callouts: matched sequence banked={clean} (player {player}, tick {tick})");
            }
            if !clean { return; }
            if matched && let Some(active) = &mut round.active && active.result.is_none() {
                let won = player == LOCAL;
                active.result = Some((won, tick));
                if trace() { eprintln!("Beta Trick Callouts: completed {} (player {player})", active.trick.label); }
                let result = format!("{}_{}", round.settings.announcer, if won { "win" } else { "ai" });
                self.voice = PACK.get().and_then(|pack| pack.results.get(&result)).and_then(|name| voice(name)).or(self.voice.take());
            } else if player == LOCAL && matches!(get("SequenceScore"),
                Some(Field::Number(score)) if (0.0..1.0e9).contains(score) && (*score as u32) >= round.settings.score)
            {
                self.voice = round.offer(self.leading, &mut self.seed, "score").or(self.voice.take());
            }
        }
    }
}
