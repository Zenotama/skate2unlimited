//! The local Skate 3 Beta Wardrobe pack joins the existing Skate 3 clothing loader.
use super::dlc::Pack;
use serde::Deserialize;
use skate2_formats::{big::BigFormat, cac_parts::CacPart, mount::MountedBig};
use std::{collections::HashMap, path::Path, sync::Arc};

const ARCHIVE: &str = "skate3_beta_cac.big";
const MANIFEST: &str = r"data\skate3_beta\manifest.json";
const RECIPE: &str = r"data\content\recipe\createacharacter\cas_db_skate3_beta.recipe";

#[derive(Deserialize)]
struct Manifest {
    format: String,
    parts: Vec<ManifestPart>,
}

#[derive(Deserialize)]
pub(crate) struct ManifestPart {
    model_id: String,
    material_id: String,
    pub name: String,
    pub thumbnail: Option<String>,
    pub selectable: bool,
}

#[derive(Default)]
pub(crate) struct Wardrobe {
    parts: HashMap<(u64, u64), ManifestPart>,
}

impl Wardrobe {
    pub(crate) fn part(&self, part: &CacPart) -> Option<&ManifestPart> {
        self.parts.get(&(part.model_id, part.material_id))
    }

    pub(crate) fn open(
        folder: &Path,
    ) -> Result<Option<(Arc<Pack>, Self)>, Box<dyn std::error::Error>> {
        let path = folder.join(ARCHIVE);
        if !path.try_exists()? {
            return Ok(None);
        }
        let archive = MountedBig::open(&path, false)?;
        if !matches!(archive.archive().format, BigFormat::Eb { .. })
            || archive.archive().find_path(RECIPE).is_none()
        {
            return Err("missing Skate 3 Beta clothing database".into());
        }
        let manifest: Manifest = serde_json::from_slice(&archive.read_path(MANIFEST)?)?;
        if manifest.format != "Skate3BetaPack1" {
            return Err("unsupported Skate 3 Beta wardrobe manifest".into());
        }
        let mut parts = HashMap::new();
        for mut part in manifest.parts {
            let id = (u64::from_str_radix(&part.model_id, 16)?, u64::from_str_radix(&part.material_id, 16)?);
            part.thumbnail = part.thumbnail.filter(|name| {
                archive.archive().find_path(&format!(r"data\{name}.rx2")).is_some()
            });
            parts.insert(id, part);
        }
        if !parts.values().any(|part| part.selectable) {
            return Err("Skate 3 Beta wardrobe has no selectable fits".into());
        }
        let pack = Pack {
            path,
            identity: ARCHIVE.into(),
            title: "Skate 3 Beta Wardrobe".into(),
            description: String::new(),
            archives: vec![archive],
        };
        Ok(Some((Arc::new(pack), Self { parts })))
    }
}
