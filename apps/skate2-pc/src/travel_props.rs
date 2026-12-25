//! Travel staging in world coordinates. Meshes and materials stay in their native passes.
use super::{CameraView, END, Flight, MIDDLE, Point, Style, dot, lerp, pitch, smooth};
use skate2_core::world_particles::ParticleVertex;
use std::f32::consts::TAU;
// Normalized times within the pickup shot. The cut and visibility
// change must agree even if a slow frame spans the entire stop.
const STOP: f32 = 0.415;
const CUT: f32 = 0.495;
pub(super) const CAB_REVEAL: f32 = 0.82;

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

fn sample(route: &[Point], distance: f32) -> Point {
    let d = (32. + distance).clamp(0., 63.999);
    lerp(route[d as usize], route[d as usize + 1], d.fract())
}
impl Flight {
    // Use the lane in its traffic direction on both legs. Store the sampled
    // curve in the shot so streaming cannot invalidate the vehicle's path.
    pub(in super::super) fn try_road(
        &mut self,
        v: CameraView,
        hips: Point,
        query: &impl Fn(Point) -> Option<Vec<Point>>,
        blocked: &impl Fn(Point, Point) -> bool,
    ) {
        if self.style != Style::Cab
            || self.lane.is_some()
            || (self.arriving() && self.phase() > CAB_REVEAL)
        {
            return;
        }
        let center = if self.holding() { self.origin } else { hips };
        let Some(route) = query(center).filter(|p| p.len() == 65) else {
            return;
        };
        let at = route[32];
        let mut r = offset(at, center, -1.);
        r[1] = 0.;
        let separation = dot(r, r).sqrt();
        if !(2.0..=6.3).contains(&separation) {
            return;
        }
        r = r.map(|x| x / separation);
        let mut tangent = offset(route[33], route[31], -1.);
        tangent[1] = 0.;
        let len = dot(tangent, tangent).sqrt();
        if len < 0.5 || dot(tangent, r).abs() > len * 0.28 {
            return;
        }
        let f = tangent.map(|x| x / len);
        let mut door = offset(at, r, -1.2);
        door[1] += 0.92;
        if blocked(center, door) {
            return;
        }
        for x in [-0.82, 0., 0.82] {
            let p = offset(offset(at, r, x), [0., 1., 0.], 0.72);
            if blocked(offset(p, f, -2.7), offset(p, f, 2.7)) {
                return;
            }
        }
        let base = if self.holding() {
            self.start
        } else {
            self.arrival.unwrap_or(v)
        };
        let old = forwards(base);
        let desired = offset(f, r, 0.88);
        let turn = desired[0].atan2(desired[2]) - old[0].atan2(old[2]);
        let shot = super::sky::yaw(base, turn);
        let side = dot(shot.right, r).signum();
        let mut eye = offset(
            offset(center, forwards(shot), -6.65),
            shot.right,
            side * separation * 0.46,
        );
        eye[1] += 1.17;
        if blocked(eye, door) || blocked(eye, center) {
            return;
        }
        self.turn = turn;
        self.lane = Some((side, 0.72));
        self.separation = separation;
        self.road = Some([at[1], 0., 0.]);
        if std::env::var_os("SKATE2_DIAGNOSTIC_TRAVEL_SHOTS").is_some() {
            eprintln!("Taxi RAIN stop {at:?} tangent {f:?} separation {separation}");
        }
        self.route = Some(route);
    }

    fn stop_axes(&self) -> (Point, Point) {
        if let Some(route) = &self.route {
            let mut r = offset(route[32], self.center(), -1.);
            r[1] = 0.;
            let mut f = offset(route[33], route[31], -1.);
            f[1] = 0.;
            let len = dot(f, f).sqrt();
            return (r.map(|x| x / self.separation), f.map(|x| x / len));
        }
        axes(
            super::sky::yaw(self.arrival.unwrap_or(self.start), self.turn),
            self.lane.unwrap_or((1., -0.59)),
        )
    }

    fn driving_away(&self) -> bool {
        self.style == Style::Cab && self.time >= CUT * MIDDLE && self.time <= MIDDLE
    }

    // Lock the reverse angle once, before streaming changes the street.
    // Prefer the far kerb. If obstructed, try the near side and a high view.
    pub(in super::super) fn frame_departure(&mut self, blocked: &impl Fn(Point, Point) -> bool) {
        if !self.holding() || self.style != Style::Cab || self.departure.is_some() {
            return;
        }
        let Some([level, _, _]) = self.road else {
            return;
        };
        let (r, f) = self.stop_axes();
        let mut car = offset(self.origin, r, self.separation);
        car[1] = level + 0.88;
        let mut eye = offset(car, f, -5.2);
        eye[1] += 1.25;
        for (side, height) in [(3.8, 0.8), (-2.6, 0.65), (0., 2.8)] {
            let mut candidate = offset(offset(car, f, -6.4), r, side);
            candidate[1] += height;
            if !blocked(car, candidate) && !blocked(candidate, offset(car, f, 3.)) {
                eye = candidate;
                break;
            }
        }
        let aim = offset(offset(car, f, 2.2), eye, -1.);
        let old = forwards(self.start);
        let view = super::sky::yaw(self.start, aim[0].atan2(aim[2]) - old[0].atan2(old[2]));
        let m = view.clip_from_world;
        let elevation = m[7].atan2(m[3].hypot(m[11]));
        let target = aim[1].atan2(aim[0].hypot(aim[2]));
        let tilt = (elevation - target) / (elevation + TAU / 4.).max(0.01);
        self.departure = Some(pitch(view, eye, tilt));
    }

    // Probe the roof and kerb clearance once at each end. Prefer a side
    // view with a clear stop, then a longer unobstructed run.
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
        if self.arriving() && self.phase() > CAB_REVEAL {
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
        // Prefer a close stop. In a bowl or beside a divider also try a
        // pickup a little farther away, without moving the simulation.
        'shots: for separation in [2.08, 3.45, 4.8] {
            for step in [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6] {
                let turn = step as f32 * TAU / 12.;
                let shot = super::sky::yaw(v, turn);
                // Positive angles put the door on the camera-facing flank.
                // Probe shallower views only where the side view is blocked.
                for lane in [
                    (1., 0.92),
                    (-1., 0.92),
                    (1., 0.68),
                    (-1., 0.68),
                    (1., 0.42),
                    (-1., 0.42),
                ] {
                    let (r, f) = axes(shot, lane);
                    let mut eye = offset(center, forwards(shot), -6.65);
                    eye[1] += 1.17;
                    eye = offset(eye, shot.right, lane.0 * separation * 0.46);
                    let mut penalty = if blocked(center, eye) { 120 } else { 0 };
                    let stop = offset(offset(pivot, r, separation), f, 0.66);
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
                        let mut at = offset(offset(stop, r, x), f, z);
                        at[1] = center[1];
                        *h = ground(at, blocked).unwrap_or(ground_y);
                    }
                    let [a, b, c, d] = heights;
                    let grade = (a + b - c - d) / (2. * 3.195);
                    let camber = (b + d - a - c) / (4. * 0.846);
                    let level = (a + b + c + d) * 0.25 - grade * 0.1805;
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
            Style::Cab => self.driving_away(),
            Style::Tunnel => self.phase() >= 0.66,
            _ => false,
        }
    }
    pub(super) fn phase(&self) -> f32 {
        (self.time.min(END - self.time) / MIDDLE).clamp(0., 1.)
    }
    pub(in super::super) fn land(&mut self, hips: Point) {
        self.subject = hips;
        if self.arriving() && self.staged() {
            if (self.style == Style::Cab && self.lane.is_none())
                || (self.style == Style::Tunnel && self.phase() > 0.80)
            {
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
        if self.driving_away()
            && let Some(view) = self.departure
        {
            return view;
        }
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
        _v: CameraView,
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
        self.lane?;
        let (r, f) = self.stop_axes();
        // Keep both journeys moving with traffic. Brake into a short hold
        // at pickup. The destination shot skips the stop entirely.
        let z = 0.66
            + if self.arriving() {
                let t = (CAB_REVEAL - p).max(0.) / CAB_REVEAL;
                4. * t + 20. * t * t
            } else if p < STOP {
                -10. * (1. - p / STOP).powi(2)
            } else {
                18. * ((p - CUT).max(0.) / (1. - CUT)).powi(2)
            };
        let mut at = offset(offset(self.center(), r, self.separation), f, z);
        let [level, grade, camber] = self.road?;
        at[1] = level + grade * (z - 0.66);
        let unit = |d: Point| d.map(|x| x / dot(d, d).sqrt());
        let (forward, normal) = if let Some(route) = &self.route {
            at = sample(route, z);
            let delta = offset(sample(route, z + 0.65), sample(route, z - 0.65), -1.);
            let ahead = unit(delta);
            (ahead, unit(offset([0., 1., 0.], ahead, -ahead[1])))
        } else {
            (
                unit([f[0], grade, f[2]]),
                unit(offset(offset([0., 1., 0.], f, -grade), r, -camber)),
            )
        };
        let side = unit(super::cross(normal, forward));
        Some(CabPose {
            root: [
                side[0], side[1], side[2], 0., normal[0], normal[1], normal[2], 0., forward[0],
                forward[1], forward[2], 0., at[0], at[1], at[2], 1.,
            ],
            distance: z,
        })
    }
}
