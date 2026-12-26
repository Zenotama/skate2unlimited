//! Build the gate variants and leave shared navigation owned by the Sim bank.

use super::Result;
use crate::skate1_import::{attrib_db::AttribDb, refpack_encode};
use skate2_formats::{
    mount::MountSet,
    pegasus::{
        DMO_DATA_TYPE_ID, INSTANCE_DATA_TYPE_ID, InstanceData, TABLE_OF_CONTENTS_TYPE_ID,
        TableOfContents,
    },
    rw4::Arena,
    stream::{CollectionMap, CollectionPayload, MAX_COLLECTION_ASSET_STRIDE, decode_arena},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const CHALLENGES: u64 = 0x8876_e0b5_5674_0e36;
const UNLOCKABLE_LOCATIONS: u64 = 0xbc5f_68b2_ae65_f212;
const GATE_FIELDS: [(u64, bool); 2] = [
    (0xb01e_ffde_4f11_cfdb, false),
    (0x3ac9_e466_2b46_7541, true),
];
const NAV_MESH: u32 = 0x00eb_0022;

fn get(bytes: &[u8], offset: usize) -> usize {
    u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize
}

fn put(bytes: &mut [u8], offset: usize, value: usize) -> Result<()> {
    bytes[offset..offset + 4].copy_from_slice(&u32::try_from(value)?.to_be_bytes());
    Ok(())
}

fn original_gates(source: &Path) -> Result<BTreeMap<u64, bool>> {
    let mut mounts = MountSet::new();
    mounts.set_loose_root(source);
    let vault = AttribDb::load(&mounts, &["data/db/skater.vlt"])?;
    let mut gates = BTreeMap::new();
    for key in vault.leaf_collections(CHALLENGES) {
        let mut parent = key;
        while parent != 0 && parent != UNLOCKABLE_LOCATIONS {
            parent = vault.parent(CHALLENGES, parent).unwrap_or(0);
        }
        if parent == 0 {
            continue;
        }
        for (field, open) in GATE_FIELDS {
            let Some(values) = vault.attribute(CHALLENGES, key, field) else {
                continue;
            };
            for i in 0..values.len() {
                let bytes = values
                    .value_bytes(i)
                    .ok_or("Gate reference data is missing")?;
                let id = u64::from_be_bytes(bytes[8..16].try_into()?);
                if id != 0
                    && gates
                        .insert(id, open)
                        .is_some_and(|previous| previous != open)
                {
                    return Err(format!("Conflicting gate states for {id:016x}").into());
                }
            }
        }
    }
    Ok(gates)
}

fn filter_gates(
    bytes: &mut [u8],
    authored: &InstanceData,
    gates: &BTreeMap<u64, bool>,
    open: bool,
    collision_only: bool,
) -> Result<()> {
    let start = authored.instances_offset as usize;
    let mut count = 0;
    for (index, instance) in authored.instances.iter().enumerate() {
        let gate_state = gates.get(&instance.local_guid).copied();
        if gate_state.is_some_and(|state| state != open) {
            continue;
        }
        if index != count {
            bytes.copy_within(
                start + index * 160..start + (index + 1) * 160,
                start + count * 160,
            );
        }
        if gate_state.is_some() && collision_only {
            // The matching Pres instance owns the gate's visible mesh. Stock
            // simulation skips environment records with both mesh references.
            let render_model = start + count * 160 + 128;
            put(bytes, render_model, 0)?;
        }
        count += 1;
    }
    bytes[start + count * 160..start + authored.instances.len() * 160].fill(0);
    put(bytes, 4, count)?;
    if InstanceData::parse(bytes)?.instances.len() != count {
        return Err("Gate instance roundtrip".into());
    }
    Ok(())
}

fn filter_navigation(
    bytes: &mut [u8],
    toc: &TableOfContents,
    duplicates: &BTreeSet<u64>,
) -> Result<usize> {
    let rows = get(bytes, 4);
    let types = get(bytes, 16);
    let kept: Vec<_> = toc
        .entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.object_type != NAV_MESH || !duplicates.contains(&entry.guid))
        .collect();
    for (new, &(old, _)) in kept.iter().enumerate() {
        if old != new {
            bytes.copy_within(rows + old * 24..rows + (old + 1) * 24, rows + new * 24);
        }
    }
    bytes[rows + kept.len() * 24..rows + toc.entries.len() * 24].fill(0);
    let mut type_count = 0;
    for ty in &toc.type_map {
        let Some(index) = kept
            .iter()
            .position(|(_, entry)| entry.object_type == ty.object_type)
        else {
            continue;
        };
        put(bytes, types + type_count * 8, ty.object_type as usize)?;
        put(bytes, types + type_count * 8 + 4, index)?;
        type_count += 1;
    }
    bytes[types + type_count * 8..types + toc.type_map.len() * 8].fill(0);
    put(bytes, 0, kept.len())?;
    put(bytes, 12, type_count)?;
    let validated = TableOfContents::parse(bytes)?;
    if !validated
        .entries
        .iter()
        .eq(kept.iter().map(|(_, entry)| *entry))
    {
        return Err("Navigation TOC roundtrip".into());
    }
    Ok(toc.entries.len() - kept.len())
}

fn encode(resources: &[Vec<u8>; 5], old: &[u8], new: &BTreeSet<usize>) -> Result<Vec<u8>> {
    let mut out = old[..80].to_vec();
    let mut offset = 80;
    for (i, resource) in resources.iter().enumerate() {
        let size = get(old, i * 16 + 4);
        if new.contains(&i) {
            let packed = refpack_encode::compress(resource)?;
            let compressed = packed.len() < resource.len();
            let data = if compressed { &packed } else { resource };
            put(&mut out, i * 16 + 4, data.len())?;
            put(&mut out, i * 16 + 8, usize::from(compressed))?;
            out.extend_from_slice(data);
        } else {
            out.extend_from_slice(&old[offset..offset + size]);
        }
        offset += size;
    }
    if decode_arena(&out)?.resources != *resources {
        return Err("City collection resource roundtrip".into());
    }
    Ok(out)
}

pub(super) fn prepare(source: &Path, work: &Path) -> Result<(BTreeMap<String, Vec<u8>>, Vec<u8>)> {
    let gates = original_gates(source)?;
    let mut overrides = BTreeMap::new();
    let mut sim_nav = BTreeSet::new();
    let mut city_dmo_chunks = BTreeSet::new();
    let mut stripped = 0;
    for kind in ["Sim", "Pres"] {
        let mut matched = BTreeSet::new();
        let map_name = format!("S1_BAM_{kind}.xsm");
        let mut map_bytes = fs::read(work.join(&map_name))?;
        let map = CollectionMap::parse(&map_bytes)?;
        for (i, row) in map.collections.iter().enumerate() {
            let filename = format!("{}.xsf", row.filename);
            let file = fs::read(work.join(&filename))?;
            let start = row.payload_offset as usize;
            let bytes = &file[start..start + row.payload_size as usize];
            let blocks = CollectionPayload::parse(bytes, row.asset_count)?.assets;
            let mut open = file[..start].to_vec();
            let mut closed = open.clone();
            let mut gate_variant = false;
            let mut changed = false;
            for block in blocks {
                let payload = &bytes[block.data_range.clone()];
                let resources = decode_arena(payload)?.resources;
                let arena = Arena::parse(&resources)?;
                let mut updates = [BTreeSet::new(), BTreeSet::new()];
                let mut variants = None;
                for entry in &arena.dictionary {
                    let resource = entry.resource_index;
                    let range = entry.object_range.clone();
                    if entry.type_id == TABLE_OF_CONTENTS_TYPE_ID {
                        let toc = TableOfContents::parse(&resources[resource][range.clone()])?;
                        if kind == "Sim" {
                            sim_nav.extend(
                                toc.entries
                                    .iter()
                                    .filter(|e| e.object_type == NAV_MESH)
                                    .map(|e| e.guid),
                            );
                            city_dmo_chunks.extend(
                                toc.entries
                                    .iter()
                                    .filter(|e| e.object_type == DMO_DATA_TYPE_ID)
                                    .map(|e| e.guid),
                            );
                        } else if toc
                            .entries
                            .iter()
                            .any(|e| e.object_type == NAV_MESH && sim_nav.contains(&e.guid))
                        {
                            let variants = variants
                                .get_or_insert_with(|| [resources.clone(), resources.clone()]);
                            for (index, variant) in variants.iter_mut().enumerate() {
                                let removed = filter_navigation(
                                    &mut variant[resource][range.clone()],
                                    &toc,
                                    &sim_nav,
                                )?;
                                if index == 0 {
                                    stripped += removed;
                                }
                                updates[index].insert(resource);
                            }
                        }
                    } else if entry.type_id == INSTANCE_DATA_TYPE_ID {
                        let authored = InstanceData::parse(&resources[resource][range.clone()])?;
                        let keys: Vec<_> = authored
                            .instances
                            .iter()
                            .map(|item| item.local_guid)
                            .filter(|id| gates.contains_key(id))
                            .collect();
                        if keys.is_empty() {
                            continue;
                        }
                        matched.extend(keys);
                        gate_variant = true;
                        let variants =
                            variants.get_or_insert_with(|| [resources.clone(), resources.clone()]);
                        for (index, variant) in variants.iter_mut().enumerate() {
                            filter_gates(
                                &mut variant[resource][range.clone()],
                                &authored,
                                &gates,
                                index == 0,
                                kind == "Sim",
                            )?;
                            updates[index].insert(resource);
                        }
                    }
                }
                let header = &bytes[block.header_offset..block.data_range.start];
                let (encoded_open, encoded_closed);
                let (open_data, closed_data) = if let Some(variants) = variants {
                    changed = true;
                    encoded_open = encode(&variants[0], payload, &updates[0])?;
                    encoded_closed = encode(&variants[1], payload, &updates[1])?;
                    (encoded_open.as_slice(), encoded_closed.as_slice())
                } else {
                    (payload, payload)
                };
                let stride =
                    (header.len() + open_data.len().max(closed_data.len())).next_multiple_of(128);
                if stride > MAX_COLLECTION_ASSET_STRIDE as usize {
                    return Err("Expanded city collection stride is too large".into());
                }
                for (output, data) in [(&mut open, open_data), (&mut closed, closed_data)] {
                    let block_start = output.len();
                    output.extend_from_slice(header);
                    put(output, block_start + 8, data.len())?;
                    put(output, block_start + 16, stride)?;
                    output.extend_from_slice(data);
                    output.resize(block_start + stride, 0);
                }
            }
            if !changed {
                continue;
            }
            let length = open.len() - start;
            for stream in [&open, &closed] {
                CollectionPayload::parse(&stream[start..], row.asset_count)?;
            }
            put(&mut map_bytes, 32 + i * 104 + 20, length)?;
            if gate_variant {
                overrides.insert(format!("{filename}.closed"), closed);
            }
            overrides.insert(filename, open);
        }
        if matched.len() != gates.len() {
            return Err(format!(
                "{kind} stream matched {} of {} gate IDs",
                matched.len(),
                gates.len()
            )
            .into());
        }
        CollectionMap::parse(&map_bytes)?;
        overrides.insert(map_name, map_bytes);
    }
    if stripped == 0 {
        return Err("No duplicate Pres NavMesh records found".into());
    }
    println!(
        "City streams: {} gate IDs in each bank, {stripped} duplicate Pres NavMesh records removed",
        gates.len()
    );
    println!(
        "City streams: {} Skate 1 dynamic-object chunks",
        city_dmo_chunks.len()
    );
    Ok((
        overrides,
        city_dmo_chunks
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .collect(),
    ))
}
