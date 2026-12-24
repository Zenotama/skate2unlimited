//! Follow the rendered skater along a continuous world-space arc. The
//! simulation still teleports through the owner's normal streaming gate.
use super::{
    CameraView, END, Flight, MIDDLE, Point, Style, dot, lerp, pitch, props::forwards, smooth,
};
use skate2_core::world_particles::ParticleVertex;
use std::f32::consts::{PI, TAU};
fn plus(a: Point, b: Point, d: f32) -> Point {
    std::array::from_fn(|i| a[i] + d * b[i])
}
pub(super) fn yaw(mut v: CameraView, angle: f32) -> CameraView {
    let (s, c) = angle.sin_cos();
    let turn = |[x, y, z]: Point| [x * c + z * s, y, z * c - x * s];
    let m = &mut v.clip_from_world;
    for i in 0..4 {
        let before = [m[i], m[4 + i], m[8 + i]];
        let after = turn(before);
        [m[i], m[4 + i], m[8 + i]] = after;
        m[12 + i] += dot(before, v.position) - dot(after, v.position);
    }
    v.right = turn(v.right);
    v.forward = turn(v.forward);
    v.up = turn(v.up);
    v
}
impl Flight {
    pub(in super::super) fn airborne(&self) -> bool {
        self.style == Style::Launch
    }
    fn climb(&self) -> f32 {
        ((self.time.min(END - self.time) / MIDDLE - 0.072) / 0.928).clamp(0., 1.)
    }
    fn bearing(&self) -> Point {
        let [x, _, z] = plus(self.goal, self.origin, -1.);
        let len = x.hypot(z);
        if len < 0.5 {
            forwards(self.start)
        } else {
            [x / len, 0., z / len]
        }
    }
    fn location(&self) -> Point {
        let t = self.time / END;
        let p = self.climb();
        let destination = lerp(self.goal, self.subject, smooth((t - 0.70) / 0.19));
        let mut pt = lerp(self.origin, destination, smooth((t - 0.105) / 0.79));
        let delta = plus(self.goal, self.origin, -1.);
        let height = (44. + 0.14 * delta[0].hypot(delta[2])).min(264.) + delta[1].abs() * 0.54;
        // A quick preload, fast take-off, weightless apex and short settling dip.
        let foot = self.time.min(END - self.time) / MIDDLE;
        let dip = if foot < 0.105 {
            (PI * foot / 0.105).sin().powi(2) * 0.095
        } else {
            0.
        };
        pt[1] += height * (p * (2. - p)) * smooth(p / 0.19) - dip;
        pt
    }
    pub(super) fn chase(&self, live: CameraView) -> CameraView {
        let (base, pivot) = if self.arriving() {
            (live, self.subject)
        } else {
            (self.start, self.origin)
        };
        let m = base.clip_from_world;
        let p = self.climb();
        let k = smooth(p / 0.43);
        let axis = forwards(base);
        let way = self.bearing();
        let desired = way[0].atan2(way[2]);
        let turn = (desired - axis[0].atan2(axis[2]) + PI).rem_euclid(TAU) - PI
            + 0.39 * (self.time * TAU / END).sin();
        let tilt = m[7].atan2(m[3].hypot(m[11]));
        let slope = 0.16 + 0.28 * (self.time * TAU / END + PI).sin();
        let distance = 3.28 + 0.46 * (PI * self.time / END).sin();
        // Rotate the arm with the lens. Lerp of absolute eye positions
        // swings through the subject when the destination is behind us.
        let base_arm = plus(base.position, pivot, -1.);
        let forward = [m[3], m[7], m[11]];
        let v = yaw(
            pitch(
                base,
                base.position,
                k * (tilt + slope) / (tilt + TAU / 4.).max(0.01),
            ),
            turn * k,
        );
        let mut arm = [0.; 3];
        for (basis, projected) in [
            (base.right, v.right),
            (base.up, v.up),
            (
                forward,
                [
                    v.clip_from_world[3],
                    v.clip_from_world[7],
                    v.clip_from_world[11],
                ],
            ),
        ] {
            arm = plus(
                arm,
                projected,
                dot(base_arm, basis) * (1. - k) / dot(basis, basis).max(0.0001),
            );
        }
        let f = [
            v.clip_from_world[3],
            v.clip_from_world[7],
            v.clip_from_world[11],
        ];
        arm = plus(arm, f, -distance * k / dot(f, f).sqrt().max(0.001));
        pitch(v, plus(self.location(), arm, 1.), 0.)
    }

    pub(in super::super) fn loose_motion(&self) -> (f32, f32, f32) {
        let weight = smooth(self.climb() / 0.18);
        (weight, self.air_time, self.time / END)
    }

    pub(in super::super) fn bank(&self) -> Point {
        if !self.airborne() {
            return [0.; 3];
        }
        let k = smooth(self.climb() / 0.53);
        let [x, _, z] = self.bearing();
        // Rotation vector around the cross-track axis in world space.
        let angle = k * (1.16 - 0.48 * (self.time * TAU / END).sin());
        let roll = k * (0.35 * (self.air_time * 2.7).sin() + 0.14 * (self.air_time * 4.4).sin());
        [z * angle + x * roll, 0., -x * angle + z * roll]
    }
    pub(super) fn sky_props(&self) -> (Point, Vec<ParticleVertex>) {
        let center = self.location();
        let shift = plus(center, self.subject, -1.);
        let p = self.climb();
        if p <= 0. {
            return (shift, Vec::new());
        }
        let mut verts = Vec::new();
        let mut face = |positions: [Point; 4], color: [f32; 4]| {
            verts.extend(positions.map(|position| ParticleVertex {
                position,
                color,
                uv: [0.5; 2],
            }))
        };
        let way = self.bearing();
        let right = [way[2], 0., -way[0]];
        let xyz = |x: f32, h: f32, d: f32| {
            let mut pos = plus(plus(center, way, d), right, x);
            pos[1] += h;
            pos
        };
        let mut seed = 7173u32;
        let mut rand = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16777216.
        };
        for _ in 0..62 {
            let angle = rand() * TAU;
            let radius = 1.5 + rand() * 3.7;
            let z = (rand() * 22. - self.air_time * 31.).rem_euclid(22.) - 4.;
            let x = angle.cos() * radius;
            let y = angle.sin() * radius;
            let tip = xyz(x, y, z + 0.6 + 2.2 * rand());
            face(
                [xyz(x - 0.009, y, z), xyz(x + 0.009, y, z), tip, tip],
                [0.96, 0.99, 1., smooth(p / 0.22) * 0.39],
            );
        }
        (shift, verts)
    }
}
