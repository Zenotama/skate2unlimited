//! Drive the existing player through the regular controller poll. There is
//! no actor replacement, warp or reset when the player takes over.
use super::XboxPadSample;
use crate::ai::{path, path_manager::PathManager};
use std::sync::{Arc, Mutex};

#[derive(Default, Clone, Copy)]
pub(crate) struct Drive {
    pub buttons: u16,
    pub steer: i16,
    pub flick: [i16; 2],
}

pub(crate) fn takeover(p: &XboxPadSample) -> bool {
    p.left_x.unsigned_abs() > 6553
        || p.left_y.unsigned_abs() > 6553
        || p.buttons != 0
        || p.left_trigger > 24
        || p.right_trigger > 24
}

#[derive(Default)]
pub(crate) struct Rider {
    ticks: u32,
    target: Option<[f32; 3]>,
    turn: f32,
    avoid: f32,
    flip: u32,
    next: u32,
    previous: Option<[f32; 3]>,
    speed: f32,
}

impl Rider {
    pub(crate) fn tick(
        &mut self,
        root: [f32; 3],
        heading: [f32; 2],
        walking: bool,
        paths: Option<&Arc<Mutex<PathManager>>>,
        blocked: impl Fn([f32; 3], [f32; 3]) -> bool,
    ) -> Drive {
        self.ticks = self.ticks.saturating_add(1);
        let t = self.ticks;
        let mut drive = Drive::default();
        if walking {
            if t % 120 == 1 {
                drive.buttons = 0x8000;
            }
            return drive;
        }
        let [x, _, z] = root;
        if let Some(p) = self.previous.replace(root) {
            self.speed += 0.08 * ((x - p[0]).hypot(z - p[2]) * 60. - self.speed);
        }
        let [fx, fz] = heading;
        let point = |a: f32, len: f32| {
            let (s, c) = a.sin_cos();
            [
                x + len * (fx * c + fz * s),
                root[1] - 0.32,
                z + len * (fz * c - fx * s),
            ]
        };
        if t % 10 == 1 {
            self.target = None;
            self.avoid = 0.;
            let eye = point(0., 0.);
            let reach = (self.speed * 0.65).clamp(2.5, 6.);
            if blocked(eye, point(0., reach)) {
                self.avoid = if blocked(eye, point(0.95, reach)) {
                    -1.
                } else {
                    1.
                };
            }
            let mut score = 18.;
            let mut pop = false;
            if let Some(paths) = paths.and_then(|p| p.lock().ok()) {
                for entry in paths.first_paths() {
                    let line = entry.path();
                    if !paths.ambient_filter().includes(&line.id) {
                        continue;
                    }
                    if x < line.bbox_min[0] - 12.
                        || x > line.bbox_max[0] + 12.
                        || z < line.bbox_min[2] - 12.
                        || z > line.bbox_max[2] + 12.
                    {
                        continue;
                    }
                    for (i, n) in line.nodes.iter().enumerate() {
                        if n.bit_flags & path::NODE_OFF_BOARD != 0
                            || (n.position[1] - root[1]).abs() > 3.
                        {
                            continue;
                        }
                        let dx = n.position[0] - x;
                        let dz = n.position[2] - z;
                        let d = dx.hypot(dz);
                        if !(2.0..12.).contains(&d) || dx * fx + dz * fz < 0.2 * d {
                            continue;
                        }
                        let cost = (d - reach).abs() + (dx * fz - dz * fx).abs() * 1.4
                            - (n.direction[0] * fx + n.direction[2] * fz).clamp(-1., 1.);
                        if cost < score {
                            self.target = Some(n.position);
                            score = cost;
                            pop = line.nodes[i.saturating_sub(2)..=i].iter().any(|p| {
                                p.event_type == path::EVENT_START_TRICK
                                    || p.bit_flags & path::NODE_AIRBORNE != 0
                            });
                        }
                    }
                }
            }
            if self.speed > 1.7
                && self.avoid == 0.
                && t >= self.next
                && (pop || t >= self.next + 145)
            {
                self.flip = t;
                self.next = t + 118;
            }
            if t == 1 && std::env::var_os("SKATE2_TRACE_IDLE").is_some() {
                eprintln!("Scenic riding start {root:?} target {:?}", self.target);
            }
        }
        let wanted = if self.avoid != 0. {
            self.avoid
        } else if let Some([tx, _, tz]) = self.target {
            ((tx - x) * fz - (tz - z) * fx)
                .atan2((tx - x) * fx + (tz - z) * fz)
                .clamp(-0.75, 0.75)
        } else {
            0.29 * (t as f32 * 0.017).sin()
        };
        self.turn += 0.13 * (wanted - self.turn);
        drive.steer = (self.turn * 30600.) as i16;
        let age = t - self.flip;
        if self.flip > 0 && age < 22 {
            drive.flick = if age < 16 {
                [0, -31500]
            } else {
                [if self.flip % 3 == 0 { 18500 } else { 0 }, 32000]
            };
        } else if (self.flip == 0 || age > 60) && self.speed < 5.8 && t % 46 < 16 {
            drive.buttons = 0x1000;
        }
        drive
    }
}

#[test]
fn user_steering_preempts_the_next_scenic_frame() {
    let mut sample = XboxPadSample {
        buttons: 0,
        left_x: -12000,
        left_y: 0,
        right_x: 7000,
        right_y: 0,
        left_trigger: 0,
        right_trigger: 0,
    };
    let old = sample;
    let f = super::Filter {
        idle: true,
        scenic: Some(Drive {
            buttons: 0x1000,
            steer: 32000,
            flick: [0, 31000],
        }),
        ..Default::default()
    };
    f.apply(&mut sample);
    assert_eq!(sample, old);
    sample.left_x = 0;
    f.apply(&mut sample);
    assert_eq!(
        (sample.left_x, sample.right_y, sample.buttons),
        (32000, 31000, 0x1000)
    );
}
