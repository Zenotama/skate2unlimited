//! CE mesh payloads are in metre-space, with independent vertex streams.
//! Keep the local model's rig and render material. Never import a skeleton.
use super::{CharacterScene, Reader};
use crate::character::CharacterLodAsset;
use skate2_formats::render::{
    DrawIndexedParameters, NativeMeshGeometry, NativeVertexAttributeValues as Values,
    PRIMITIVE_TYPE_TRIANGLE_LIST, VertexSemantic as Sem,
};

type V = [f32; 3];
pub(super) struct Mesh {
    pub points: Vec<V>,
    normals: Vec<V>,
    uv: Vec<[f32; 2]>,
    pub names: Vec<String>,
    joints: Vec<[u8; 4]>,
    weights: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

fn vectors<const N: usize>(r: &mut Reader<'_>, n: usize) -> Option<Vec<[f32; N]>> {
    (0..n)
        .map(|_| {
            let mut v = [0.; N];
            for x in &mut v {
                *x = r.f32().ok()?;
            }
            Some(v)
        })
        .collect()
}

pub(super) fn read_primary(r: &mut Reader<'_>, count: u8) -> Option<Mesh> {
    // check_item has validated counts, finite coordinates, indices and byte lengths.
    for _ in 0..count {
        let role = r.u8().ok()?;
        let bones = r.u8().ok()?;
        let mut names = Vec::new();
        for _ in 0..bones {
            let n = r.u8().ok()?;
            names.push(std::str::from_utf8(r.raw(n.into()).ok()?).ok()?.to_owned());
        }
        let n = r.u32().ok()? as usize;
        let m = r.u32().ok()? as usize;
        let points = vectors(r, n)?;
        let normals = vectors(r, n)?;
        let uv = vectors(r, n)?;
        let skin = if bones == 0 { 0 } else { n };
        let joints = r
            .raw(skin * 4)
            .ok()?
            .chunks_exact(4)
            .map(|v| [v[0], v[1], v[2], v[3]])
            .collect();
        let weights = vectors(r, skin)?;
        let indices = (0..m).map(|_| r.u32().ok()).collect::<Option<_>>()?;
        if role == 0 {
            return Some(Mesh {
                points,
                normals,
                uv,
                names,
                joints,
                weights,
                indices,
            });
        }
    }
    None
}

fn sub(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(v: V, fallback: V) -> V {
    let len = dot(v, v).sqrt();
    if len > 1e-7 {
        v.map(|x| x / len)
    } else {
        fallback
    }
}
fn basis(m: &Mesh) -> (Vec<V>, Vec<V>) {
    let mut ts = vec![[0.; 3]; m.points.len()];
    for tri in m.indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| tri[i] as usize);
        let u = sub(m.points[b], m.points[a]);
        let v = sub(m.points[c], m.points[a]);
        let [p, q] = [b, c].map(|j| [m.uv[j][0] - m.uv[a][0], m.uv[j][1] - m.uv[a][1]]);
        let det = p[0] * q[1] - q[0] * p[1];
        if det.abs() < 1e-8 {
            continue;
        }
        for i in [a, b, c] {
            for k in 0..3 {
                ts[i][k] += (u[k] * q[1] - v[k] * p[1]) / det;
            }
        }
    }
    let mut bs = Vec::with_capacity(ts.len());
    for (t, &normal) in ts.iter_mut().zip(&m.normals) {
        let n = unit(normal, [0., 1., 0.]);
        let ref_axis = if n[1].abs() < 0.9 {
            [0., 1., 0.]
        } else {
            [1., 0., 0.]
        };
        *t = unit(
            sub(*t, n.map(|x| x * dot(n, *t))),
            unit(cross(ref_axis, n), [1., 0., 0.]),
        );
        bs.push(cross(n, *t));
    }
    (ts, bs)
}

// Balanced nearest-vertex search on the trusted garment, instead of a
// quadratic scan of every imported point against every donor vertex.
type Point = (V, usize);
fn split(points: &mut [Point], axis: usize) {
    if points.len() < 2 {
        return;
    }
    let (l, _, r) =
        points.select_nth_unstable_by(points.len() / 2, |a, b| a.0[axis].total_cmp(&b.0[axis]));
    split(l, (axis + 1) % 3);
    split(r, (axis + 1) % 3);
}
fn nearest(points: &[Point], axis: usize, p: V, best: &mut (f32, usize), budget: &mut u16) {
    if points.is_empty() || *budget == 0 {
        return;
    }
    *budget -= 1;
    let (l, rest) = points.split_at(points.len() / 2);
    let (v, i) = rest[0];
    let diff = sub(p, v);
    let dist = dot(diff, diff);
    if dist < best.0 {
        *best = (dist, i);
    }
    let r = &rest[1..];
    let (near, far) = if diff[axis] < 0. { (l, r) } else { (r, l) };
    nearest(near, (axis + 1) % 3, p, best, budget);
    if diff[axis] * diff[axis] < best.0 {
        nearest(far, (axis + 1) % 3, p, best, budget);
    }
}

fn quantize(weights: [f32; 4]) -> Option<[u8; 4]> {
    let sum = weights.iter().sum::<f32>();
    if sum <= 1e-7 {
        return None;
    }
    let mut q = [0; 4];
    let mut remaining = 255u8;
    for i in 0..3 {
        q[i] = ((weights[i] * 255. / sum).round() as u8).min(remaining);
        remaining -= q[i];
    }
    q[3] = remaining;
    Some(q)
}

fn replace(lod: &mut CharacterLodAsset, m: &Mesh, ts: &[V], bs: &[V]) -> Option<()> {
    let arena = &mut lod.arena;
    let index = arena.instances.iter().find_map(|i| i.render_model)?;
    let model = arena.models.get_mut(index)?;
    let link = *model.meshes.first()?;
    let target = arena.meshes.get_mut(link.mesh_index)?;
    let g = &target.geometry;
    let bytes = |sem| {
        g.attributes.iter().find_map(|a| match &a.values {
            Values::UnsignedByte4(v) if a.semantic == sem => Some(v),
            _ => None,
        })
    };
    let src_j = bytes(Sem::BlendIndices(0))?;
    let src_w = bytes(Sem::BlendWeight(0))?;
    if g.positions.is_empty() || target.skin_palette.is_empty() {
        return None;
    }
    let mut palette = target.skin_palette.clone();
    let map: Vec<_> = m
        .names
        .iter()
        .map(|name| {
            let bone = model
                .bone_names
                .iter()
                .position(|s| s.eq_ignore_ascii_case(name))? as u16;
            if let Some(i) = palette.iter().position(|&id| id == bone) {
                return u8::try_from(i).ok();
            }
            let i = u8::try_from(palette.len()).ok()?;
            palette.push(bone);
            Some(i)
        })
        .collect();
    let mut donor: Vec<_> = g.positions.iter().copied().zip(0..).collect();
    split(&mut donor, 0);
    let mut joints = Vec::new();
    let mut weights = Vec::new();
    let points: Vec<V> = m
        .points
        .iter()
        .map(|&[x, y, z]| [x * 0.5, (y - 0.8) * 0.5, z * 0.5])
        .collect();
    for (i, &p) in points.iter().enumerate() {
        let mut ids = [0; 4];
        if let Some(w) = m.weights.get(i).copied().and_then(quantize)
            && (0..4).all(|k| {
                if w[k] == 0 {
                    return true;
                }
                if let Some(id) = map[usize::from(m.joints[i][k])] {
                    ids[k] = id;
                    true
                } else {
                    false
                }
            })
        {
            joints.push(ids);
            weights.push(w);
        } else {
            let mut best = (f32::INFINITY, 0);
            nearest(&donor, 0, p, &mut best, &mut 128);
            joints.push(*src_j.get(best.1)?);
            weights.push(*src_w.get(best.1)?);
        }
    }
    let mut attrs = g.attributes.clone();
    for a in &mut attrs {
        a.values = match a.semantic {
            Sem::TextureCoordinate(0) => Values::Float2(m.uv.clone()),
            Sem::Tangent(0) => Values::Float3(ts.to_vec()),
            Sem::Other { usage: 7, index: 0 } => Values::Float3(bs.to_vec()),
            Sem::Normal(0) => Values::Float3(m.normals.clone()),
            Sem::BlendWeight(0) => Values::UnsignedByte4(weights.clone()),
            Sem::BlendIndices(0) => Values::UnsignedByte4(joints.clone()),
            _ => match &a.values {
                Values::Float2(_) => Values::Float2(m.uv.clone()),
                Values::Float3(_) => Values::Float3(points.clone()),
                Values::Float4(_) => Values::Float4(vec![[0.; 4]; points.len()]),
                Values::UnsignedByte4(_) => Values::UnsignedByte4(vec![[0; 4]; points.len()]),
                Values::SignedShort2(_) => Values::SignedShort2(vec![[0; 2]; points.len()]),
            },
        };
    }
    target.geometry = NativeMeshGeometry {
        positions: points,
        attributes: attrs,
        position_format: g.position_format,
        indices: m.indices.clone(),
        draws: vec![DrawIndexedParameters {
            primitive_type: PRIMITIVE_TYPE_TRIANGLE_LIST,
            base_vertex_index: 0,
            start_index: 0,
            index_count: m.indices.len() as u32,
        }],
    };
    target.skin_palette = palette;
    model.meshes.truncate(1);
    // Retail cloth simulation addresses the original vertex indices only.
    lod.ropa_bindings.clear();
    lod.ropa_effects = Some(Vec::new());
    Some(())
}

pub(super) fn install(scene: &mut CharacterScene, slot: &str, base: u64, m: &Mesh) -> bool {
    let Some(model) = scene
        .components
        .iter_mut()
        .find(|c| c.name == slot)
        .and_then(|c| c.models.iter_mut().find(|model| model.asset_id == base))
    else {
        return false;
    };
    let (ts, bs) = basis(m);
    let mut lods = model.lods.clone();
    if !lods
        .iter_mut()
        .all(|lod| replace(lod, m, &ts, &bs).is_some())
    {
        return false;
    }
    model.lods = lods;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn named_weights_have_an_exact_byte_sum() {
        assert_eq!(quantize([0.; 4]), None);
        assert_eq!(quantize([1., 0., 0., 0.]), Some([255, 0, 0, 0]));
        let bytes = quantize([0.2, 0.3, 0.4, 0.1]).unwrap();
        assert_eq!(bytes.map(u16::from).into_iter().sum::<u16>(), 255);
    }
    #[test]
    fn donor_search_keeps_left_and_right_separate() {
        let mut v = vec![([0.4, 0., 0.], 1), ([-0.4, 0., 0.], 2), ([0., 1., 0.], 3)];
        split(&mut v, 0);
        for (x, id) in [(0.32, 1), (-0.38, 2)] {
            let mut best = (f32::INFINITY, 0);
            nearest(&v, 0, [x, 0., 0.], &mut best, &mut 128);
            assert_eq!(best.1, id);
        }
    }
}
