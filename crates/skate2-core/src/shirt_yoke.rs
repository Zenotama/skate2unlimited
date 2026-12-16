//! Flatten the doubled rear yoke of the retail plaid shirt before skinning.
use crate::character::CharacterScene;
use skate2_formats::render::{
    NativeMeshGeometry, NativeVertexAttributeValues as Values, VertexSemantic,
};

pub(crate) fn apply(scene: &mut CharacterScene) {
    for model in scene
        .components
        .iter_mut()
        .filter(|p| p.name == "OuterTorso")
        .flat_map(|p| &mut p.models)
    {
        for lod in &mut model.lods {
            for mesh in &mut lod.arena.meshes {
                let g = &mut mesh.geometry;
                // Include texture swaps sharing the same panel. The two
                // return edges are 6 mm apart at the centre of the back.
                let has = |z: f32| {
                    g.positions.iter().any(|&[x, y, d]| {
                        x.abs() < 0.002 && (y - 0.224).abs() < 0.001 && (d - z).abs() < 0.001
                    })
                };
                if model.asset_id == 0xa91e_c5e3_b9cf_11fa || (has(-0.071) && has(-0.068)) {
                    flatten(g);
                }
            }
        }
    }
}

// The panel rolls under itself along a curved line between the armholes.
// Interpolate the back depth and tangent frame from the adjacent unpleated
// rows. Keep original weights, UVs and button/sleeve geometry.
fn flatten(g: &mut NativeMeshGeometry) {
    let samples: Vec<_> = g
        .positions
        .iter()
        .enumerate()
        .filter_map(|(i, &[x, y, z])| {
            let x = 2. * x;
            let y = 2. * y + 0.8;
            let dy = y - (1.248 - 0.72 * x * x);
            (x.abs() < 0.18 && z < -0.029 && dy.abs() < 0.060).then_some((i, x, dy, z))
        })
        .collect();
    let mut changes = vec![];
    for &(i, x, dy, z) in &samples {
        if dy.abs() > 0.015 || x.abs() > 0.158 {
            continue;
        }
        let adjacent = |side: f32| {
            samples
                .iter()
                .filter(|p| p.2 * side > 0.022 && (p.1 - x).abs() < 0.024)
                .min_by_key(|p| ((p.1 - x).abs() * 100000.) as u32)
        };
        let (Some(&(a, _, lo, za)), Some(&(b, _, hi, zb))) = (adjacent(-1.), adjacent(1.)) else {
            continue;
        };
        let t = -lo / (hi - lo);
        let depth = za + (zb - za) * t;
        if (depth - z).abs() > 0.010 {
            continue;
        }
        changes.push((i, a, b, t, depth, dy));
    }
    for &(i, _, _, _, depth, dy) in &changes {
        g.positions[i][1] -= dy * 0.5;
        g.positions[i][2] = depth;
    }
    for attr in &mut g.attributes {
        if !matches!(
            attr.semantic,
            VertexSemantic::Tangent(0)
                | VertexSemantic::Other { usage: 7, index: 0 }
                | VertexSemantic::Normal(0)
        ) {
            continue;
        }
        let Values::Float3(data) = &mut attr.values else {
            continue;
        };
        if data.len() != g.positions.len() {
            continue;
        }
        for &(i, a, b, t, _, _) in &changes {
            let v: [f32; 3] = std::array::from_fn(|j| data[a][j] * (1. - t) + data[b][j] * t);
            let length = v.iter().map(|x| x * x).sum::<f32>().sqrt();
            if length > 0.5 {
                data[i] = v.map(|x| x / length);
            }
        }
    }
}
