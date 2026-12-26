//! Translate Skate's recorded ambient routes and pedestrian grid to Skate 2 layouts.
use super::Result;
use skate2_formats::ai_path::AiPathData;

pub(crate) const NAV_MESH: u32 = 0x00eb_0012;
pub(crate) const NAV_MESH_2: u32 = 0x00eb_0022;
pub(crate) const RAIN: u32 = 0x00eb_0013;
pub(crate) const AI_PATH: u32 = 0x00eb_0014;

fn read(bytes: &[u8], at: usize, size: usize) -> Result<&[u8]> {
    bytes
        .get(at..at + size)
        .ok_or_else(|| format!("Skate navigation record at {at:#x}").into())
}

fn word(bytes: &[u8], at: usize) -> Result<usize> {
    Ok(u32::from_be_bytes(read(bytes, at, 4)?.try_into()?) as usize)
}

fn put(bytes: &mut [u8], at: usize, value: usize) -> Result<()> {
    bytes[at..at + 4].copy_from_slice(&u32::try_from(value)?.to_be_bytes());
    Ok(())
}

fn half_indices(src: &[u8], dst: &mut [u8], count: usize) -> Result<()> {
    for i in 0..count {
        let index = u16::from_be_bytes(read(src, i * 2, 2)?.try_into()?);
        let word = if index == u16::MAX {
            u32::MAX
        } else {
            u32::from(index)
        };
        dst[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    Ok(())
}

/// Retain the old 128 m grid's authored vertices, edge directions,
/// walk costs and lookup objects. Its neighbour queries stop at tile borders.
pub(crate) fn nav_mesh(bytes: &[u8]) -> Result<Vec<u8>> {
    let n = word(bytes, 0x14)?;
    if !(1..=128).contains(&n) {
        return Err("unexpected Skate navigation grid dimensions".into());
    }
    let counts = [(n + 1).pow(2), (3 * n + 2) * n, 2 * n * n];
    let offsets = [
        0x70,
        0x70 + counts[0] * 12,
        0x70 + counts[0] * 12 + counts[1] * 44,
    ];
    let mut output = vec![0; offsets[2] + counts[2] * 56];
    for i in 0..3 {
        put(&mut output, 0x50 + i * 4, counts[i])?;
        put(&mut output, 0x5c + i * 4, offsets[i])?;
    }
    output[0x68..0x70].copy_from_slice(read(bytes, 0x24, 8)?);
    let points = read(bytes, word(bytes, 0x18)?, counts[0] * 12)?;
    output[offsets[0]..offsets[1]].copy_from_slice(points);
    let mut minimum = [f32::INFINITY; 3];
    let mut maximum = [f32::NEG_INFINITY; 3];
    for point in points.chunks_exact(12) {
        for axis in 0..3 {
            let value = f32::from_bits(word(point, axis * 4)? as u32);
            if !value.is_finite() {
                return Err("nonfinite Skate navigation vertex".into());
            }
            minimum[axis] = minimum[axis].min(value);
            maximum[axis] = maximum[axis].max(value);
        }
    }
    for (at, bounds) in [(0x30, minimum), (0x40, maximum)] {
        for (axis, value) in bounds.into_iter().enumerate() {
            output[at + axis * 4..at + axis * 4 + 4].copy_from_slice(&value.to_be_bytes());
        }
    }
    let source_edges = read(bytes, word(bytes, 0x1c)?, counts[1] * 36)?;
    for (source, target) in source_edges
        .chunks_exact(36)
        .zip(output[offsets[1]..offsets[2]].chunks_exact_mut(44))
    {
        half_indices(source, target, 4)?;
        target[16..44].copy_from_slice(&source[8..36]);
    }
    let source_cells = read(bytes, word(bytes, 0x20)?, counts[2] * 36)?;
    for (source, target) in source_cells
        .chunks_exact(36)
        .zip(output[offsets[2]..].chunks_exact_mut(56))
    {
        half_indices(source, target, 9)?;
        target[36..52].copy_from_slice(&source[20..36]);
    }
    Ok(output)
}

/// Keep the original ambient path IDs, timing, positions and branch topology.
/// Skate 2 picks its own skating recipes. Translate valid jumps to its ollie
/// and leave ground trick scoring to the sequel's physics.
pub(crate) fn ambient_paths(bytes: &[u8]) -> Result<Vec<u8>> {
    let count = word(bytes, 0)?;
    let offset = word(bytes, 4)?;
    let records = read(bytes, offset, count * 80)?;
    let old = records
        .chunks_exact(80)
        .enumerate()
        .filter(|(_, path)| path[0] == 0)
        .collect::<Vec<_>>();
    let mut out = vec![0; 16 + old.len() * 96];
    put(&mut out, 0, old.len())?;
    put(&mut out, 4, 16)?;
    for (index, (old_index, header)) in old.into_iter().enumerate() {
        let source = offset + old_index * 80;
        let at = 16 + index * 96;
        out[at..at + 32].copy_from_slice(&header[32..64]);
        out[at + 32..at + 48].copy_from_slice(&header[..16]);
        out[at + 72..at + 80].fill(u8::MAX);
        let count = word(header, 20)?;
        let old_nodes = source + word(header, 16)?;
        let new_nodes = out.len();
        put(&mut out, at + 48, new_nodes - at)?;
        put(&mut out, at + 52, count)?;
        out.resize(new_nodes + count * 44, 0);
        let mut airborne = false;
        for i in 0..count {
            let from = old_nodes + i * 40;
            let to = new_nodes + i * 44;
            let node = read(bytes, from, 40)?;
            out[to..to + 32].copy_from_slice(&node[..32]);
            out[to + 36..to + 39].copy_from_slice(&[node[36], node[37], node[37]]);
            let event = node[38];
            let extended = word(node, 32)?;
            if matches!(event, 1 | 4) && extended != 0 {
                let data = read(bytes, from + extended, 56)?;
                if data[55] & 1 != 0 {
                    let record = out.len();
                    if word(&out, at + 56)? == 0 {
                        put(&mut out, at + 56, record - at)?;
                    }
                    put(&mut out, to + 32, record - to)?;
                    out.extend_from_slice(&data[..24]);
                    out.extend_from_slice(&data[36..48]);
                    out.extend_from_slice(&[0, 128, 0, 1]);
                    out[to + 39] = event;
                    airborne = true;
                }
            } else if matches!(event, 2 | 3) {
                if airborne {
                    out[to + 39] = event;
                }
                airborne = false;
            }
            out[to + 40] = (node[39] & 3) | (u8::from(airborne) << 2);
        }
        let groups = word(header, 72)?;
        if groups == 0 {
            continue;
        }
        let old_groups = source + word(header, 68)?;
        let new_groups = out.len();
        put(&mut out, at + 60, new_groups - at)?;
        put(&mut out, at + 64, groups)?;
        out.resize(new_groups + groups * 12, 0);
        for i in 0..groups {
            let from = old_groups + i * 12;
            let to = new_groups + i * 12;
            let group = read(bytes, from, 12)?;
            let count = word(group, 4)?;
            let branches = read(bytes, from + word(group, 0)?, count * 24)?;
            let start = out.len();
            out[to + 8..to + 12].copy_from_slice(&group[8..12]);
            let mut written = 0;
            for branch in branches.chunks_exact(24).filter(|branch| branch[0] == 0) {
                out.extend_from_slice(branch);
                written += 1;
            }
            if written != 0 {
                put(&mut out, to, start - to)?;
                put(&mut out, to + 4, written)?;
            }
        }
    }
    let _ = AiPathData::parse(&out)?;
    Ok(out)
}
