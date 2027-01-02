//! Optional Unlimited controller filtering and camera. State belongs to a local session.
use crate::{
    hud_theme::{Preferences, Setting},
    input_pad::XboxPadSample,
    nis::manager::NisCamera,
};

#[path = "scenic_skater.rs"]
mod scenic;

#[derive(Default, Clone, Copy)]
pub(crate) struct Filter {
    pub gestures: u16,
    pub subway: bool,
    pub interacting: bool,
    pub approach: crate::world_interactions::Approach,
    pub music: bool,
    pub walking: bool,
    pub look_only: bool,
    pub idle: bool,
    pub scenic: Option<scenic::Drive>,
}
impl Filter {
    pub(crate) fn apply(self, p: &mut XboxPadSample) {
        if self.interacting {
            // CapturePad saved the raw sample. A hard movement or any other
            // command cancels and reaches its original owner on the same poll.
            if p.buttons == 0x2000 {
                p.buttons = 0;
                p.left_x = 0;
                p.left_y = 0;
            } else if p.buttons & !1 == 0 && p.left_x.unsigned_abs() < 18000
                && p.left_y.unsigned_abs() < 18000 && p.left_trigger <= 60 && p.right_trigger <= 60
            {
                [p.left_x, p.left_y] = self.approach.stick;
                p.right_x = 0;
                p.right_y = 0;
                if self.approach.release {
                    p.right_trigger = u8::MAX;
                }
            }
        }
        if self.subway {
            // CapturePad has already retained the original packet for the station.
            p.buttons &= !0x000f;
        }
        if p.buttons.is_power_of_two() && self.gestures & p.buttons != 0 {
            p.buttons = 0;
        }
        crate::phone_music::filter(&mut p.buttons,self.music);
        if let Some(drive) = self.scenic {
            if scenic::takeover(p) { return; }
            p.buttons |= drive.buttons;
            p.left_x = drive.steer;
            p.right_x = drive.flick[0];
            p.right_y = drive.flick[1];
            return;
        }
        if self.idle || (self.walking && self.look_only) {
            p.right_x = 0;
            p.right_y = 0;
        }
    }
}

#[derive(Default)]
pub(crate) struct Controls {
    pub camera: Option<NisCamera>,
    pub scenic: scenic::Rider,
    pub camera_cut: bool,
    pub idle_view: bool,
    pub pressed: u16,
    subway_held: u16,
    pub phone_idle:bool,
    idle: u32,
    anchor: Option<[f32; 3]>,
    orbit: Option<(f32, f32)>,
    idle_look: [f32; 2],
}
impl Controls {
    pub(crate) fn subway_step(&mut self, buttons: u16) -> i32 {
        let held = buttons & 3;
        let edge = held & !self.subway_held;
        self.subway_held = held;
        match (held, edge) {
            (1, 1) => -1,
            (2, 2) => 1,
            _ => 0,
        }
    }

    pub fn cancel_view(&mut self) {
        self.orbit = None;
        self.idle = 0;
        self.idle_look = [0.; 2];
        self.anchor = None;
        self.idle_view = false;
        self.scenic = Default::default();
        self.pressed = 0;
        self.camera = None;
    }
    pub fn idle_ticks(&self) -> u32 {
        self.idle
    }
    pub fn camera_tick(
        &mut self,
        prefs: Preferences,
        packet: Option<XboxPadSample>,
        walking: bool,
        jumping: bool,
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
        let moving = packet.is_some_and(|p| axis(p.left_x) != 0. || axis(p.left_y) != 0.);
        // Require rest to enter. Once latched, only locomotion or a jump
        // releases the camera. Idle look consumes the unfiltered right stick.
        let auto = self.idle_view && prefs.index(Setting::IdleView) == 3;
        // The skater's own ollie is not a request for manual control.
        let active = moving || (jumping && !auto) || (auto && packet.as_ref().is_some_and(scenic::takeover)) || (!self.idle_view && packet.is_some_and(|p| {
            p.buttons != 0 || p.left_trigger > 24 || p.right_trigger > 24 || dx != 0. || dy != 0.
        }));
        self.pressed = packet.map_or(0, |p| p.buttons);
        // Filter out balance and breathing motion. Compare total displacement
        // from rest so a slow roll still cancels the view.
        let [x, y, z] = *self.anchor.get_or_insert(root);
        self.idle =
            if active || (!self.idle_view && ((root[0] - x).hypot(root[2] - z) > 0.30 || (root[1] - y).abs() > 0.40)) {
                self.anchor = None;
                0
            } else {
                self.idle.saturating_add(1)
            };
        let delay = [30, 60, 120, 10][prefs.index(Setting::IdleDelay)] * 60;
        let idle = prefs.index(Setting::IdleView);
        self.idle_view = idle != 0 && self.idle >= delay;
        if !self.idle_view || idle != 3 { self.scenic = Default::default(); }
        if self.idle_view {
            self.orbit = None;
            self.idle_look[0] -= dx * if invert[0] { -0.048 } else { 0.048 };
            self.idle_look[1] = (self.idle_look[1] + dy * if invert[1] { -0.033 } else { 0.033 }).clamp(-0.92, 1.);
            let [pan, tilt] = self.idle_look;
            let t = (self.idle - delay) as f32 / 60.;
            let yaw = forward[0].atan2(forward[2]);
            if idle == 3 {
                self.camera = Some(view(root, yaw + pan + 0.52 * (t * 0.27).sin(),
                    tilt - 0.21, 4.6 + 0.6 * (t * 0.34).sin(), fov));
            } else if idle == 1 {
                let eye = [
                    root[0] + 0.30 * yaw.sin(),
                    root[1] + 0.71,
                    root[2] + 0.30 * yaw.cos(),
                ];
                self.camera = Some(view(eye, yaw + pan, tilt - 0.10, 0., fov.max(53.)));
            } else {
                self.camera = Some(view(
                    root,
                    yaw + pan + t * 0.13,
                    tilt - 0.24 - 0.12 * (t * 0.19).sin(),
                    7. + 2. * (t * 0.23).sin(),
                    fov,
                ));
            }
            return;
        }
        self.idle_look = [0.; 2];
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
    fn subway_keeps_confirm_and_bumper_but_consumes_all_gesture_directions() {
        let mut controls = Controls::default();
        for (buttons, step) in [(1, -1), (1, 0), (0, 0), (2, 1), (3, 0), (4, 0), (8, 0)] {
            let mut p = XboxPadSample {
                buttons: 0x1100 | buttons, left_trigger: 0, right_trigger: 0,
                left_x: 0, left_y: 0, right_x: 0, right_y: 0,
            };
            assert_eq!(controls.subway_step(p.buttons), step);
            Filter { subway: true, ..Filter::default() }.apply(&mut p);
            assert_eq!(p.buttons, 0x1100);
        }
    }

    #[test]
    fn camera_filter_preserves_board_flick() {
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
            gestures: 0, subway: false, interacting:false, approach: Default::default(), music: false, walking: false,
            look_only: true, idle: false, scenic: None,
        };
        f.apply(&mut p);
        assert_eq!(
            (p.buttons, p.left_trigger, p.right_trigger, p.right_x),
            (0x5000, 255, 255, 16000)
        );
        f.idle = true;
        let mut during_idle = p;
        f.apply(&mut during_idle);
        assert_eq!([during_idle.right_x, during_idle.right_y], [0, 0]);
        f.idle = false;
        f.walking = true;
        f.apply(&mut p);
        assert_eq!([p.right_x, p.right_y], [0, 0]);
    }
}
