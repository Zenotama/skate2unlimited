//! Convert a customized waist and belt into a CE textured garment.
use super::{ce_fabric, ce_picture};
// CE takes skin weights and morphs from its own base garment by proximity.
use crate::{character::CharacterScene, pants_fit::Fit};
use sha2::{Digest, Sha256};
use skate2_formats::render::{NativeVertexAttributeValues as Values, VertexSemantic as Sem};
use skate2_net::{ce_items, codec::Writer};

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// garment_fit.wgsl denim_travel, with the standard uncuffed hem.
fn fit(p: [f32; 3], delta: f32) -> [f32; 3] {
    let [x, y, z] = [p[0] * 2., p[1] * 2. + 0.8, p[2] * 2.];
    let start = 0.107;
    let span = 0.698 - start;
    let ease = 0.061;
    let t = (y - start).clamp(0., span);
    let lo = (ease - t).max(0.);
    let hi = (t - span + ease).max(0.);
    let travel =
        ((t - 0.5 * ease + (lo * lo - hi * hi) / (2. * ease)) / (span - ease)).clamp(0., 1.);
    let lowered = y + delta * travel;
    let axis = smooth(0.36, 0.589, lowered) - smooth(0.36, 0.589, y);
    [x - x.signum() * 0.012 * axis, lowered, z + 0.057 * axis]
}

// Bake the neutral-pose boxer_radius and trouser_radius curves from
// garment_fit.wgsl. CE transfers its own body morphs after this step.
fn envelope([x, y, z]: [f32; 3], edge: f32, sag: f32, uv: [f32; 2], liner: bool) -> [f32; 3] {
    let radial = z - 0.011;
    let r = x.hypot(radial).max(0.00001);
    let side = (x / r).powi(2);
    let back = (-radial / r).max(0.).powi(2);
    let band = smooth(0.002, 0.043, 1.033 + 0.024 * side - y);
    let surface = 0.1088 + 0.024 * side
        + (0.003 + 0.009 * side + 0.008 * back) * band
        + (0.012 * side + 0.015 * back) * smooth(0., 0.11, 0.973 - y);
    let below = edge - y;
    let radius = if liner {
        let outside = smooth(0.071, 0.105, r);
        let panel = smooth(0.824, 0.850, y) * (1. - outside) + smooth(0.784, 0.845, y) * outside;
        (r + (surface - r) * panel) * (1. - 0.10 * smooth(0.022, 0.054, below))
    } else {
        let lift = match uv {
            [u, v] if u >= 7.99 && v >= 9.99 => 0.011,
            [u, _] if u >= 7.99 => 0.0045,
            [u, _] if (6.0..7.1).contains(&u) => 0.0085,
            [u, _] if (4.0..6.0).contains(&u) => 0.001,
            _ => 0.,
        };
        let minimum = surface + 0.0065 + lift;
        let cinch = (1. - smooth(0.039, 0.075, below)) * smooth(0., 0.065, sag);
        let fitted = minimum + (r - minimum).max(0.) * (1. - 0.82 * cinch);
        r + (fitted - r) * (1. - smooth(0.045, 0.092, below))
    };
    [x * (radius / r), y, 0.011 + radial * (radius / r)]
}

pub fn waist(scene: &CharacterScene) -> Option<(u64, f32)> {
    let custom = scene.customizations.as_ref()?;
    let pants = scene.components.iter().find(|p| p.name == "Pants")?;
    pants.models.iter().find_map(|model| {
        let id = model.asset_id;
        let delta = Fit::of(id)?.shader(&custom.colours, custom.is_male, id)[0][0];
        let belt = crate::belts::Belt::read(&custom.colours, custom.is_male);
        (delta.abs() > 0.001 || belt.strap != 0).then_some((id, delta))
    })
}

pub fn build(scene: &CharacterScene, base: u64) -> Option<(u64, Vec<u8>)> {
    let (id, delta) = waist(scene)?;
    let models = &scene.components.iter().find(|p| p.name == "Pants")?.models;
    let edge = Fit::of(id)?.waist() + delta;
    let mut points = Vec::new();
    let mut uv = Vec::new();
    let mut indices = Vec::new();
    let mut denim = None;
    let mut shorts = None;
    for part in [id, crate::underwear::MODEL] {
        let model = models.iter().find(|m| m.asset_id == part)?;
        let lod = model.lods.iter().min_by_key(|l| l.level)?;
        let diffuse = lod
            .material_instances
            .iter()
            .flat_map(|i| &i.materials)
            .flat_map(|m| &m.shader_parameters)
            .find(|p| p.channel_name == "diffuse")
            .and_then(|p| ce_fabric::texture(scene, p.asset_id));
        if part == id {
            denim = diffuse;
        } else {
            shorts = diffuse;
        }
        let first = indices.len();
        for mesh in &lod.arena.meshes {
            let g = &mesh.geometry;
            let Some(coords) =
                g.attributes
                    .iter()
                    .find_map(|attr| match (&attr.semantic, &attr.values) {
                        (Sem::TextureCoordinate(0), Values::Float2(uv)) => Some(uv),
                        _ => None,
                    })
            else {
                continue;
            };
            if g.positions.len() != coords.len() {
                return None;
            }
            let offset = u32::try_from(points.len()).ok()?;
            for draw in &g.draws {
                let start = draw.start_index as usize;
                for &index in g.indices.get(start..start + draw.index_count as usize)? {
                    let at =
                        u32::try_from(i64::from(index) + i64::from(draw.base_vertex_index)).ok()?;
                    if at as usize >= coords.len() {
                        return None;
                    }
                    indices.push(offset.checked_add(at)?);
                }
            }
            points.extend(g.positions.iter().zip(coords).map(|(&p, &tex)| {
                let liner = part != id;
                let v = if liner {
                    [2. * p[0], 2. * p[1] + 0.8, 2. * p[2]]
                } else {
                    fit(p, delta)
                };
                envelope(v, edge, -delta, tex, liner)
            }));
            uv.extend(coords.iter().map(|&p| ce_fabric::uv(p, part != id)));
        }
        if indices.len() == first {
            return None;
        }
    }
    if indices.is_empty() || points.len() > 65535 || indices.len() > 196608 {
        return None;
    }
    let mut normals = vec![[0f32; 3]; points.len()];
    for triangle in indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| points[triangle[i] as usize]);
        let u = [0, 1, 2].map(|i| b[i] - a[i]);
        let v = [0, 1, 2].map(|i| c[i] - a[i]);
        for &i in triangle {
            for j in 0..3 {
                let (k, l) = ((j + 1) % 3, (j + 2) % 3);
                normals[i as usize][j] += u[k] * v[l] - u[l] * v[k];
            }
        }
    }
    for n in &mut normals {
        let length = n.iter().map(|v| v * v).sum::<f32>().sqrt();
        *n = if length > 1e-9 {
            n.map(|v| v / length)
        } else {
            [0., 1., 0.]
        };
    }
    let mut mesh = Writer::new();
    mesh.u8(0); // primary mesh
    mesh.u8(0); // CE transfers the base garment's joint weights
    mesh.u32(points.len() as u32);
    mesh.u32(indices.len() as u32);
    for v in points
        .into_iter()
        .flatten()
        .chain(normals.into_iter().flatten())
        .chain(uv.into_iter().flatten())
    {
        mesh.f32(v);
    }
    for i in indices {
        mesh.u32(i);
    }
    let atlas = ce_fabric::atlas(scene, &denim?, shorts.as_ref())?;
    let image = ce_picture::texture(&atlas)?;
    wearable(base, "Fitted pants", &image, mesh.as_slice())
}

pub(super) fn wearable(
    base: u64,
    title: &str,
    image: &[u8],
    mesh: &[u8],
) -> Option<(u64, Vec<u8>)> {
    let key = format!(
        "fit-{:x}",
        Sha256::new()
            .chain_update(image)
            .chain_update(mesh)
            .finalize()
    );
    let pack = "unlimited-fit";
    let name = format!("{pack}\n{key}\n{base:016x}");
    let id = name.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    let mut out = Writer::new();
    out.raw(b"S3CI");
    out.u16(1);
    out.u16(0);
    for s in [pack, &key, title, "", ""] {
        out.u8(s.len() as u8);
        out.raw(s.as_bytes());
    }
    out.u64(base);
    out.u64(0);
    out.u64(0);
    out.f32(0.);
    out.u8(1);
    out.raw(image);
    out.u8(u8::from(!mesh.is_empty()));
    out.raw(mesh);
    ce_items::check_item(out.as_slice()).ok()?;
    Some((
        0xce5c_0000_0000_0000 | (id & 0xffff_ffff_ffff),
        out.into_vec(),
    ))
}

#[cfg(test)]
mod tests {
    use super::envelope;

    #[test]
    fn lowered_belt_clears_denim_and_liner_in_each_direction() {
        for edge in [0.856, 0.944, 1.0155] {
            for i in 0..48 {
                let (x, z) = (i as f32 * std::f32::consts::TAU / 48.).sin_cos();
                let radius = |r: f32, uv, liner| {
                    let p = envelope([x * r, edge - 0.02, z * r + 0.011], edge, 1.0155 - edge, uv, liner);
                    p[0].hypot(p[2] - 0.011)
                };
                let cloth = radius(0.11, [0., 0.], false);
                // The lowest setting blends toward the thigh at this depth.
                // Measure actual clearance here, below the top seam.
                assert!(cloth > radius(0.16, [0., 0.], true) + 0.003);
                assert!(radius(0.11, [8., 8.], false) > cloth + 0.004);
            }
        }
    }
}
