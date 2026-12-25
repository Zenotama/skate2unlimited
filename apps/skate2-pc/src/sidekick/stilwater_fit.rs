//! Fit the imported geometry to the active rostral LOD. Each sample carries
//! the original facial rig weights so expressions still deform the print.
use super::{CharacterPalette, pose};
use skate2_formats::render::{NativeVertexAttributeValues as Values, VertexSemantic as Sem};
type P = [f32; 3];

#[derive(Clone, Copy)]
pub(in super::super) struct Vertex {
    pub p: P,
    pub bones: [u8; 4],
    pub weights: [u8; 4],
}
fn rigid(p: P, bone: u8) -> Vertex {
    Vertex {
        p,
        bones: [bone, 0, 0, 0],
        weights: [255, 0, 0, 0],
    }
}
fn sub(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: P, b: P) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn blend(a: f32, b: f32, x: f32) -> f32 {
    a + (b - a) * x.clamp(0., 1.)
}

pub(in super::super) struct Face {
    skin: Vec<[Vertex; 3]>,
    lip: f32,
    top: f32,
    band: [f32; 16],
}
fn sector(x: f32, z: f32) -> usize {
    ((x.atan2(z) * 16. / std::f32::consts::TAU).round() as i32).rem_euclid(16) as usize
}
impl Face {
    pub fn new(palette: &CharacterPalette) -> Self {
        let mut face = Self {
            skin: Vec::new(),
            lip: 1.579,
            top: 1.75,
            band: [1.70; 16],
        };
        for part in &palette.skinning().parts {
            let component = &palette.scene().components[part.component_index];
            if component.name == "Hat" {
                let lod = &component.models[part.model_index].lods[part.lod_index];
                for mesh in &lod.arena.meshes {
                    for &[x, y, z] in &mesh.geometry.positions {
                        let y = 2. * y + 0.8;
                        if (1.60..1.71).contains(&y) && (0.069..0.123).contains(&(2. * x.hypot(z)))
                        {
                            let k = sector(x, z);
                            face.band[k] = face.band[k].min(y);
                        }
                    }
                }
            }
            if component.name != "Rostral" {
                continue;
            }
            let lod = &component.models[part.model_index].lods[part.lod_index];
            for mesh in &lod.arena.meshes {
                let g = &mesh.geometry;
                let stream = |s| {
                    g.attributes.iter().find_map(|a| match &a.values {
                        Values::UnsignedByte4(v) if a.semantic == s => Some(v),
                        _ => None,
                    })
                };
                let ids = stream(Sem::BlendIndices(0));
                let weights = stream(Sem::BlendWeight(0));
                let vertex = |i: usize| {
                    let [x, y, z] = *g.positions.get(i)?;
                    let mut v = rigid([x * 2., y * 2. + 0.8, z * 2.], 8);
                    if let (Some(j), Some(w)) =
                        (ids.and_then(|q| q.get(i)), weights.and_then(|q| q.get(i)))
                    {
                        v.bones = j.map(|k| {
                            // Blend indices are local to this mesh. Mirror
                            // CharacterScene::pack_skin_matrices before mixing.
                            mesh.skin_palette
                                .get(k as usize)
                                .and_then(|&model| part.bone_remap.get(usize::from(model)))
                                .copied()
                                .filter(|b| *b < pose::BONES)
                                .unwrap_or(8) as u8
                        });
                        v.weights = *w;
                    }
                    Some(v)
                };
                for draw in &g.draws {
                    let start = draw.start_index as usize;
                    let Some(indices) = g.indices.get(start..start + draw.index_count as usize)
                    else {
                        continue;
                    };
                    for tri in indices.chunks_exact(3) {
                        let at = |n: usize| {
                            vertex((i64::from(tri[n]) + i64::from(draw.base_vertex_index)) as usize)
                        };
                        if let (Some(a), Some(b), Some(c)) = (at(0), at(1), at(2)) {
                            face.skin.push([a, b, c]);
                        }
                    }
                }
            }
        }
        face.lip = (0..=14)
            .filter_map(|i| face.front(0., 1.572 + i as f32 * 0.001))
            .min_by(|a, b| a.p[2].total_cmp(&b.p[2]))
            .map_or(face.lip, |v| v.p[1]);
        face.top = face
            .skin
            .iter()
            .flatten()
            .map(|v| v.p[1])
            .fold(1.708, f32::max)
            .clamp(1.725, 1.80);
        face
    }
    fn front(&self, x: f32, y: f32) -> Option<Vertex> {
        self.hit([x, y, 0.], 2, 1.)
    }
    // Intersect from outside, then interpolate the same skin palette as the face.
    fn hit(&self, p: P, k: usize, sign: f32) -> Option<Vertex> {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        let mut best = None;
        let mut depth = 0.;
        for &[a, b, c] in &self.skin {
            if p[i] < a.p[i].min(b.p[i]).min(c.p[i]) || p[i] > a.p[i].max(b.p[i]).max(c.p[i]) {
                continue;
            }
            let [u, v, r] = [sub(b.p, a.p), sub(c.p, a.p), sub(p, a.p)];
            let det = u[i] * v[j] - u[j] * v[i];
            if det.abs() < 1e-10 {
                continue;
            }
            let t = (r[i] * v[j] - r[j] * v[i]) / det;
            let s = (u[i] * r[j] - u[j] * r[i]) / det;
            if t < 0. || s < 0. || t + s > 1.00001 {
                continue;
            }
            let z = a.p[k] + t * u[k] + s * v[k];
            if sign * z <= depth {
                continue;
            }
            depth = sign * z;
            let mut result = rigid(p, 8);
            result.p[k] = z;
            let mut weights = [(0u8, 0f32); 12];
            let mut count = 0;
            for (v, w) in [(a, 1. - s - t), (b, t), (c, s)] {
                let mut rest = 255.;
                for n in 0..4 {
                    let value = if n == 3 {
                        rest
                    } else {
                        f32::from(v.weights[n]).min(rest)
                    };
                    rest -= value;
                    if value <= 0. {
                        continue;
                    }
                    let index = weights[..count]
                        .iter()
                        .position(|x| x.0 == v.bones[n])
                        .unwrap_or_else(|| {
                            count += 1;
                            count - 1
                        });
                    weights[index].0 = v.bones[n];
                    weights[index].1 += w * value;
                }
            }
            weights.sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
            let sum = weights[..4].iter().map(|x| x.1).sum::<f32>().max(1.);
            result.bones = std::array::from_fn(|i| weights[i].0);
            result.weights = std::array::from_fn(|i| (255. * weights[i].1 / sum) as u8);
            result.bones[3] = if count < 4 {
                result.bones[0]
            } else {
                result.bones[3]
            };
            best = Some(result);
        }
        best
    }
    pub fn hair(&self, id: u8, hat: bool, [x, y, z]: P) -> Vertex {
        // Corrections in millimetres, indexed by saved cut (including
        // independent offsets for the SR1 cropped alternatives).
        const LIFT: [i8; 42] = [
            0, 3, 5, 1, 1, 2, 7, 7, 8, 5, -3, 0, 1, 2, 7, 0, 1, 0, 0, 1, 5, 3, 1, 1, 6, 6, 1, 6, 3,
            2, 1, 0, 1, 0, 0, 2, 1, 1, 3, 1, 0, 0,
        ];
        let shift = if hat {
            0.
        } else {
            LIFT.get(id.saturating_sub(1) as usize)
                .copied()
                .unwrap_or(0) as f32
                * 0.001
        };
        let mut p = [
            x,
            1.63 + y + shift + (self.top - 1.763).clamp(-0.018, 0.014),
            z,
        ];
        // Keep the scalp shell just above the skin, without moving loose ends.
        let axis = if y > 0. && y * 0.68 > x.abs().max(z.abs()) {
            1
        } else if x.abs() > z.abs() * 0.77 {
            0
        } else {
            2
        };
        let sign = p[axis].signum();
        if y > -0.065
            && (z < 0.06 || y > 0.035)
            && let Some(hit) = self.hit(p, axis, sign)
        {
            let need = sign * (hit.p[axis] - p[axis]) + if hat { 0.001 } else { 0.0055 };
            if (0.0..0.049).contains(&need) {
                p[axis] += sign * need;
            }
        }
        if hat {
            // Keep the lower locks free. Compress the crown inside the
            // actual hat band, including the sides of low baseball caps.
            let i = sector(x, z);
            let rim = self.band[i]
                .min(self.band[(i + 15) % 16])
                .min(self.band[(i + 1) % 16])
                .min(self.top - 0.086);
            let k = ((p[1] - rim + 0.018) / 0.035).clamp(0., 1.);
            let k = k * k * (3. - 2. * k);
            p[0] *= 1. - 0.29 * k;
            p[2] *= 1. - 0.26 * k;
            p[1] = p[1].min(self.top - 0.033);
        }
        rigid(p, 8)
    }
    pub fn beard(&self, id: u8, [x, y, z]: P) -> Vertex {
        let burns = (25..=31).contains(&id);
        let moustache = matches!(id,6|19..=24|37..=43);
        let mut p = [x * 0.95, self.lip + (y + 0.060) * 0.90, z];
        if moustache {
            // Preserve the droop of the ends but attach the central band
            // between the mouth seam and nose for each individual cut.
            let (mid, height) = match id {
                6 | 20 => (-0.051, 0.58),
                19 => (-0.052, 0.53),
                21 | 22 => (-0.049, 0.50),
                23 | 24 => (-0.054, 0.54),
                37 => (-0.052, 0.50),
                38 | 43 => (-0.050, 0.53),
                39 => (-0.045, 0.44),
                40 => (-0.052, 0.55),
                41 => (-0.053, 0.55),
                _ => (-0.049, 0.54),
            };
            p[1] = self.lip + 0.012 + (y - mid) * blend(height, 0.86, (x.abs() - 0.013) * 55.);
            if x.abs() < 0.016 {
                p[1] = p[1].clamp(self.lip + 0.002, self.lip + 0.018);
            }
        }
        let axis = if burns || (x.abs() > 0.044 && z < 0.074) {
            0
        } else {
            2
        };
        let sign = if axis == 0 { x.signum() } else { 1. };
        if axis == 0 {
            p[2] -= 0.008;
        }
        let drop = (1.543 - p[1]).max(0.);
        let mut sample = p;
        sample[1] += drop;
        if let Some(mut v) = self.hit(sample, axis, sign) {
            let distance = (p[axis] - v.p[axis]) * sign;
            let thick = matches!(id, 1 | 3 | 4 | 7 | 8 | 12..=14 | 34 | 35);
            let relief = if thick {
                0.36
            } else if moustache {
                0.18
            } else {
                0.09
            };
            p[axis] = v.p[axis]
                + sign
                    * ((if moustache { 0.0038 } else { 0.003 })
                        + distance.clamp(0., 0.04) * relief);
            p[axis] = blend(p[axis], if axis == 2 { z - 0.009 } else { x }, drop * 24.);
            v.p = p;
            return v;
        }
        rigid(p, 8)
    }
    pub fn site(&self, i: usize) -> Vertex {
        let side = if matches!(i, 2 | 4 | 6 | 8 | 10 | 13 | 15) {
            1.
        } else {
            -1.
        };
        let nose = (0..=32)
            .filter_map(|j| self.front(0., self.lip + 0.021 + j as f32 * 0.001))
            .max_by(|a, b| a.p[2].total_cmp(&b.p[2]))
            .map_or(1.610, |v| v.p[1]);
        let (x, y, z) = match i {
            2 | 3 => (0.074, 1.605, -0.008),
            4 | 5 => (0.081, 1.622, -0.024),
            6 | 7 => (0.084, 1.644, -0.023),
            8 | 9 => (0.047, nose + 0.052, 0.087),
            10 | 12 => (0.014, nose - 0.003, 0.112),
            11 => (0., nose - 0.013, 0.113),
            13 | 14 => (0.014, self.lip - 0.006, 0.104),
            15 | 16 => (0.017, self.lip + 0.006, 0.104),
            17 => (0., self.lip - 0.007, 0.109),
            _ => (0., nose + 0.025, 0.102),
        };
        let p = [x * side, y, z];
        let mut anchor = if i < 8 {
            // Search for the outer helix near this level on the morphed ear.
            (-5..=5)
                .filter_map(|j| self.hit([p[0], y, z + j as f32 * 0.0015], 0, side))
                .max_by(|a, b| a.p[0].abs().total_cmp(&b.p[0].abs()))
        } else {
            self.front(p[0], p[1])
        }
        .unwrap_or(rigid(p, 8));
        if i < 8 {
            anchor.p[0] -= side * 0.002;
        } else if i == 18 {
            // Bridge bar passes through the nose, with both ends exposed.
            anchor.p[2] -= 0.004;
        } else {
            anchor.p[2] += 0.0008;
        }
        anchor
    }
}

// The SR1 coat is authored with lowered arms. Map its sleeve centerline
// to the current bind rig instead of assuming a particular T-pose.
pub(in super::super) fn coat([x, y, z]: P, palette: &CharacterPalette) -> Vertex {
    let bind = &palette.skinning().hierarchy_inverse_bind_pose;
    let joint = |i: usize| {
        let a = pose::inverse(&bind[i]);
        [a[12], a[13], a[14]]
    };
    let side = if x < 0. { -1. } else { 1. };
    let u = x.abs();
    let arm = if side * joint(10)[0] > 0. { 10 } else { 14 };
    // Give the outer coat clearance over the waistband during hip twists.
    let ease = (1. - (y - 0.96).abs() * 4.).clamp(0., 1.);
    let mut p = [
        x * (1.09 + 0.14 * ease),
        y * 1.026,
        z * (1.12 + 0.12 * ease),
    ];
    let weights = |p: P, a: usize, b: usize, t: f32| {
        let w = (255. * t.clamp(0., 1.)).round() as u8;
        Vertex {
            p,
            bones: [a as u8, b as u8, 0, 0],
            weights: [255 - w, w, 0, 0],
        }
    };
    let sleeve = (0.63 * (u - 0.186) + 0.78 * (1.407 - y)).clamp(0., 0.548);
    if y > 0.89 && (u > 0.24 || (u > 0.143 && y > 1.20 && z.abs() < 0.125)) {
        let t = (sleeve / 0.275).min(1.94);
        let a = arm + usize::from(t > 1.);
        let f = t - (a - arm) as f32;
        let (start, end) = (joint(a), joint(a + 1));
        let d = sub(end, start);
        let length = dot(d, d).sqrt().max(0.001);
        let shoulder = (1. - t * 1.5).max(0.);
        // Reserve room for the skater's inner sleeves at the bicep
        // and elbow. Taper to the original fit at the open cuffs.
        let clearance = 1.15 + 0.24 * (1.8 - t).clamp(0., 1.);
        let dy = ((u - 0.186) * 0.78 + (y - 1.407) * 0.63) * clearance + shoulder * 0.017;
        let mix = ((u - 0.135) * 13.).clamp(0., 1.);
        let offset = [
            -d[1] * side * dy / length,
            d[0] * side * dy / length,
            (z + 0.022 - 0.016 * (t - 1.).max(0.)) * (clearance + shoulder * 0.17),
        ];
        p = std::array::from_fn(|i| blend(p[i], start[i] + d[i] * f + offset[i], mix));
        if mix < 1. {
            return weights(p, 5, arm, mix);
        }
        return weights(p, arm, arm + 1, (t - 0.74) * 2.);
    }
    if y < 0.98 {
        let leg = if side * joint(17)[0] > 0. { 17 } else { 21 };
        let panel = pose::BONES + usize::from(x > 0.);
        return weights(
            p,
            leg,
            panel,
            0.42 + 0.55 * ((0.99 - y) * 1.4).clamp(0., 1.),
        );
    }
    let level = ((y - 0.98) * 8.).clamp(0., 4.);
    let a = 1 + level as usize;
    weights(p, a, a + 1, level.fract())
}

// Two independent spring panels lag hip movement and follow the thighs.
// Clamp elapsed time and reinitialize across travel cuts and menu changes.
#[derive(Default)]
pub(crate) struct Hem {
    previous: Option<(std::time::Instant, P)>,
    angle: [f32; 2],
    velocity: [f32; 2],
}
impl Hem {
    pub(in super::super) fn advance(
        &mut self,
        palette: &CharacterPalette,
        matrices: &mut Vec<pose::Matrix>,
    ) {
        let now = std::time::Instant::now();
        let inv = &palette.skinning().hierarchy_inverse_bind_pose;
        let bind = |i| pose::inverse(&inv[i]);
        let hip = pose::multiply(&matrices[1], &bind(1));
        let current = [hip[12], hip[13], hip[14]];
        let (time, prev) = self
            .previous
            .replace((now, current))
            .unwrap_or((now, current));
        let dt = now.duration_since(time).as_secs_f32();
        let delta = sub(current, prev);
        let cut = dt > 0.2 || dot(delta, delta) > 1.;
        let dt = dt.clamp(0.001, 0.033);
        let speed = dot(delta, [matrices[1][8], matrices[1][9], matrices[1][10]]) / dt;
        for i in 0..2 {
            let thigh = if (bind(17)[12] > 0.) == (i == 1) {
                17
            } else {
                21
            };
            let target =
                (speed * 0.041 + (matrices[thigh][6] - matrices[1][6]) * 0.36).clamp(-0.52, 0.52);
            if cut {
                self.velocity[i] = 0.;
                self.angle[i] = 0.;
            } else {
                self.velocity[i] += dt * (58. * (target - self.angle[i]) - 10. * self.velocity[i]);
                self.angle[i] += dt * self.velocity[i];
            }
            let (s, c) = self.angle[i].sin_cos();
            let swing = [
                1.,
                0.,
                0.,
                0.,
                0.,
                c,
                s,
                0.,
                0.,
                -s,
                c,
                0.,
                0.,
                1. - c,
                -s,
                1.,
            ];
            matrices.push(pose::multiply(&matrices[1], &swing));
        }
    }
}

pub(in super::super) fn hat([x, y, z]: P, face: &Face) -> Vertex {
    // Align the band to the crown. Only ease out the inner radius
    // so the wide brim and plume keep their original proportions.
    let band = (1. - ((x.abs() - 0.095) * 8.).max(0.)).max(0.);
    rigid(
        [
            x * (1. + 0.12 * band),
            face.top + (y - 1.719) + z * 0.045,
            z * 1.06 - 0.017,
        ],
        8,
    )
}

// Sample the active pants instead of assuming the SR2 medium waist matches.
// The source slopes down towards the fly and the buckle stands proud.
pub(in super::super) struct Waist {
    y: f32,
    radius: [f32; 32],
}
impl Waist {
    pub fn new(palette: &CharacterPalette) -> Self {
        let mut ring = Self {
            y: 0.955,
            radius: [0.; 32],
        };
        for part in &palette.skinning().parts {
            let c = &palette.scene().components[part.component_index];
            if c.name != "Pants" {
                continue;
            }
            let lod = &c.models[part.model_index].lods[part.lod_index];
            let Some(mesh) = lod.arena.meshes.first() else {
                continue;
            };
            let points = &mesh.geometry.positions;
            // The first UV strip is the exposed boxer waistband. Use the
            // outer denim seam, as the native belt builder does.
            let uv = mesh
                .geometry
                .attributes
                .iter()
                .find(|a| a.semantic == Sem::TextureCoordinate(0));
            let high = points
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let v = match uv.map(|a| &a.values) {
                        Some(Values::Float2(v)) => v.get(i)?[1],
                        Some(Values::Float4(v)) => v.get(i)?[1],
                        _ => 1.,
                    };
                    (v >= 0.09).then_some(p[1] * 2. + 0.8)
                })
                .fold(0., f32::max);
            ring.y = high.clamp(0.89, 1.016) - 0.042;
            for &[x, y, z] in points {
                let (x, y, z) = (2. * x, 2. * y + 0.8, 2. * z + 0.01);
                if (y - ring.y).abs() > 0.037 {
                    continue;
                }
                for (i, r) in ring.radius.iter_mut().enumerate() {
                    let (s, c) = (std::f32::consts::TAU * i as f32 / 32.).sin_cos();
                    if (x * c - z * s).abs() < 0.032 {
                        *r = r.max(x * s + z * c);
                    }
                }
            }
            break;
        }
        ring
    }
    pub fn place(&self, [x, y, z]: P) -> Vertex {
        let a = x.atan2(z + 0.021);
        let t = (a / std::f32::consts::TAU * 32.).rem_euclid(32.);
        let i = t as usize % 32;
        let (s, c) = a.sin_cos();
        let base = 0.123 + 0.046 * s * s;
        let radius = |i: usize| {
            if self.radius[i] > 0.08 {
                self.radius[i]
            } else {
                base
            }
        };
        let fit = blend(radius(i), radius((i + 1) % 32), t.fract());
        // The lower edge crosses the upper thigh blend. Ease it out as
        // the jeans widen so that the rigid strap clears the hip crease.
        let flare = ((1.055 - y) * 0.12).clamp(0., 0.007);
        let r = fit + 0.006 + flare + (x.hypot(z + 0.021) - base).clamp(-0.001, 0.010);
        rigid([r * s, self.y + 0.57 * (y - 1.037), r * c - 0.01], 1)
    }
}
