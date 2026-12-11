//! Authored pedestrian and traffic counts from Skate's regional census.
use crate::challenge::attrib_db::AttribDb;
use skate2_formats::mount::MountSet;
use std::{collections::BTreeMap, sync::OnceLock};

const VAULT: &str = r"data\skate1\db\skater.vlt";
const CENSUS: u64 = 0x1b7b_a277_2f01_1bcd;
type Counts = BTreeMap<u64, [u32; 2]>;
static COUNTS: OnceLock<Counts> = OnceLock::new();

pub(super) fn minimum(layer: usize, region: u64) -> u32 {
    COUNTS.get().and_then(|counts| counts.get(&region)).map_or(0, |min| min[layer - 2])
}

pub(super) fn load(mounts: &MountSet) -> super::Result<()> {
    let source = AttribDb::load(mounts, &[VAULT])?;
    super::visuals::load_lens(&source);
    let counts = source.collections(CENSUS).iter().map(|&key| {
        (key, [source.layout_word(CENSUS, key, 22), source.layout_word(CENSUS, key, 6)])
    }).collect();
    let _ = COUNTS.set(counts);
    Ok(())
}

pub(crate) struct RosterEntry {
    pub model: u64,
    pub entity: u64,
    pub name: String,
}

pub(super) static ROSTERS: OnceLock<[Vec<RosterEntry>; 2]> = OnceLock::new();

pub(crate) fn roster_choices() -> [u8; 2] {
    if !super::active() || ROSTERS.get().is_none() {
        return [0; 2];
    }
    use super::settings::{self, Setting};
    [
        if super::pedestrian::available() { settings::value(Setting::PedestrianRoster) } else { 0 },
        settings::value(Setting::TrafficRoster),
    ]
}

pub(crate) fn roster(group: usize) -> &'static [RosterEntry] {
    ROSTERS.get().map_or(&[], |rosters| rosters[group].as_slice())
}

pub(crate) fn select(
    group: usize, position: [f32; 3], count: u32, original: u64,
    recipes: &crate::living_world_recipe_manager::runtime::RecipeMan,
) -> Option<u64> {
    let choice = roster_choices()[group];
    let seed = original ^ u64::from(position[0].to_bits()).rotate_left(13)
        ^ u64::from(position[2].to_bits()).rotate_left(31) ^ u64::from(count);
    let draw = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(29);
    if choice == 0 || (choice == 2 && draw & 1 == 0) {
        return Some(original);
    }
    let ready = recipes.skate1_roster(group);
    if ready.is_empty() {
        return (choice == 2).then_some(original);
    }
    Some(ready[(draw >> 1) as usize % ready.len()])
}
