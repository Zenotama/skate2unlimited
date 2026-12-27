//! Online map jumps never hold a player's simulation or commandeer the camera.
//! Only the traveller probes the road. Everyone renders the sampled prop.
use super::{CameraView, LiveSkatingView, travel_camera::Flight};
use skate2_core::{
    online::effects::Arrival,
    ui::travel_style::{self, Style},
    world_particles::{ParticleCamera, ParticleVertex},
};

#[derive(Default)]
pub(super) struct Landing {
    flight: Option<Flight>,
    pub(super) cue: Option<Arrival>,
}

impl LiveSkatingView {
    pub(crate) fn step_landing(
        &mut self,
        event: Option<bool>,
        dt: f32,
        lane: impl Fn([f32; 3], [f32; 3]) -> bool,
        road: impl Fn([f32; 3]) -> Option<Vec<[f32; 3]>>,
    ) -> Option<Arrival> {
        let state = &mut self.landing;
        if event.is_none() {
            *state = Landing::default();
            return None;
        }
        if event == Some(true) {
            *state = Landing::default();
            let frame = self.retained.as_ref()?;
            let style = travel_style::current().mode(false);
            if style == Style::Fade || frame.in_replay {
                return None;
            }
            let hips = frame.local.hips_position;
            let mut flight = Flight::new(frame.camera, hips, hips, style, 0);
            flight.begin_city_arrival();
            flight.land(hips);
            flight.try_road(frame.camera, hips, &road, &lane);
            flight.pick_lane(frame.camera, hips, &lane);
            if std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
                eprintln!("City arrival {style:?} at {hips:?}");
            }
            state.flight = Some(flight);
        }
        let flight = state.flight.as_mut()?;
        if !flight.advance(dt, None) {
            *state = Landing::default();
            return None;
        }
        state.cue = Some(flight.city_prop());
        state.cue
    }
}

pub(super) fn taxi(cue: Arrival) -> Option<([f32; 16], f32)> {
    let Arrival::Taxi {
        position,
        forward,
        distance,
    } = cue
    else {
        return None;
    };
    let [x, y, z] = forward;
    let flat = x.hypot(z);
    let len = flat.hypot(y);
    if flat < 0.01 || !len.is_finite() {
        return None;
    }
    let (rx, rz) = (z / flat, -x / flat);
    let (fx, fy, fz) = (x / len, y / len, z / len);
    let [a, b, c] = position;
    Some((
        [
            rx,
            0.,
            rz,
            0.,
            fy * rz,
            flat / len,
            -fy * rx,
            0.,
            fx,
            fy,
            fz,
            0.,
            a,
            b,
            c,
            1.,
        ],
        distance,
    ))
}

pub(super) fn portal(cue: Arrival) -> Option<[f32; 4]> {
    if let Arrival::Tunnel([x, y, z], r) = cue {
        Some([x, y, z, r * 1.22])
    } else {
        None
    }
}

pub(super) fn particles(view: CameraView, cue: Arrival, grains: &mut Vec<ParticleVertex>) {
    let camera = ParticleCamera {
        right: view.right,
        up: view.up,
        forward: view.forward,
        position: view.position,
    };
    match cue {
        Arrival::Dust(p, phase) => {
            grains.extend(crate::particle_view::travel_grains(&camera, p, phase))
        }
        Arrival::Launch(p, phase) => {
            // Short descending streaks around the landing point in world space.
            for i in 0..38 {
                let a = i as f32 * 2.39996;
                let radius = 0.47 + 0.55 * (a * 4.).sin().abs();
                let y = (phase * 5. - (i % 9) as f32 * 0.32).max(0.);
                if y <= 0. {
                    continue;
                }
                let alpha = 0.32 * (1. - phase) * (y * 3.).min(1.);
                let tip = [
                    p[0] + a.sin() * radius,
                    p[1] - 0.9 + y,
                    p[2] + a.cos() * radius,
                ];
                for (x, h) in [(-0.008, 0.), (0.008, 0.), (0., 0.65), (0., 0.65)] {
                    let mut position = std::array::from_fn(|j| tip[j] + camera.right[j] * x);
                    position[1] += h;
                    grains.push(ParticleVertex {
                        position,
                        color: [0.96, 0.99, 1., alpha],
                        uv: [0.5; 2],
                    });
                }
            }
        }
        _ => {}
    }
}
