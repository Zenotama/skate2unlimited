//! Linked Own the Lot. A type 52 record is a playlist of type 42 missions,
//! not itself a playable mission. Never infer membership from file names.
use super::*;
use crate::challenge::objectives::field;
use std::{collections::BTreeSet, io::Write};

const STAGES: u64 = 0xabe7_49c8_0e8a_dbce;
const ACCUMULATION_TYPE: u64 = 0xa74f_ec89_c254_dc43;
const TARGET: u64 = 0xe221_0cb6_d497_fefb;

pub(crate) struct Lot {
    pub title: String,
    pub stages: Vec<u64>,
}

pub(super) fn catalog(db: &AttribDb, text: &dyn Fn(&str) -> Option<String>) -> Vec<Lot> {
    let mut lots: Vec<_> = db
        .leaf_collections(CHALLENGES)
        .into_iter()
        .filter_map(|key| {
            let (g, global) = db.attribute(CHALLENGES, key, GLOBAL_DATA)?.ref_spec(0)?;
            if db.attribute(g, global, CHALLENGE_TYPE)?.i32(0)? != 52 {
                return None;
            }
            let title = text(db.attribute(g, global, TITLE)?.text(0)?)?;
            let refs = db.attribute(g, global, STAGES)?;
            let stages = (0..refs.len())
                .map(|i| {
                    let (class, child) = refs.ref_spec(i)?;
                    (class == CHALLENGES).then_some(child)
                })
                .collect::<Option<Vec<_>>>()?;
            (!stages.is_empty() && !title.is_empty() && !title.starts_with('#'))
                .then_some(Lot { title, stages })
        })
        .collect();
    lots.sort_by_key(|lot| lot.title.to_lowercase());
    lots
}

impl Skate3Data {
    // No partial lots if a DLC bank, district, or objective failed to mount.
    pub(crate) fn playable_lots(&self) -> impl Iterator<Item = (&Lot, Vec<&solo::Event>)> {
        self.lots.iter().filter_map(|lot| {
            let stages = lot
                .stages
                .iter()
                .map(|source| self.solo.iter().find(|e| e.source == *source))
                .collect::<Option<Vec<_>>>()?;
            Some((lot, stages))
        })
    }
}

// A separate append-only ledger under the active save root avoids allocating
// retail signpost IDs and survives changes in mounted pack order.
fn ledger() -> std::path::PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT")
        .map_or_else(
            || std::path::PathBuf::from("saves"),
            std::path::PathBuf::from,
        )
        .join("skate3-lots.txt")
}

pub(crate) fn completed() -> BTreeSet<u64> {
    std::fs::read_to_string(ledger())
        .unwrap_or_default()
        .lines()
        .filter_map(|s| u64::from_str_radix(s.trim(), 16).ok())
        .collect()
}

pub(crate) fn record_win(key: u64) {
    let Some(data) = linked() else { return };
    let Some(event) = data.solo_event(key) else {
        return;
    };
    let Some((lot, stages)) = data
        .playable_lots()
        .find(|(_, stages)| stages.iter().any(|e| e.key == key))
    else {
        return;
    };
    let mut wins = completed();
    if !wins.insert(key) {
        return;
    }
    let persist = || -> std::io::Result<()> {
        let path = ledger();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        writeln!(file, "{key:016x}")
    };
    if let Err(error) = persist() {
        eprintln!("Own the Lot save failed: {error}");
        return;
    }
    eprintln!(
        "Own the Lot: {} ({}/{}) owned {}",
        lot.title,
        stages.iter().filter(|e| wins.contains(&e.key)).count(),
        stages.len(),
        event.title
    );
}

// Keep the per-sequence predicate from the disc inside the total test.
// Only a landed sequence passing that predicate contributes. The live
// fraction uses percent since the host denominator is a signed short and
// some lots require 40,000 points.
pub(super) fn adapt(
    db: &AttribDb,
    local: u64,
    code: &mut String,
    v: &mut Synthesis,
    fields: &mut Vec<(u64, usize)>,
) -> Option<Option<String>> {
    let read = |field| {
        db.attribute(class::CHALLENGE_LOCAL_DATA, local, field)
            .and_then(|a| a.i32(0))
    };
    if let Some(target) = read(TARGET).filter(|&n| n > 0) {
        let (value, label) = match read(ACCUMULATION_TYPE)? {
            0 => (
                "ObjectivePoints.GetSequencePoints()",
                format!("Score {target} pts (%)"),
            ),
            2 => (
                "Grind.GetTotalGrindLengthInSequence()",
                format!("Grind {target} m (%)"),
            ),
            _ => return None,
        };
        *code = format!(
            "local function qualifies(vars)\n{code}\nend
InitVars(vars, 'total', 0)
if qualifies(vars) then vars.total = vars.total + {value} end
ObjectiveGameInfo.SetFractionValue(vars.total * 100 / {target})
return vars.total >= {target}"
        );
        fields.push((field::FRACTION_DENOMINATOR, v.word([0, 100, 0, 0])));
        return Some(Some(label));
    }
    // These four moves have no input in stock Skate 2. Substitute a playable
    // move only at those goals, leaving the original gap checks intact.
    let label = if code.contains("darkcatchs") {
        // The original tracked dark catch frame by frame. Its replacement
        // is evaluated on landing like the other scored trick goals.
        let mut triggers = [0; 20];
        triggers[1] = 1;
        fields.push((field::OBJECTIVE_TRIGGERS, v.value(&triggers, &[])));
        *code="return Tricks.DidSpecificTrickGroup(\"grabs_tweak\") and ObjectiveAir.GetAirTime() >= 3".into();
        Some("Tweak a grab with 3s air")
    } else if code.contains("'underflips'") {
        *code = code.replace("'underflips'", "'late_flips'");
        Some("Late flip across any gap")
    } else if code.contains("\"darkslides\"") {
        *code = code.replace("\"darkslides\"", "\"just_slides\"");
        Some("Do a slide")
    } else if code.contains("\"lateflip_darkcatch\"") {
        *code = "return Tricks.DidSpecificTrickGroup(\"late_flips\")".into();
        Some("Do a late flip")
    } else {
        None
    };
    Some(label.map(str::to_owned))
}

// TU3 interpolates numeric placeholders in localized strings. Obtain the
// value from the stage predicate (including its distance in world metres).
pub(super) fn caption(label: &str, code: &str, stage: &str) -> String {
    if !label.contains("{0:") {
        return label.to_owned();
    }
    let threshold = code
        .lines()
        .filter_map(|line| line.split("--").next()?.split_once(">="))
        .find_map(|(left, right)| {
            if ![
                "Points",
                "points",
                "Score",
                "Length",
                "Height",
                "ManDist",
                "DegreesOfSpin",
                "RailCount",
            ]
            .iter()
            .any(|word| left.contains(word))
            {
                return None;
            }
            let n = right
                .trim_start()
                .split(|ch: char| !ch.is_ascii_digit() && ch != '.')
                .next()?;
            (!n.is_empty()).then_some(n)
        });
    // This summary counts tags. Each hidden grind script tests 500 pts.
    let Some(value) = threshold.or_else(|| (stage == "otl_dwtn_03_tag_02").then_some("500")) else {
        return label.to_owned();
    };
    label
        .replace("{0:points}", value)
        .replace("{0:s}", value)
        .replace("{0:distance}", &format!("{value} m"))
}

pub(crate) fn result_title(key: u64) -> Option<String> {
    let data = linked()?;
    data.solo_event(key)?;
    let (lot, stages) = data
        .playable_lots()
        .find(|(_, stages)| stages.iter().any(|e| e.key == key))?;
    let wins = completed();
    let done = stages
        .iter()
        .filter(|e| e.key == key || wins.contains(&e.key))
        .count();
    Some(if done == stages.len() {
        format!("#Lot owned - {}", lot.title)
    } else {
        format!("#{} - {done}/{}", lot.title, stages.len())
    })
}
