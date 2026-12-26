//! Survey corresponding landing surfaces in the two retail simulation streams.
use super::{
    Result,
    skate2_beta_world::{Ground, add_ground},
};
use skate2_formats::{
    collision::{thin_segment_triangle_intersection, triangle_aabb_overlap},
    mount::MountedBig,
    rw4::Arena,
    stream::{CollectionMap, CollectionPayload, CollectionSpace, decode_arena},
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::Path,
};

const CELL: f32 = 2.0;
const BIN: f32 = 8.0;
const HEIGHT_DIFFERENCE: f32 = 0.38;
const ATLAS: &str = r"data\skate1\time_travel.bin";
const LANDMARKS: &str = r"data\skate1\time_travel_landmarks.bin";
type Grid = (i16, i16);
type Terrain = HashMap<Grid, Vec<Triangle>>;
type Floors = BTreeMap<Grid, Vec<[f32; 4]>>;
struct Triangle {
    vertices: [[f32; 3]; 3],
    lo: [f32; 3],
    hi: [f32; 3],
}

fn grid(x: f32, z: f32, size: f32) -> Grid {
    ((x / size).floor() as i16, (z / size).floor() as i16)
}

fn add_triangle(bins: &mut Terrain, vertices: [[f32; 3]; 3]) {
    let bounds = |axis, take: fn(f32, f32) -> f32, start| {
        vertices.iter().map(|point| point[axis]).fold(start, take)
    };
    let lo = std::array::from_fn(|axis| bounds(axis, f32::min, f32::INFINITY));
    let hi = std::array::from_fn(|axis| bounds(axis, f32::max, f32::NEG_INFINITY));
    if !lo
        .iter()
        .chain(&hi)
        .all(|v| v.is_finite() && v.abs() < 8192.)
    {
        return;
    }
    let a = grid(lo[0], lo[2], BIN);
    let b = grid(hi[0], hi[2], BIN);
    for x in a.0..=b.0 {
        for z in a.1..=b.1 {
            bins.entry((x, z))
                .or_default()
                .push(Triangle { vertices, lo, hi });
        }
    }
}

fn terrain(
    world: &str,
    read: impl Fn(&str, Option<std::ops::Range<u64>>) -> Result<Vec<u8>>,
) -> Result<Terrain> {
    let prefix = format!(r"data\content\world\stream\{world}");
    let space = CollectionSpace::parse(&read(&format!(r"{prefix}\{world}_Sim.xss"), None)?)?;
    let map = CollectionMap::parse(&read(&format!(r"{prefix}\{world}_Sim.xsm"), None)?)?;
    let near: BTreeSet<_> = space
        .collections
        .iter()
        .filter(|row| row.lod == 0)
        .map(|row| row.id)
        .collect();
    let mut ground = Ground::new();
    for row in map.collections.iter().filter(|row| near.contains(&row.id)) {
        let path = format!(r"{prefix}\{}.xsf", row.filename);
        let offset = u64::from(row.payload_offset);
        let payload = read(&path, Some(offset..offset + u64::from(row.payload_size)))?;
        for block in CollectionPayload::parse(&payload, row.asset_count)?.assets {
            let resources = decode_arena(&payload[block.data_range])?.resources;
            let arena = Arena::parse(&resources)?;
            add_ground(&arena, &resources, &mut ground)?;
        }
    }
    if ground.is_empty() {
        return Err(format!("{world} has no near collision meshes").into());
    }
    println!("{world}: {} near collision meshes", ground.len());
    let mut bins = Terrain::new();
    for (mesh, bytes) in ground {
        let tree = mesh.kd_tree(&bytes)?;
        let [lx, ly, lz, _] = mesh.bounding_box_min;
        let [hx, hy, hz, _] = mesh.bounding_box_max;
        let ranges = tree.leaf_ranges_for_aabb(&bytes, [lx, ly, lz], [hx, hy, hz])?;
        for face in mesh.triangles_for_leaf_ranges(&bytes, &ranges)? {
            add_triangle(&mut bins, face.vertices);
        }
    }
    Ok(bins)
}

fn surfaces(terrain: &Terrain, x: f32, z: f32, [top, bottom]: [f32; 2]) -> Vec<(f32, f32)> {
    let mut hits = Vec::new();
    if let Some(triangles) = terrain.get(&grid(x, z, BIN)) {
        for &Triangle { vertices, lo, hi } in triangles {
            if x < lo[0] || x > hi[0] || z < lo[2] || z > hi[2] || top < lo[1] || bottom > hi[1] {
                continue;
            }
            if let Some(hit) =
                thin_segment_triangle_intersection([x, top, z], [0., bottom - top, 0.], vertices)
            {
                hits.push((hit.position[1], hit.normal[1]));
            }
        }
    }
    hits.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    hits
}

fn footprint(terrain: &Terrain, x: f32, z: f32, height: f32) -> Option<[f32; 2]> {
    let mut min = height;
    let mut max = height;
    for (dx, dz) in [
        (-1.4, -1.4),
        (0., -1.4),
        (1.4, -1.4),
        (-1.4, 0.),
        (1.4, 0.),
        (-1.4, 1.4),
        (0., 1.4),
        (1.4, 1.4),
    ] {
        let hits = surfaces(terrain, x + dx, z + dz, [height + 1.95, height - 0.4]);
        let &(floor, normal) = hits.first()?;
        if (floor - height).abs() > 0.28 || normal < 0.91 {
            return None;
        }
        min = min.min(floor);
        max = max.max(floor);
    }
    Some([min, max])
}

fn clear_above(terrain: &Terrain, x: f32, z: f32, floor_max: f32) -> bool {
    let lo = [x - 1.4, floor_max + 0.12, z - 1.4];
    let hi = [x + 1.4, floor_max + 1.95, z + 1.4];
    let a = grid(lo[0], lo[2], BIN);
    let b = grid(hi[0], hi[2], BIN);
    !(a.0..=b.0).any(|ix| {
        (a.1..=b.1).any(|iz| {
            terrain.get(&(ix, iz)).is_some_and(|triangles| {
                triangles.iter().any(|triangle| {
                    (0..3)
                        .all(|axis| lo[axis] <= triangle.hi[axis] && hi[axis] >= triangle.lo[axis])
                        && triangle_aabb_overlap(lo, hi, triangle.vertices)
                })
            })
        })
    })
}

pub(super) fn survey(
    read: impl Fn(&str, Option<std::ops::Range<u64>>) -> Result<Vec<u8>>,
    stock: &Path,
) -> Result<[(&'static str, Vec<u8>); 2]> {
    let one = terrain("S1_BAM", read)?;
    let stock = MountedBig::open(stock.join("data/content/worldbam.big"), false)?;
    let two = terrain("BAM", |path, range| {
        Ok(match range {
            Some(span) => stock.read_path_range(path, span)?.bytes,
            None => stock.read_path(path)?,
        })
    })?;
    paired(one, two)
}

pub(super) fn native(mounts: &skate2_formats::mount::MountSet) -> Result<[(&'static str, Vec<u8>); 2]> {
    let read = |path: &str, range| -> Result<Vec<u8>> {
        Ok(match range {
            Some(span) => mounts.read_path_range(path, span)?.bytes,
            None => mounts.read_path(path)?,
        })
    };
    paired(terrain(skate2_formats::skate1_stream::WORLD, read)?, terrain("BAM", read)?)
}

fn paired(one: Terrain, two: Terrain) -> Result<[(&'static str, Vec<u8>); 2]> {
    let bins: Vec<_> = one
        .keys()
        .filter(|key| two.contains_key(key))
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let workers = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(12);
    println!(
        "Surveying {} shared collision bins across {workers} workers",
        bins.len()
    );
    let cells = std::thread::scope(|scope| -> Result<Floors> {
        let workers = bins
            .chunks(bins.len().div_ceil(workers).max(1))
            .map(|batch| {
                let (one, two) = (&one, &two);
                scope.spawn(move || paired_cells(batch, one, two))
            })
            .collect::<Vec<_>>();
        let mut all = BTreeMap::new();
        for worker in workers {
            all.extend(
                worker
                    .join()
                    .map_err(|_| "collision survey worker panicked")?,
            );
        }
        Ok(all)
    })?;
    if cells.is_empty() {
        return Err("no compatible collision cells in the two cities".into());
    }
    Ok([
        (ATLAS, encode_floors(cells)),
        (LANDMARKS, landmarks(&one, &two)?),
    ])
}

fn encode_floors(cells: Floors) -> Vec<u8> {
    let mut bytes = b"STT1".to_vec();
    bytes.extend_from_slice(&(cells.len() as u32).to_le_bytes());
    for ((x, z), floors) in cells {
        bytes.extend_from_slice(&x.to_le_bytes());
        bytes.extend_from_slice(&z.to_le_bytes());
        bytes.extend_from_slice(&(floors.len() as u16).to_le_bytes());
        for floor in floors {
            for height in floor {
                bytes.extend_from_slice(&height.to_le_bytes());
            }
        }
    }
    bytes
}

fn paired_cells(bins: &[Grid], one: &Terrain, two: &Terrain) -> Floors {
    let side = (BIN / CELL) as i16;
    let mut cells = BTreeMap::new();
    for &(bx, bz) in bins {
        for ix in bx * side..(bx + 1) * side {
            for iz in bz * side..(bz + 1) * side {
                let x = (f32::from(ix) + 0.5) * CELL;
                let z = (f32::from(iz) + 0.5) * CELL;
                let one_hits = surfaces(one, x, z, [420., -130.]);
                if one_hits.is_empty() {
                    continue;
                }
                let two_hits = surfaces(two, x, z, [420., -130.]);
                let mut floors = Vec::new();
                for (y1, n1) in one_hits {
                    if n1 < 0.91
                        || floors
                            .iter()
                            .any(|prev: &[f32; 4]| (prev[1] - y1).abs() < 0.5)
                    {
                        continue;
                    }
                    let Some(&(y2, _)) = two_hits
                        .iter()
                        .find(|&&(y2, n2)| n2 >= 0.91 && (y2 - y1).abs() <= HEIGHT_DIFFERENCE)
                    else {
                        continue;
                    };
                    let Some([lo1, hi1]) = footprint(one, x, z, y1) else {
                        continue;
                    };
                    let Some([lo2, hi2]) = footprint(two, x, z, y2) else {
                        continue;
                    };
                    if (hi1 - lo2).abs().max((hi2 - lo1).abs()) <= HEIGHT_DIFFERENCE
                        && clear_above(one, x, z, hi1)
                        && clear_above(two, x, z, hi2)
                    {
                        floors.push([lo1, hi1, lo2, hi2]);
                    }
                }
                if !floors.is_empty() {
                    cells.insert((ix, iz), floors);
                }
            }
        }
    }
    cells
}

fn local_terrain(
    terrain: &Terrain,
    [ox, oy, oz]: [f32; 3],
    [cos, sin]: [f32; 2],
    radius: f32,
) -> Terrain {
    let extent = (radius + 4.) * (cos.abs() + sin.abs());
    let mut local = Terrain::new();
    for (&bin, triangles) in terrain {
        for triangle in triangles {
            let [lx, _, lz] = triangle.lo;
            let [hx, _, hz] = triangle.hi;
            if bin != grid(lx, lz, BIN)
                || lx > ox + extent
                || hx < ox - extent
                || lz > oz + extent
                || hz < oz - extent
            {
                continue;
            }
            add_triangle(
                &mut local,
                triangle.vertices.map(|[x, y, z]| {
                    let (x, z) = (x - ox, z - oz);
                    [cos * x + sin * z, y - oy, cos * z - sin * x]
                }),
            );
        }
    }
    local
}

fn landmarks(skate1: &Terrain, skate2: &Terrain) -> Result<Vec<u8>> {
    // These origins and rotations were measured from corresponding Sim collision triangles.
    // In each pair, the first origin is in Skate 1 and the second is its equivalent in Skate 2.
    let sites = [
        (
            "Mega Compound",
            [-139.54562, 142.53702, -972.48065],
            [1142.6744, 206.51802, -1154.0127],
            0_f32,
            125_f32,
        ),
        (
            "Mini-Mega",
            [461.71848, 104.71207, -835.99896],
            [1157.6782, 89.71207, -370.4696],
            75_f32,
            110_f32,
        ),
    ];
    let mut bytes = b"STL1".to_vec();
    bytes.extend_from_slice(&(sites.len() as u32).to_le_bytes());
    for (name, origin, destination, angle, radius) in sites {
        let (sin, cos) = angle.to_radians().sin_cos();
        // Survey both collision meshes in the same coordinate frame, so even a rotated
        // landing's entire footprint and clearance are checked in the destination.
        let one = local_terrain(skate1, origin, [1., 0.], radius);
        let two = local_terrain(skate2, destination, [cos, sin], radius);
        let limit = (radius / BIN).ceil() as i16;
        let bins: Vec<_> = one
            .keys()
            .copied()
            .filter(|&(x, z)| {
                (-limit..limit).contains(&x)
                    && (-limit..limit).contains(&z)
                    && two.contains_key(&(x, z))
            })
            .collect();
        let mut cells = paired_cells(&bins, &one, &two);
        cells.retain(|&(x, z), _| {
            ((f32::from(x) + 0.5) * CELL).hypot((f32::from(z) + 0.5) * CELL) <= radius
        });
        if cells.is_empty() {
            return Err(format!("{name} has no paired Time Travel landings").into());
        }
        println!("{name}: {} clear two-way cells", cells.len());
        for value in origin.into_iter().chain(destination).chain([cos, sin]) {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        let floors = encode_floors(cells);
        bytes.extend_from_slice(&u32::try_from(floors.len())?.to_le_bytes());
        bytes.extend_from_slice(&floors);
    }
    Ok(bytes)
}
