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

// Eight azimuths and five elevations. The high bit group selects a
// deeper variant. Replays store the sector, never a new random draw.
pub(super) fn head_sector(axes: Option<[V; 2]>, normal: V, seed: u32, accel: f32) -> u8 {
    let [look, spine] = axes.unwrap_or([[0., 0., 1.], [0., 1., 0.]]);
    let cross = |a: V, b: V| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let front = unit(look);
    let side = unit(cross(spine, front));
    let up = unit(cross(front, side));
    let hit = unit(normal.map(|x| -x));
    let yaw = (dot(hit, side).atan2(dot(hit, front)) / std::f32::consts::FRAC_PI_4).round() as i32;
    let pitch = (dot(hit, up).clamp(-1., 1.).asin() / 0.67)
        .round()
        .clamp(-2., 2.) as i32;
    let deep = accel > 17.8 || noise(seed ^ 427) > 0.53;
    7 + ((pitch + 2) * 8 + yaw.rem_euclid(8)) as u8 + 40 * u8::from(deep)
}

// Outcomes per side: unaffected, displaced, tethered, released.
// Select once for this hit. No frame or playback rerolls.
pub(super) fn eye_modes(code: u8, seed: u32, accel: f32) -> [u8; 2] {
    let yaw = f32::from((code - 7) % 8) * std::f32::consts::FRAC_PI_4;
    let pitch = (f32::from((code - 7) % 40 / 8) - 2.) * 0.67;
    let crush = code >= 47;
    std::array::from_fn(|i| {
        let side = if i == 0 { -1. } else { 1. };
        let facing = (0.69 * yaw.cos() + 0.62 * yaw.sin() * side) * pitch.cos();
        if facing < 0.17 || pitch.abs() > 1.2 {
            return 0;
        }
        let roll = noise(seed ^ (937 + i as u32 * 379));
        if !crush {
            return 1;
        }
        if accel > 17. && roll < 0.29 {
            3
        } else if roll < 0.84 {
            2
        } else {
            1
        }
    })
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

impl Spatter {
    // Two ten-node tubes at the upper cut, then two six-node optic
    // tethers. The first point of each strip stays on its skinned anchor.
    fn simulate_soft(
        &mut self,
        parts: &Separation,
        waist: V,
        head: V,
        up: V,
        sweep: &mut impl FnMut(&[(V, V)], &mut [Sweep]),
    ) {
        let look = unit(parts.head_axes.map_or([0., 0., 1.], |a| a[0]));
        let right = unit(cross(up, look));
        let mut lines = [([0.; 3], [0.; 3]); 32];
        let mut slots = [0; 32];
        let mut count = 0;
        for (first, len) in [(0, 10), (10, 10), (20, 6), (26, 6)] {
            let eye = first >= 20;
            let mode = if eye {
                parts.eye_modes[(first - 20) / 6]
            } else if parts.pose[5][0][3] > 0. {
                2
            } else {
                0
            };
            if mode == 0 {
                continue;
            }
            let sign = if first == 0 || first == 20 { -1. } else { 1. };
            let root = if eye {
                offset(offset(head, right, sign * 0.031), look, 0.071)
            } else {
                offset(waist, right, sign * 0.034)
            };
            let fresh = self.soft[first][3] == 0.;
            let age = parts.pose[5][2][3];
            let unfurl = (age * 1.65).clamp(0., 1.);
            let spacing = if eye {
                0.015
            } else if first == 0 {
                0.013 + 0.037 * unfurl
            } else {
                0.011 + 0.024 * unfurl
            };
            self.soft[first] = [root[0], root[1], root[2], mode as f32];
            if mode == 1 {
                continue;
            }
            let begin = if mode == 3 { len - 1 } else { 1 };
            for j in begin..len {
                let i = first + j;
                let t = j as f32;
                let dir = if eye {
                    look
                } else {
                    offset(up.map(|v| -v), right, 0.56 * sign * (t * 0.63).sin())
                };
                let p = if fresh {
                    offset(root, dir, t * spacing)
                } else {
                    xyz(self.soft[i])
                };
                let mut delta = if fresh {
                    dir.map(|x| x * if eye { 0.044 } else { 0.019 })
                } else {
                    offset(p, self.previous_soft[i], -1.)
                };
                let speed = dot(delta, delta).sqrt();
                let drag = if mode == 3 { 0.992 } else { 0.94 };
                delta = delta.map(|v| v * drag * (0.36 / speed.max(0.36)));
                let mut next = offset(p, delta, 1.);
                next[1] -= 9.81 / 3600.;
                self.previous_soft[i] = p;
                self.soft[i] = [next[0], next[1], next[2], mode as f32];
            }
            if mode == 2 {
                for _ in 0..5 {
                    for j in (1..len).rev() {
                        let i = first + j;
                        let a = xyz(self.soft[i - 1]);
                        let b = xyz(self.soft[i]);
                        let d = offset(b, a, -1.);
                        let correction = dot(d, d).sqrt() - spacing;
                        let adj = unit(d);
                        for k in 0..3 {
                            if j > 1 {
                                self.soft[i - 1][k] += 0.5 * correction * adj[k];
                            }
                            self.soft[i][k] -= correction * adj[k] * if j == 1 { 1. } else { 0.5 };
                        }
                    }
                }
                // Bound extension even on a teleport or sudden roll.
                for j in 1..len {
                    let i = first + j;
                    let a = xyz(self.soft[i - 1]);
                    let d = offset(xyz(self.soft[i]), a, -1.);
                    if dot(d, d) > spacing * spacing {
                        self.soft[i][..3].copy_from_slice(&offset(a, unit(d), spacing));
                    }
                }
            }
            for j in begin..len {
                let i = first + j;
                slots[count] = i;
                let mut from = self.previous_soft[i];
                let mut to = xyz(self.soft[i]);
                from[1] += 0.012;
                to[1] -= if eye && j < len - 1 { 0.003 } else { 0.015 };
                lines[count] = (from, to);
                count += 1;
            }
        }
        if count == 0 {
            return;
        }
        let mut hits = [Err(()); 32];
        sweep(&lines[..count], &mut hits[..count]);
        for j in 0..count {
            let Ok(Some((n, t))) = hits[j] else { continue };
            if !(0.0..=1.).contains(&t) {
                continue;
            }
            let i = slots[j];
            let (a, b) = lines[j];
            let hit = offset(a, offset(b, a, -1.), t);
            let at = offset(
                hit,
                unit(n),
                if (21..25).contains(&i) || (27..31).contains(&i) {
                    0.004
                } else {
                    0.016
                },
            );
            self.soft[i][..3].copy_from_slice(&at);
            self.previous_soft[i] = offset(at, offset(self.previous_soft[i], at, -1.), 0.53);
        }
    }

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
                && d < (0.47 * (size + pair[0][3])).powi(2)
            {
                best = Some(i);
                dist = d;
            }
        }
        if let Some(id) = best {
            let (pair, age) = &mut self.sites[id];
            let r = pair[0][3];
            let area = r * r + size * size;
            let weight = (size * size / area).min(0.22);
            for k in 0..3 {
                pair[0][k] += (at[k] - pair[0][k]) * weight;
            }
            pair[0][3] = area.sqrt().min(0.65);
            *age = (*age).min(230);
            return;
        }
        if self.sites.len() >= 192 {
            // Existing marks are persistent. At capacity allow nearby drops
            // to feed existing pools, never recycle an earlier footprint.
            return;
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
            self.origins = [[None; 25]; 2];
            self.soft = [[0.; 4]; 32];
            return;
        };
        let up = unit(offset(head, hip, -1.));
        let span = offset(head, hip, -1.);
        let base = offset(hip, span, 0.13);
        let half = parts.pose[5];
        if half[0][3] > 0. || parts.crushed {
            self.simulate_soft(parts, base, head, up, &mut sweep);
        }
        // Rotate through active sources when the sprite budget is full.
        for j in 0..6 {
            let g = (j + self.tick as usize) % 6;
            let [pos, plane, motion] = parts.pose[g];
            let id = pos[3] as usize;
            if id == 0 {
                continue;
            }
            let age = (motion[3] * 60.).round() as u32;
            if age > 420 {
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
                let id = r + side as usize * 25;
                let (p, dir) = if side == 0 {
                    (root, axis)
                } else {
                    (xyz(pos), out)
                };
                let trail = &mut self.origins[side as usize][r];
                let mut inherited = if side == 1 { xyz(motion) } else { [0.; 3] };
                if let Some(prev) = trail.replace(p) {
                    let travel = offset(p, prev, -1.);
                    if side == 0 && dot(travel, travel) < 0.36 {
                        inherited = travel.map(|x| x * 60.);
                    }
                }
                let moving = dot(inherited, inherited) > 1.;
                let pattern = (id as u32 + 3) * 7919;
                let seed = age + pattern;
                let life = if side == 0 { 360. } else { 265. } + noise(pattern) * 60.;
                let remaining = (1. - age as f32 / life).max(0.);
                let wave = (age as f32 * (0.21 + 0.09 * noise(pattern ^ 23))
                    + noise(pattern ^ 3) * 6.28)
                    .cos();
                let surge = (1. - age as f32 / (83. + 85. * noise(pattern ^ 29))).max(0.);
                let pulse = surge * (0.54 + 0.46 * wave);
                let chance =
                    0.047 + 0.09 * remaining + 0.22 * pulse + if moving { 0.18 } else { 0. };
                if remaining <= 0. || (age > 0 && noise(seed ^ 0xb21) > chance) {
                    continue;
                }
                let jitter = [
                    noise(seed + 11) - 0.5,
                    noise(seed + 17) - 0.5,
                    noise(seed + 19) - 0.5,
                ];
                let mut speed = offset(
                    dir.map(|x| x * (0.18 + pulse * (1.5 + noise(seed) * 2.8))),
                    jitter,
                    0.21 + 1.65 * pulse,
                );
                speed = offset(speed, inherited, 0.6 + noise(seed ^ 10) * 0.29);
                speed[1] += 0.65 * pulse - 0.6;
                // Interleave short downward drips with arterial pulses.
                if moving && noise(seed ^ 230) < 0.54 {
                    speed[1] -= 1.8;
                }
                let vol = match r {
                    13 => 0.143,
                    2 | 6 | 15 | 19 => 0.075,
                    0 | 17 | 21 => 0.126,
                    _ => 0.098,
                };
                self.emit(
                    p,
                    speed,
                    vol * (0.43 + 0.65 * noise(seed + 37)) * (0.63 + 0.37 * remaining),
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
    fn eye_response_respects_direction_severity_and_side() {
        assert_eq!(eye_modes(23, 93, 13.), [1, 1]);
        assert_eq!(eye_modes(27, 93, 20.), [0, 0]);
        assert_eq!(eye_modes(25, 93, 13.), [0, 1]);
        assert_eq!(eye_modes(29, 93, 13.), [1, 0]);
        let outcomes: Vec<_> = (0..256).map(|s| eye_modes(63, s, 22.)).collect();
        assert!(outcomes.iter().any(|pair| pair[0] != pair[1]));
        for mode in 1..=3 {
            assert!(outcomes.iter().any(|pair| pair.contains(&mode)));
        }
        assert!((0..256).all(|s| !eye_modes(63, s, 15.).contains(&3)));
    }

    #[test]
    fn anchored_soft_parts_follow_the_body_while_free_eye_falls_independently() {
        let mut blood = Spatter::default();
        let mut parts = Separation::default();
        parts.eye_modes = [2, 3];
        parts.pose[5][0][3] = 13.;
        parts.pose[5][2][3] = 1.;
        for tick in 0..60 {
            let x = tick as f32 * 0.02;
            blood.simulate_soft(
                &parts,
                [x, 1., 0.],
                [x, 1.6, 0.],
                [0., 1., 0.],
                &mut |_, out| out.fill(Ok(None)),
            );
        }
        for (first, last, limit) in [(0, 9, 0.451), (10, 19, 0.316), (20, 25, 0.076)] {
            let d = offset(xyz(blood.soft[last]), xyz(blood.soft[first]), -1.);
            assert!(dot(d, d).sqrt() < limit);
            assert!(blood.soft[first][0] > 1.);
        }
        assert!(blood.soft[31][0] < 0.1 && blood.soft[31][1] < 0.);
        blood.advance_flow(&parts, None, |_, out| out.fill(Ok(None)));
        assert_eq!(blood.soft, [[0.; 4]; 32]);
    }

    #[test]
    fn trail_lasts_until_next_bail_or_travel_from_nearest_site() {
        let mut b = Spatter::default();
        b.observe_bail([0.; 4], true);
        for i in 0..220 {
            b.land([i as f32, 0., 0.], [0., 1., 0.], 0.03, 3);
        }
        b.observe_bail([300., 0., 0., 0.], true);
        assert_eq!(b.sites.len(), 192);
        assert_eq!(b.rows()[0][0], 0.);
        b.cosmetics([6; 25]);
        b.observe_bail([300., 0., 0., 0.], false);
        assert_eq!(b.cosmetics([0; 25]), [5; 25]);
        assert!(b.rows()[0][3] > 0.);
        b.observe_bail([300., 0., 0., 0.], true);
        assert_eq!(b.cosmetics([0; 25]), [0; 25]);
        assert_eq!(b.rows()[0][3], 0.);
        b.land([300., 0., 0.], [0., 1., 0.], 0.03, 3);
        b.observe_bail([421., 0., 0., 0.], false);
        assert_eq!(b.rows()[0][3], 0.);
    }

    #[test]
    fn long_slide_keeps_both_ends_and_spin_limit_is_local() {
        let mut blood = Spatter::default();
        for i in 0..150 {
            blood.land([i as f32 * 0.3, 0., 0.], [0., 1., 0.], 0.03, 3);
        }
        let rows = blood.rows();
        assert_eq!(
            rows.chunks_exact(2).filter(|pair| pair[0][3] > 0.).count(),
            150
        );
        assert!(rows[0][3] > 0. && rows[298][0] > 44.);
        let mut parts = Separation::default();
        parts.damage[3] = 6;
        let w = [0., 0., 42.];
        assert_eq!(parts.limit_spin(4, w), [0., 0., 17.]);
        assert_eq!(parts.limit_spin(8, w), w);
        parts.pose[0][0][3] = 4.;
        assert_eq!(parts.limit_spin(4, w), [0., 0., 10.]);
    }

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
