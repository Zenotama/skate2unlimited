use super::Result;
use skate2_formats::{
    collision::ClusteredMesh,
    pegasus::{INSTANCE_DATA_TYPE_ID, InstanceData},
    rw4::Arena,
};
pub(crate) type Ground = Vec<(ClusteredMesh, Vec<u8>)>;
pub(crate) fn spawn_footprint(ground: &Ground, [x, y, z]: [f32; 3]) -> Option<[f32; 3]> {
    for distance in [0., 0.5, 1., 2., 3., 4., 6., 8.] {
        for (dx, dz) in [
            (0., 0.),
            (1., 0.),
            (-1., 0.),
            (0., 1.),
            (0., -1.),
            (1., 1.),
            (-1., 1.),
            (1., -1.),
            (-1., -1.),
        ] {
            if distance > 0. && dx == 0. && dz == 0. {
                continue;
            }
            let x = x + dx * distance;
            let z = z + dz * distance;
            let top = y + 1.25;
            let Ok((height, _)) = floor(ground, x, z, top) else {
                continue;
            };
            if (height - y).abs() > 2.0 {
                continue;
            }
            let clear = [-0.45, 0., 0.45].into_iter().all(|dx| {
                [-0.45, 0., 0.45].into_iter().all(|dz| {
                    floor(ground, x + dx, z + dz, top)
                        .is_ok_and(|(surface, up)| up > 0.9 && (surface - height).abs() <= 0.19)
                })
            });
            if clear {
                return Some([x, height + 0.02, z]);
            }
        }
    }
    None
}

pub(crate) fn add_ground(
    arena: &Arena,
    resources: &[Vec<u8>; 5],
    ground: &mut Ground,
) -> Result<()> {
    let mut world_space = false;
    for entry in arena
        .dictionary
        .iter()
        .filter(|entry| entry.type_id == INSTANCE_DATA_TYPE_ID)
    {
        let bytes = arena
            .object_bytes(resources, entry)
            .ok_or("instance range")?;
        world_space |= InstanceData::parse(bytes)?
            .instances
            .iter()
            .any(|instance| {
                instance.collision_model.is_some()
                    && instance.transform
                        == [
                            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
                        ]
            });
    }
    if world_space {
        for entry in arena
            .dictionary
            .iter()
            .filter(|entry| entry.type_id == 0x0008_0006)
        {
            let bytes = arena.object_bytes(resources, entry).ok_or("mesh range")?;
            ground.push((ClusteredMesh::parse(bytes)?, bytes.to_vec()));
        }
    }
    Ok(())
}

fn floor(ground: &[(ClusteredMesh, Vec<u8>)], x: f32, z: f32, top: f32) -> Result<(f32, f32)> {
    let mut best: Option<(f32, f32)> = None;
    for (mesh, bytes) in ground {
        for hit in mesh.thin_segment_intersections(bytes, [x, top, z], [x, top - 200., z])? {
            let p = hit.intersection.position;
            if best.is_none_or(|other| p[1] > other.0) {
                best = Some((p[1], hit.intersection.normal[1]));
            }
        }
    }
    best.ok_or_else(|| format!("no collision under {x}, {z}").into())
}
