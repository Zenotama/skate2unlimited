//! CE has no stock ear hardware. Create one lightweight head-bound item
//! for both ears, including the inner wall instead of a shader cutout.
use super::{Image, ce_fit, ce_picture};
use crate::beta_piercings::{Finish, Gauge, GaugeEar, worn_marker};
use crate::character::CharacterScene;
use skate2_net::codec::Writer;

const STEPS: u32 = 32;

#[derive(Default)]
struct Sleeves {
    points: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Sleeves {
    fn add(&mut self, center: [f32; 3], gauge: Gauge, u: f32) {
        // Same cylindrical section as the local sleeve. The receiving head
        // has no ear-angle morph, so use its original orientation.
        let s = gauge.stretch;
        let extra = (s - 1.).max(0.);
        let side = center[0].signum();
        let (sin, cos) = (side * 0.4).sin_cos();
        let rotate = |x: f32, y: f32, z: f32| [x * cos - z * sin, y, x * sin + z * cos];
        let scale = 1. + 1.65 * s;
        let width = 1. + 0.35 * s.min(1.);
        let bore = if gauge.tunnel { 0.00355 } else { 0. };
        let profile = [
            (-0.0038, bore),
            (-0.0038, 0.0049),
            (-0.0028, 0.0049),
            (-0.002, 0.00455),
            (0.002, 0.00455),
            (0.0028, 0.0049),
            (0.0038, 0.0049),
            (0.0038, bore),
            (-0.0038, bore),
        ];
        for pair in profile.windows(2) {
            let (x0, r0) = pair[0];
            let (x1, r1) = pair[1];
            if r0 == 0. && r1 == 0. {
                continue;
            }
            let dx = (x1 - x0) * width;
            let dr = (r1 - r0) * scale;
            let len = dx.hypot(dr);
            let base = self.points.len() as u32;
            for &(x, radius) in pair {
                for j in 0..STEPS {
                    let (a, b) = (std::f32::consts::TAU * j as f32 / STEPS as f32).sin_cos();
                    let [x, y, z] = rotate(x * width, radius * b * scale, radius * a * scale);
                    self.points.push([
                        center[0] + x + side * 0.004 * extra,
                        center[1] + y - 0.006 * s - 0.0025 * extra,
                        center[2] + z,
                    ]);
                    self.normals
                        .push(rotate(-dr / len, dx * b / len, dx * a / len));
                    self.uv.push([u, 0.5]);
                }
            }
            for j in 0..STEPS {
                let a = base + j;
                let b = base + (j + 1) % STEPS;
                if r0 > 0. {
                    self.indices.extend([a, b, a + STEPS]);
                }
                if r1 > 0. {
                    self.indices.extend([a + STEPS, b, b + STEPS]);
                }
            }
        }
    }

    fn encode(self) -> Vec<u8> {
        let mut data = Writer::new();
        data.u8(0);
        data.u8(0); // CE transfers skin weights from its own head.
        data.u32(self.points.len() as u32);
        data.u32(self.indices.len() as u32);
        for v in self
            .points
            .into_iter()
            .flatten()
            .chain(self.normals.into_iter().flatten())
            .chain(self.uv.into_iter().flatten())
        {
            data.f32(v);
        }
        for i in self.indices {
            data.u32(i);
        }
        data.into_vec()
    }
}

pub(super) fn build(scene: &CharacterScene, head: u64) -> Option<(u64, Vec<u8>)> {
    let custom = scene.customizations.as_ref()?;
    let models = &scene
        .components
        .iter()
        .find(|p| p.name == "Piercings")?
        .models;
    let mut sleeves = Sleeves::default();
    let mut location = None;
    let mut pixels = vec![[255; 4]; 32];
    for (i, ear) in GaugeEar::BOTH.into_iter().enumerate() {
        let Some(model) = models
            .iter()
            .find(|m| GaugeEar::from_model(m.asset_id) == Some(ear))
        else {
            continue;
        };
        let marker = worn_marker(&custom.colours, custom.is_male, model.asset_id)?;
        let lod = model.lods.iter().min_by_key(|l| l.level)?;
        let bounds = &lod.arena.meshes.first()?.bounding_box;
        let center = std::array::from_fn(|i| bounds.minimum[i].midpoint(bounds.maximum[i]));
        let [r, g, b, _] = Finish::read(marker).shader();
        for row in pixels.chunks_exact_mut(8) {
            for pixel in &mut row[i * 4..i * 4 + 4] {
                *pixel = [r, g, b, 1.].map(|v| (v.sqrt() * 255.).round() as u8);
            }
        }
        sleeves.add(
            center,
            Gauge::from_marker(marker),
            if i == 0 { 0.25 } else { 0.75 },
        );
        location.get_or_insert(if i == 0 { "ear_left" } else { "ear_right" });
    }
    let location = location?;
    let texture = ce_picture::texture(&Image {
        width: 8,
        height: 4,
        pixels,
        gif: None,
    })?;
    ce_fit::placed(
        head,
        "Ear jewelry",
        &texture,
        &sleeves.encode(),
        "Piercings",
        location,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ears_share_one_bounded_ce_item() {
        let mut mesh = Sleeves::default();
        for (side, tunnel, u) in [(1., true, 0.25), (-1., false, 0.75)] {
            mesh.add(
                [0.08 * side, 1.61, 0.],
                Gauge {
                    stretch: 1.,
                    tunnel,
                },
                u,
            );
        }
        let mut texture = vec![0, 1, 8, 0, 4, 0];
        texture.extend([0; 16]);
        let (_, bytes) = ce_fit::placed(
            1,
            "Ear jewelry",
            &texture,
            &mesh.encode(),
            "Piercings",
            "ear_left",
        )
        .unwrap();
        skate2_net::ce_items::check_item(&bytes).unwrap();
        assert!(bytes.len() < 48 * 1024);
    }

    #[test]
    fn tunnel_and_plug_have_different_bores_and_bounded_indices() {
        for tunnel in [false, true] {
            let mut mesh = Sleeves::default();
            let model = 0xeb44_00af_b729_5e58;
            mesh.add(
                [0.08, 1.61, 0.],
                Gauge {
                    stretch: Gauge::limit(model),
                    tunnel,
                },
                0.25,
            );
            assert!(
                mesh.indices
                    .iter()
                    .all(|&i| (i as usize) < mesh.points.len())
            );
            assert_eq!(mesh.indices.len() % 3, 0);
            let y = mesh.points.iter().map(|v| v[1]);
            let diameter =
                y.clone().fold(f32::NEG_INFINITY, f32::max) - y.fold(f32::INFINITY, f32::min);
            assert!((diameter - 0.0508 * 4.9 / 4.55).abs() < 1e-5);
            let center =
                (mesh.points[STEPS as usize][1] + mesh.points[STEPS as usize * 3 / 2][1]) * 0.5;
            let bore = mesh.points[0][1] - center;
            assert!(if tunnel {
                bore > 0.019
            } else {
                bore.abs() < 1e-5
            });
        }
    }
}
