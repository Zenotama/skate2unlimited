//! Presentation-only travel. Keep the simulation's teleport and stream gates intact.
use super::CameraView;
use skate2_core::ui::travel_style::Style;
#[path = "travel_props.rs"]
mod props;
#[path = "travel_sky.rs"]
mod sky;
type Point = [f32; 3];
const RISE: f32 = 0.85;
const PAN: f32 = 1.32;
const MIDDLE: f32 = RISE + PAN * 0.5;
const END: f32 = RISE * 2. + PAN;

fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn lerp(a: Point, b: Point, t: f32) -> Point {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

// Rotate the projection's spatial rows with the camera, retaining the native
// lens, aspect, depth range and off-centre offsets on each end of the flight.
fn pitch(mut v: CameraView, eye: Point, amount: f32) -> CameraView {
    let m = v.clip_from_world;
    let f = [m[3], m[7], m[11]];
    let len = dot(f, f).sqrt();
    if len < 1e-5 {
        return v;
    }
    let down = [0., -1., 0.];
    let axis = cross(f, down);
    let n = dot(axis, axis).sqrt();
    let axis = if n > 1e-5 {
        axis.map(|x| x / n)
    } else {
        v.right
    };
    let (s, c) = ((dot(f, down) / len).clamp(-1., 1.).acos() * amount).sin_cos();
    let rotate = |x: Point| {
        let y = cross(axis, x);
        std::array::from_fn(|i| x[i] * c + y[i] * s + axis[i] * dot(axis, x) * (1. - c))
    };
    for i in 0..4 {
        let old = [m[i], m[4 + i], m[8 + i]];
        let row = rotate(old);
        for j in 0..3 {
            v.clip_from_world[4 * j + i] = row[j];
        }
        v.clip_from_world[12 + i] = m[12 + i] + dot(old, v.position) - dot(row, eye);
    }
    v.position = eye;
    v.right = rotate(v.right);
    v.up = rotate(v.up);
    v.forward = rotate(v.forward);
    v
}

pub(super) struct Flight {
    start: CameraView,
    arrival: Option<CameraView>,
    anchor: Option<Point>,
    subject: Point,
    air_time: f32,
    lane: Option<(f32, f32)>,
    road: Option<Point>,
    route: Option<Vec<Point>>,
    separation: f32,
    turn: f32,
    origin: Point,
    goal: Point,
    time: f32,
    style: Style,
    cover: usize,
}
impl Flight {
    pub(super) fn new(
        start: CameraView,
        origin: Point,
        goal: Point,
        style: Style,
        cover: usize,
    ) -> Self {
        Self {
            start,
            arrival: None,
            anchor: None,
            subject: origin,
            air_time: 0.,
            lane: None,
            road: None,
            route: None,
            separation: 2.08,
            turn: 0.,
            origin,
            goal,
            time: 0.,
            style,
            cover,
        }
    }
    pub(super) fn advance(&mut self, dt: f32, target: Option<Point>) -> bool {
        let previous = self.time;
        self.air_time += dt.clamp(0., 0.065);
        self.time += dt.clamp(0., 0.065)
            * match self.style {
                Style::Quick => 2.5,
                Style::Cab => 0.29,
                Style::Launch => 0.49,
                Style::Orbit => 0.35,
                Style::Tunnel => 0.69,
                _ => 1.,
            };
        if let Some(goal) = target {
            self.goal = goal;
            self.time = self.time.min(MIDDLE);
        }
        if previous < MIDDLE && self.time >= MIDDLE {
            self.lane = None;
            self.road = None;
            self.route = None;
            self.separation = 2.08;
            self.turn = 0.;
        }
        if (self.staged() || self.style == Style::Orbit)
            && std::env::var_os("SKATE2_DIAGNOSTIC_TRAVEL_SHOTS").is_some()
            && (previous * 8. / MIDDLE).floor() != (self.time * 8. / MIDDLE).floor()
        {
            eprintln!("Travel scene {:?} at {:.3}", self.style, self.time);
            crate::render_window::request_diagnostic_capture();
        }
        self.time < END
    }
    pub(super) fn cover_arrival(&mut self) {
        if !self.staged() && self.style != Style::Orbit {
            self.style = Style::Dust;
        }
    }
    pub(super) fn arriving(&self) -> bool {
        self.time > MIDDLE
    }
    pub(super) fn holding(&self) -> bool {
        self.time < MIDDLE
    }
    // Use the same normalized clock in both directions, including slow loads.
    pub(super) fn dust(&self) -> f32 {
        if self.style != Style::Dust {
            return 0.;
        }
        (self.time.min(END - self.time) / 1.24).clamp(0., 1.)
    }
    pub(super) fn effect(&self) -> [f32; 4] {
        if self.style == Style::Orbit {
            return [
                8.,
                0.,
                smooth((self.time.min(END - self.time) / MIDDLE - 0.21) / 0.22),
                self.time / END,
            ];
        }
        if self.style == Style::Launch {
            return [
                9.,
                0.,
                smooth((self.time.min(END - self.time) / MIDDLE - 0.19) / 0.35),
                self.air_time,
            ];
        }
        let r = (self.time - MIDDLE).abs();
        [
            1. + self.cover as f32,
            if self.staged() || self.style == Style::Dust || self.cover == 3 {
                0.
            } else {
                smooth((0.81 - r) / 0.65)
            },
            if self.staged() {
                smooth((0.23 - r) / 0.16)
            } else {
                smooth((0.41 - r) / 0.31)
            },
            self.time,
        ]
    }
    pub(super) fn camera(&mut self, live: CameraView) -> CameraView {
        let t = self.time;
        if t >= END {
            return live;
        }
        if t <= 0. {
            return self.start;
        }
        if self.style == Style::Launch {
            return self.chase(live);
        }
        if self.style == Style::Orbit {
            let (base, subject) = if self.holding() {
                (self.start, self.origin)
            } else {
                (live, self.subject)
            };
            let h = t.min(END - t) / MIDDLE;
            let rise = smooth(h / 0.55);
            let mut eye = lerp(base.position, subject, smooth(h / 0.31));
            eye[1] += 210. * rise * rise;
            return pitch(base, eye, smooth(h / 0.34));
        }
        if self.staged() {
            let shot = if self.holding() {
                self.start
            } else {
                *self.arrival.get_or_insert(live)
            };
            return self.shot(shot, live);
        }
        let v = if self.holding() { self.start } else { live };
        if self.style == Style::Dust {
            return v;
        }
        let lift = smooth(t.min(END - t) / RISE);
        let [x, _, z] = std::array::from_fn(|i| self.goal[i] - self.origin[i]);
        let mut point = lerp(self.origin, self.goal, smooth((t - RISE) / PAN));
        point[1] = self.origin[1].max(self.goal[1]) + 88. + (x.hypot(z) * 0.17).min(195.);
        let mut eye = lerp(v.position, point, lift);
        eye[1] = v.position[1] + (point[1] - v.position[1]) * lift * lift;
        pitch(v, eye, 1. - (1. - lift).powi(3))
    }
}

#[test]
fn holds_covered_until_publish_and_returns_exact_live_camera() {
    let view = CameraView {
        position: [0.; 3],
        right: [1., 0., 0.],
        up: [0., 1., 0.],
        forward: [0., 0., 1.],
        planes: [0.1, 2000.],
        update_counter: 0,
        clip_from_world: [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 1., 0., 0., -0.1, 0.,
        ],
    };
    let goal = [500., 40., 300.];
    let mut orbit = Flight::new(view, [0.; 3], goal, Style::Orbit, 0);
    orbit.cover_arrival();
    assert_eq!(orbit.effect()[2], 0.);
    for _ in 0..150 {
        assert!(orbit.advance(0.05, Some(goal)));
    }
    assert_eq!(orbit.effect(), [8., 0., 1., 0.5]);
    orbit.advance(0.05, None);
    assert!(orbit.arriving());
    assert_eq!(orbit.effect()[2], 1.);
    orbit.time = END;
    assert_eq!(orbit.effect()[2], 0.);
    assert_eq!(orbit.camera(view).position, view.position);
    let mut quick = Flight::new(view, [0.; 3], goal, Style::Quick, 0);
    for _ in 0..20 {
        assert!(quick.advance(0.05, Some(goal)));
    }
    assert_eq!(quick.effect()[2], 1.);
    assert!(!quick.holding());
    for _ in 0..14 {
        quick.advance(0.05, None);
    }
    assert_eq!(quick.camera(view).clip_from_world, view.clip_from_world);
    let mut flight = Flight::new(view, [0.; 3], goal, Style::Full, 0);
    assert_eq!(flight.camera(view).clip_from_world, view.clip_from_world);
    for _ in 0..300 {
        assert!(flight.advance(0.05, Some(goal)));
    }
    let camera = flight.camera(view);
    assert_eq!(flight.effect()[2], 1.);
    assert!(!flight.holding());
    assert!((camera.position[0] - 250.).abs() < 0.01 && camera.position[1] > 125.);
    assert!(camera.forward[1] < -0.999);
    let m = camera.clip_from_world;
    assert!(
        (m[3] * 250. + m[7] * 40. + m[11] * 150. + m[15] - (camera.position[1] - 40.)).abs() < 0.01
    );
    for _ in 0..60 {
        flight.advance(0.05, None);
    }
    assert_eq!(flight.camera(view).clip_from_world, view.clip_from_world);
}

#[test]
fn dust_holds_camera_and_reverses() {
    let view = CameraView {
        position: [1., 1., 1.],
        right: [1., 0., 0.],
        up: [0., 1., 0.],
        forward: [0., 0., 1.],
        planes: [0.1, 2000.],
        update_counter: 0,
        clip_from_world: [0.; 16],
    };
    let mut dust = Flight::new(view, [0.; 3], [3.; 3], Style::Dust, 1);
    assert_eq!(dust.camera(view).position, view.position);
    for _ in 0..45 {
        dust.advance(0.05, Some([3.; 3]));
    }
    assert_eq!(dust.dust(), 1.);
    assert_eq!(dust.effect()[2], 1.);
    for _ in 0..32 {
        dust.advance(0.05, None);
    }
    assert_eq!(dust.dust(), 0.);
}

#[test]
fn local_scenes_hold_a_fixed_shot_and_uncover_at_the_new_skater() {
    let view = CameraView {
        position: [0., 2., -3.],
        right: [1., 0., 0.],
        up: [0., 1., 0.],
        forward: [0., 0., 1.],
        planes: [0.1, 2000.],
        update_counter: 0,
        clip_from_world: [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 1., 0., 0., -0.1, 0.,
        ],
    };
    let dest = [420., 3., 112.];
    // Same street on arrival and departure. A curved lane must steer the
    // cab in the traffic direction even though the shot clock reverses.
    for sign in [-1., 1.] {
        for arrival in [false, true] {
            let mut scene = Flight::new(view, [0.; 3], dest, Style::Cab, 0);
            let clock = |p| if arrival {END - MIDDLE*p} else {MIDDLE*p};
            scene.time = clock(0.40);
            scene.try_road(view, [0.;3], &|_| Some((-32..=32).map(|i| {
                let d = i as f32;
                [sign * 3. + 0.006 * d * d, -0.92, d]
            }).collect()), &|_,_|false);
            let parked = scene.taxi().unwrap();
            assert!(parked.door * sign > 1. && parked.root[10] > 0.99);
            assert!(scene.boarding().is_some() && !scene.concealed());
            scene.time = clock(0.62);
            let shut = scene.taxi().unwrap();
            assert_eq!(shut.root, parked.root);
            assert_eq!(shut.door, 0.);
            assert!(scene.concealed());
            scene.time = clock(0.94);
            let moving = scene.taxi().unwrap();
            assert!(moving.root[12] > parked.root[12] + 1.);
            assert_eq!(moving.root[8] < 0., arrival);
        }
    }
    for style in [Style::Tunnel, Style::Cab] {
        let mut scene = Flight::new(view, [0.; 3], dest, style, 0);
        scene.pick_lane(view, [0.; 3], &|pt, end| pt[0] < 0. || end[1] < -1.);
        if style == Style::Cab {
            assert!(scene.lane.unwrap().1 > 0., "the cab must not hide the rider");
        }
        scene.time = MIDDLE * 0.3;
        let shot = scene.camera(view);
        let (shift, mesh) = scene.props(shot, [0.; 3]);
        assert!(shift[1] < 0. && mesh.is_empty());
        if style==Style::Cab {
            let cab=scene.taxi().unwrap();
            assert!(cab.root.iter().all(|v|v.is_finite()));
            assert_eq!(scene.portal()[3],0.);
            assert!((cab.root[13]+1.22).abs()<0.004);
        } else {
            assert!(scene.taxi().is_none());
            assert!(scene.portal()[3]>1.2);
        }
        scene.time = MIDDLE * 0.75;
        assert!(scene.concealed());
        assert_eq!(shot.position, scene.camera(view).position);
        for _ in 0..90 {
            assert!(scene.advance(0.05, Some(dest)));
        }
        assert_eq!(scene.effect()[2], 1.);
        scene.advance(0.05, None);
        scene.land(dest);
        scene.pick_lane(view, dest, &|pt, end| {
            pt[0] < dest[0] || end[1] < dest[1] - 1.
        });
        scene.time = MIDDLE * 1.7;
        scene.pick_lane(view, dest, &|pt, end| {
            pt[0] < dest[0] || end[1] < dest[1] - 1.
        });
        let end = scene.camera(view);
        assert!(!scene.concealed());
        if style == Style::Cab {
            // Reversing traffic can change which shot clears the obstacle.
            // In either case the shot must hold still through the exit.
            scene.time = MIDDLE * 1.4;
            assert_eq!(scene.camera(view).position, end.position);
            scene.time = MIDDLE * 1.7;
            let cab = scene.taxi().unwrap();
            let door = [cab.root[12] - dest[0], 0., cab.root[14] - dest[2]];
            let eye = [end.position[0] - dest[0], 0., end.position[2] - dest[2]];
            let side = [cab.root[0], 0., cab.root[2]];
            assert!((dot(eye,side)-dot(door,side))*dot(door,side)<0., "{eye:?} {side:?} {door:?}");
        } else {
            assert!((end.position[0] - dest[0] - shot.position[0]).abs() < 0.001);
        }
        // Walk bob is distance-dependent on the cab route. The tunnel
        // always has the same depth curve at either end.
        let height = scene.props(end, dest).0[1];
        if style == Style::Tunnel {
            assert!((height - shift[1]).abs() < 0.001);
        } else {
            assert!((height - shift[1]).abs() < 0.033);
        }
        scene.time = END;
        assert_eq!(scene.camera(view).position, view.position);
        assert_eq!(scene.props(view, dest).0, [0.; 3]);
    }
}

#[test]
fn launch_tracks_subject_across_world_swap_without_cover() {
    let start = CameraView {
        position: [0., 0., -3.],
        right: [1., 0., 0.],
        up: [0., 1., 0.],
        forward: [0., 0., 1.],
        planes: [0.1, 2000.],
        update_counter: 0,
        clip_from_world: [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 1., 0., 0., 2.9, 3.,
        ],
    };
    let goal = [350., 71., -700.];
    let mut end = start;
    end.position = [350., 71., -703.];
    end.clip_from_world[12..].copy_from_slice(&[-350., -71., 702.9, 703.]);
    let mut flight = Flight::new(start, [0.; 3], goal, Style::Launch, 2);
    for n in 0..=64 {
        flight.time = END * n as f32 / 64.;
        let (v, hips) = if n <= 32 {
            (start, [0.; 3])
        } else {
            (end, goal)
        };
        flight.land(hips);
        let camera = flight.camera(v);
        let (shift, _) = flight.props(camera, hips);
        let pt: Point = std::array::from_fn(|i| hips[i] + shift[i]);
        let m = camera.clip_from_world;
        let project = |i: usize| m[i] * pt[0] + m[i + 4] * pt[1] + m[i + 8] * pt[2] + m[i + 12];
        assert!(
            project(3) > 2. && project(0).abs() < 0.01 && project(1).abs() < 0.02,
            "{n} {:?} {:?}",
            pt,
            camera
        );
        assert!(!flight.concealed());
        assert_eq!(flight.effect()[0], 9.);
        if n == 0 || n == 64 {
            assert_eq!(flight.loose_motion().0, 0.);
            assert_eq!(flight.bank(), [0.; 3]);
        }
        if n == 32 {
            assert!(pt[1] > 120. && flight.bank()[0].abs() > 0.5);
            let bank = flight.bank();
            for _ in 0..60 {
                assert!(flight.advance(1. / 60., Some(goal)));
            }
            let (weight, seconds, phase) = flight.loose_motion();
            assert_eq!((weight, phase), (1., 0.5));
            assert!((seconds - 1.).abs() < 0.001);
            assert_ne!(bank, flight.bank());
        }
        if n == 64 {
            assert_eq!(shift, [0.; 3]);
            assert_eq!(camera.position, end.position);
        }
    }
}
