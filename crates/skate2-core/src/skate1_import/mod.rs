//! Convert the player's Skate disc into stream banks and parts understood by Skate 2.
use crate::challenge::attrib_db;
use serde_json::json;
use sha2::{Digest, Sha256};
use skate2_formats::{
    cac_parts::{CacPartDb, SLOT_NAMES},
    mount::{MountSet, MountedBig, SKATE2_ARCHIVES},
    recipe::CharacterRecipe,
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
mod image;
mod pack;
mod refpack_encode;
mod skate1_city_pack;
mod skate1_collision;
mod skate1_mesh;
mod skate1_navigation;
mod skate1_pack;
mod skate1_ped_animation;
mod skate1_rig;
mod skate1_shadows;
mod skate1_texture;
mod skate1_world_pack;
mod skate2_beta_world;
mod travel;
mod world_vault;
fn mounted(root: &Path, s2: bool) -> Result<MountSet> {
    let mut mounts = MountSet::new();
    if s2 {
        for spec in SKATE2_ARCHIVES {
            let p = spec.path_under(root);
            if skate2_formats::host_path::is_file(&p) {
                mounts.push(MountedBig::open(p, spec.use_external_header)?);
            }
        }
    } else {
        for file in [
            "data/content/createacharacter.big",
            "data/content/marquee.big",
            "data/content/livingworld.big",
            "data/big/miscboot.big",
            "data/big/db.big",
            "data/big/miscload.big",
            "data/big/fedynamic.big",
            "data/big/fedata.big",
            "data/big/miscgame.big",
            "data/big/english.big",
            "data/big/render.big",
        ] {
            let p = root.join(file);
            if skate2_formats::host_path::is_file(&p) {
                mounts.push(MountedBig::open(p, false)?);
            }
        }
    }
    Ok(mounts)
}

use crate::ui::game_config::GameConfig;
use std::{fs, path::PathBuf};

pub const WARDROBE: &str = "skate1-wardrobe.bin";
pub const CITY: &str = "skate1-city.bin";
const VERSION: &str = "skate1-v1";

pub fn source() -> Option<PathBuf> {
    let path = GameConfig::load().skate1_data;
    (!path.is_empty()).then(|| PathBuf::from(path))
}

// Include both inputs. Skate 2 supplies the bind poses and half of the
// collision survey, so a different base install must not reuse a stale pair.
fn directory(source: &Path, stock: &Path) -> Result<PathBuf> {
    let mut hash = Sha256::new();
    for (path, member) in [
        (source, "data/content/world/stream/BAM.xst"),
        (stock, "data/content/worldbam.big"),
    ] {
        let disk = if path.is_dir() {
            skate2_formats::host_path::on_disk(&path.join(member))
        } else {
            path.to_owned()
        };
        let meta = fs::metadata(&disk)?;
        hash.update(std::path::absolute(&disk)?.as_os_str().as_encoded_bytes());
        hash.update(meta.len().to_le_bytes());
        hash.update(
            meta.modified()?
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
                .to_le_bytes(),
        );
    }
    let key = format!("{:x}", hash.finalize());
    Ok(GameConfig::path()?
        .with_file_name("cache")
        .join(VERSION)
        .join(&key[..24]))
}

fn sizes(dir: &Path) -> Result<String> {
    let city = dir.join(CITY);
    let wardrobe = dir.join(WARDROBE);
    Ok(format!(
        "{} {}",
        fs::metadata(city)?.len(),
        fs::metadata(wardrobe)?.len()
    ))
}
fn check(dir: &Path) -> Result<()> {
    if fs::read_to_string(dir.join("ready"))? != sizes(dir)? {
        return Err("Skate 1 cache size mismatch".into());
    }
    let city = MountedBig::open(dir.join(CITY), false)?;
    let wardrobe = MountedBig::open(dir.join(WARDROBE), false)?;
    if city
        .archive()
        .find_path(r"data\db\skate1_san_vanelona.vlt")
        .is_none()
        || city
            .archive()
            .find_path(r"data\skate1\time_travel_landmarks.bin")
            .is_none()
        || wardrobe
            .archive()
            .find_path(skate1_pack::DATABASE)
            .is_none()
        || wardrobe
            .archive()
            .find_path(r"data\skate1\manifest.json")
            .is_none()
    {
        return Err("Incomplete Skate 1 import".into());
    }
    crate::skate1_city::city_locations(&city)?;
    crate::beta_wardrobe::validate_skate1(&wardrobe)?;
    Ok(())
}

pub fn linked_cache(stock: &Path) -> Option<PathBuf> {
    let source = source()?;
    match directory(&source, stock).and_then(|dir| {
        check(&dir)?;
        Ok(dir)
    }) {
        Ok(dir) => Some(dir),
        Err(error) => {
            eprintln!("Skate 1 link unavailable ({error}). Select Link Skate 1 Data again.");
            None
        }
    }
}

// Only clean a private directory that this invocation successfully created.
// Publication is a single same-volume rename after both archives validate.
struct Staging(PathBuf);
impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn prepare(file: &Path, stock: &Path, progress: &dyn Fn(u8)) -> Result<PathBuf> {
    let source = if skate2_formats::disc::is_image(file) {
        skate2_formats::disc::check_image(file)?;
        file
    } else if file.is_file()
        && file
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("xex"))
    {
        file.parent().ok_or("Missing Skate 1 folder")?
    } else if file.is_dir() {
        file
    } else {
        return Err("Select a Skate 1 Xbox 360 ISO or XEX".into());
    };
    let source = std::path::absolute(source)?;
    for name in [
        "data/content/world/stream/BAM.xsf",
        "data/content/createacharacter.big",
        "data/big/missions.big",
    ] {
        if !skate2_formats::host_path::is_file(&source.join(name)) {
            return Err(format!("Skate 1 disc is missing {name}").into());
        }
    }
    let dir = directory(&source, stock)?;
    if check(&dir).is_ok() {
        return Ok(source);
    }
    let parent = dir.parent().ok_or("Missing cache directory")?;
    fs::create_dir_all(parent)?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let tmp = parent.join(format!(".building-{}-{nonce}", std::process::id()));
    fs::create_dir(&tmp)?;
    let stage = Staging(tmp);
    let work = stage.0.join("tiles");
    progress(1);
    // Preflight the small v4 catalog before converting any world tiles.
    skate1_pack::preflight(&source)?;
    skate1_world_pack::build(&source, &work, progress)?;
    skate1_world_pack::loose_models(&source, &work)?;
    progress(60);
    skate1_city_pack::build(&source, &work, &stage.0.join(CITY), stock, progress)?;
    fs::remove_dir_all(&work)?;
    progress(73);
    skate1_pack::build(&source, stock, &stage.0.join(WARDROBE), &|p| {
        progress(73 + (u16::from(p) * 26 / 100) as u8)
    })?;
    fs::write(stage.0.join("ready"), sizes(&stage.0)?)?;
    check(&stage.0)?;
    if dir.exists() {
        if check(&dir).is_ok() {
            return Ok(source);
        }
        fs::rename(&dir, parent.join(format!("incomplete-{nonce}")))?;
    }
    fs::rename(&stage.0, &dir)?;
    progress(100);
    Ok(source)
}
