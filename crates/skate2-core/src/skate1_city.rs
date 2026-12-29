//! City catalog and imported stream data mounted by the offline fork.
use skate2_formats::{
    attrib::{AttributePointerLocation, AttributePointerValue, AttributeVaultMetadata, string_hash64},
    location::LocationTable,
    mount::{MountSet, MountedBig},
};
use std::{path::Path, sync::{Arc, OnceLock, atomic::{AtomicBool, Ordering::Relaxed}}};

pub mod time_travel;
pub mod settings;
pub mod ambience;
pub mod emitters;
pub mod visuals;
pub mod character_shadows;
pub mod streaming;
pub mod pedestrian;
pub(crate) mod heightmap;
pub(crate) mod gates;
pub(crate) mod camera;
pub(crate) mod glass;
pub(crate) mod palette;
pub(crate) mod population;
pub(crate) mod population_vault;
pub(crate) mod materials;
pub(crate) mod spots;

pub(crate) const TITLE: &str = "Skate 1 San Vanelona";
pub const WORLD: &str = "S1_BAM";
const VAULT: &str = r"data\db\skate1_san_vanelona.vlt";
const LOCATORS: &str = r"data\content\world\stream\S1_BAM\S1_BAM_Sim.loc";
const GENERIC_LOCATION_IMAGE: &str = "any_location";
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub(crate) struct Destination {
    pub spawn: String,
    pub map: [f32; 3],
    pub stop: Option<usize>,
    pub label: String,
    pub image: String,
    pub key: u64,
    pub transform: [f32; 16],
}

static DESTINATIONS: OnceLock<Vec<Destination>> = OnceLock::new();

/// The configured disc can supply menu media before the stream is mounted.
pub fn source() -> Option<std::path::PathBuf> {
    let path = crate::ui::game_config::GameConfig::load().skate1_data;
    (!path.is_empty()).then(|| path.into())
}

pub fn mount(mounts: &Arc<MountSet>, custom: &Path) {
    if installed() || crate::skate1::is_linked() { return; }
    let path = custom.join("Skate 1 San Vanelona.big");
    if !path.is_file() {
        return;
    }
    let result = (|| -> Result<_> {
        let archive = MountedBig::open(path, false)?;
        let locations = city_locations(&archive)?;
        for bank in ["Sim", "Pres", "Tex"] {
            let path = format!("data\\content\\world\\stream\\{WORLD}\\{WORLD}_{bank}.xsm");
            if archive.archive().find_path(&path).is_none() {
                return Err(format!("missing city stream {path}").into());
            }
        }
        spots::load_missions(custom);
        time_travel::mount(&archive);
        materials::load_detail_normals(&archive);
        camera::load(&archive);
        character_shadows::mount(&archive);
        visuals::load_grunge(&archive);
        pedestrian::mount(&archive);
        gates::mount(mounts, &archive);
        if let Err(error) = population::load(mounts) {
            eprintln!("Skate 1 San Vanelona population: {error}");
        }
        Ok(locations)
    })();
    match result {
        Ok(locations) => {
            eprintln!("Skate 1 San Vanelona: {} destinations", locations.len());
            let _ = DESTINATIONS.set(locations);
        }
        Err(error) => eprintln!("Skate 1 San Vanelona: {error}"),
    }
}

pub(crate) fn destinations() -> &'static [Destination] {
    DESTINATIONS.get().map_or(&[], Vec::as_slice)
}

/// The Unlimited map and subway use the same locator keys as the native
/// linked area. Legacy collision, painter and mission tables stay separate.
pub(crate) fn map_destinations() -> &'static [Destination] {
    let Some(data) = crate::skate1::linked() else { return destinations() };
    static NATIVE: OnceLock<Vec<Destination>> = OnceLock::new();
    NATIVE.get_or_init(|| data.district.spots.iter().map(|spot| {
        let t = spot.transform;
        let stop = STATIONS.iter().position(|(prefix,_,_)|
            spot.locator.eq_ignore_ascii_case(&format!("{prefix}_spawn")));
        Destination {
            key: spot.key, label: format!("#{}",spot.title), spawn: spot.locator.clone(),
            image: GENERIC_LOCATION_IMAGE.into(), transform: t, map: [t[12],t[13],t[14]], stop,
        }
    }).collect())
}

pub(crate) fn destination(key: u64) -> Option<&'static Destination> {
    destinations().iter().find(|location| location.key == key)
}

static ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn installed() -> bool {
    DESTINATIONS.get().is_some()
}

pub(crate) fn active() -> bool {
    ACTIVE.load(Relaxed)
}

pub(crate) fn set_active(active: bool) {
    if ACTIVE.swap(active, Relaxed) && !active {
        character_shadows::reset();
        pedestrian::leave_city();
    }
}

/// Read a district tile from HUD.big through the native WorldPainter data reader.
pub fn radar_district_region(tree: &[u8], dictionary: &[u8], position: [f32; 2]) -> Option<u32> {
    use crate::world_painter_layer_asset::{dictionary_region_word, quad_tree_lookup};
    let index = quad_tree_lookup(tree, position).ok().flatten()?;
    dictionary_region_word(dictionary, index).ok()
}

pub fn map_stream() -> &'static str {
    if crate::skate1::is_linked() { crate::skate1::SPEC.stream } else { WORLD }
}

pub fn is_city(world: &str) -> bool {
    crate::skate1::is_world(world) || is_world(world)
}

pub fn is_world(world: &str) -> bool {
    installed() && world.eq_ignore_ascii_case(WORLD)
}

pub(crate) fn city_locations(archive: &MountedBig) -> Result<Vec<Destination>> {
    let vault = archive.read_path(VAULT)?;
    let metadata = AttributeVaultMetadata::parse(&vault)?;
    let pointers = metadata.resolve_pointers(&[vault.len()])?;
    let locators = LocationTable::parse(&archive.read_path(LOCATORS)?)?;
    let offset_at = |offset| -> Result<u32> {
        match pointers.get(&AttributePointerLocation { dependency_index: 0, offset }) {
            Some(AttributePointerValue::Direct { dependency_index: 0, offset }) => {
                Ok(u32::try_from(*offset)?)
            }
            _ => Err("city location has no local pointer".into()),
        }
    };
    let name_at = |offset| -> Result<String> {
        let bytes = vault.get(offset_at(offset)? as usize..).ok_or("city location text offset")?;
        let end = bytes.iter().position(|&byte| byte == 0).ok_or("unterminated city location text")?;
        Ok(std::str::from_utf8(&bytes[..end])?.to_owned())
    };
    let mut locations = Vec::new();
    let class = string_hash64("fe_locations");
    for export in &metadata.exports {
        let data = export.collection_load_data(&vault)?;
        if data.class_id != class {
            continue;
        }
        let layout = offset_at(export.data_offset + 40)?;
        let spawn = name_at(layout + 4)?;
        let start = locators.find(&spawn)
            .ok_or_else(|| format!("city location has no original locator: {spawn}"))?;
        let image = name_at(layout + 12)?;
        locations.push(Destination {
            spawn,
            label: name_at(layout + 8)?,
            image: if image.is_empty() { GENERIC_LOCATION_IMAGE.to_owned() } else { image },
            key: data.collection_id,
            transform: start.transform,
            map: [start.transform[12], start.transform[13], start.transform[14]],
            stop: None,
        });
    }
    if locations.is_empty() {
        return Err("city location vault is empty".into());
    }
    for (stop, (prefix, title, _)) in STATIONS.iter().enumerate() {
        let spawn = format!("{prefix}_spawn");
        let Some(exit) = locators.find(&spawn) else { continue };
        let Some(pin) = locators.find(&format!("{prefix}_maploc")) else { continue };
        if !exit.transform.iter().chain(&pin.transform).all(|n| n.is_finite()) { continue; }
        locations.push(Destination {
            key: string_hash64(&spawn.to_ascii_lowercase()),
            label: format!("#Subway - {title}"),
            spawn, image: GENERIC_LOCATION_IMAGE.into(), transform: exit.transform,
            map: [pin.transform[12], pin.transform[13], pin.transform[14]],
            stop: Some(stop),
        });
    }
    Ok(locations)
}

// Skate's train_stations records in skater.bin. The three TrainStationRegion
// IDs are local trigger GUIDs, all with low word 03e38706. Only offer stops
// with a matching arrival and map locator in the mounted city.
const STATIONS: &[(&str, &str, [u32; 3])] = &[
    ("suburbs_subway1003", "Upper Suburbs", [0x2861e, 0x2861f, 0x28620]),
    ("suburbs_subway1001", "Mid Suburbs", [0x24333, 0x28606, 0x28246]),
    ("suburbs_subway1002", "Lower Suburbs", [0x28624, 0x28625, 0x28626]),
    ("Urban_Res_ArtGallery_subway", "Art Gallery", [0x35262, 0x35263, 0x35264]),
    ("Financial_subway1001", "Upper Financial", [0x3666b, 0x3666c, 0x3666d]),
    ("Financial_subway1002", "Lower Financial", [0x36673, 0x36674, 0x36675]),
    ("Old_Town_subway1001", "Upper Old Town", [0x2f5c2, 0x2f5c3, 0x2f5c4]),
    ("Old_Town_subway1002", "Mid Old Town", [0x2f5bd, 0x2f5be, 0x2f5bf]),
    ("Old_Town_subway1003", "Lower Old Town", [0x35368, 0x35369, 0x3536a]),
];

/// The automatic overlay and the phone selector share the mounted stops.
pub fn subway_stops() -> impl Iterator<Item = (usize, &'static str)> {
    (0..STATIONS.len()).filter_map(|index| {
        let stop = map_destinations().iter().find(|d| d.stop == Some(index))?;
        Some((index, stop.label.trim_start_matches('#').trim_start_matches("Subway - ").trim_start_matches("Subway: ")))
    })
}

pub(crate) fn station_region(guid: u64) -> Option<usize> {
    if guid as u32 != 0x03e3_8706 { return None; }
    STATIONS.iter().position(|s| s.2.contains(&((guid >> 32) as u32)))
}

pub(crate) fn nearby_station([x, y, z]: [f32; 3]) -> Option<usize> {
    // Free Skate has no career volume tester. Also cover the arrival apron.
    map_destinations().iter().find_map(|s| {
        let stop = s.stop?;
        [s.map, [s.transform[12], s.transform[13], s.transform[14]]].iter()
            .any(|&[a,b,c]| (y-b).abs() < 4. && (x-a).hypot(z-c) < 12.).then_some(stop)
    })
}

pub(crate) fn subway(from: usize, selected: Option<usize>, step: i32) -> Option<&'static Destination> {
    let mut next = selected.unwrap_or(from);
    for _ in 0..STATIONS.len() {
        next = (next + if step < 0 { STATIONS.len()-1 } else { 1 }) % STATIONS.len();
        if next != from && let Some(exit) = map_destinations().iter().find(|d| d.stop == Some(next)) {
            return Some(exit);
        }
    }
    None
}

#[cfg(test)]
mod station_tests {
    use super::*;

    #[test]
    #[ignore = "requires SKATE1_CITY_PACK pointing to the converted city archive"]
    fn all_station_exits_are_reachable_in_both_directions() {
        let path = std::env::var_os("SKATE1_CITY_PACK").unwrap();
        let archive = MountedBig::open(std::path::PathBuf::from(path), false).unwrap();
        DESTINATIONS.get_or_init(|| city_locations(&archive).unwrap());
        let stations: Vec<_> = destinations().iter().filter(|d| d.stop.is_some()).collect();
        assert_eq!(stations.len(), STATIONS.len());
        for (i, station) in stations.iter().enumerate() {
            assert_eq!(nearby_station(station.map), Some(i));
            assert_eq!(nearby_station(station.transform[12..15].try_into().unwrap()), Some(i));
            for id in STATIONS[i].2 {
                assert_eq!(station_region((u64::from(id) << 32) | 0x03e3_8706), Some(i));
            }
            for step in [1, -1] {
                let mut seen = vec![i];
                let mut choice = None;
                for _ in 1..stations.len() {
                    choice = subway(i, choice, step).unwrap().stop;
                    let next = choice.unwrap();
                    assert!(!seen.contains(&next));
                    seen.push(next);
                }
                assert_eq!(subway(i, choice, step).unwrap().stop, Some(seen[1]));
            }
        }
    }
}
