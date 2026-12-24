//! Travel-only world geometry. The particle pass supplies depth-tested unlit
//! quads. The opaque travel pass writes depth, including between panels.
use super::{CameraView, END, Flight, MIDDLE, Point, Style, dot, lerp, pitch, smooth};
use skate2_core::world_particles::ParticleVertex;
use std::f32::consts::TAU;
type Ink = [f32; 4];
const BLACK: Ink = [0.012, 0.014, 0.019, 1.];
const TRIM: Ink = [0.091, 0.10, 0.12, 1.];
const CHROME: Ink = [0.65, 0.68, 0.69, 1.];
const GOLD: Ink = [0.94, 0.47, 0.024, 1.];
const GLASS: Ink = [0.048, 0.108, 0.16, 1.];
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
        let mut best = u32::MAX;
        // Rotate the entire stationary shot when the original camera faces
        // a wall. A lengthwise cast alone misses a divider parallel to the
        // lane and a solid curb when the cast starts inside it.
        let center = if self.holding() { self.origin } else { hips };
        let v = if self.holding() { self.start } else { v };
        let mut pivot = center;
        pivot[1] -= 0.44;
        'shots: for turn in [0., 1.05, -1.05, 2.10, -2.10, TAU / 2.] {
            let shot = super::sky::yaw(v, turn);
            let mut eye = offset(center, forwards(shot), -5.5);
            eye[1] += 1.24;
            let blocked_camera = blocked(center, eye);
            for lane in [(1., 0.52), (-1., 0.52), (1., -0.36), (-1., -0.36)] {
                let (r, f) = axes(shot, lane);
                let mut penalty = if blocked_camera { 80 } else { 0 };
                for x in [1.24, 1.94, 2.64] {
                    let wheel = offset(pivot, r, x);
                    if blocked(offset(wheel, f, -2.7), offset(wheel, f, 2.7)) {
                        penalty += 16;
                    }
                    for z in [-2., -0.7, 0., 0.7, 2.] {
                        let low = offset(wheel, f, z);
                        let up = offset(low, [0., 1., 0.], 1.48);
                        if blocked(up, low) || blocked(pivot, low) {
                            penalty += 12;
                        }
                        // Reject drop-offs as well as high spots.
                        if !blocked(up, offset(low, [0., 1., 0.], -0.92)) {
                            penalty += 6;
                        }
                    }
                    if blocked(offset(wheel, f, 2.7), offset(wheel, f, 17.)) {
                        penalty += 2;
                    }
                    if penalty >= best {
                        break;
                    }
                }
                if penalty < best {
                    best = penalty;
                    self.lane = Some(lane);
                    self.turn = turn;
                    if best == 0 {
                        break 'shots;
                    }
                }
            }
        }
        if std::env::var_os("SKATE2_DIAGNOSTIC_TRAVEL_SHOTS").is_some() {
            eprintln!(
                "Taxi lane {:?} turn {} clearance penalty {best}",
                self.lane, self.turn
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
            self.anchor.get_or_insert(hips);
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
        let mut eye = offset(self.center(), f, if cab { -5.5 } else { -3.6 });
        eye[1] += if cab { 1.24 } else { 2.0 };
        if cab {
            eye = offset(eye, v.right, self.lane.unwrap_or((1., 0.)).0 * 0.92);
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
        deck: Option<[f32; 16]>,
    ) -> (Point, Vec<ParticleVertex>) {
        if self.style == Style::Launch {
            return self.sky_props();
        }
        if !self.staged() {
            return Default::default();
        }
        let p = self.phase();
        let mut center = self.center();
        let mut shift = std::array::from_fn(|i| (center[i] - hips[i]) * smooth(p / 0.14));
        let h = deck
            .map(|d| hips[1] - d[13] + 0.085)
            .filter(|h| (0.52..1.16).contains(h))
            .unwrap_or(0.92);
        center[1] -= h - 0.026;
        let f = forwards(v);
        let mut geo = Mesh {
            center,
            right: v.right,
            f,
            vertices: Vec::new(),
        };
        if self.style == Style::Tunnel {
            let open = smooth((p - 0.03) / 0.25) * smooth((0.85 - p) / 0.19);
            shift[1] -= 2.65 * ((p - 0.24) / 0.42).clamp(0., 1.).powi(2);
            if open > 0. {
                geo.tunnel(open);
            }
        } else {
            let seated = smooth((p - 0.245) / 0.18);
            let lane = self.lane.unwrap_or((1., 0.39));
            let (r, f) = axes(v, lane);
            shift = offset(shift, r, 1.55 * seated);
            shift[1] -= 0.54 * seated;
            let direction = if self.arriving() { -1. } else { 1. };
            let run = 31. * ((p - 0.5) / 0.47).max(0.).powi(2);
            let pickup = 10. * (1. - (p / 0.17).min(1.)).powi(2);
            let z = run - pickup + direction * 0.54;
            geo.center = offset(offset(center, r, 1.94), f, z);
            geo.right = r;
            geo.f = f.map(|x| x * direction);
            geo.cab(
                smooth((p - 0.15) / 0.115) * smooth((0.51 - p) / 0.10),
                z * direction,
                lane.0 * direction,
            );
        }
        (shift, geo.vertices)
    }
}

struct Mesh {
    center: Point,
    right: Point,
    f: Point,
    vertices: Vec<ParticleVertex>,
}
impl Mesh {
    fn face(&mut self, points: [Point; 4], color: Ink) {
        let points = points.map(|[x, y, z]| {
            let mut w = offset(offset(self.center, self.right, x), self.f, z);
            w[1] += y;
            w
        });
        self.vertices.extend(points.map(|position| ParticleVertex {
            position,
            color,
            uv: [0.5; 2],
        }));
    }
    fn tunnel(&mut self, open: f32) {
        for i in 0..64 {
            let point = |j: i32, r: f32, y: f32| {
                let a = j as f32 * TAU / 64.;
                let r = r * open * (1. + 0.028 * (7. * a).sin() + 0.016 * (17. * a).cos());
                [r * a.cos(), y * open, r * a.sin()]
            };
            let dirt = 0.073 + 0.04 * ((i * 17) as f32).sin();
            for (r, h, s, k, ink) in [
                (1.19, 0., 1.04, 0.07, [dirt * 1.7, dirt, dirt * 0.57, 1.]),
                (1.04, 0.07, 0.95, 0.09, [0.32 + dirt, 0.21, 0.114, 1.]),
                (0.95, 0.09, 0.78, 0.018, [dirt, 0.04, 0.026, 1.]),
                (0.78, 0.018, 0., 0.012, [0.003, 0.002, 0.006, 1.]),
            ] {
                self.face(
                    [
                        point(i, r, h),
                        point(i + 1, r, h),
                        point(i + 1, s, k),
                        point(i, s, k),
                    ],
                    ink,
                );
            }
        }
    }
    fn block(&mut self, [x, y, z]: Point, [w, h, l]: Point, ink: Ink) {
        let a = x - w;
        let b = x + w;
        let c = y - h;
        let d = y + h;
        let e = z - l;
        let f = z + l;
        for t in [a, b] {
            self.face([[t, c, e], [t, c, f], [t, d, f], [t, d, e]], ink);
        }
        for t in [e, f] {
            self.face([[a, c, t], [a, d, t], [b, d, t], [b, c, t]], ink);
        }
        self.face(
            [[a, d, e], [a, d, f], [b, d, f], [b, d, e]],
            ink.map(|v| (v * 1.17).min(1.)),
        );
    }
    fn cab(&mut self, door: f32, distance: f32, facing: f32) {
        let lamp = [1., 0.93, 0.72, 1.];
        self.face(
            [
                [-1., 0., -2.25],
                [1., 0., -2.25],
                [1., 0., 2.25],
                [-1., 0., 2.25],
            ],
            [0., 0., 0., 0.52],
        );
        self.block([0., 0.555, 0.], [0.83, 0.33, 2.13], GOLD);
        self.block([0., 0.24, 0.], [0.8, 0.06, 2.08], BLACK);
        for sign in [-1., 1.] {
            let front = sign > 0.;
            let z = 2.15 * sign;
            self.block([0., 0.405, z], [0.855, 0.069, 0.053], TRIM);
            self.block([0., 0.485, z], [0.858, 0.012, 0.054], CHROME);
            self.block(
                [0., 0.66, z],
                [0.396, 0.128, 0.018],
                if front { BLACK } else { TRIM },
            );
            if front {
                for j in 0..5 {
                    self.block(
                        [0., 0.557 + j as f32 * 0.05, z + 0.026],
                        [0.365, 0.007, 0.008],
                        CHROME,
                    );
                }
            }
            self.block([0., 0.458, z * 1.034], [0.179, 0.065, 0.012], lamp);
            for side in [-1., 1.] {
                self.block(
                    [0.612 * side, 0.687, z],
                    [0.199, 0.098, 0.031],
                    if front {
                        lamp
                    } else {
                        [0.86, 0.013, 0.004, 1.]
                    },
                );
                self.block(
                    [0.785 * side, 0.687, z + sign * 0.04],
                    [0.026, 0.083, 0.012],
                    GOLD,
                );
            }
            self.face(
                [
                    [-0.821, 0.878, sign * 1.44],
                    [0.821, 0.878, sign * 1.44],
                    [0.676, 1.438, sign * 0.794],
                    [-0.676, 1.438, sign * 0.794],
                ],
                GLASS,
            );
            self.face(
                [
                    [sign * 0.821, 0.878, sign * 1.44],
                    [sign * 0.83, 0.878, sign * 0.97],
                    [sign * 0.68, 1.438, sign * 0.79],
                    [sign * 0.68, 1.438, sign * 0.79],
                ],
                GOLD,
            );
            self.face(
                [
                    [sign * 0.821, 0.878, -sign * 1.44],
                    [sign * 0.83, 0.878, -sign * 0.97],
                    [sign * 0.68, 1.438, -sign * 0.79],
                    [sign * 0.68, 1.438, -sign * 0.79],
                ],
                GOLD,
            );
            let x = 0.84 * sign;
            self.block([x, 0.572, 0.], [0.017, 0.29, 0.994], BLACK);
            for j in 0..2 {
                let rear = j == 0;
                let angle = if rear && sign < 0. { door * 1.14 } else { 0. };
                let (s, c) = angle.sin_cos();
                let panel = |q: f32, y: f32, bias: f32| {
                    [
                        x + sign * (0.03 + bias + q * s - 0.137 * (y - 0.88).max(0.) / 0.55),
                        y,
                        1. - j as f32 - q * c,
                    ]
                };
                let mut pane = |a, b, h, k, col| {
                    let bias = if a == 0. && b == 0.986 { 0. } else { 0.009 };
                    self.face(
                        [
                            panel(a, h, bias),
                            panel(b, h, bias),
                            panel(b, k, bias),
                            panel(a, k, bias),
                        ],
                        col,
                    )
                };
                pane(0., 0.986, 0.28, 0.883, GOLD);
                pane(0., 0.986, 0.884, 1.43, BLACK);
                pane(0.04, 0.95, 0.912, 1.39, GLASS);
                for i in 0..10 {
                    let a = i as f32 * 0.097;
                    let y = 0.637 + (i % 2) as f32 * 0.068;
                    pane(a, a + 0.097, y, y + 0.068, BLACK);
                }
                pane(0.71, 0.9, 0.797, 0.83, TRIM);
            }
            self.block([x * 1.12, 0.964, 0.874], [0.11, 0.057, 0.063], TRIM);
            for z in [-1.41, 1.41] {
                for j in 0..24 {
                    let edge = |k: i32, r: f32, t: f32| {
                        let (s, c) = (k as f32 * TAU / 24. + distance / 0.34).sin_cos();
                        [sign * t, 0.331 + r * s, z + r * c]
                    };
                    self.face(
                        [
                            edge(j, 0.344, 0.88),
                            edge(j + 1, 0.344, 0.88),
                            edge(j + 1, 0.344, 0.616),
                            edge(j, 0.344, 0.616),
                        ],
                        BLACK,
                    );
                    for (r, t, col) in [
                        (0.344, 0.223, BLACK),
                        (0.223, 0.194, CHROME),
                        (0.194, 0.065, if j % 4 == 0 { CHROME } else { TRIM }),
                        (0.065, 0., CHROME),
                    ] {
                        self.face(
                            [
                                edge(j, r, 0.897),
                                edge(j + 1, r, 0.897),
                                edge(j + 1, t, 0.897),
                                edge(j, t, 0.897),
                            ],
                            col,
                        );
                    }
                }
            }
        }
        self.block([0., 1.449, 0.], [0.705, 0.034, 0.827], GOLD);
        self.block([0., 1.517, 0.113], [0.303, 0.047, 0.166], BLACK);
        self.block(
            [0., 1.62, 0.113],
            [0.28, 0.088, 0.145],
            [1., 0.78, 0.19, 1.],
        );
        // Two-sided illuminated roof lettering.
        for side in [-1., 1.] {
            for (i, rows) in [
                [7, 2, 2, 2, 2],
                [2, 5, 7, 5, 5],
                [5, 5, 2, 5, 5],
                [7, 2, 2, 2, 7],
            ]
            .iter()
            .enumerate()
            {
                for (j, bits) in rows.iter().enumerate() {
                    for k in 0..3 {
                        if bits & (4 >> k) == 0 {
                            continue;
                        }
                        let x = side * facing * ((i * 4 + k) as f32 - 7.) * 0.031;
                        let y = 1.68 - j as f32 * 0.028;
                        let z = 0.113 + side * 0.152;
                        self.face(
                            [
                                [x, y, z],
                                [x + 0.024, y, z],
                                [x + 0.024, y - 0.027, z],
                                [x, y - 0.027, z],
                            ],
                            BLACK,
                        );
                    }
                }
            }
        }
    }
}
