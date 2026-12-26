//! Convert the older ClusteredMesh allocation without changing its geometry.
use super::*;
use skate2_formats::collision::{ClusteredMesh, KdLeafRange};
fn u(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(b[at..at + 4].try_into().unwrap())
}
fn put(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_be_bytes());
}
pub fn convert(old: &[u8], resource_base: u32) -> Result<Vec<u8>> {
    if old.len() < 96 {
        return Err("S1 collision header truncated".into());
    }
    let mut b = old.to_vec();
    for (dst, src) in [
        (56, 72),
        (60, 80),
        (64, 56),
        (68, 60),
        (72, 64),
        (76, 68),
        (80, 76),
    ] {
        b[dst..dst + 4].copy_from_slice(&old[src..src + 4]);
    }
    b[62] = old[88];
    b[63] = old[87];
    let kd = u(old, 48)
        .checked_sub(resource_base)
        .ok_or("S1 KD pointer precedes mesh")?;
    let table = u(old, 52)
        .checked_sub(resource_base)
        .ok_or("S1 cluster table precedes mesh")?;
    put(&mut b, 48, kd);
    put(&mut b, 52, table);
    let at = kd as usize;
    if at + 48 > b.len() {
        return Err("S1 KD pointer outside allocation".into());
    }
    let branch = u(old, at)
        .checked_sub(resource_base)
        .ok_or("S1 branch pointer precedes mesh")?
        .checked_add(kd)
        .ok_or("S1 branch overflow")?;
    put(&mut b, at, branch);
    let m = ClusteredMesh::parse(&b)?;
    let offsets = m.cluster_offsets(&b)?;
    for (i, &offset) in offsets.iter().enumerate() {
        let at = offset as usize;
        let end = offsets.get(i + 1).copied().unwrap_or(b.len() as u32) as usize;
        if at + 16 > end || end > b.len() {
            return Err("S1 cluster allocation bounds".into());
        }
        let size = u16::try_from(end - at)?;
        let vertex = b[at + 8];
        let normal = b[at + 9];
        let compression = b[at + 10];
        b[at + 8..at + 10].copy_from_slice(&size.to_be_bytes());
        b[at + 10] = vertex;
        b[at + 11] = normal;
        b[at + 12] = compression;
    }
    Ok(b)
}
pub fn validate(b: &[u8]) -> Result<serde_json::Value> {
    let m = ClusteredMesh::parse(b)?;
    let tree = m.kd_tree(b)?;
    let nodes = tree.branch_nodes(b)?;
    let clusters = m.clusters(b)?;
    let mut units = 0;
    let mut triangles = 0;
    let mut outside = 0;
    for (i, c) in clusters.iter().enumerate() {
        units += c.units(&m)?.len();
        let ts = m.triangles_for_leaf_ranges(
            b,
            &[KdLeafRange {
                encoded_start: (i as u32)
                    << if m.maximum_cluster_count <= 0x10000 {
                        16
                    } else {
                        20
                    },
                unit_count: c.unit_count as u32,
            }],
        )?;
        for t in &ts {
            for v in t.vertices {
                if (0..3).any(|j| {
                    !v[j].is_finite()
                        || v[j] < m.bounding_box_min[j] - 0.1
                        || v[j] > m.bounding_box_max[j] + 0.1
                }) {
                    outside += 1;
                }
            }
        }
        triangles += ts.len();
    }
    if units != m.unit_count as usize {
        return Err(format!("S1 collision unit count {units} != {}", m.unit_count).into());
    }
    if outside > 0 {
        return Err(format!("S1 collision has {outside} vertices outside bounds").into());
    }
    // Exercise the same KD broad phase and one-sided triangle test used by the game.
    let mut ray_hits = 0;
    for x in 0..5 {
        for z in 0..5 {
            let x = m.bounding_box_min[0]
                + (m.bounding_box_max[0] - m.bounding_box_min[0]) * (x as f32 + 0.5) / 5.;
            let z = m.bounding_box_min[2]
                + (m.bounding_box_max[2] - m.bounding_box_min[2]) * (z as f32 + 0.5) / 5.;
            ray_hits += m
                .thin_segment_intersections(
                    b,
                    [x, m.bounding_box_max[1] + 1., z],
                    [x, m.bounding_box_min[1] - 1., z],
                )?
                .len();
        }
    }
    Ok(
        json!({"clusters":clusters.len(),"units":units,"triangles":triangles,"branches":nodes.len(),"downward_ray_hits":ray_hits}),
    )
}
