//! Minimal native AttribSys collection vault for a separately streamed city.
use super::*;
use skate2_formats::attrib::{AttributeVaultMetadata, COLLECTION_LOAD_TYPE_ID, string_hash64};
fn put(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_be_bytes())
}
fn align(b: &mut Vec<u8>) {
    while b.len() % 16 != 0 {
        b.push(0)
    }
}
fn chunk(tag: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut b = tag.to_vec();
    b.extend(((payload.len() + 8) as u32).to_be_bytes());
    b.extend(payload);
    b
}
fn text(b: &mut Vec<u8>, s: &str) -> usize {
    let at = b.len();
    b.extend(s.as_bytes());
    b.push(0);
    at
}

pub(crate) fn skate1_city_locations(
    locations: &[(&str, &str, &str, &str, &str)],
) -> Result<Vec<u8>> {
    // World_Extents from Skate's MapBackend. World Z increases down the paper map.
    locations_vault(
        locations,
        "skate1_san_vanelona.vlt",
        0,
        Some(("s1_city_map", [1792, -1408, 1408, -2688, 1024, 1024])),
    )
}

fn locations_vault(
    locations: &[(&str, &str, &str, &str, &str)],
    vault_name: &str,
    parent: u64,
    map: Option<(&str, [i32; 6])>,
) -> Result<Vec<u8>> {
    const WORLD_FILE: u64 = 0x116c_a244_49c4_ce44;
    const IS_DLC: u64 = 0xd0cc_ffee_3455_65a4;
    const MAP: u64 = 0x20bb_c594_cd2f_aef8;
    let class = string_hash64("fe_locations");
    let mut data = Vec::new();
    let mut fixups = Vec::new();
    let mut exports = Vec::new();
    for &(world, name, title, spawn, image) in locations {
        let key = string_hash64(name);
        let at = data.len();
        let collection_size = 80 + usize::from(map.is_some()) * 16;
        data.resize(at + collection_size, 0);
        data[at..at + 8].copy_from_slice(&key.to_be_bytes());
        data[at + 8..at + 16].copy_from_slice(&class.to_be_bytes());
        data[at + 16..at + 24].copy_from_slice(&parent.to_be_bytes());
        put(&mut data, at + 32, 2 + u32::from(map.is_some()));
        data[at + 48..at + 56].copy_from_slice(&WORLD_FILE.to_be_bytes());
        data[at + 62] = 0x40;
        data[at + 64..at + 72].copy_from_slice(&IS_DLC.to_be_bytes());
        data[at + 72] = 1;
        data[at + 78] = 0x40;
        let layout = data.len();
        data.extend([0; 16]);
        fixups.push((at + 40, layout));
        fixups.push((at + 56, text(&mut data, world)));
        for (i, value) in [name, spawn, title, image].into_iter().enumerate() {
            fixups.push((layout + i * 4, text(&mut data, value)));
        }
        if let Some((name, dimensions)) = map {
            let info = data.len();
            data[at + 80..at + 88].copy_from_slice(&MAP.to_be_bytes());
            fixups.push((at + 88, info));
            data.extend([0; 4]);
            data.extend(dimensions.into_iter().flat_map(i32::to_be_bytes));
            fixups.push((info, text(&mut data, name)));
        }
        exports.push((key, at, collection_size));
        align(&mut data);
    }
    let mut out = chunk(b"Vers", &3u64.to_be_bytes());
    let mut dep = 1u64.to_be_bytes().to_vec();
    dep.extend([0; 12]);
    dep.extend(vault_name.as_bytes());
    dep.push(0);
    out.extend(chunk(b"DepN", &dep));
    let base = out.len() + 24 + exports.len() * 24;
    let mut entries = (exports.len() as u64).to_be_bytes().to_vec();
    for (key, at, size) in exports {
        entries.extend(key.to_be_bytes());
        entries.extend(COLLECTION_LOAD_TYPE_ID.to_be_bytes());
        entries.extend(u32::try_from(size)?.to_be_bytes());
        entries.extend(u32::try_from(base + at)?.to_be_bytes());
    }
    out.extend(chunk(b"ExpN", &entries));
    assert_eq!(out.len() + 8, base);
    out.extend(chunk(b"DatN", &data));
    let mut pointers = vec![0; 16];
    put(&mut pointers, 4, 0x0002_0000);
    for (slot, target) in fixups {
        pointers.extend(u32::try_from(base + slot)?.to_be_bytes());
        pointers.extend(0x0003_0000u32.to_be_bytes());
        pointers.extend(u64::try_from(base + target)?.to_be_bytes());
    }
    pointers.extend([0; 24]);
    out.extend(chunk(b"PtrN", &pointers));
    out.extend(chunk(b"EndC", &[]));
    let vault = AttributeVaultMetadata::parse(&out)?;
    vault.resolve_pointers(&[out.len()])?;
    for entry in vault.exports {
        entry.collection_load_data(&out)?;
    }
    Ok(out)
}
