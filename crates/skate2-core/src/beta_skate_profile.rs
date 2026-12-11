//! Native skate.Profile data for the October profile archive.
use skate2_formats::{mount::MountedBig, skater_profile::SkaterProfile};
use std::{path::Path, sync::OnceLock};

static ARCHIVE: OnceLock<MountedBig> = OnceLock::new();

pub fn load(custom: &Path) {
    let path = custom.join("Beta Skate Profile.big");
    if !path.is_file() {
        return;
    }
    match MountedBig::open(path, false) {
        Ok(archive) => { let _ = ARCHIVE.set(archive); }
        Err(error) => eprintln!("Beta Skate Profile: {error}"),
    }
}

pub fn archive() -> Option<&'static MountedBig> {
    ARCHIVE.get()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Diy {
    pub values: [f32; 13],
    pub favorite: Option<usize>,
    pub types_moved: usize,
}

impl Diy {
    pub(crate) fn from_stats(values: [f32; 13], times: &[f32; 52]) -> Self {
        let mut favorite = None;
        let mut longest = 0.;
        let mut types_moved = 0;
        for (kind, &seconds) in times.iter().enumerate() {
            if seconds >= 0.0001 {
                types_moved += 1;
            }
            if seconds > longest {
                longest = seconds;
                favorite = Some(kind);
            }
        }
        Self { values, favorite, types_moved }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snapshot {
    pub diy: Diy,
    pub awards: u32,
    pub cash: Option<i32>,
}

pub(crate) fn saved_awards() -> u32 {
    crate::edit_skater_profile::EditSkaterProfileStore::default_path().ok()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| SkaterProfile::parse(&bytes).ok())
        .and_then(|profile| awards_from_save(&profile).ok())
        .unwrap_or_default()
}

// October's StatsBackEnd award table at 0x8359dab8, indexed by eAwards.
pub const AWARDS: [&str; 15] = [
    "broken_helmet",
    "cheap_medallian",
    "sanvan_jam",
    "sanvan_street",
    "tmobile",
    "gvr",
    "sanvan_slamma",
    "monster_jam",
    "fabio_memorial",
    "urban_series",
    "throwdowngoldcellphone",
    "skateroftheyear",
    "skatepark_series",
    "kingofthemountain",
    "hallofmeat",
];
// Completion triggers that enter a state with an unconditional GrantAward.
// Fabio Memorial also uses October's trigger for Fabio's race.
const AWARD_CHALLENGES: &[(u32, u32)] = &[
    (0, 1014),
    (2, 1104),
    (3, 612),
    (4, 1161),
    (5, 1106),
    (6, 586),
    (8, 586),
    (9, 604),
    (13, 755),
];
// The original GetFavoriteObjectType name table indexes the movable-object timers.
pub const OBJECTS: [&str; 52] = [
    "AD_Bench",
    "AD_BenchNoBack",
    "BrokenBench",
    "Construction_Barrier",
    "DumpsterGrunge",
    "KickerRampLarge",
    "KickerRampMedium",
    "LoadingRamp",
    "ManualPad",
    "NewsPaperBox",
    "NoSkateSign_DMO",
    "OT_BarcelonaBench",
    "OT_BenchNoBack",
    "PatioChair",
    "PatioTableUmbrella",
    "PicnicTable_Broken",
    "PicnicTable_Plastic",
    "PicnicTable_Wood",
    "PJ_Bench",
    "PJ_BenchKinked",
    "PJ_garbageBin",
    "QuarterPipeLarge",
    "QuarterPipeLargeWithDeck",
    "QuarterPipeMedium",
    "QuarterPipeMediumWithDeck",
    "Rail_Dragon",
    "Rail_RainbowDown",
    "Rail_RainbowUp",
    "RailLong_High",
    "RailLong_HiLoKink",
    "RailLong_Low",
    "RailLong_Med",
    "RailLongCornerBend_Low",
    "SafetyBarrier",
    "SOHO_Bench",
    "SpineRampMedium",
    "TrafficBarrier",
    "UR_Bench",
    "UR_Dumpster",
    "UR_Mailbox",
    "UR_RecycleBin",
    "US_Mailbox",
    "WedgeRamp_Large",
    "WedgeRamp_Medium",
    "WF_Bench",
    "WF_GarbageCan",
    "WF_Planter01",
    "WF_SunChair",
    "WoodCrate",
    "UR_GarbageCan",
    "OilDrum",
    "MetalKeg",
];

fn awards_from_save(profile: &SkaterProfile) -> Result<u32, Box<dyn std::error::Error>> {
    let Some(leaf) = profile
        .leaf("SignPost", "cSignPost::Data")?
        .filter(|leaf| leaf.version == 14)
    else {
        return Ok(0);
    };
    let read = |tuple: &[u8]| <[u8; 4]>::try_from(tuple).ok().map(u32::from_be_bytes);
    // SaveProgressionData v14 writes active challenges and groups, then three tuples per completion.
    const COMPLETED: usize = 2048 * 2 + 80;
    const POOLS: usize = COMPLETED + 2048 * 3 + 80 * 2 * 2;
    const RANKINGS: usize = POOLS + 80 * 2;
    let completed = leaf
        .tuples
        .get(COMPLETED..COMPLETED + 2048 * 3)
        .ok_or("truncated career completions")?;
    let mut mask = 0;
    for item in completed.chunks_exact(3) {
        if let Some(challenge) = read(&item[0]) {
            for &(award, required) in AWARD_CHALLENGES {
                if challenge == required {
                    mask |= 1 << award;
                }
            }
        }
    }
    // Trigger_Two_Covers is attached to both magazines' cover ranks.
    let rankings = leaf
        .tuples
        .get(RANKINGS..RANKINGS + 32 * 2)
        .ok_or("truncated career rankings")?;
    let has_rank = |group, rank| {
        rankings
            .chunks_exact(2)
            .any(|row| read(&row[0]) == Some(group) && read(&row[1]) == Some(rank))
    };
    if has_rank(1, 10) && has_rank(2, 8) {
        mask |= 1 << 11;
    }
    Ok(mask)
}
