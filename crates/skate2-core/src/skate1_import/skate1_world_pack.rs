//! Rebuild S1's combined city stream as native Sim, Pres and Tex streams.
use super::*;
use skate2_formats::{host_path, pegasus::*, render::*, rw4::Arena, stream::*};
use std::io::{Read, Seek, SeekFrom, Write};
fn u(b: &[u8], i: usize) -> u32 {
    u32::from_be_bytes(b[i..i + 4].try_into().unwrap())
}
fn put(b: &mut [u8], i: usize, v: u32) {
    b[i..i + 4].copy_from_slice(&v.to_be_bytes())
}
pub(crate) fn id(kind: &str, old: u64) -> u64 {
    let s = Sha256::digest(format!("Skate1World1/{kind}/{old:016x}").as_bytes());
    u64::from_be_bytes(s[..8].try_into().unwrap())
}
fn header(magic: &[u8; 4], stamp: u64, size: usize) -> Vec<u8> {
    let mut b = vec![0; size];
    b[..4].copy_from_slice(magic);
    put(&mut b, 4, 3);
    b[8..16].copy_from_slice(&stamp.to_be_bytes());
    b
}
/// Loose models belong to the district for its full lifetime, including the
/// low-detail skyline visible outside the 3x3 presentation window.
pub fn loose_models(root: &Path, output: &Path) -> Result<()> {
    let input = root.join("data/content/world/models");
    let output = output.join("models");
    std::fs::create_dir_all(&output)?;
    let mut arenas = Vec::new();
    let mut exports = HashMap::new();
    for stem in [
        "DIST_skybox_Textures",
        "DIST_skybox",
        "DIST_ProxyWorld_Textures",
        "DIST_ProxyWorld",
    ] {
        let name = format!("{stem}.rx2");
        let bytes = host_path::read(&input.join(&name))?;
        let converted = skate1_mesh::convert(&bytes, &Default::default(), "WorldLightmap")?;
        let resources = Arena::split_file_resources(&converted)?;
        let arena = Arena::parse(&resources)?;
        for entry in arena
            .dictionary
            .iter()
            .filter(|e| e.type_id == TABLE_OF_CONTENTS_TYPE_ID)
        {
            let table = TableOfContents::parse(
                arena
                    .object_bytes(&resources, entry)
                    .ok_or("Missing loose model TOC")?,
            )?;
            for item in table.entries.into_iter().filter(|item| item.guid != 0) {
                let is_texture = arena
                    .local_entry(item.object)
                    .is_some_and(|e| e.type_id == skate2_formats::material::TEXTURE_TYPE_ID);
                let key = if is_texture {
                    id("texture", item.guid) & !(1u64 << 62)
                } else {
                    id("asset", item.guid)
                };
                exports.insert(item.guid, key);
            }
        }
        arenas.push((name, resources));
    }
    for (name, mut resources) in arenas {
        let metadata = &mut resources[0];
        for at in (0..metadata.len().saturating_sub(7)).step_by(4) {
            let old = u64::from_be_bytes(metadata[at..at + 8].try_into()?);
            if let Some(new) = exports.get(&old) {
                metadata[at..at + 8].copy_from_slice(&new.to_be_bytes());
            }
        }
        Arena::parse(&resources)?;
        std::fs::write(output.join(name), resources.concat())?;
    }
    Ok(())
}
pub(super) fn build(root: &Path, out: &Path, progress: &dyn Fn(u8)) -> Result<()> {
    let original = "BAM";
    let world = "S1_BAM";
    let target = &skate1_rig::Target::default();
    let material_mode = "WorldLightmap";
    let scoped = id;
    std::fs::create_dir_all(out)?;
    let stream = root.join("data/content/world/stream");
    let old_xst = host_path::read(&stream.join(format!("{original}.xst")))?;
    let toc = AssetToc::parse(&old_xst)?;
    let old_cmap = host_path::read(&stream.join(format!("{original}.xsm")))?;
    let old_space = host_path::read(&stream.join(format!("{original}.xss")))?;
    let space = CollectionSpace::parse(&old_space)?;
    if old_cmap.len() < 32
        || u(&old_cmap, 4) != 2
        || old_cmap.len() != 32 + u(&old_cmap, 16) as usize * 40
    {
        return Err(format!("{original} has an invalid version-2 collection table").into());
    }
    let mut source = host_path::open(&stream.join(format!("{original}.xsf")))?;
    let mut maps: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 3];
    let mut spaces = maps.clone();
    let mut source_links = [Vec::new(), Vec::new(), Vec::new()];
    let mut asset_rows: Vec<BTreeMap<u64, Vec<u8>>> = vec![BTreeMap::new(); 3];
    let assets: HashMap<_, _> = toc
        .assets
        .iter()
        .enumerate()
        .map(|(i, a)| (a.id, i))
        .collect();
    let mut remap: HashMap<u64, u64> = toc
        .assets
        .iter()
        .map(|a| (a.id, scoped("asset", a.id)))
        .collect();
    // Also isolate TOC-owned sub-assets, whose GUIDs are referenced by other arenas.
    // Every aligned metadata GUID is rewritten only if it names an actual exported asset.
    let mut texture_ids = HashSet::new();
    // Forward references must already be known before an arena is rewritten.
    for row in old_cmap[32..].chunks_exact(40) {
        source.seek(SeekFrom::Start(u(row, 16) as u64))?;
        let mut raw = vec![0; u(row, 20) as usize];
        source.read_exact(&mut raw)?;
        for block in CollectionPayload::parse(&raw, u(row, 24))?.assets {
            let b = skate2_formats::refpack::decompress(&raw[block.data_range])?;
            let r = Arena::split_file_resources(&b)?;
            let a = Arena::parse(&r)?;
            for e in a
                .dictionary
                .iter()
                .filter(|e| e.type_id == TABLE_OF_CONTENTS_TYPE_ID)
            {
                for item in
                    TableOfContents::parse(a.object_bytes(&r, e).ok_or("S1 export scan")?)?.entries
                {
                    if item.guid != 0 {
                        remap
                            .entry(item.guid)
                            .or_insert_with(|| scoped("asset", item.guid));
                        if a.local_entry(item.object)
                            .is_some_and(|e| e.type_id == skate2_formats::material::TEXTURE_TYPE_ID)
                        {
                            texture_ids.insert(item.guid);
                        }
                    }
                }
            }
        }
    }
    // The source audit found no paired texture GUIDs. Preserve every full ID
    // independently and reserve the importer's bit 62 instead of hashing into it.
    for &texture in &texture_ids {
        remap.insert(texture, scoped("texture", texture) & !(1u64 << 62));
    }
    println!(
        "Isolated {} full source texture IDs in the importer's domain",
        texture_ids.len()
    );
    println!("Isolating {} world and sub-asset GUIDs", remap.len());
    for (ci, row) in old_cmap[32..].chunks_exact(40).enumerate() {
        let old_id = u64::from_be_bytes(row[..8].try_into()?);
        let old_parent = u64::from_be_bytes(row[8..16].try_into()?);
        let raw_at = u(row, 16);
        let raw_size = u(row, 20);
        let count = u(row, 24);
        source.seek(SeekFrom::Start(raw_at as u64))?;
        let mut raw = vec![0; raw_size as usize];
        source.read_exact(&mut raw)?;
        let payload = CollectionPayload::parse(&raw, count)?;
        let mut blocks: Vec<Vec<u8>> = vec![Vec::new(); 3];
        let mut block_counts = [0u32; 3];
        for block in payload.assets {
            let raw = skate2_formats::refpack::decompress(&raw[block.data_range])?;
            let r = Arena::split_file_resources(&raw)?;
            let a = Arena::parse(&r)?;
            let texture = a
                .dictionary
                .iter()
                .any(|e| e.type_id == skate2_formats::material::TEXTURE_TYPE_ID);
            let render = a.dictionary.iter().any(|e| {
                e.type_id == R_MODEL_DATA_TYPE_ID
                    || e.type_id == INSTANCE_DATA_TYPE_ID
                    || e.type_id == 0x00eb001a
            }) || (ci == 0 && texture);
            let sim = a.dictionary.iter().any(|e| {
                matches!(
                    e.type_id,
                    0x00080006
                        | 0x00080001
                        | C_MODEL_DATA_TYPE_ID
                        | INSTANCE_DATA_TYPE_ID
                        | SPLINE_DATA_TYPE_ID
                ) || matches!(
                    e.type_id,
                    0x00eb000f
                        | super::skate1_navigation::NAV_MESH
                        | super::skate1_navigation::AI_PATH
                        | super::skate1_navigation::RAIN
                )
            });

            let raw = skate1_mesh::convert(&raw, target, material_mode)?;
            let mut r = Arena::split_file_resources(&raw)?;
            let a = Arena::parse(&r)?;
            // The arena's exported objects are independent GUIDs as well as its XST id.
            for e in a
                .dictionary
                .iter()
                .filter(|e| e.type_id == TABLE_OF_CONTENTS_TYPE_ID)
            {
                let t = TableOfContents::parse(a.object_bytes(&r, e).ok_or("S1 TOC")?)?;
                for item in t.entries {
                    if item.guid != 0 {
                        remap
                            .entry(item.guid)
                            .or_insert_with(|| scoped("asset", item.guid));
                    }
                }
            }
            for at in (0..r[0].len().saturating_sub(7)).step_by(4) {
                let old = u64::from_be_bytes(r[0][at..at + 8].try_into()?);
                if let Some(new) = remap.get(&old) {
                    r[0][at..at + 8].copy_from_slice(&new.to_be_bytes());
                }
            }
            let mut encoded = vec![0; 80];
            for (i, resource) in r.iter().enumerate() {
                let c = super::refpack_encode::compress(resource)?;
                let compressed = c.len() < resource.len();
                let source = if compressed { &c } else { resource };
                put(&mut encoded, i * 16, resource.len() as u32);
                put(&mut encoded, i * 16 + 4, source.len() as u32);
                put(&mut encoded, i * 16 + 8, u32::from(compressed));
                encoded.extend_from_slice(source);
            }
            if decode_arena(&encoded)?.resources != r {
                return Err("S1 stream resource roundtrip".into());
            }
            let ai = *assets.get(&block.id).ok_or("S1 XST asset missing")?;
            let mut asset = old_xst[24 + ai * 64..24 + (ai + 1) * 64].to_vec();
            asset[..8].copy_from_slice(&remap[&block.id].to_be_bytes());
            put(&mut asset, 12, r.iter().map(Vec::len).sum::<usize>() as u32);
            for j in 0..5 {
                put(&mut asset, 16 + j * 8, r[j].len() as u32);
            }
            for (k, needed) in [sim, render, texture].into_iter().enumerate() {
                if !needed {
                    continue;
                }
                let start = blocks[k].len();
                blocks[k].resize(start + 128, 0);
                blocks[k][start..start + 8].copy_from_slice(&remap[&block.id].to_be_bytes());
                put(&mut blocks[k], start + 8, encoded.len() as u32);
                put(&mut blocks[k], start + 12, 128);
                blocks[k].extend_from_slice(&encoded);
                while blocks[k].len() % 128 != 0 {
                    blocks[k].push(0)
                }
                let stride = blocks[k].len() - start;
                if stride > MAX_COLLECTION_ASSET_STRIDE as usize {
                    return Err(format!("S1 world block {stride} exceeds native stride").into());
                }
                put(&mut blocks[k], start + 16, stride as u32);
                block_counts[k] += 1;
                asset_rows[k].insert(block.id, asset.clone());
            }
        }
        for (k, suffix) in ["Sim", "Pres", "Tex"].iter().enumerate() {
            if block_counts[k] == 0 {
                continue;
            }
            if k == 0
                && space
                    .collections
                    .iter()
                    .find(|s| s.id == old_id)
                    .is_some_and(|s| s.lod != 0)
            {
                continue;
            }
            let c = space.collections.iter().find(|s| s.id == old_id);
            let new_id = scoped(suffix, old_id);
            let (offset, filename) = {
                // Native rendering opens a collection member at a time. The original
                // city's combined XSF includes every tile, so emit separate SFIL files.
                let filename = format!("s1_{suffix}_{ci:03}");
                let mut file = std::fs::File::create(out.join(format!("{filename}.xsf")))?;
                let mut file_header = header(b"SFIL", toc.stamp, 128);
                put(&mut file_header, 16, 128);
                file.write_all(&file_header)?;
                file.write_all(&blocks[k])?;
                (128, filename)
            };

            let mut m = vec![0; 104];
            m[..8].copy_from_slice(&new_id.to_be_bytes());
            source_links[k].push((old_id, old_parent, new_id));
            put(&mut m, 16, offset);
            put(&mut m, 20, blocks[k].len() as u32);
            put(&mut m, 24, block_counts[k]);
            m[28..28 + filename.len()].copy_from_slice(filename.as_bytes());
            m[92..100].copy_from_slice(&row[28..36]);
            maps[k].push(m);
            if let Some(c) = c {
                let i = space.collections.iter().position(|x| x.id == c.id).unwrap();
                let mut s = old_space[24 + i * 80..24 + (i + 1) * 80].to_vec();
                s[..8].copy_from_slice(&new_id.to_be_bytes());
                spaces[k].push(s);
            }
        }
        progress(5 + ((ci + 1) * 54 / ((old_cmap.len() - 32) / 40)) as u8);
    }

    for (k, suffix) in ["Sim", "Pres", "Tex"].iter().enumerate() {
        // A combined-bank parent only exists for stream kinds that kept its assets.
        // Format 2 identifies the compressed arenas written above.
        let ids: HashMap<_, _> = source_links[k]
            .iter()
            .map(|&(old, _, new)| (old, new))
            .collect();
        for (row, &(_, parent, _)) in maps[k].iter_mut().zip(&source_links[k]) {
            row[8..16].copy_from_slice(
                &ids.get(&parent)
                    .copied()
                    .unwrap_or(0xe171_e1ab_fedb_69ed)
                    .to_be_bytes(),
            );
        }

        let mut m = header(b"CMAP", toc.stamp, 32);
        put(&mut m, 16, maps[k].len() as u32);
        put(&mut m, 20, 2);
        for r in &maps[k] {
            m.extend(r)
        }
        CollectionMap::parse(&m)?;
        std::fs::write(out.join(format!("{world}_{suffix}.xsm")), m)?;
        let mut s = header(b"CSPA", toc.stamp, 24);
        put(&mut s, 16, spaces[k].len() as u32);
        for r in &spaces[k] {
            s.extend(r)
        }
        CollectionSpace::parse(&s)?;
        std::fs::write(out.join(format!("{world}_{suffix}.xss")), s)?;
        let mut t = header(b"ATOC", toc.stamp, 24);
        put(&mut t, 16, asset_rows[k].len() as u32);
        for r in asset_rows[k].values() {
            t.extend(r)
        }
        AssetToc::parse(&t)?;
        std::fs::write(out.join(format!("{world}_{suffix}.xst")), t)?;
    }
    let locations = host_path::read(&stream.join(format!("{original}.loc")))?;
    std::fs::write(out.join(format!("{world}_Sim.loc")), &locations)?;
    skate2_formats::location::LocationTable::parse(&locations)?;
    Ok(())
}
