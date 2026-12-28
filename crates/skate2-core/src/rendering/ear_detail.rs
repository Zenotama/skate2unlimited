//! Refine long edges around the gauge before applying the nonlinear lobe stretch.
//! Use the same subdivision on morph deltas and split adjoining triangles at shared edges.
use super::MorphPositions;
use skate2_formats::render::{NativeMeshGeometry as Mesh, NativeVertexAttributeValues as V};
use std::{collections::BTreeMap, sync::Arc};

fn midpoint<const N: usize>(v: &mut Vec<[f32; N]>, a: usize, b: usize) {
    v.push(std::array::from_fn(|i| v[a][i].midpoint(v[b][i])));
}
type Edges = BTreeMap<(u32, u32), u32>;
fn edge(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}
fn split(t: [u32; 3], edges: &Edges, out: &mut Vec<u32>) {
    for i in 0..3 {
        let [a, b, c] = [t[i], t[(i + 1) % 3], t[(i + 2) % 3]];
        if let Some(&m) = edges.get(&edge(a, b)) {
            split([a, m, c], edges, out);
            split([m, b, c], edges, out);
            return;
        }
    }
    out.extend(t);
}
pub(crate) fn refine(g: &mut Mesh, mut source: Option<&mut Arc<MorphPositions>>) {
    let n = g.positions.len();
    if g.draws.len() != 1
        || g.draws[0].base_vertex_index != 0
        || g.draws[0].start_index != 0
        || g.draws[0].index_count as usize != g.indices.len()
        || g.indices.len() % 3 != 0
        || g.indices.iter().any(|&i| i as usize >= n)
        || source
            .as_ref()
            .is_some_and(|s| s.base.len() != n || s.targets.iter().any(|(_, t)| t.len() != n))
    {
        return;
    }
    for _ in 0..2 {
        let mut edges = Edges::new();
        for t in g.indices.chunks_exact(3) {
            for i in 0..3 {
                let key = edge(t[i], t[(i + 1) % 3]);
                let (a, b) = (key.0 as usize, key.1 as usize);
                let p = g.positions[a];
                let q = g.positions[b];
                let [x, y, z] = std::array::from_fn(|j| p[j] + q[j]);
                if x.abs() < 0.058
                    || (y - 0.814).abs() > 0.026
                    || (z + 0.006).abs() > 0.027
                    || (0..3).map(|j| (p[j] - q[j]).powi(2)).sum::<f32>() < 0.000001
                {
                    continue;
                }
                edges.insert(key, 0);
            }
        }
        if edges.is_empty() || edges.len() > 4096 {
            break;
        }
        for (&(a, b), id) in &mut edges {
            *id = g.positions.len() as u32;
            let (a, b) = (a as usize, b as usize);
            midpoint(&mut g.positions, a, b);
            for attr in &mut g.attributes {
                match &mut attr.values {
                    V::Float2(v) => midpoint(v, a, b),
                    V::Float3(v) => midpoint(v, a, b),
                    V::Float4(v) => midpoint(v, a, b),
                    V::SignedShort2(v) => {
                        v.push(std::array::from_fn(|i| v[a][i].midpoint(v[b][i])))
                    }
                    V::UnsignedByte4(v) => v.push(v[a]),
                }
            }
            if let Some(s) = source.as_deref_mut() {
                let s = Arc::make_mut(s);
                midpoint(&mut s.base, a, b);
                for (_, v) in &mut s.targets {
                    midpoint(v, a, b);
                }
            }
        }
        let old = std::mem::take(&mut g.indices);
        for t in old.chunks_exact(3) {
            split([t[0], t[1], t[2]], &edges, &mut g.indices);
        }
        g.draws[0].index_count = g.indices.len() as u32;
    }
}
