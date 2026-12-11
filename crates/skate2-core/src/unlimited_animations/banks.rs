use super::Result;
use skate2_formats::andale::{
    AndaleAnimationController, AndaleClip, AndaleDatabase, AndaleRecord, PackedFastString,
};
use std::collections::{BTreeMap, BTreeSet};

const PACKED_NAME: usize = 24;
const HEADER_NAME: usize = 16;
const CLIP: u32 = 2;
const BLEND_SPACE: u32 = 6;
const PHASE_BLEND: u32 = 7;
const LOCOMOTION_GROUPS: [&str; 6] = ["al", "ar", "cpl", "cpr", "pal", "par"];

fn named<'a>(bank: &'a AndaleDatabase, kind: u32, name: &str) -> Result<&'a AndaleRecord> {
    bank.records
        .iter()
        .find(|r| r.header.data_type == kind && r.header.name.decode().is_ok_and(|key| key == name))
        .ok_or_else(|| format!("missing animation record {name}").into())
}

fn data<'a>(bytes: &'a [u8], record: &AndaleRecord) -> &'a [u8] {
    &bytes[record.offset..record.data_range.end]
}

fn put(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_be_bytes());
}

fn read(bytes: &[u8], at: usize) -> Result<usize> {
    Ok(u32::from_be_bytes(
        bytes
            .get(at..at + 4)
            .ok_or("invalid animation table offset")?
            .try_into()?,
    ) as usize)
}

fn finish(
    original: &[u8],
    bank: &AndaleDatabase,
    mut edits: BTreeMap<usize, Vec<u8>>,
    added: &[&[u8]],
) -> Result<Vec<u8>> {
    let first = bank.records.first().ok_or("empty animation bank")?.offset;
    let end = bank
        .records
        .last()
        .ok_or("empty animation bank")?
        .data_range
        .end;
    let mut merged = original[..first].to_vec();
    for record in &bank.records {
        if let Some(replacement) = edits.remove(&record.offset) {
            merged.extend(replacement);
        } else {
            merged.extend_from_slice(data(original, record));
        }
    }
    for record in added {
        merged.extend_from_slice(record);
    }
    if !edits.is_empty() {
        return Err("animation edit did not match a record boundary".into());
    }
    merged.extend_from_slice(&original[end..bank.file_header.size as usize]);
    let size = u32::try_from(merged.len())?;
    put(&mut merged, 0, size);
    Ok(merged)
}

pub(super) fn restore_pedestrian_taunt(original: &[u8], record: &[u8]) -> Result<Vec<u8>> {
    let bank = AndaleDatabase::parse(original)?;
    let merged = finish(original, &bank, BTreeMap::new(), &[record])?;
    let verified = AndaleDatabase::parse(&merged)?;
    let name = "npc_atck_taunt_n8_0_n";
    if verified.clips.len() != bank.clips.len() + 1
        || !verified.clips.iter().any(|clip| clip.name == name && clip.frame_count == 605.)
    {
        return Err("unexpected October pedestrian taunt".into());
    }
    Ok(merged)
}

fn name_at(bytes: &mut [u8], start: usize, name: &str) -> Result<()> {
    let field = bytes
        .get_mut(start..start + PACKED_NAME)
        .ok_or("animation name outside record")?;
    for (word, value) in field
        .chunks_exact_mut(4)
        .zip(PackedFastString::<6>::encode(name)?.words)
    {
        word.copy_from_slice(&value.to_be_bytes());
    }
    Ok(())
}

fn check_hierarchy(a: &AndaleDatabase, b: &AndaleDatabase) -> Result<()> {
    if a.hierarchy.bone_names != b.hierarchy.bone_names
        || a.hierarchy.parents != b.hierarchy.parents
        || !a
            .hierarchy
            .parts
            .iter()
            .map(|p| (&p.name, p.bone_offset, p.bone_count))
            .eq(b
                .hierarchy
                .parts
                .iter()
                .map(|p| (&p.name, p.bone_offset, p.bone_count)))
    {
        return Err("prototype and retail skeletons differ".into());
    }
    Ok(())
}

pub(super) type OffboardAliases = BTreeMap<[u32; 6], [u32; 6]>;

pub(super) fn live_offboard(
    original: &[u8],
    retail: &AndaleDatabase,
    beta: &[u8],
    prototype: &AndaleDatabase,
) -> Result<(Vec<u8>, OffboardAliases)> {
    let (mut edits, imports) = offboard_plan(original, retail, prototype)?;
    let records: Vec<_> = retail
        .records
        .iter()
        .filter_map(|record| edits.remove(&record.offset).map(|bytes| (record, bytes)))
        .chain(
            imports
                .into_iter()
                .map(|record| (record, data(beta, record).to_vec())),
        )
        .collect();
    let aliases = records
        .iter()
        .enumerate()
        .map(|(index, (record, _))| {
            let alias = PackedFastString::<6>::encode(&format!("s2oct_{index}"))?;
            if retail
                .records
                .iter()
                .any(|record| record.header.name == alias)
            {
                return Err("prototype animation alias conflicts with retail".into());
            }
            Ok((record.header.name.words, alias.words))
        })
        .collect::<Result<OffboardAliases>>()?;
    if aliases.len() != records.len() || !edits.is_empty() {
        return Err("unexpected duplicate off-board animations".into());
    }

    let mut appended = Vec::with_capacity(records.len());
    for (record, mut bytes) in records {
        let write_name = |bytes: &mut [u8], offset: usize, name: [u32; 6]| {
            for (i, word) in name.into_iter().enumerate() {
                put(bytes, offset + i * 4, word);
            }
        };
        write_name(&mut bytes, HEADER_NAME, aliases[&record.header.name.words]);
        let payload = record.data_range.start - record.offset;
        let children = match record.header.data_type {
            BLEND_SPACE => Some((payload + read(&bytes, payload + 4)?, read(&bytes, payload)?)),
            PHASE_BLEND => Some((payload + 36, read(&bytes, payload + 8)?)),
            _ => None,
        };
        if let Some((start, count)) = children {
            for offset in (start..start + count * PACKED_NAME).step_by(PACKED_NAME) {
                let mut words = [0; 6];
                for (i, word) in words.iter_mut().enumerate() {
                    *word = u32::try_from(read(&bytes, offset + i * 4)?)?;
                }
                if let Some(&alias) = aliases.get(&words) {
                    write_name(&mut bytes, offset, alias);
                }
            }
        }
        appended.push(bytes);
    }
    let bytes = finish(
        original,
        retail,
        BTreeMap::new(),
        &appended.iter().map(Vec::as_slice).collect::<Vec<_>>(),
    )?;
    AndaleDatabase::parse(&bytes)?;
    Ok((bytes, aliases))
}

type RecordEdits = BTreeMap<usize, Vec<u8>>;

fn offboard_plan<'a>(
    original: &[u8],
    retail: &AndaleDatabase,
    prototype: &'a AndaleDatabase,
) -> Result<(RecordEdits, Vec<&'a AndaleRecord>)> {
    check_hierarchy(retail, prototype)?;
    let mut edits = BTreeMap::new();
    let mut imports = BTreeSet::new();
    let mut blends = Vec::new();
    for suffix in LOCOMOTION_GROUPS {
        let stairs = format!("stairsdn{suffix}");
        let into_jump = format!("intojump{suffix}");
        let space = |db: &AndaleDatabase| {
            db.controllers
                .iter()
                .find_map(|controller| match controller {
                    AndaleAnimationController::BlendSpace(space) if space.name == stairs => {
                        Some(space.clone())
                    }
                    _ => None,
                })
                .ok_or("missing descent blend space")
        };
        let stock = space(retail)?;
        let early = space(prototype)?;
        let phase = prototype
            .controllers
            .iter()
            .find_map(|controller| match controller {
                AndaleAnimationController::PhaseBlend(phase) if phase.name == into_jump => {
                    Some(phase)
                }
                _ => None,
            })
            .ok_or("missing prototype drop-down blend")?;
        if phase.children.len() != 2 {
            return Err("expected two prototype drop-down variants".into());
        }

        let foot = if phase.children[0].contains("_lf_") {
            "_lf_"
        } else {
            "_rf_"
        };
        let drop_slot = stock
            .animation_names
            .iter()
            .position(|name| name.contains(foot) && name.ends_with("_ofb_run_dropdwn_short"))
            .ok_or("missing matching drop-down foot slot")?;
        let record = named(retail, BLEND_SPACE, &stairs)?;
        let mut patched = data(original, record).to_vec();
        let payload = record.data_range.start - record.offset;
        let table = payload + read(&patched, payload + 4)?;
        name_at(&mut patched, table + drop_slot * PACKED_NAME, &into_jump)?;
        blends.push(named(prototype, PHASE_BLEND, &into_jump)?);
        imports.extend(phase.children.iter().cloned());

        let beta_steps: Vec<_> = early
            .animation_names
            .iter()
            .filter(|name| name.ends_with("_bl_ofb_stairs_run_d_2step"))
            .collect();
        let stock_steps: Vec<_> = stock
            .animation_names
            .iter()
            .enumerate()
            .filter(|(_, name)| name.ends_with("_bl_ofb_stairs_run_d_2step"))
            .collect();
        // Keep the retail descent grid. Its three left-side step slots use
        // the prototype's corresponding step heights, with the missing end
        // variant occupying the nearest retail slot.
        let exclusive = |name: &str| !retail.clips.iter().any(|clip| clip.name == name);
        if stock_steps.len() != 3 || beta_steps.len() != 4 {
            return Err("unexpected stair blend slots".into());
        }
        let indices = if exclusive(beta_steps[0]) {
            [0, 2, 3]
        } else {
            [0, 1, 3]
        };
        for ((i, _), beta_index) in stock_steps.into_iter().zip(indices) {
            let child = beta_steps[beta_index];
            imports.insert(child.clone());
            name_at(&mut patched, table + i * PACKED_NAME, child)?;
        }
        edits.insert(record.offset, patched);
    }

    // Same transition names and event contracts as the retail command graph.
    // Sprint mounts retain their retail clip data and routes.
    imports.extend(
        [
            "ofb_mount_run_0_from_lf",
            "ofb_mount_run_0_from_rf",
            "ofb_mount_air_jlf_bs",
            "ofb_mount_air_jrf_bs",
        ]
        .map(str::to_owned),
    );
    let mut records = imports
        .iter()
        .map(|name| named(prototype, CLIP, name))
        .collect::<Result<Vec<_>>>()?;
    records.extend(blends);
    Ok((edits, records))
}

pub(super) fn gameplay_face(
    original: &[u8],
    retail: &AndaleDatabase,
    source_bytes: &[u8],
    face: &AndaleDatabase,
    clip: &AndaleClip,
) -> Result<Vec<u8>> {
    check_hierarchy(retail, face)?;
    let name = &retail
        .clips
        .first()
        .ok_or("missing retail face palette")?
        .name;
    let target = named(retail, CLIP, name)?;
    let mut replacement = data(source_bytes, named(face, CLIP, &clip.name)?).to_vec();
    name_at(&mut replacement, HEADER_NAME, name)?;
    finish(
        original,
        retail,
        BTreeMap::from([(target.offset, replacement)]),
        &[],
    )
}

const STANDARD_FACE_FRAME_COUNT: usize = 30;
const BETA_FACE_FRAME_COUNT: usize = 59;
// This palette count distinguishes the two retained CAC palettes from native
// face (30) and hand (61) commands in the stock x64 renderer.
const LIVE_FACE_FRAME_COUNT: usize = STANDARD_FACE_FRAME_COUNT + BETA_FACE_FRAME_COUNT;

pub(super) fn live_face(
    original: &[u8],
    retail: &AndaleDatabase,
    prototype: &AndaleDatabase,
    beta_clip: &AndaleClip,
) -> Result<Vec<u8>> {
    check_hierarchy(retail, prototype)?;
    let clip = retail.clips.first().ok_or("missing retail face palette")?;
    if !clip.attributes.is_empty()
        || clip.frame_count != STANDARD_FACE_FRAME_COUNT as f32
        || beta_clip.frame_count != BETA_FACE_FRAME_COUNT as f32
        || beta_clip.frames_per_second != clip.frames_per_second
        || beta_clip.base_speed != clip.base_speed
    {
        return Err("incompatible face palette timings".into());
    }
    let frames = (0..LIVE_FACE_FRAME_COUNT)
        .map(|frame| {
            if frame < STANDARD_FACE_FRAME_COUNT {
                clip.sample_raw_frame_sqt(&retail.hierarchy, frame)
            } else {
                beta_clip
                    .sample_raw_frame_sqt(&prototype.hierarchy, frame - STANDARD_FACE_FRAME_COUNT)
            }
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let record = named(retail, CLIP, &clip.name)?;
    let source = data(original, record);
    let payload = record.data_range.start - record.offset;
    let first_part = (clip
        .parts
        .first()
        .ok_or("missing face part")?
        .encoded_offset
        & 0x00ff_ffff) as usize;
    let mut replacement = source[..payload + first_part].to_vec();
    put(
        &mut replacement,
        payload + 36,
        (LIVE_FACE_FRAME_COUNT as f32).to_bits(),
    );
    for (index, (part, hierarchy)) in clip.parts.iter().zip(&retail.hierarchy.parts).enumerate() {
        let start = replacement.len() - payload;
        let encoded = (part.encoded_offset & 0xff00_0000) | u32::try_from(start)?;
        put(&mut replacement, payload + 56 + index * 4, encoded);
        let old = payload + (part.encoded_offset & 0x00ff_ffff) as usize;
        let data_start = part.compressed_data_offset as usize;
        let header = part.compression_header_offset as usize;
        let mut prefix = source[old..old + data_start].to_vec();
        let bones = hierarchy.bone_count as usize;
        let first_bone = hierarchy.bone_offset as usize;
        let mask = u32::MAX >> (32 - bones);
        let stride = bones * 40;
        put(&mut prefix, 4, u32::try_from(stride * frames.len())?);
        for (channel, mask) in [mask, 0, mask, 0, mask, 0].into_iter().enumerate() {
            put(&mut prefix, header + channel * 4, mask);
        }
        prefix[header + 24..header + 26].copy_from_slice(&u16::try_from(stride)?.to_be_bytes());
        prefix[header + 27..header + 29].fill(0);
        replacement.extend(prefix);
        for pose in &frames {
            for bone in &pose[first_bone..first_bone + bones] {
                replacement.extend(
                    bone.scale[..3]
                        .iter()
                        .chain(&bone.rotation)
                        .chain(&bone.translation[..3])
                        .flat_map(|value| value.to_be_bytes()),
                );
            }
        }
        replacement.resize(replacement.len().next_multiple_of(16), 0xcd);
    }
    let size = u32::try_from(replacement.len())?;
    put(&mut replacement, 0, size);
    let hybrid = finish(
        original,
        retail,
        BTreeMap::from([(record.offset, replacement)]),
        &[],
    )?;
    let parsed = AndaleDatabase::parse(&hybrid)?;
    for (index, frame) in frames.into_iter().enumerate() {
        if parsed.clips[0].sample_raw_frame_sqt(&parsed.hierarchy, index)? != frame {
            return Err("repacked face palette changed a pose".into());
        }
    }
    Ok(hybrid)
}

pub(super) fn editor(
    original: &[u8],
    retail: &AndaleDatabase,
    beta: &[u8],
    prototype: &AndaleDatabase,
) -> Result<Vec<u8>> {
    check_hierarchy(retail, prototype)?;
    let idle = named(retail, CLIP, "cas_stand")?;
    let mut idle_bytes = data(beta, named(prototype, CLIP, "cac_stand_neutral_idle")?).to_vec();
    name_at(&mut idle_bytes, HEADER_NAME, "cas_stand")?;
    finish(
        original,
        retail,
        BTreeMap::from([(idle.offset, idle_bytes)]),
        &[],
    )
}
