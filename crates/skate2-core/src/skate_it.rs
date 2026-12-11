//! The Skate It companion's validated stream destinations.
use std::{collections::HashSet, path::Path, sync::OnceLock};

use serde::Deserialize;
use skate2_formats::{attrib::string_hash64, mount::{MountSet, MountedBig}};

const PACK: &str = "Skate It.big";
const VAULT: &str = r"data\db\skate_it_locations.vlt";
const CATALOG: &str = r"data\skate_it\locations.json";
pub(crate) const TITLE: &str = "Skate It";
pub(crate) const IMAGE: &str = "any_location";

#[derive(Deserialize)]
struct Source {
    key: String,
    world: String,
    title: String,
    transform: [f32; 16],
}

pub(crate) struct Destination {
    pub key: u64,
    pub spawn: String,
    pub world: String,
    pub title: String,
    pub transform: [f32; 16],
}

static DESTINATIONS: OnceLock<Vec<Destination>> = OnceLock::new();

/// Load only the flat custom companion. The content carries its own streams,
/// validated launch transforms, and native world-location Vault records.
pub fn mount(mounts: &MountSet, custom: &Path) {
    let path = custom.join(PACK);
    if !path.is_file() {
        return;
    }
    let result = (|| -> Result<Vec<Destination>, Box<dyn std::error::Error>> {
        let archive = MountedBig::open(path, false)?;
        let source: Vec<Source> = serde_json::from_slice(&archive.read_path(CATALOG)?)?;
        if archive.archive().find_path(VAULT).is_none() || !(1..=64).contains(&source.len()) {
            return Err("missing Skate It locations".into());
        }
        let mut keys = HashSet::new();
        let mut destinations = Vec::with_capacity(source.len());
        for Source { key: spawn, world, title, transform } in source {
            let key = string_hash64(&spawn);
            if !world.starts_with("dist_sk8it") || !world.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                || title.is_empty() || spawn.is_empty() || !keys.insert(key)
                || !transform.iter().all(|value| value.is_finite())
            {
                return Err(format!("invalid destination {title}").into());
            }
            for bank in ["sim", "pres", "tex"] {
                let path = format!(r"data\content\world\stream\{world}\{world}_{bank}.xsm");
                if archive.archive().find_path(&path).is_none() {
                    return Err(format!("missing destination stream {path}").into());
                }
            }
            destinations.push(Destination { key, spawn, world, title, transform });
        }
        if !mounts.contains_path(VAULT) {
            mounts.push_dlc(archive);
        }
        Ok(destinations)
    })();
    match result {
        Ok(destinations) => { let _ = DESTINATIONS.set(destinations); }
        Err(error) => eprintln!("Skate It: {error}"),
    }
}

pub(crate) fn destinations() -> &'static [Destination] {
    DESTINATIONS.get().map_or(&[], Vec::as_slice)
}

pub(crate) fn destination(key: u64) -> Option<&'static Destination> {
    destinations().iter().find(|spot| spot.key == key)
}

pub(crate) fn travel_destination(key: u64) -> Option<(&'static str, [f32; 16])> {
    destination(key).map(|spot| (spot.world.as_str(), spot.transform))
        .or_else(|| crate::skate1_city::destination(key).map(|spot| (crate::skate1_city::WORLD, spot.transform)))
}

/// These worlds use Skate 2's spatial focus on their own stream data.
pub fn is_world(world: &str) -> bool {
    DESTINATIONS.get().is_some()
        && world.len() > "dist_sk8it".len()
        && world.get(.."dist_sk8it".len()).is_some_and(|prefix| prefix.eq_ignore_ascii_case("dist_sk8it"))
}
