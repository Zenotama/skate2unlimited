//! SKATER.P has a fixed native buffer. Publish immutable slot files before
//! committing their identifiers, then retire only the superseded generation.
use super::{GIF_LEAF, GIF_LIMIT, HIGH_RES_SAVABLE, SkaterProfile};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

pub(super) fn id(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |hash, &b| {
        (hash ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

pub(crate) fn reference(profile: &SkaterProfile, slot: usize) -> Option<u64> {
    let leaf = profile.leaf(HIGH_RES_SAVABLE, GIF_LEAF).ok()??;
    (leaf.version == 1).then_some(())?;
    Some(u64::from_le_bytes(
        leaf.tuples.get(slot)?.get(4..)?.try_into().ok()?,
    ))
}

fn file(profile: &Path, slot: usize, key: u64) -> PathBuf {
    profile
        .with_file_name("AnimatedGraphics")
        .join(format!("slot-{}-{key:016x}.gif", slot + 1))
}

pub(super) fn read(profile: &Path, slot: usize, tag: &[u8]) -> Option<Arc<[u8]>> {
    let key = u64::from_le_bytes(tag.try_into().ok()?);
    let mut bytes = Vec::new();
    fs::File::open(file(profile, slot, key))
        .ok()?
        .take(GIF_LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= GIF_LIMIT && bytes.starts_with(b"GIF") && id(&bytes) == key)
        .then(|| bytes.into())
}

pub(crate) fn store(profile: &Path, slot: usize, bytes: &[u8]) -> io::Result<()> {
    let key = id(bytes);
    let path = file(profile, slot, key);
    if read(profile, slot, &key.to_le_bytes()).as_deref() == Some(bytes) {
        return Ok(());
    }
    fs::create_dir_all(path.parent().unwrap())?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut out = fs::File::create_new(&temp)?;
    let written = out.write_all(bytes).and_then(|()| out.sync_all());
    drop(out);
    written
        .and_then(|()| fs::rename(&temp, path))
        .inspect_err(|_| {
            let _ = fs::remove_file(temp);
        })
}

pub(crate) fn retire(profile: &Path, slot: usize, key: u64) {
    if read(profile, slot, &key.to_le_bytes()).is_some() {
        let _ = fs::remove_file(file(profile, slot, key));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_wrong_companion_never_plays_another_slots_graphic() {
        let root = std::env::temp_dir().join(format!("sk2-slot-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let profile = root.join("SKATER.P");
        let data = b"GIF89a-test";
        let key = id(data);
        let tag = key.to_le_bytes();
        assert!(read(&profile, 1, &tag).is_none());
        store(&profile, 1, data).unwrap();
        assert_eq!(read(&profile, 1, &tag).as_deref(), Some(data.as_slice()));
        assert!(read(&profile, 2, &tag).is_none());
        fs::write(file(&profile, 1, key), b"GIF89a-other").unwrap();
        assert!(read(&profile, 1, &tag).is_none());
        store(&profile, 1, data).unwrap();
        retire(&profile, 1, key);
        assert!(!file(&profile, 1, key).exists());
        fs::remove_dir(root.join("AnimatedGraphics")).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
