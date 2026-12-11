//! Native admission and career behavior for the local Gap to Meat companion.
use crate::challenge::{keys::class, players::GM_SINGLE_PLAYER, system::World};
use skate2_formats::{
    attrib::AttributeVaultMetadata,
    localization::{Histogram, LanguageCategory, string_hash},
    mount::{MountSet, MountedBig},
};
use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ARCHIVE: &str = "GapToMeat.big";
const VAULT: &str = r"data\db\gap_to_meat.vlt";
const DATA: &str = r"data\db\gap_to_meat.bin";
const HISTOGRAM: &str = r"data\fe\languages\english\dlc_gap_to_meat_HISTOGRAM.bin";
const CATEGORY: &str = r"data\fe\languages\english\dlc_gap_to_meat_Global.bin";
const SIGNPOST: u64 = 0x0759_9fe4_3886_f8db;
pub(crate) const CHALLENGE: u64 = 0x113b_a324_50ca_e7c5;
pub(crate) const BONUS_LIST: i32 = 86;

fn open_archive(path: &Path) -> Result<MountedBig> {
    let archive = MountedBig::open(path, false)?;
    let vault = archive.read_path(VAULT)?;
    let data = archive.read_path(DATA)?;
    let metadata = AttributeVaultMetadata::parse(&vault)?;
    if !matches!(metadata.exports.len(), 3 | 5)
        || metadata.dependencies.len() != 1
        || metadata.dependencies[0].name != "gap_to_meat.bin"
    {
        return Err("unexpected Gap to Meat database records".into());
    }
    metadata.resolve_pointers(&[vault.len(), data.len()])?;
    let mut keys = Vec::new();
    for export in &metadata.exports {
        let collection = export.collection_load_data(&vault)?;
        keys.push((collection.class_id, collection.collection_id));
    }
    keys.sort_unstable();
    let legacy = [
        (0x46a5_6add_f284_c381, CHALLENGE),
        (0x8876_e0b5_5674_0e36, CHALLENGE),
        (0xa4f3_5b15_9d74_32b5, CHALLENGE),
    ];
    let career = [
        (0x46a5_6add_f284_c381, CHALLENGE),
        (0x62a8_c252_3da4_1d76, 0x0759_9fe4_3886_f8db),
        (0x8876_e0b5_5674_0e36, CHALLENGE),
        (0xa4f3_5b15_9d74_32b5, CHALLENGE),
        (0xf788_504a_8d92_2ced, 0x2b0d_86e0_1a48_0326),
    ];
    if keys != legacy && keys != career {
        return Err("unexpected Gap to Meat collection keys".into());
    }
    let histogram = Histogram::parse(&archive.read_path(HISTOGRAM)?)?;
    let strings = archive.read_path(CATEGORY)?;
    let strings = LanguageCategory::parse(&strings)?;
    let title = strings
        .packed_string(string_hash(b"ID_CHALLENGE_OL_HOM_25_DT08_GAPDROP"))
        .ok_or("missing Gap to Meat title")?;
    let title = histogram.unpack(title, 64, false)?;
    if !title.valid || !title.terminated || String::from_utf16(&title.units)? != "Gap to Meat" {
        return Err("invalid Gap to Meat title".into());
    }
    Ok(archive)
}


pub fn mount(mounts: &MountSet, custom: &Path) -> Result<()> {
    let path = custom.join(ARCHIVE);
    if path.try_exists()? && !installed(mounts) {
        mounts.push_dlc(open_archive(&path)?);
    }
    Ok(())
}

pub(crate) fn installed(mounts: &MountSet) -> bool {
    mounts.contains_path(VAULT)
}

pub(crate) fn in_career(world: &World, key: u64) -> bool {
    key == CHALLENGE && world.game_mode == GM_SINGLE_PLAYER
        && world.db.has_collection(class::PROGRESSION_CHALLENGES, SIGNPOST)
}

pub(crate) fn solo_activity(world: &World, activity: usize) -> bool {
    world.activities.activities.get(activity).is_some_and(|activity| in_career(world, activity.key))
}
