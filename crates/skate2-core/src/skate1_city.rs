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
mod heightmap;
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
    pub label: String,
    pub image: String,
    pub key: u64,
    pub transform: [f32; 16],
}

static DESTINATIONS: OnceLock<Vec<Destination>> = OnceLock::new();

pub fn mount(mounts: &Arc<MountSet>, custom: &Path) {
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
        Ok(locations) => { let _ = DESTINATIONS.set(locations); }
        Err(error) => eprintln!("Skate 1 San Vanelona: {error}"),
    }
}

pub(crate) fn destinations() -> &'static [Destination] {
    DESTINATIONS.get().map_or(&[], Vec::as_slice)
}

pub(crate) fn destination(key: u64) -> Option<&'static Destination> {
    destinations().iter().find(|location| location.key == key)
}

static ACTIVE: AtomicBool = AtomicBool::new(false);

pub(crate) fn installed() -> bool {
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

pub fn is_world(world: &str) -> bool {
    installed() && world.eq_ignore_ascii_case(WORLD)
}

fn city_locations(archive: &MountedBig) -> Result<Vec<Destination>> {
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
        });
    }
    if locations.is_empty() {
        return Err("city location vault is empty".into());
    }
    Ok(locations)
}
