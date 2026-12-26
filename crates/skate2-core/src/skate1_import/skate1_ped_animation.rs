//! Retain Skate 1 movement banks with Skate 2's presentation skeleton.
use super::Result;
use crate::skate1_city::pedestrian::packed::Bank;
use skate2_formats::{andale::AndaleDatabase, mount::MountedBig};
use std::{collections::BTreeMap, path::Path};
const RECORD_HEADER: usize = 48;
pub(crate) fn playback_resources(source: &Path, stock: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
    let names = [
        "pedestriansDB",
        "pedestriansDBlefthand",
        "pedestriansDBface",
    ];
    let mut assets = BTreeMap::new();
    for (root, banks) in [
        (source, names.as_slice()),
        (stock, &["PedestrianSkeletonPres"][..]),
    ] {
        let archive = MountedBig::open(root.join("data/big/anim.big"), true)?;
        for bank in banks {
            let input = format!("data/anim/{bank}.abin");
            let mut bytes = archive.read_path(&input)?;
            if *bank == "PedestrianSkeletonPres" {
                let end = RECORD_HEADER
                    + u32::from_be_bytes(
                        bytes
                            .get(RECORD_HEADER..RECORD_HEADER + 4)
                            .ok_or("Truncated skeleton")?
                            .try_into()?,
                    ) as usize;
                bytes.truncate(end);
                bytes[..4].copy_from_slice(&u32::try_from(end)?.to_be_bytes());
                AndaleDatabase::parse(&bytes)?;
            } else {
                Bank::parse(&bytes)?;
            }
            assets.insert(format!(r"data\skate1\animation\{bank}.abin"), bytes);
        }
    }
    Ok(assets)
}
