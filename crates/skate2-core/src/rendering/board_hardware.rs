//! Board-local fittings in metres. Keep the axles and the contact patch fixed.
use super::CharacterScene;
use crate::appearance_finish::Finish;
use skate2_formats::render::{
    NativeMeshGeometry as Mesh, NativeVertexAttributeValues as V, VertexSemantic as S,
};

pub(super) fn apply(scene: &mut CharacterScene) {
    let Some(c) = &scene.customizations else {
        return;
    };
    let step = |f: Finish| f.read(&c.colours, c.is_male).1;
    let lift = [0., 0.003175, 0.00635, 0.0127][step(Finish::RiserPads) as usize];
    let style = step(Finish::DeckRails);
    if lift == 0. && style == 0 {
        return;
    }
    for lod in scene
        .components
        .iter_mut()
        .filter(|c| c.name == "SkateBoard")
        .flat_map(|c| &mut c.models)
        .flat_map(|m| &mut m.lods)
    {
        let Some(deck) = lod.arena.meshes.first_mut() else {
            continue;
        };
        let g = &mut deck.geometry;
        let count = g.positions.len();
        if count == 0
            || g.draws.len() != 1
            || g.draws[0].base_vertex_index != 0
            || g.draws[0].start_index != 0
            || g.draws[0].index_count as usize != g.indices.len()
        {
            continue;
        }
        for p in &mut g.positions {
            p[1] += lift * 0.5;
        }
        for sign in [-1., 1.] {
            if lift > 0. {
                fitting(
                    g,
                    count,
                    [0., sign * 0.23],
                    [0.028, 0.040],
                    0.005,
                    0.084,
                    0.087 + lift,
                    5,
                );
            }
            if style > 0 {
                let x = sign * 0.067;
                fitting(
                    g,
                    count,
                    [x, 0.],
                    [0.007, 0.158],
                    0.006,
                    0.076 + lift,
                    0.089 + lift,
                    style,
                );
                for z in [-0.137, -0.046, 0.046, 0.137] {
                    fitting(
                        g,
                        count,
                        [x, z],
                        [0.0028; 2],
                        0.0028,
                        0.0757 + lift,
                        0.0767 + lift,
                        6,
                    );
                }
            }
        }
        g.draws[0].index_count = g.indices.len() as u32;
    }
}

// A rounded perimeter and a small bevel on the exposed sliding face.
// Inherit the closest native deck vertex's skin attributes, including break weights.
fn fitting(
    g: &mut Mesh,
    n: usize,
    [cx, cz]: [f32; 2],
    [w, l]: [f32; 2],
    r: f32,
    low: f32,
    high: f32,
    material: u8,
) {
    let distance =
        |i: usize| (2. * g.positions[i][0] - cx).powi(2) + (2. * g.positions[i][2] - cz).powi(2);
    let anchor = (0..n)
        .min_by(|&i, &j| distance(i).total_cmp(&distance(j)))
        .unwrap();
    let bevel = (r * 0.26).min((high - low) * 0.45);
    let start = g.positions.len() as u32;
    let steps = if material == 6 { 3 } else { 4 };
    let size = steps * 4;
    for (inset, y, ny) in [(bevel, low, -1.), (0., low + bevel, 0.), (0., high, 0.)] {
        for i in 0..size {
            let quadrant = i / steps;
            let a = (quadrant as f32 + (i % steps) as f32 / (steps - 1) as f32)
                * std::f32::consts::FRAC_PI_2;
            let (s, c) = a.sin_cos();
            let x = cx + (w - r) * [1., -1., -1., 1.][quadrant as usize] + (r - inset) * c;
            let z = cz + (l - r) * [1., 1., -1., -1.][quadrant as usize] + (r - inset) * s;
            g.positions.push([x * 0.5, (y - 0.8) * 0.5, z * 0.5]);
            let uv = [16. + f32::from(material), 16.];
            for attr in &mut g.attributes {
                let dir = match attr.semantic {
                    S::Normal(0) => Some(if ny < 0. { [0., -1., 0.] } else { [c, 0., s] }),
                    S::Tangent(0) => Some([-s, 0., c]),
                    S::Other { usage: 7, index: 0 } => {
                        Some(if ny < 0. { [-c, 0., -s] } else { [0., -1., 0.] })
                    }
                    _ => None,
                };
                let tag = attr.semantic == S::TextureCoordinate(0);
                match &mut attr.values {
                    V::Float2(v) => v.push(if tag { uv } else { v[anchor] }),
                    V::Float3(v) => v.push(dir.unwrap_or(v[anchor])),
                    V::Float4(v) => {
                        let mut value = v[anchor];
                        if let Some(d) = dir {
                            value[..3].copy_from_slice(&d);
                        }
                        if tag {
                            value[..2].copy_from_slice(&uv);
                        }
                        v.push(value);
                    }
                    V::UnsignedByte4(v) => v.push(v[anchor]),
                    V::SignedShort2(v) => v.push(v[anchor]),
                }
            }
        }
    }
    for i in 0..size {
        let j = (i + 1) % size;
        for base in [start, start + size] {
            g.indices.extend([
                base + i,
                base + size + i,
                base + j,
                base + j,
                base + size + i,
                base + size + j,
            ]);
        }
        if i > 0 && j > 0 {
            g.indices.extend([start, start + i, start + j]);
            let end = start + 2 * size;
            g.indices.extend([end, end + j, end + i]);
        }
    }
}
