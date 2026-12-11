//! Local October activities and their optional MondoCorp and pedestrian companions.
use std::path::Path;

use skate2_formats::{
    attrib::AttributeVaultMetadata,
    mount::{MountSet, MountedBig},
    stream::{CollectionMap, StreamFile},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const ACTIVITY_ARCHIVE: &str = "Cut Activities.big";
const MONDOCORP_ARCHIVE: &str = "MondoCorp Interior.big";
const PEDESTRIAN_ARCHIVE: &str = "Beta Pedestrians.big";
const ACTIVITY_VAULT: &str = r"data\db\cut_activities.vlt";

fn validate_vault(archive: &MountedBig, name: &str, exports: usize) -> Result<()> {
    let vault = archive.read_path(&format!(r"data\db\{name}.vlt"))?;
    let data = archive.read_path(&format!(r"data\db\{name}.bin"))?;
    let metadata = AttributeVaultMetadata::parse(&vault)?;
    if metadata.exports.len() != exports
        || metadata.dependencies.len() != 1
        || metadata.dependencies[0].name != format!("{name}.bin")
    {
        return Err(format!("unexpected October {name} vault").into());
    }
    metadata.resolve_pointers(&[vault.len(), data.len()])?;
    Ok(())
}

fn validate_mondocorp(archive: &MountedBig) -> Result<()> {
    for (name, exports) in [
        ("mondocorp_doors", 3),
        ("mondocorp_progression", 9),
        ("mondocorp_movie", 1),
    ] {
        validate_vault(archive, name, exports)?;
    }
    if archive.archive().find_path(r"data\movies\Unlock_MondoCorpInterior_english_ntsc.vp6").is_none() {
        return Err("missing the October MondoCorp movie".into());
    }
    Ok(())
}

fn validate_pedestrian_streams(archive: &MountedBig) -> Result<()> {
    let bytes = archive.read_path(r"data\beta_pedestrians\BAM_Sim.xsm")?;
    let map = CollectionMap::parse(&bytes)?;
    let mut found = 0;
    for tile in map.collections.iter().filter(|tile| tile.filename.ends_with("_october_props")) {
        let path = format!(r"data\content\world\stream\BAM\{}.xsf", tile.filename);
        StreamFile::parse(&archive.read_path(&path)?, tile.asset_count)?;
        found += 1;
    }
    if found != 3 {
        return Err("incomplete October pedestrian stream overlay".into());
    }
    Ok(())
}

/// Validate each supplied companion independently so one damaged optional archive does not
/// prevent the activities or the other October content from loading.
pub fn mount(mounts: &MountSet, custom: &Path) {
    type Validate = fn(&MountedBig) -> Result<()>;
    let companions: [(&str, Validate); 3] = [
        (ACTIVITY_ARCHIVE, |archive| validate_vault(archive, "cut_activities", 7)),
        (MONDOCORP_ARCHIVE, validate_mondocorp),
        (PEDESTRIAN_ARCHIVE, validate_pedestrian_streams),
    ];
    for (name, validate) in companions {
        let path = custom.join(name);
        let result = (|| -> Result<()> {
            if path.try_exists()? {
                let archive = MountedBig::open(path, false)?;
                validate(&archive)?;
                mounts.push_dlc(archive);
            }
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("{name}: {error}");
        }
    }
}

pub(crate) fn installed(mounts: &MountSet) -> bool {
    mounts.contains_path(ACTIVITY_VAULT)
}
