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

#[derive(Clone, Deserialize)]
pub(crate) struct DisplayEntry {
    model: u64,
    material: u64,
    #[serde(skip)]
    pub skate1: bool,
    pub label: String,
    pub thumbnail: Option<String>,
    #[serde(default = "selectable_by_default")]
    pub selectable: bool,
}

fn selectable_by_default() -> bool {
    true
}

#[derive(Clone, Default)]
pub(crate) struct Wardrobe {
    display: HashMap<(u64, u64), DisplayEntry>,
}

impl Wardrobe {
    pub fn display(&self, part: &CacPart) -> Option<&DisplayEntry> {
        self.display.get(&(part.model_id, part.material_id))
    }

    pub fn available(&self) -> bool {
        self.display.values().any(|e| !e.skate1)
    }

    pub fn has_skate1(&self) -> bool {
        self.display.values().any(|e| e.skate1)
    }

    fn add_piercing_placements(&mut self, db: &mut CacPartDb) -> Result<()> {
        use crate::beta_piercings::{ExpandedPlacement, SLOT};

        let Some(component) = db.master.components.iter().find(|c| c.name == "Piercings") else {
            return Ok(());
        };
        let mut additions = Vec::new();
        for part in db.parts_in_slot(SLOT) {
            let Some(display) = self.display(part).filter(|entry| entry.selectable) else {
                continue;
            };
            let name = db.attribute(part, 38)?;
            let Some(model) = component.models.iter().find(|model| model.asset_id == part.model_id)
            else {
                continue;
            };
            for placement in ExpandedPlacement::ALL {
                let Some(style) = placement.style_from_donor(name) else { continue };
                let mut model = model.clone();
                model.asset_id = placement.model_id(model.asset_id);
                for lod in &mut model.lods {
                    lod.asset_id = skate2_formats::hash::rw_hash64_string(
                        &format!("Unlimited/Piercing/{:016x}/{:016x}", model.asset_id, lod.asset_id),
                    );
                }
                let mut part = part.clone();
                part.model_id = model.asset_id;
                part.default = 0;
                let mut entry = display.clone();
                entry.model = model.asset_id;
                entry.label = style.to_owned();
                additions.push((part, model, entry, placement.model_name(style)));
            }
        }
        for (mut part, model, entry, name) in additions {
            part.attributes[27] = u16::try_from(db.strings.len())?;
            db.strings.push(name);
            db.insert_local_part(part, model)?;
            self.display.insert((entry.model, entry.material), entry);
        }
        Ok(())
    }
}

fn packed_catalog(archive: &MountedBig) -> Result<(CacPartDb, Wardrobe)> {
    let mut db = CacPartDb::parse(&archive.read_path(COMBINED_CATALOG)?)?;
    let entries: Vec<DisplayEntry> = serde_json::from_slice(&archive.read_path(DISPLAY)?)?;
    let display = entries.into_iter().map(|entry| ((entry.model, entry.material), entry)).collect();
    let mut wardrobe = Wardrobe { display };
    wardrobe.add_piercing_placements(&mut db)?;
    Ok((db, wardrobe))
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
    // Skate 1 clothing is disabled even if an older installation still has a pack.
    match mounted_archive(mounts) {
        Some(archive) => packed_catalog(&archive),
        None => Ok((CacPartDb::parse(&mounts.read_path(DATABASE_PATH)?)?, Wardrobe::default())),
    }
}

static IMPORT_MODELS: std::sync::OnceLock<HashMap<u64, u8>> = std::sync::OnceLock::new();

pub(crate) fn imported(model: u64, slot: u8) -> bool {
    IMPORT_MODELS.get().and_then(|ids| ids.get(&model)) == Some(&slot)
}

// Compare the actual cut and colourway. Some low cargo shorts reuse
// the Hip material and the khaki model spells "combined" incorrectly.
pub(crate) fn waist_style(db: &CacPartDb, p: &CacPart) -> Option<(&'static str, bool)> {
    if p.slot != 15 || !imported(p.model_id, 15) { return None; }
    let model = db.string(p.attributes[27]).ok()?;
    let low = model.contains("_lo_");
    if !low && !model.contains("_hip_") { return None; }
    Some((if low { "#Low" } else { "#Hip" }, low))
}

pub(crate) fn matching_waist(db: &CacPartDb, p: &CacPart, other: &CacPart) -> bool {
    let key = |part: &CacPart| {
        let (_, low) = waist_style(db, part)?;
        let name = db.string(part.attributes[27]).ok()?;
        let cut = name.split_once(if low { "_lo_" } else { "_hip_" })?.0;
        let fabric = db.string(part.attributes[26]).ok()?.replace("_lo_", "_hip_");
        Some((low, cut, fabric))
    };
    matches!((key(p), key(other)), (Some((a, x, m)), Some((b, y, n))) if a != b && x == y && m == n)
}
