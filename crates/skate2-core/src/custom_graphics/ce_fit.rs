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

// garment_fit.wgsl in neutral pose. The edited mesh already contains
// the folds. Start compressing the fabric above each finished lip.
fn fit(p: [f32; 3], delta: f32, cuff: f32, shorts: bool, slim: bool) -> [f32; 3] {
    let [x, y, z] = [p[0] * 2., p[1] * 2. + 0.8, p[2] * 2.];
    if delta >= 0. {
        return [x, y + delta * smooth(0.56, 0.85, y), z];
    }
    let side = if x > 0. { 1. } else { -1. };
    if shorts {
        let down = y + delta * smooth(0.105, 0.69, y);
        let calf = 1. - smooth(0.345, 0.525, down);
        let hem = 1. - smooth(0.52, 0.644, down);
        let dx = x - 0.095 * side;
        let dz = z - 0.006;
        let extra = 0.006 * smooth(0.40, 0.57, down);
        let ratio = (dx / (0.081 + extra)).hypot(dz / (0.09 + extra));
        let push = (1. / ratio.max(0.30) - 1.).max(0.);
        return [
            x + hem * (0.013 * side * calf + dx * push),
            down,
            z + hem * (-0.050 * calf + dz * push),
        ];
    }
    let start = (cuff + 0.042).max(0.107);
    let span = 0.698 + 0.265 * cuff - start;
    let ease = 0.061;
    let t = (y - start).clamp(0., span);
    let lo = (ease - t).max(0.);
    let hi = (t - span + ease).max(0.);
    let travel =
        ((t - 0.5 * ease + (lo * lo - hi * hi) / (2. * ease)) / (span - ease)).clamp(0., 1.);
    let lowered = y + delta * travel;
    let thigh = smooth(0.36, 0.589, y);
    let axis = smooth(0.36, 0.589, lowered) - thigh;
    let dx = x - side * (0.106 - 0.012 * thigh);
    let dz = z + 0.041 - 0.057 * thigh;
    let d = lowered - cuff.max(0.09);
    let ripple = (68. * d + side * 0.72 + dz * 11.).sin() + 0.34 * (113. * d + 2.7 * side).sin();
    let stack = smooth(0.038, 0.079, d) * (1. - smooth(0.146, 0.29, d));
    let factor = if slim { 0.042 } else { 0.064 };
    let gather = -delta * stack * factor * (0.84 + 0.61 * ripple) / dx.hypot(dz).max(0.001);
    [
        x - side * 0.012 * axis + dx * gather,
        lowered,
        z + 0.057 * axis + dz * gather,
    ]
}

// CE uses one knee-down leg mesh for both sides even when only one
// cuff is raised. Its calf can poke through the opposite trouser leg
// in the skating stance. Add clearance only around that part of the
// shin, after lowering the waist. Leave the shoes and thighs alone.
fn clear_calf([x, y, z]: [f32; 3]) -> [f32; 3] {
    let weight = smooth(0.17, 0.32, y) * (1. - smooth(0.45, 0.56, y));
    if weight == 0. {
        return [x, y, z];
    }
    let thigh = smooth(0.36, 0.589, y);
    let dx = x - x.signum() * (0.106 - 0.012 * thigh);
    let dz = z + 0.041 - 0.057 * thigh;
    let r = dx.hypot(dz);
    let clearance = (0.093 - r).clamp(0., 0.024) * weight / r.max(0.03);
    [x + clearance * dx, y, z + clearance * dz]
}

// Bake the neutral-pose boxer_radius and trouser_radius curves from
// garment_fit.wgsl. CE transfers its own body morphs after this step.
fn envelope([x, y, z]: [f32; 3], edge: f32, sag: f32, uv: [f32; 2], liner: bool) -> [f32; 3] {
    let radial = z - 0.011;
    let r = x.hypot(radial).max(0.00001);
    let side = (x / r).powi(2);
    let back = (-radial / r).max(0.).powi(2);
    let band = smooth(0.002, 0.043, 1.033 + 0.024 * side - y);
    let surface = 0.1088
        + 0.024 * side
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
        (delta.abs() > 0.001 || belt.strap != 0 || crate::pants_cuffs::levels(scene) != [0; 2])
            .then_some((id, delta))
    })
}

pub fn build(scene: &CharacterScene, base: u64) -> Option<(u64, Vec<u8>)> {
    let (id, delta) = waist(scene)?;
    let models = &scene.components.iter().find(|p| p.name == "Pants")?.models;
    let edge = Fit::of(id)?.waist() + delta;
    let cuffs = crate::pants_cuffs::levels(scene).map(crate::pants_cuffs::height);
    let shorts_cut = crate::pants_fit::is_shorts(id);
    let slim = crate::pants_fit::is_slim(id);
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
                    let v = fit(p, delta, cuffs[usize::from(p[0] <= 0.)], shorts_cut, slim);
                    if !shorts_cut && cuffs != [0.; 2] {
                        clear_calf(v)
                    } else {
                        v
                    }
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
    placed(base, title, image, mesh, "", "")
}

pub(super) fn placed(
    base: u64,
    title: &str,
    image: &[u8],
    mesh: &[u8],
    slot: &str,
    location: &str,
) -> Option<(u64, Vec<u8>)> {
    let key = format!(
        "fit-{:x}",
        Sha256::new()
            .chain_update(slot)
            .chain_update(location)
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
    for s in [pack, &key, title, slot, location] {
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
    use super::{clear_calf, envelope, fit};

    #[test]
    fn knee_down_legs_clear_both_shins_without_moving_the_shoes() {
        for side in [-1., 1.] {
            for y in [0.13, 0.60] {
                let p = [side * 0.17, y, -0.04];
                assert_eq!(clear_calf(p), p);
            }
            let [x, y, z] = clear_calf([side * 0.18, 0.35, -0.041]);
            assert!((x.abs() - 0.199).abs() < 1e-5);
            assert_eq!([y, z], [0.35, -0.041]);
        }
    }

    #[test]
    fn each_lip_stays_above_its_own_roll() {
        for cuff in [0.21, 0.34, 0.50] {
            for side in [-1., 1.] {
                let p = [side * 0.075, (cuff - 0.8) * 0.5, 0.02];
                let rolled = fit(p, -0.16, cuff, false, true);
                assert!((rolled[1] - cuff).abs() < 1e-5);
                assert!(fit(p, -0.16, 0., false, true)[1] < rolled[1]);
            }
        }
    }

    #[test]
    fn lowered_belt_clears_denim_and_liner_in_each_direction() {
        for edge in [0.856, 0.944, 1.0155] {
            for i in 0..48 {
                let (x, z) = (i as f32 * std::f32::consts::TAU / 48.).sin_cos();
                let radius = |r: f32, uv, liner| {
                    let p = envelope(
                        [x * r, edge - 0.02, z * r + 0.011],
                        edge,
                        1.0155 - edge,
                        uv,
                        liner,
                    );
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
