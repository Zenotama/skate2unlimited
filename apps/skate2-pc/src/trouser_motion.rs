//! Unlimited local presentation. Two damped responses per leg, sampled at
//! simulation ticks from the skinned thigh and shin, independent of render FPS.
#[derive(Default)]
pub(super) struct Motion {
    model: u64,
    probes: [Probe; 4],
}

#[derive(Default)]
struct Probe {
    last: Option<(u32, [f32; 3])>,
    velocity: Option<[f32; 3]>,
    displacement: f32,
    speed: f32,
    lift: f32,
    lift_rate: f32,
}

impl Probe {
    fn sample(&mut self, tick: u32, rows: &[[f32; 4]], side: f32, shin: bool) -> f32 {
        let [a, b, c, ..] = rows else { return 0. };
        let (x, y, z) = if shin {
            (side * 0.106, 0.28, -0.041)
        } else {
            (side * 0.094, 0.64, 0.016)
        };
        let pos = [a, b, c].map(|r| r[0] * x + r[1] * y + r[2] * z + r[3]);
        if !pos.iter().all(|f| f.is_finite()) {
            *self = Self::default();
            return 0.;
        }
        if self.last.is_some_and(|(frame, _)| frame == tick) {
            return self.displacement;
        }
        let Some((frame, old)) = self.last.replace((tick, pos)) else {
            return 0.;
        };
        let gap = tick.saturating_sub(frame);
        if !(1..=8).contains(&gap)
            || (0..3).any(|i| (pos[i] - old[i]).abs() > 0.8 + 0.4 * gap as f32)
        {
            *self = Self {
                last: Some((tick, pos)),
                ..Self::default()
            };
            return 0.;
        }
        let velocity = std::array::from_fn(|i| (pos[i] - old[i]) * 60. / gap as f32);
        let prev = self.velocity.replace(velocity).unwrap_or(velocity);
        let axis = [a, b, c].map(|r| r[2]);
        let norm = axis.iter().map(|v| v * v).sum::<f32>().sqrt().max(0.001);
        let impulse = (0..3)
            .map(|i| (prev[i] - velocity[i]) * axis[i])
            .sum::<f32>()
            / norm;
        let (stiffness, damping, limit) = if shin {
            (145., 14., 0.012)
        } else {
            (220., 18., 0.008)
        };
        self.speed += (impulse * 0.045).clamp(-0.18, 0.18);
        // A bent shin loses the downward component of gravity along
        // the leg. Fabric rides up as the foot decelerates in a tuck.
        let up = [a[1], b[1], c[1]];
        let length = up.iter().map(|v| v * v).sum::<f32>().sqrt().max(0.001);
        let tilt = ((0.92 - b[1] / length) / 0.92).clamp(0., 1.);
        let carry = (0..3).map(|i| (prev[i] - velocity[i]) * up[i]).sum::<f32>() / length;
        if shin {
            self.lift_rate += (carry * 0.045).clamp(-0.16, 0.16);
        }
        for _ in 0..gap {
            if shin {
                self.lift_rate += (190. * (0.015 * tilt - self.lift) - 20. * self.lift_rate) / 60.;
                self.lift = (self.lift + self.lift_rate / 60.).clamp(0., 0.018);
                if self.lift == 0. || self.lift >= 0.018 {
                    self.lift_rate = 0.;
                }
            }
            self.speed -= (stiffness * self.displacement + damping * self.speed) / 60.;
            self.displacement = (self.displacement + self.speed / 60.).clamp(-limit, limit);
        }
        self.displacement
    }
}

pub(super) fn loose(model: u64) -> bool {
    matches!(
        model,
        // Retail and October cargos, straight baggy denim and low-rise cuts.
        0xa9d4_c98f_5c94_c86b|0x9193_faeb_2596_688f|0xdda1_23e2_0d7d_7eb8|
        0xb247_aa16_f59e_37e3|0xa9be_3285_6faa_a8cb|0xe375_2bfb_853f_abd0|
        0xa73c_86be_25b7_126d|0xf26a_fa94_bce8_7eb7|0xe47d_a438_4aa7_1459|0xfbd1_78f2_d716_711a|
        // Wide sweats, long baggy shorts and linked Skate 3 equivalents.
        0xe730_dd09_3127_7e55|0x9a9c_dfc0_d551_7af8|0xf3f8_a5e0_ff4d_841d|
        0xabc8_157b_e32a_69f4|0xdf3b_bacf_deb4_b6f2|0xb6fd_cf6c_57de_fd3b|0xcb01_47d1_a90c_70d8
    )
}

impl Motion {
    pub(super) fn advance(
        &mut self,
        model: u64,
        tick: u32,
        rows: &[[f32; 4]],
        bones: &[String],
        palette: &[u16],
    ) -> [f32; 6] {
        if self.model != model {
            *self = Self {
                model,
                ..Self::default()
            };
        }
        let names = ["LeftUpLeg", "LeftLeg", "RightUpLeg", "RightLeg"];
        let folds: [f32; 4] = std::array::from_fn(|i| {
            let Some(index) = palette.iter().position(|&id| {
                bones
                    .get(usize::from(id))
                    .is_some_and(|name| name == names[i])
            }) else {
                return 0.;
            };
            self.probes[i].sample(
                tick,
                rows.get(index * 3..).unwrap_or_default(),
                if i < 2 { 1. } else { -1. },
                i % 2 == 1,
            )
        });
        let denim = matches!(
            model,
            0xdda1_23e2_0d7d_7eb8
                | 0xb247_aa16_f59e_37e3
                | 0xa9be_3285_6faa_a8cb
                | 0xe375_2bfb_853f_abd0
                | 0xabc8_157b_e32a_69f4
        );
        // The narrow cuts have less free cloth. All four cuff levels
        // still travel with the shin, with less sway on fitted trousers.
        let slim = matches!(model,0xa73c_86be_25b7_126d|0xf26a_fa94_bce8_7eb7|0xe47d_a438_4aa7_1459|0xfbd1_78f2_d716_711a);
        let cargo = matches!(model,0xa9d4_c98f_5c94_c86b|0x9193_faeb_2596_688f);
        let folds = folds.map(|v| if slim {v * 0.4} else {v});
        let gain = if denim {1.} else if slim {0.52} else if cargo {0.82} else {0.};
        let hem = |index: usize| self.probes[index].lift * gain;
        [folds[0], folds[1], folds[2], folds[3], hem(1), hem(3)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(m: &mut Motion, tick: u32, z: f32) -> [f32; 6] {
        m.advance(
            1,
            tick,
            &[[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., z]],
            &["LeftLeg".into()],
            &[0],
        )
    }
    #[test]
    fn tuck_only_raises_the_bent_leg_and_settles() {
        let mut m = Motion::default();
        let mut pose = |tick, angle: f32| {
            let (s, c) = angle.sin_cos();
            let rows = [
                [1., 0., 0., 0.],
                [0., c, -s, 0.],
                [0., s, c, 0.],
                [1., 0., 0., 0.],
                [0., 1., 0., 0.],
                [0., 0., 1., 0.],
            ];
            m.advance(
                0xdda1_23e2_0d7d_7eb8,
                tick,
                &rows,
                &["LeftLeg".into(), "RightLeg".into()],
                &[0, 1],
            )
        };
        for frame in 0..30 {
            pose(frame, 1.4);
        }
        let tucked = pose(30, 1.4);
        assert!((0.009..=0.018).contains(&tucked[4]));
        assert_eq!(tucked[5], 0.);
        for frame in 31..100 {
            pose(frame, 0.);
        }
        assert!(pose(100, 0.)[4] < 0.0001);
        assert_eq!(pose(1024, 1.4)[4], 0.);
    }
    #[test]
    fn load_release_and_rewind() {
        let mut m = Motion::default();
        for i in 0..3 {
            sample(&mut m, i, 0.);
        }
        let v = sample(&mut m, 3, 0.1);
        assert!(v[1] < 0. && v[1] >= -0.012);
        assert_eq!([v[0], v[2], v[3]], [0.; 3]);
        assert_eq!(sample(&mut m, 3, 0.1), v);
        for i in 4..100 {
            assert!(sample(&mut m, i, 0.1)[1].abs() <= 0.012);
        }
        assert!(sample(&mut m, 100, 0.1)[1].abs() < 0.00001);
        assert_eq!(sample(&mut m, 101, 105.), [0.; 6]);
        assert_eq!(sample(&mut m, 10, 0.), [0.; 6]);
        assert!(!loose(0));
    }

    #[test]
    fn fitted_and_cargo_cuffs_move_less_than_baggy_denim() {
        let lift = |model| {
            assert!(loose(model));
            let mut motion = Motion::default();
            let mut last = [0.; 6];
            for tick in 0..60 {
                last = motion.advance(
                    model, tick,
                    &[[1.,0.,0.,0.], [0.,0.,-1.,0.], [0.,1.,0.,0.]],
                    &["LeftLeg".into()], &[0],
                );
            }
            assert_eq!(last[5], 0.);
            last[4]
        };
        let fitted = lift(0xfbd1_78f2_d716_711a);
        let cargo = lift(0xa9d4_c98f_5c94_c86b);
        let baggy = lift(0xdda1_23e2_0d7d_7eb8);
        assert!(0. < fitted && fitted < cargo && cargo < baggy && baggy <= 0.018);
    }
}
