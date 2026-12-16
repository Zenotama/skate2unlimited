//! Closed, fitted boxer construction in metres. The waist and each cuff
//! are continuous loops. Both legs share the same saddle vertices.
use crate::character::CharacterLodAsset;
use skate2_formats::render::{
    AxisAlignedBox, DrawIndexedParameters, NativeMeshGeometry, NativeVertexAttribute,
    NativeVertexAttributeValues as Values, PRIMITIVE_TYPE_TRIANGLE_LIST, VERTEX_FORMAT_FLOAT2,
    VERTEX_FORMAT_FLOAT3, VERTEX_FORMAT_UBYTE4, VertexSemantic,
};
use std::f32::consts::{PI, TAU};

type Point = [f32; 3];
fn ramp(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(p: Point) -> Point {
    let len = p.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-9);
    p.map(|v| v / len)
}
#[derive(Default)]
struct Shell {
    vertices: Vec<Point>,
    indices: Vec<u32>,
}
impl Shell {
    fn push(&mut self, p: Point) -> u32 {
        let index = self.vertices.len() as u32;
        self.vertices.push(p);
        index
    }
    fn join(&mut self, upper: &[u32], lower: &[u32], reverse: bool) {
        for i in 0..upper.len() {
            let j = (i + 1) % upper.len();
            let (a, b) = if reverse { (j, i) } else { (i, j) };
            self.indices
                .extend([upper[a], lower[a], upper[b], upper[b], lower[a], lower[b]]);
        }
    }
    fn fitted(n: usize) -> Self {
        let mut cloth = Self::default();
        let mut previous = Vec::new();
        for y in [
            1.012, 1.009, 0.998, 0.994, 0.991, 0.98, 0.962, 0.939, 0.912, 0.89, 0.865, 0.844, 0.826,
        ] {
            let blend = ramp((0.91 - y) / 0.084);
            let ring: Vec<_> = (0..n)
                .map(|i| {
                    let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
                    let x = if i % (n / 2) == 0 {
                        0.
                    } else {
                        s * (0.14 + 0.021 * blend)
                    };
                    cloth.push([x, y, 0.011 - 0.008 * blend + c * (0.11 - 0.004 * blend)])
                })
                .collect();
            cloth.join(&previous, &ring, false);
            previous = ring;
        }
        let seam: Vec<_> = (1..n / 4)
            .map(|i| {
                let (s, c) = (PI * i as f32 / (n / 4) as f32).sin_cos();
                cloth.push([0., 0.826 - 0.033 * s, 0.003 - 0.106 * c])
            })
            .collect();
        for side in [1., -1.] {
            let start: Vec<_> = (0..=n / 2)
                .map(|i| previous[if side > 0. { i } else { (n - i) % n }])
                .chain(seam.iter().copied())
                .collect();
            let mut last = start.clone();
            for t in [0.15, 0.32, 0.54, 0.77, 0.90, 0.96, 0.985, 1.] {
                let ring: Vec<_> = start
                    .iter()
                    .enumerate()
                    .map(|(j, &idx)| {
                        let (s, c) = (TAU * j as f32 / start.len() as f32 - PI / 6.).sin_cos();
                        let turn = if t == 1. { 0.002 } else { 0. };
                        let hem = [
                            side * (0.093 + (0.077 - turn) * s),
                            0.731,
                            0.015 + (0.09 - turn) * c,
                        ];
                        let p = cloth.vertices[idx as usize];
                        cloth.push(std::array::from_fn(|k| p[k] + t * (hem[k] - p[k])))
                    })
                    .collect();
                cloth.join(&last, &ring, side < 0.);
                last = ring;
            }
        }
        cloth
    }
    fn normals(&self) -> Vec<Point> {
        let mut normals = vec![[0.; 3]; self.vertices.len()];
        for face in self.indices.chunks_exact(3) {
            let p = self.vertices[face[0] as usize];
            let edge =
                |i: usize| std::array::from_fn(|k| self.vertices[face[i] as usize][k] - p[k]);
            let delta = cross(edge(1), edge(2));
            for &i in face {
                for (v, d) in normals[i as usize].iter_mut().zip(delta) {
                    *v += d;
                }
            }
        }
        normals.into_iter().map(unit).collect()
    }
}

// Local palette ordering is independent of the source mesh's vertex stream.
fn skin([x, y, _]: Point) -> ([u8; 4], [u8; 4]) {
    let spine = (90. * ramp((y - 0.96) / 0.075)).round() as u8;
    let leg = (248. * ramp((0.93 - y) / 0.18)).round() as u8;
    let (bones, first, second) = if x == 0. {
        let shared = leg.min(134) / 2;
        ([1, 3, 5, 0], shared, shared)
    } else {
        let upper = (leg as f32 * 0.28).round() as u8;
        (
            if x > 0. { [1, 2, 3, 0] } else { [1, 4, 5, 0] },
            upper,
            leg - upper,
        )
    };
    (bones, [spine, first, second, 255 - spine - first - second])
}

pub(crate) fn install(
    lod: &mut CharacterLodAsset,
    level: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let index = lod
        .arena
        .instances
        .iter()
        .find(|x| x.guid == lod.asset_id)
        .and_then(|x| x.render_model)
        .ok_or("missing boxer rig")?;
    let model = &mut lod.arena.models[index];
    let mesh_index = model
        .meshes
        .first()
        .ok_or("missing boxer material binding")?
        .mesh_index;
    let mesh = &mut lod.arena.meshes[mesh_index];
    let mut palette = Vec::new();
    for name in [
        "Hips",
        "Spine",
        "LeftUpLeg",
        "LeftUpLegTwist",
        "RightUpLeg",
        "RightUpLegTwist",
    ] {
        let i = model
            .bone_names
            .iter()
            .position(|x| x == name)
            .ok_or("missing boxer joint")?;
        palette.push(u16::try_from(i)?);
    }
    let shell = Shell::fitted(if level == 0 { 48 } else { 24 });
    let normals = shell.normals();
    let tangents: Vec<_> = normals
        .iter()
        .map(|&p| unit(cross([0., 1., 0.], p)))
        .collect();
    let binormals = normals
        .iter()
        .zip(&tangents)
        .map(|(&n, &t)| cross(n, t))
        .collect();
    let (bones, weights): (Vec<_>, Vec<_>) = shell.vertices.iter().copied().map(skin).unzip();
    let uv = shell
        .vertices
        .iter()
        .map(|&[x, y, z]| [0.5 + x.atan2(0.011 - z) / TAU, (1.012 - y) / 0.281])
        .collect();
    let decal = vec![[0.; 2]; shell.vertices.len()];
    let attribute = |semantic, values| NativeVertexAttribute {
        semantic,
        original_format: match &values {
            Values::UnsignedByte4(_) => VERTEX_FORMAT_UBYTE4,
            Values::Float2(_) => VERTEX_FORMAT_FLOAT2,
            Values::Float3(_) => VERTEX_FORMAT_FLOAT3,
            _ => unreachable!(),
        },
        values,
    };
    let bounds = AxisAlignedBox {
        minimum: [-0.10, -0.05, -0.08, 1.],
        maximum: [0.10, 0.13, 0.08, 1.],
    };
    mesh.bounding_box = bounds;
    mesh.skin_palette = palette;
    mesh.geometry = NativeMeshGeometry {
        positions: shell
            .vertices
            .into_iter()
            .map(|[x, y, z]| [x * 0.5, (y - 0.8) * 0.5, z * 0.5])
            .collect(),
        position_format: mesh.geometry.position_format,
        attributes: vec![
            attribute(
                VertexSemantic::BlendIndices(0),
                Values::UnsignedByte4(bones),
            ),
            attribute(
                VertexSemantic::BlendWeight(0),
                Values::UnsignedByte4(weights),
            ),
            attribute(VertexSemantic::TextureCoordinate(0), Values::Float2(uv)),
            attribute(VertexSemantic::TextureCoordinate(1), Values::Float2(decal)),
            attribute(VertexSemantic::Normal(0), Values::Float3(normals)),
            attribute(VertexSemantic::Tangent(0), Values::Float3(tangents)),
            attribute(
                VertexSemantic::Other { usage: 7, index: 0 },
                Values::Float3(binormals),
            ),
        ],
        draws: vec![DrawIndexedParameters {
            primitive_type: PRIMITIVE_TYPE_TRIANGLE_LIST,
            base_vertex_index: 0,
            start_index: 0,
            index_count: shell.indices.len() as u32,
        }],
        indices: shell.indices,
    };
    model.total_bone_count = 6;
    model.bounding_box = bounds;
    model.meshes.truncate(1);
    model.island_bounding_boxes = vec![bounds];
    model.island_areas.clear();
    lod.ropa_bindings.clear();
    lod.ropa_effects = Some(Vec::new());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    fn closed_sides_and_saddle() {
        for n in [24, 48] {
            let shell = Shell::fitted(n);
            let mut edges = BTreeMap::new();
            for f in shell.indices.chunks_exact(3) {
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    let (a, b) = (f[i], f[j]);
                    *edges.entry((a.min(b), a.max(b))).or_insert(0i32) +=
                        if a < b { 1 } else { -1 };
                }
            }
            let mut ends = [0; 3];
            for ((a, b), winding) in edges {
                if winding == 0 {
                    continue;
                }
                assert_eq!(winding.abs(), 1);
                let p = shell.vertices[a as usize];
                let q = shell.vertices[b as usize];
                if (p[1] - 1.012).abs() < 0.0001 && (q[1] - 1.012).abs() < 0.0001 {
                    ends[0] += 1;
                } else {
                    assert!((p[1] - 0.731).abs() < 0.0001 && (q[1] - 0.731).abs() < 0.0001);
                    assert!(p[0] * q[0] > 0.);
                    ends[if p[0] > 0. { 1 } else { 2 }] += 1;
                }
            }
            assert_eq!(ends, [n, 3 * n / 4, 3 * n / 4]);
            for (p, normal) in shell.vertices.iter().zip(shell.normals()) {
                let (_, weights) = skin(*p);
                assert_eq!(weights.map(u32::from).iter().sum::<u32>(), 255);
                assert!(normal.iter().map(|v| v * v).sum::<f32>() > 0.99);
            }
        }
    }
}
