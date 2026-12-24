//! Travel staging in world coordinates. Meshes and materials stay in their native passes.
use super::{CameraView, END, Flight, MIDDLE, Point, Style, dot, lerp, pitch, smooth};
use skate2_core::world_particles::ParticleVertex;
use std::f32::consts::TAU;
// The stock taxi bind pose places the front axle along local +Z.
#[derive(Clone, Copy, Debug)]
pub(in super::super) struct CabPose {
    pub(in super::super) root: [f32; 16],
    pub(in super::super) distance: f32,
}

fn ground(point: Point, blocked: &impl Fn(Point, Point) -> bool) -> Option<f32> {
    // travel_lane_blocked casts a 22 cm sphere. Find the first support
    // from above, including the radius in the final height correction.
    let start = offset(point, [0., 1., 0.], -0.18);
    let mut low = start;
    low[1] -= 2.4;
    if !blocked(start, low) {
        return None;
    }
    let mut high = start[1];
    for _ in 0..10 {
        let mid = (low[1] + high) * 0.5;
        if blocked(start, [low[0], mid, low[2]]) {
            low[1] = mid;
        } else {
            high = mid;
        }
    }
    Some(high - 0.22)
}

fn offset(a: Point, b: Point, d: f32) -> Point {
    std::array::from_fn(|i| a[i] + b[i] * d)
}
pub(super) fn forwards(v: CameraView) -> Point {
    let m = v.clip_from_world;
    let len = m[3].hypot(m[11]).max(0.0001);
    [m[3] / len, 0., m[11] / len]
}
fn axes(v: CameraView, (side, angle): (f32, f32)) -> (Point, Point) {
    let f = forwards(v);
    let right = super::cross(f, [0., 1., 0.]);
    let side = side * if dot(right, v.right) < 0. { -1. } else { 1. };
    let (s, c) = angle.sin_cos();
    (
        std::array::from_fn(|i| right[i] * side * c + f[i] * s),
        std::array::from_fn(|i| f[i] * c - right[i] * side * s),
    )
}

impl Flight {
    // Probe the roof and kerb clearance once at each end. Prefer a side
    // view with a clear boarding area, then a longer unobstructed run.
    pub(in super::super) fn pick_lane(
        &mut self,
        v: CameraView,
        hips: Point,
        blocked: &impl Fn(Point, Point) -> bool,
    ) {
        if self.style != Style::Cab || self.lane.is_some() {
            return;
        }
        // The spawn marker is initially above the pavement. Wait for the
        // body to settle before locking the shot and probing the road.
        if self.arriving() && self.phase() > 0.82 {
            return;
        }
        let mut best = u32::MAX;
        let center = if self.holding() { self.origin } else { hips };
        let v = if self.holding() {
            self.start
        } else {
            self.arrival.unwrap_or(v)
        };
        let ground_y = ground(center, blocked).unwrap_or(center[1] - 0.92);
        let mut pivot = center;
        pivot[1] = ground_y + 0.46;
        let direction = if self.arriving() { -1. } else { 1. };
        // Prefer a short walk. In a bowl or beside a divider also try a
        // pickup a little farther away, without moving the simulation.
        'shots: for separation in [2.08, 3.45, 4.8] {
            for step in [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6] {
                let turn = step as f32 * TAU / 12.;
                let shot = super::sky::yaw(v, turn);
                for lane in [
                    (1., -0.72),
                    (-1., -0.72),
                    (1., -0.32),
                    (-1., -0.32),
                    (1., 0.32),
                    (-1., 0.32),
                ] {
                    let (r, f) = axes(shot, lane);
                    let mut eye = offset(center, forwards(shot), -6.65);
                    eye[1] += 1.17;
                    eye = offset(eye, shot.right, lane.0 * separation * 0.46);
                    let mut penalty = if blocked(center, eye) { 120 } else { 0 };
                    let stop = offset(offset(pivot, r, separation), f, direction * 0.66);
                    if blocked(eye, stop) {
                        penalty += 80;
                    }
                    for x in [-0.88, 0., 0.88] {
                        let wheel = offset(stop, r, x);
                        if blocked(offset(wheel, f, -2.85), offset(wheel, f, 2.85)) {
                            penalty += 60;
                        }
                        for z in [-2.5, -1.52, 0., 1.52, 2.5] {
                            let low = offset(wheel, f, z);
                            let up = offset(low, [0., 1., 0.], 1.42);
                            if blocked(up, low) {
                                penalty += 36;
                            }
                            if !blocked(up, offset(low, [0., 1., 0.], -0.55)) {
                                penalty += 24;
                            }
                        }
                        if blocked(wheel, offset(wheel, f, 16.)) {
                            penalty += 16;
                        }
                        if blocked(wheel, offset(wheel, f, -9.)) {
                            penalty += 5;
                        }
                        if penalty >= best {
                            break;
                        }
                    }
                    if penalty >= best {
                        continue;
                    }
                    // Fit the chassis to its real axle footprint, and reject
                    // cases where a wheel would straddle a kerb or a drop.
                    let mut heights = [0.; 4];
                    for (h, (x, z)) in heights.iter_mut().zip([
                        (-0.846, 1.778),
                        (0.846, 1.778),
                        (-0.846, -1.417),
                        (0.846, -1.417),
                    ]) {
                        let mut at = offset(offset(stop, r, x), f, z * direction);
                        at[1] = center[1];
                        *h = ground(at, blocked).unwrap_or(ground_y);
                    }
                    let [a, b, c, d] = heights;
                    let grade = (a + b - c - d) * direction / (2. * 3.195);
                    let camber = (b + d - a - c) / (4. * 0.846);
                    let level = (a + b + c + d) * 0.25 - grade * direction * 0.1805;
                    let uneven = (a + d - b - c).abs()
                        + (level - ground_y).abs()
                        + grade.abs()
                        + camber.abs();
                    penalty += (uneven * 64.) as u32;
                    penalty += ((separation - 2.) * 2.) as u32;
                    if penalty < best {
                        best = penalty;
                        self.lane = Some(lane);
                        self.turn = turn;
                        self.separation = separation;
                        self.road =
                            Some([level, grade.clamp(-0.23, 0.23), camber.clamp(-0.23, 0.23)]);
                        if best <= 2 {
                            break 'shots;
                        }
                    }
                }
            }
        }
        if std::env::var_os("SKATE2_DIAGNOSTIC_TRAVEL_SHOTS").is_some() {
            eprintln!(
                "Taxi lane {:?} turn {} clearance penalty {best} ground {ground_y} separation {} road {:?}",
                self.lane, self.turn, self.separation, self.road
            );
        }
    }
    pub(super) fn staged(&self) -> bool {
        matches!(self.style, Style::Cab | Style::Tunnel | Style::Launch)
    }
    pub(in super::super) fn concealed(&self) -> bool {
        match self.style {
            Style::Cab => self.phase() >= 0.414,
            Style::Tunnel => self.phase() >= 0.66,
            _ => false,
        }
    }
    fn phase(&self) -> f32 {
        (self.time.min(END - self.time) / MIDDLE).clamp(0., 1.)
    }
    pub(in super::super) fn land(&mut self, hips: Point) {
        self.subject = hips;
        if self.arriving() && self.staged() {
            if self.phase() > 0.80 && matches!(self.style, Style::Cab | Style::Tunnel) {
                self.anchor = Some(hips);
            } else {
                self.anchor.get_or_insert(hips);
            }
        }
    }
    fn center(&self) -> Point {
        self.anchor.unwrap_or(self.origin)
    }
    pub(super) fn shot(&self, shot: CameraView, live: CameraView) -> CameraView {
        let cab = self.style == Style::Cab;
        let p = smooth(self.phase() / 0.14);
        let v = if self.arriving() && p < 1. {
            live
        } else {
            shot
        };
        let v = super::sky::yaw(v, self.turn * p);
        let f = forwards(v);
        let mut eye = offset(self.center(), f, if cab { -6.65 } else { -3.6 });
        eye[1] += if cab { 1.17 } else { 2.0 };
        if cab {
            eye = offset(
                eye,
                v.right,
                self.lane.unwrap_or((1., 0.)).0 * self.separation * 0.46,
            );
        }
        let m = v.clip_from_world;
        let angle = m[7].atan2(m[3].hypot(m[11]));
        let amount = (angle + if cab { 0.21 } else { 0.56 }) / (angle + TAU / 4.).max(0.01);
        pitch(v, lerp(v.position, eye, p), amount * p)
    }
    pub(in super::super) fn props(
        &self,
        v: CameraView,
        hips: Point,
    ) -> (Point, Vec<ParticleVertex>) {
        if self.style == Style::Launch {
            return self.sky_props();
        }
        if !self.staged() {
            return Default::default();
        }
        let p = self.phase();
        let center = self.center();
        let mut shift = std::array::from_fn(|i| (center[i] - hips[i]) * smooth(p / 0.14));
        if self.style == Style::Tunnel {
            shift[1] -= 2.65 * ((p - 0.24) / 0.42).clamp(0., 1.).powi(2);
        } else {
            let seated = smooth((p - 0.245) / 0.18);
            let (r, _) = axes(v, self.lane.unwrap_or((1., -0.59)));
            shift = offset(shift, r, (self.separation - 0.44) * seated);
            shift[1] -= 0.66 * seated;
        }
        (shift, Vec::new())
    }

    pub(in super::super) fn portal(&self) -> [f32; 4] {
        if self.style != Style::Tunnel {
            return [0.; 4];
        }
        let p = self.phase();
        let open = smooth((p - 0.03) / 0.25) * smooth((0.85 - p) / 0.19);
        let [x, y, z] = self.center();
        [x, y - 0.92, z, 1.22 * open]
    }

    pub(in super::super) fn taxi(&self) -> Option<CabPose> {
        if self.style != Style::Cab {
            return None;
        }
        let p = self.phase();
        let direction = if self.arriving() { -1. } else { 1. };
        let shot = self.arrival.unwrap_or(self.start);
        let (r, f) = axes(super::sky::yaw(shot, self.turn), self.lane?);
        let z = 31. * ((p - 0.5) / 0.47).max(0.).powi(2) - 14. * (1. - (p / 0.20).min(1.)).powi(2)
            + direction * 0.66;
        let mut at = offset(offset(self.center(), r, self.separation), f, z);
        let [level, grade, camber] = self.road?;
        at[1] = level + grade * (z - direction * 0.66);
        let unit = |d: Point| d.map(|x| x / dot(d, d).sqrt());
        let forward = unit([f[0] * direction, grade * direction, f[2] * direction]);
        let normal = unit(offset(offset([0., 1., 0.], f, -grade), r, -camber));
        let side = unit(super::cross(normal, forward));
        Some(CabPose {
            root: [
                side[0], side[1], side[2], 0., normal[0], normal[1], normal[2], 0., forward[0],
                forward[1], forward[2], 0., at[0], at[1], at[2], 1.,
            ],
            distance: z * direction,
        })
    }
}
