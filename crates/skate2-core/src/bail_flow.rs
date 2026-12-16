//! Fixed-step cosmetic liquid. Each replay sample stores the live drops,
//! not the emitters, so reversing time never reruns collision queries.
use super::{Separation, Spatter, Sweep};
type V = [f32; 3];
pub(crate) type Spray = [[[f32; 4]; 2]; 32];

fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn offset(a: V, b: V, t: f32) -> V {
    std::array::from_fn(|k| a[k] + t * b[k])
}
fn unit(v: V) -> V {
    let l = dot(v, v).sqrt();
    if l > 0.0001 {
        v.map(|x| x / l)
    } else {
        [0., -1., 0.]
    }
}
fn xyz(p: [f32; 4]) -> V {
    [p[0], p[1], p[2]]
}
pub(super) fn noise(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9e3779b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85ebca6b);
    ((x ^ (x >> 13)) >> 8) as f32 / 16777216.
}

impl Spatter {
    // Store area, rather than taking the max radius of two hits. Only
    // merge on the same plane. Opposite faces of a thin wall stay separate.
    pub(crate) fn start_face_flow(&mut self) {
        self.bleeding[23] = 144;
    }

    pub(super) fn land(&mut self, at: V, normal: V, size: f32, key: usize) {
        if !at.iter().chain(&normal).all(|x| x.is_finite()) || dot(normal, normal) < 0.25 {
            return;
        }
        let n = unit(normal);
        let mut best = None;
        let mut dist = f32::MAX;
        for (i, (pair, _)) in self.sites.iter().enumerate() {
            let delta = offset(at, xyz(pair[0]), -1.);
            let d = dot(delta, delta);
            if dot(n, xyz(pair[1])) > 0.96
                && dot(delta, n).abs() < 0.015
                && d < dist
                && d < (0.59 * (size + pair[0][3])).powi(2)
            {
                best = Some(i);
                dist = d;
            }
        }
        if let Some(id) = best {
            let (pair, age) = &mut self.sites[id];
            let r = pair[0][3];
            let area = r * r + size * size;
            let weight = (size * size / area).min(0.42);
            for k in 0..3 {
                pair[0][k] += (at[k] - pair[0][k]) * weight;
            }
            pair[0][3] = area.sqrt().min(0.65);
            *age = (*age).min(230);
            return;
        }
        if self.sites.len() >= 96 {
            let old = self
                .sites
                .iter()
                .enumerate()
                .max_by_key(|(_, (_, age))| *age)
                .unwrap()
                .0;
            self.sites.swap_remove(old);
        }
        // A stable patch seed varies impacts from one emitter. Never hash
        // the moving centroid while the surface grows.
        let seed = (self.tick.wrapping_mul(31) ^ (key as u32 * 17) ^ self.sites.len() as u32) % 997;
        self.sites.push((
            [
                [at[0], at[1], at[2], size],
                [n[0], n[1], n[2], (seed + 1) as f32],
            ],
            0,
        ));
    }
    fn emit(&mut self, p: V, v: V, volume: f32, id: usize) {
        if !p.iter().chain(&v).all(|x| x.is_finite()) {
            return;
        }
        let Some(slot) = self.spray.iter_mut().find(|s| s[0][3] == 0.) else {
            return;
        };
        *slot = [
            [p[0], p[1], p[2], volume],
            [v[0], v[1], v[2], (id + 1) as f32],
        ];
    }
    fn step(&mut self, sweep: &mut impl FnMut(&[(V, V)], &mut [Sweep])) {
        let mut lines = [([0.; 3], [0.; 3]); 32];
        let mut ids = [0; 32];
        let mut hits = [Err(()); 32];
        let mut count = 0;
        for i in 0..self.spray.len() {
            let [p, v] = self.spray[i];
            if p[3] <= 0. {
                continue;
            }
            let vel = offset(xyz(v).map(|x| x * 0.996), [0., -9.81, 0.], 1. / 60.);
            let start = xyz(p);
            let end = offset(start, vel, 1. / 60.);
            // An impact during the previous tick can leave the emitter
            // barely inside the support plane. Sweep from above it once.
            let age = v[3].fract();
            let from = if age == 0. && vel[1] < 0. {
                offset(start, [0., 1., 0.], 0.022)
            } else {
                start
            };
            lines[count] = (from, end);
            ids[count] = i;
            count += 1;
            self.spray[i][1] = [vel[0], vel[1], vel[2], v[3]];
        }
        if count == 0 {
            return;
        }
        sweep(&lines[..count], &mut hits[..count]);
        for j in 0..count {
            let i = ids[j];
            let (from, end) = lines[j];
            let [p, v] = self.spray[i];
            let age = v[3].fract();
            let vel = xyz(v);
            if let Ok(Some((normal, t))) = hits[j]
                && (0.0..=1.).contains(&t)
            {
                let at = offset(from, offset(end, from, -1.), t);
                let id = v[3] as usize - 1;
                self.land(at, normal, p[3], id);
                if std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some() {
                    eprintln!(
                        "HoM drop landed source={id} point={at:?} normal={normal:?} sites={}",
                        self.sites.len()
                    );
                }
                self.spray[i] = [[0.; 4]; 2];
            } else if age >= 0.70 {
                self.spray[i] = [[0.; 4]; 2];
            } else {
                self.spray[i] = [
                    [end[0], end[1], end[2], p[3]],
                    [vel[0], vel[1], vel[2], v[3] + 1. / 256.],
                ];
            }
        }
    }
    pub(crate) fn advance_flow(
        &mut self,
        parts: &Separation,
        anchors: Option<[V; 4]>,
        mut sweep: impl FnMut(&[(V, V)], &mut [Sweep]),
    ) {
        self.step(&mut sweep);
        let Some([hip, head, left, right]) = anchors else {
            self.bleeding = [0; 25];
            return;
        };
        let up = unit(offset(head, hip, -1.));
        let span = offset(head, hip, -1.);
        let base = offset(hip, span, 0.13);
        let half = parts.pose[5];
        // Rotate through active sources when the sprite budget is full.
        for j in 0..6 {
            let g = (j + self.tick as usize) % 6;
            let [pos, plane, motion] = parts.pose[g];
            let id = pos[3] as usize;
            if id == 0 {
                continue;
            }
            let age = (motion[3] * 60.).round() as u32;
            if age > 360 {
                continue;
            }
            let r = id - 1;
            let fallback = match g {
                4 => offset(hip, span, 0.78),
                5 => base,
                2 | 3 => offset(
                    hip,
                    offset(if g == 2 { left } else { right }, hip, -1.),
                    if r == 17 || r == 21 { 0.26 } else { 0.72 },
                ),
                _ => offset(hip, span, 0.65),
            };
            let mut root = if g == 5 {
                base
            } else {
                parts.centres[r].unwrap_or(fallback)
            };
            let mut axis = match g {
                4 => up,
                5 => up.map(|x| -x),
                0 | 1 => unit(offset(root, offset(hip, span, 0.65), -1.)),
                _ => unit(offset(root, hip, -1.)),
            };
            if g == 4 {
                root = fallback;
            }
            if (g == 2 || g == 3) && half[0][3] > 0. {
                let yaw = half[1][3];
                axis = [yaw.cos(), 0., yaw.sin()];
                root = offset(
                    xyz(half[0]),
                    axis,
                    if r == 17 || r == 21 { 0.31 } else { 0.72 },
                );
                root = offset(
                    root,
                    [-axis[2], 0., axis[0]],
                    if g == 2 { 0.096 } else { -0.096 },
                );
            }
            let n = xyz(plane);
            let along = [plane[3].cos(), 0., plane[3].sin()];
            let out = unit(offset(along, n, -dot(along, n))).map(|x| -x);
            for side in 0..2 {
                let seed = age + g as u32 * 451 + side * 109;
                let interval = if age < 90 {
                    5
                } else if age < 190 {
                    10
                } else {
                    17
                };
                if age > 0 && (age + g as u32 * 2 + side * 3) % interval != 0 {
                    continue;
                }
                let (p, dir) = if side == 0 {
                    (root, axis)
                } else {
                    (xyz(pos), out)
                };
                let pulse =
                    (1. - age as f32 / 145.).max(0.) * (0.62 + 0.38 * (age as f32 * 0.23).cos());
                let jitter = [
                    noise(seed + 11) - 0.5,
                    noise(seed + 17) - 0.5,
                    noise(seed + 19) - 0.5,
                ];
                let mut speed = offset(
                    dir.map(|x| x * (2.95 * pulse + 0.09)),
                    jitter,
                    0.92 * pulse + 0.08,
                );
                speed[1] += 1.15 * pulse - 0.19;
                if side == 1 {
                    speed = offset(speed, xyz(motion), 0.44);
                }
                let vol = if g == 5 { 0.14 } else { 0.103 };
                self.emit(
                    p,
                    speed,
                    vol * (0.68 + 0.32 * noise(seed + 37)),
                    r + side as usize * 25,
                );
            }
        }
        for r in 0..25 {
            let ticks = self.bleeding[r];
            if ticks == 0 {
                continue;
            }
            self.bleeding[r] -= 1;
            if ticks % 12 != 0 || parts.missing(r) {
                continue;
            }
            let Some(p) = parts.centres[if r == 23 {
                0
            } else if r == 24 {
                22
            } else {
                r
            }] else {
                continue;
            };
            let seed = self.tick.wrapping_add(r as u32);
            self.emit(
                p,
                [noise(seed) - 0.5, -0.5, noise(seed ^ 73) - 0.5],
                0.058,
                r,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Impact;
    use super::*;

    #[test]
    fn bleeding_follows_a_moving_intact_body_and_stops_on_recovery() {
        let mut blood = Spatter::default();
        let mut parts = Separation::default();
        let mut hits = [None; 25];
        hits[4] = Some(Impact {
            point: [1., 1., 1.],
            world: true,
            force: 1.,
            normal: [0., 1., 0.],
            direct_ratio: 0.55,
            acceleration: 5.,
        });
        let mut levels = [0; 25];
        levels[4] = 5;
        blood.update(levels, hits);
        for i in 0..=12 {
            let mut velocity = [0.; 3];
            parts.advance(Some([0.; 4]), levels, &[None; 25]);
            parts.collide(Some(5), [i as f32, 1., 0.], &mut velocity, 1.);
            blood.advance_flow(&parts, Some([[0.; 3]; 4]), |_, out| out.fill(Ok(None)));
        }
        assert!(
            blood
                .spray
                .iter()
                .any(|drop| drop[0][0] == 12. && drop[0][3] > 0.)
        );
        blood.advance_flow(&parts, None, |_, out| out.fill(Ok(None)));
        assert_eq!(blood.bleeding, [0; 25]);
    }

    #[test]
    fn remote_pool_outweighs_small_nearby_marks() {
        let mut blood = Spatter::default();
        for i in 0..18 {
            blood.land([i as f32 * 0.09, 0., 0.], [0., 1., 0.], 0.03, 3);
        }
        blood.land([5., 0., 0.], [0., 1., 0.], 0.22, 26);
        assert!(
            blood
                .rows()
                .chunks_exact(2)
                .any(|site| site[0][0] == 5. && site[0][3] == 0.22)
        );
    }

    #[test]
    fn only_the_swept_drop_can_add_volume() {
        let mut blood = Spatter::default();
        blood.emit([1., 0.4, 1.], [1., 0., 0.], 0.1, 27);
        let mut hit = None;
        for _ in 0..50 {
            blood.step(&mut |lines, out| {
                let (a, b) = lines[0];
                out[0] = (|| {
                    if b[1] > 0. {
                        return Ok(None);
                    }
                    let u = a[1] / (a[1] - b[1]);
                    hit = Some(offset(a, offset(b, a, -1.), u));
                    Ok(Some(([0., 1., 0.], u)))
                })();
            });
        }
        assert_eq!(blood.sites.len(), 1);
        assert_eq!(xyz(blood.sites[0].0[0]), hit.unwrap());
        assert!(blood.spray.iter().all(|d| d[0][3] == 0.));
        blood.land(hit.unwrap(), [0., 1., 0.], 0.1, 3);
        assert_eq!(blood.sites.len(), 1);
        assert!((blood.sites[0].0[0][3].powi(2) - 0.02).abs() < 1e-6);
        blood.land(hit.unwrap(), [1., 0., 0.], 0.1, 3);
        assert_eq!(blood.sites.len(), 2);
        blood.emit([0.; 3], [0.; 3], 0.1, 2);
        for _ in 0..200 {
            blood.step(&mut |_, out| out.fill(Err(())));
        }
        assert_eq!(blood.sites.len(), 2);
    }

    #[test]
    fn all_twelve_cut_faces_emit_and_a_minor_hit_cannot_split_the_waist() {
        let mut parts = Separation::default();
        let anchors = [[0., 1., 0.], [0., 1.6, 0.], [0.1, 0., 0.], [-0.1, 0., 0.]];
        let mut hit = [None; 25];
        hit[13] = Some(Impact {
            direct_ratio: 3.,
            world: true,
            point: anchors[0],
            normal: [0., 1., 0.],
            force: 1.,
            acceleration: 5.,
        });
        parts.advance(Some([0.; 4]), [6; 25], &hit);
        parts.advance(Some([0.; 4]), [6; 25], &[None; 25]);
        assert_eq!(parts.pose[5][0][3], 0.);
        parts.burst([0.; 4], anchors);
        let mut blood = Spatter::default();
        blood.advance_flow(&parts, Some(anchors), |_, out| out.fill(Ok(None)));
        assert_eq!(blood.spray.iter().filter(|d| d[0][3] > 0.).count(), 12);
        for p in parts.render_pose() {
            let id = p[0][3].floor();
            for key in [id, id + 25.] {
                assert!(blood.spray.iter().any(|d| d[1][3] == key));
            }
        }
    }

    #[test]
    fn direct_hits_vary_and_replay_tags_remain_stable() {
        let mut totals = [0; 3];
        for n in 1..65 {
            let mut parts = Separation::default();
            let mut hit = [None; 25];
            let contact = Some(Impact {
                direct_ratio: 2.2,
                world: true,
                point: [n as f32 * 0.127, 1., 3.],
                normal: [0., 1., 0.],
                force: 1.,
                acceleration: 21.,
            });
            hit[23] = contact;
            hit[13] = contact;
            parts.advance(Some([0.; 4]), [6; 25], &hit);
            parts.advance(Some([0.; 4]), [6; 25], &[None; 25]);
            let tags = parts.render_pose().map(|p| p[0][3]);
            assert_ne!(parts.crushed, tags[4] > 0.);
            totals[0] += usize::from(parts.crushed);
            totals[1] += usize::from(tags[4] > 0.);
            totals[2] += usize::from(tags[5] > 0.);
            parts.advance(Some([0.; 4]), [6; 25], &[None; 25]);
            assert_eq!(parts.render_pose().map(|p| p[0][3]), tags);
        }
        assert!(totals.iter().all(|&c| c > 0 && c < 64));
    }
}
