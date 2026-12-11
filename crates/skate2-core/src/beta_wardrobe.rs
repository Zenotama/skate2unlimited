//! Local Skate 2 Beta Wardrobe pack, loaded through the game's ordinary archive and CAS APIs.
use std::{collections::HashMap, path::Path};

use serde::Deserialize;
use skate2_formats::{
    cac_parts::{CacPart, CacPartDb, DATABASE_PATH},
    mount::{MountSet, MountedBig},
    skater_profile::native_crc,
};

const ARCHIVE: &str = "skate2_beta_wardrobe.big";
const BASE_SIGNATURE: &str = r"data\pc\skate2_beta_base.sig";
const COMBINED_CATALOG: &str = r"data\pc\skate2_beta_combined.recipe";
const DISPLAY: &str = r"data\pc\skate2_beta_wardrobe.json";

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
pub(crate) struct DisplayEntry {
    model: u64,
    material: u64,
    pub label: String,
    pub thumbnail: Option<String>,
    #[serde(default = "selectable_by_default")]
    pub selectable: bool,
}

fn selectable_by_default() -> bool {
    true
}

#[derive(Default)]
pub(crate) struct Wardrobe {
    display: HashMap<(u64, u64), DisplayEntry>,
}

impl Wardrobe {
    pub fn display(&self, part: &CacPart) -> Option<&DisplayEntry> {
        self.display.get(&(part.model_id, part.material_id))
    }

    pub fn available(&self) -> bool {
        !self.display.is_empty()
    }
}

fn packed_catalog(archive: &MountedBig) -> Result<(CacPartDb, Wardrobe)> {
    let db = CacPartDb::parse(&archive.read_path(COMBINED_CATALOG)?)?;
    let entries: Vec<DisplayEntry> = serde_json::from_slice(&archive.read_path(DISPLAY)?)?;
    let display = entries.into_iter().map(|entry| ((entry.model, entry.material), entry)).collect();
    Ok((db, Wardrobe { display }))
}

/// Mount the known wardrobe companion from the flat custom folder. A pack built for a different
/// base catalog must remain out of the mount set so the regular wardrobe can still load.
pub fn mount(mounts: &MountSet, custom_dir: &Path) -> Result<()> {
    let path = custom_dir.join(ARCHIVE);
    if !path.try_exists()? {
        return Ok(());
    }
    let archive = MountedBig::open(path, false)?;
    let stock = mounts.read_path(DATABASE_PATH)?;
    let mut signature = [0; 8];
    signature[..4].copy_from_slice(&u32::try_from(stock.len())?.to_be_bytes());
    signature[4..].copy_from_slice(&native_crc(&stock).to_be_bytes());
    if archive.read_path(BASE_SIGNATURE)? != signature {
        return Err("the wardrobe pack expects a different Skate 2 clothing catalog".into());
    }
    if !packed_catalog(&archive)?.1.available() {
        return Err("the wardrobe catalog has no display entries".into());
    }
    mounts.push_dlc(archive);
    Ok(())
}

fn mounted_archive(mounts: &MountSet) -> Option<std::sync::Arc<MountedBig>> {
    mounts.dlc_archives().into_iter().find(|archive| {
        archive.data_path().file_name().is_some_and(|name| name.eq_ignore_ascii_case(ARCHIVE))
    })
}

pub(crate) fn installed(mounts: &MountSet) -> bool {
    mounted_archive(mounts).is_some()
}

pub(crate) fn clothing_catalog(mounts: &MountSet) -> Result<(CacPartDb, Wardrobe)> {
    if let Some(archive) = mounted_archive(mounts) {
        return packed_catalog(&archive);
    }
    Ok((CacPartDb::parse(&mounts.read_path(DATABASE_PATH)?)?, Wardrobe::default()))
}
