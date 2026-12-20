//! Presentation-only travel. Keep the simulation's teleport and stream gates intact.
use super::CameraView;
use skate2_core::ui::travel_style::Style;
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
    origin: Point,
    goal: Point,
    time: f32,
    style: Style,
    cover: usize,
}
impl Flight {
    pub(super) fn new(start: CameraView, origin: Point, goal: Point, style: Style, cover: usize) -> Self {
        Self {
            start,
            origin,
            goal,
            time: 0.,
            style, cover,
        }
    }
    pub(super) fn advance(&mut self, dt: f32, target: Option<Point>) -> bool {
        self.time += dt.clamp(0., 0.065) * if self.style == Style::Quick { 2.5 } else { 1. };
        if let Some(goal) = target {
            self.goal = goal;
            self.time = self.time.min(MIDDLE);
        }
        self.time < END
    }
    pub(super) fn arriving(&self) -> bool {
        self.time > MIDDLE
    }
    pub(super) fn holding(&self) -> bool {
        self.time < MIDDLE
    }
    // Use the same normalized clock in both directions, including slow loads.
    pub(super) fn dust(&self) -> f32 {
        if self.style != Style::Dust {return 0.;}
        (self.time.min(END-self.time)/1.24).clamp(0.,1.)
    }
    pub(super) fn launch(&self) -> f32 {
        if self.style != Style::Launch {return 0.;}
        let t=(self.time.min(END-self.time)/0.54).clamp(0.,1.);
        // Continue above the camera while it crosses the city.
        6.*t*t + 420.*smooth((self.time.min(END-self.time)-0.54)/0.63)
    }
    pub(super) fn effect(&self) -> [f32; 4] {
        let r = (self.time - MIDDLE).abs();
        [
            1. + self.cover as f32,
            if self.style == Style::Dust {0.} else {smooth((0.81-r)/0.65)},
            smooth((0.41 - r) / 0.31),
            self.time,
        ]
    }
    pub(super) fn camera(&self, live: CameraView) -> CameraView {
        let t = self.time;
        if t >= END {
            return live;
        }
        if t <= 0. {
            return self.start;
        }
        let v = if self.holding() { self.start } else { live };
        if self.style == Style::Dust {return v;}
        // Launch holds the regular shot until the skater clears it.
        let delay = if self.style == Style::Launch {0.54} else {0.};
        let lift = smooth((t.min(END - t)-delay) / (RISE-delay));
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
    let mut quick = Flight::new(view, [0.; 3], goal, Style::Quick, 0);
    for _ in 0..20 { assert!(quick.advance(0.05, Some(goal))); }
    assert_eq!(quick.effect()[2], 1.);
    assert!(!quick.holding());
    for _ in 0..14 { quick.advance(0.05, None); }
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
fn launch_holds_camera_and_dust_reverses() {
    let view=CameraView{position:[1.,1.,1.],right:[1.,0.,0.],up:[0.,1.,0.],forward:[0.,0.,1.],planes:[0.1,2000.],update_counter:0,clip_from_world:[0.;16]};
    let mut launch=Flight::new(view,[0.;3],[3.;3],Style::Launch,0);
    let mut dust=Flight::new(view,[0.;3],[3.;3],Style::Dust,1);
    for _ in 0..8{launch.advance(0.05,Some([3.;3]));}
    assert_eq!(launch.camera(view).position,view.position);
    assert!(launch.launch()>3.);
    for _ in 0..45{dust.advance(0.05,Some([3.;3]));}
    assert_eq!(dust.dust(),1.);
    assert_eq!(dust.effect()[2],1.);
    for _ in 0..32{dust.advance(0.05,None);}
    assert_eq!(dust.dust(),0.);
}
