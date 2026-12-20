//! Orthographic atlas. One pixel per metre, with world zero at the centre
//! of texel (2048,2048). Pins and cropped image edges use inverse transforms.
#[derive(Clone, Copy)]
pub struct SurveyView {
    center: [f32; 2],
    focus: [f32; 2],
    bounds: [f32; 4],
    pub scale: f32,
}
impl SurveyView {
    pub fn local(center: [f32; 2], bounds: [f32; 4], focus: [f32; 2]) -> Self {
        Self {
            center,
            bounds,
            focus,
            scale: 1.,
        }
    }
    pub fn new(center: [f32; 2], bounds: [f32; 4], full: bool, selected: Option<[f32; 2]>) -> Self {
        let focus = if full { selected } else { None };
        Self {
            center,
            bounds,
            focus: focus.unwrap_or([720., -110.]),
            scale: if focus.is_some() {
                0.54
            } else if full {
                0.179
            } else {
                0.164
            },
        }
    }
    pub fn pin(self, world: [f32; 2]) -> Option<[f32; 2]> {
        let p = std::array::from_fn(|i| self.center[i] + (world[i] - self.focus[i]) * self.scale);
        (0..2)
            .all(|i| p[i] >= self.bounds[i] + 14. && p[i] <= self.bounds[i + 2] - 14.)
            .then_some(p)
    }
    pub fn crop(self) -> ([f32; 4], [f32; 4]) {
        let mut rect = self.bounds;
        let uv = std::array::from_fn(|j| {
            let i = j % 2;
            let pixel =
                (2048.5 + self.focus[i] + (rect[j] - self.center[i]) / self.scale).clamp(0., 4096.);
            rect[j] = self.center[i] + (pixel - 2048.5 - self.focus[i]) * self.scale;
            pixel / 4096.
        });
        (rect, uv)
    }
}
/// North is negative world Z, the top of the overhead image. Read camera
/// direction from clip W to account for either view matrix convention.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bearing(f32);

impl Bearing {
    pub fn update(&mut self, clip: &[f32; 16]) {
        let (x, z) = (clip[3], clip[11]);
        if x * x + z * z > 0.0001 {
            self.0 = x.atan2(-z);
        }
    }
    pub fn offset(self, angle: f32) -> f32 {
        let d = angle - self.0;
        d.sin().atan2(d.cos()).to_degrees()
    }
    pub fn marker(self, delta: [f32; 2], range: f32) -> Option<(f32, f32, f32)> {
        let [dx, dz] = delta;
        let distance = dx.hypot(dz);
        let max = if range > 0. { range.min(260.) } else { 260. };
        if !(1.5..max).contains(&distance) {
            return None;
        }
        let degrees = self.offset(dx.atan2(-dz));
        let opacity = ((1. - distance / max) * 3.5).clamp(0., 1.)
            * ((81. - degrees.abs()) / 10.).clamp(0., 1.);
        (opacity > 0.).then_some((degrees, distance, opacity))
    }
}

/// Find the nearest clear place for a compass label, in stage units.
pub fn label_center(x: f32, radius: f32, half: f32, pins: &[f32]) -> Option<f32> {
    let clear = |pos: f32| {
        (pos - 640.).abs() + radius <= half - 1.
            && pins.iter().all(|at| (at - pos).abs() >= radius + 12.)
    };
    if clear(x) {
        return Some(x);
    }
    let max_shift = if half < 100. { 10 } else { 26 };
    (1..=max_shift)
        .flat_map(|n| [x - n as f32, x + n as f32])
        .find(|&at| clear(at))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thin_labels_clear_the_pin_and_stay_on_the_strip() {
        assert_eq!(label_center(640., 10., 250., &[]), Some(640.));
        assert_eq!(label_center(640., 10., 250., &[640.]), Some(618.));
        assert_eq!(label_center(404., 10., 250., &[404.]), Some(426.));
        assert_eq!(label_center(640., 10., 250., &[618., 640., 662.]), None);
    }

    #[test]
    fn pin_matches_texel_in_both_layouts() {
        for full in [false, true] {
            for spot in [[950., 920.], [-420., -1750.], [1850., 1550.], [0., 0.]] {
                let view = SurveyView::new([652., 332.], [382., 32., 922., 632.], full, Some(spot));
                let (r, uv) = view.crop();
                let p = view.pin(spot).unwrap();
                for i in 0..2 {
                    let sample = uv[i] + (p[i] - r[i]) / (r[i + 2] - r[i]) * (uv[i + 2] - uv[i]);
                    assert!((sample * 4096. - 2048.5 - spot[i]).abs() < 0.001);
                }
            }
        }
    }

    #[test]
    fn square_keeps_the_player_at_the_center() {
        for p in [[954., 921.], [-120., -2010.], [0., 0.]] {
            let v = SurveyView::local([100., 100.], [18., 18., 182., 182.], p);
            let (r, uv) = v.crop();
            for i in 0..2 {
                let w = uv[i] + (100. - r[i]) / (r[i + 2] - r[i]) * (uv[i + 2] - uv[i]);
                assert!((4096. * w - 2048.5 - p[i]).abs() < 0.001);
            }
        }
    }
    #[test]
    fn compass_wraps_and_filters_behind_camera_and_out_of_range() {
        let mut facing = Bearing::default();
        assert!(facing.marker([0., -90.], 0.).is_some());
        assert!(facing.marker([0., -90.], 60.).is_none());
        assert!(facing.marker([0., -260.], 0.).is_none());
        assert!(facing.marker([0., 90.], 0.).is_none());
        assert!(facing.marker([0., -220.], 0.).unwrap().2 < 1.);
        let mut clip = [0.; 16];
        clip[11] = 1.;
        clip[3] = 0.01;
        facing.update(&clip);
        assert!(facing.marker([-1., 100.], 0.).unwrap().0.abs() < 2.);
        facing.update(&[0.; 16]);
        assert!(facing.marker([0., 100.], 0.).is_some());
    }
}
