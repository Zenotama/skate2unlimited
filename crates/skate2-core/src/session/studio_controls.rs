//! Optional Unlimited controller filtering and camera. State belongs to a local session.
use crate::{
    hud_theme::{Preferences, Setting},
    input_pad::XboxPadSample,
    nis::manager::NisCamera,
};

#[derive(Default, Clone, Copy)]
pub(crate) struct Filter {
    pub cuts: [u8; 4],
    pub walking: bool,
    pub look_only: bool,
}
impl Filter {
    pub(crate) fn apply(self, p: &mut XboxPadSample) {
        if self.cuts[0] != 0 {
            p.left_trigger = 0;
        }
        if self.cuts[1] != 0 {
            p.right_trigger = 0;
        }
        if self.walking {
            if self.look_only {
                p.right_x = 0;
                p.right_y = 0;
            }
            if self.cuts[2] != 0 || self.cuts[3] != 0 {
                p.left_x /= 2;
                p.left_y /= 2;
                p.buttons &= !0x4000;
                if self.cuts[2] != 0 && self.cuts[3] != 0 {
                    p.left_x = 0;
                    p.left_y = 0;
                }
            }
        } else {
            if self.cuts[2] != 0 {
                p.buttons &= !0x4000;
            }
            if self.cuts[3] != 0 {
                p.buttons &= !0x1000;
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct Controls {
    pub cuts: [u8; 4],
    pending: [u8; 4],
    pub camera: Option<NisCamera>,
    pub camera_cut: bool,
    pub idle_view: bool,
    pub pressed: u16,
    idle: u32,
    anchor: Option<[f32; 3]>,
    orbit: Option<(f32, f32)>,
}
impl Controls {
    pub fn cancel_view(&mut self) {
        self.orbit = None;
        self.idle = 0;
        self.anchor = None;
        self.idle_view = false;
        self.pressed = 0;
        self.camera = None;
    }
    pub fn idle_ticks(&self) -> u32 {
        self.idle
    }
    pub fn respawn(&mut self) {
        self.cuts = std::mem::take(&mut self.pending);
        self.cancel_view();
    }
    pub fn observe(&mut self, enabled: bool, bailing: bool, pose: &[[[f32; 4]; 3]; 6]) {
        if !enabled {
            self.cuts = [0; 4];
            self.pending = [0; 4];
            return;
        }
        if bailing {
            for (i, p) in pose[..4].iter().enumerate() {
                if self.cuts[i] == 0 && p[0][3] > 0. {
                    self.pending[i] = p[0][3] as u8;
                }
            }
        }
    }
    pub fn camera_tick(
        &mut self,
        prefs: Preferences,
        packet: Option<XboxPadSample>,
        walking: bool,
        root: [f32; 3],
        forward: [f32; 3],
        live: [f32; 16],
        fov: f32,
        invert: [bool; 2],
    ) {
        self.camera = None;
        let axis = |a: i16| {
            let v = f32::from(a) / 32768.;
            v.signum() * (v.abs() - 0.20).max(0.) / 0.8
        };
        let (dx, dy) = packet.map_or((0., 0.), |p| (axis(p.right_x), axis(p.right_y)));
        let active = packet.is_some_and(|p| {
            p.buttons != 0
                || p.left_trigger > 24
                || p.right_trigger > 24
                || axis(p.left_x) != 0.
                || axis(p.left_y) != 0.
                || dx != 0.
                || dy != 0.
        });
        self.pressed = packet.map_or(0, |p| p.buttons);
        // Filter out balance and breathing motion. Compare total displacement
        // from rest so a slow roll still cancels the view.
        let [x, y, z] = *self.anchor.get_or_insert(root);
        self.idle =
            if active || (root[0] - x).hypot(root[2] - z) > 0.30 || (root[1] - y).abs() > 0.40 {
                self.anchor = None;
                0
            } else {
                self.idle.saturating_add(1)
            };
        let delay = [30, 60, 120, 10][prefs.index(Setting::IdleDelay)] * 60;
        let idle = prefs.index(Setting::IdleView);
        self.idle_view = idle != 0 && self.idle >= delay;
        if self.idle_view {
            let t = (self.idle - delay) as f32 / 60.;
            let yaw = forward[0].atan2(forward[2]);
            if idle == 1 {
                let eye = [
                    root[0] + 0.30 * yaw.sin(),
                    root[1] + 0.71,
                    root[2] + 0.30 * yaw.cos(),
                ];
                self.camera = Some(view(eye, yaw, -0.10, 0., fov.max(53.)));
            } else {
                self.camera = Some(view(
                    root,
                    yaw + t * 0.13,
                    -0.24 - 0.12 * (t * 0.19).sin(),
                    7. + 2. * (t * 0.23).sin(),
                    fov,
                ));
            }
            return;
        }
        let free = prefs.index(Setting::AutoCenter) != 0;
        if !walking || (!free && prefs.index(Setting::LookOnly) == 0) {
            self.orbit = None;
            return;
        }
        let base = live[8].atan2(live[10]);
        let pitch = live[9].clamp(-1., 1.).asin();
        let (yaw, tilt) = self.orbit.get_or_insert((base, pitch));
        *yaw -= dx * if invert[0] { -0.048 } else { 0.048 };
        *tilt = (*tilt + dy * if invert[1] { -0.033 } else { 0.033 }).clamp(-1.05, 0.72);
        if !free && dx == 0. && dy == 0. {
            *yaw += (base - *yaw).sin().atan2((base - *yaw).cos()) * 0.06;
            *tilt += (pitch - *tilt) * 0.06;
        }
        let distance = (live[12] - root[0])
            .hypot(live[14] - root[2])
            .clamp(1.6, 5.);
        self.camera = Some(view(root, *yaw, *tilt, distance, fov));
    }
}
fn view(p: [f32; 3], yaw: f32, pitch: f32, distance: f32, fov: f32) -> NisCamera {
    let (s, c) = yaw.sin_cos();
    let (v, h) = pitch.sin_cos();
    NisCamera {
        matrix: Some([
            c,
            0.,
            -s,
            0.,
            -s * v,
            h,
            -c * v,
            0.,
            s * h,
            v,
            c * h,
            0.,
            p[0] - s * h * distance,
            p[1] - v * distance,
            p[2] - c * h * distance,
            1.,
        ]),
        fov,
        near_plane: 0.08,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loss_survives_one_respawn_and_disabling_clears_it() {
        let mut c = Controls::default();
        let mut poses = [[[0.; 4]; 3]; 6];
        poses[2][0][3] = 18.125;
        c.observe(true, true, &poses);
        assert_eq!(c.cuts, [0; 4]);
        c.respawn();
        assert_eq!(c.cuts, [0, 0, 18, 0]);
        c.respawn();
        assert_eq!(c.cuts, [0; 4]);
        c.observe(true, true, &poses);
        c.observe(false, false, &poses);
        c.respawn();
        assert_eq!(c.cuts, [0; 4]);
    }
    #[test]
    fn independent_sides_and_board_flick() {
        let mut p = XboxPadSample {
            buttons: 0x5000,
            left_trigger: 255,
            right_trigger: 255,
            left_x: 123,
            left_y: 12,
            right_x: 16000,
            right_y: 234,
        };
        let mut f = Filter {
            cuts: [3, 0, 0, 20],
            walking: false,
            look_only: true,
        };
        f.apply(&mut p);
        assert_eq!(
            (p.buttons, p.left_trigger, p.right_trigger, p.right_x),
            (0x4000, 0, 255, 16000)
        );
        f.walking = true;
        f.apply(&mut p);
        assert_eq!([p.right_x, p.right_y], [0, 0]);
    }
}
