//! Unsaved wardrobe gag. Only the owner rolls the odds. Polling can happen several times per tick.
//! Only the active pad owns the chord. Animation uses simulation ticks.
use skate2_core::XboxPadSample;

const CHORD: u16 = 0xc2;
pub(crate) const LINER: u64 = 0xf380_396e_64d9_5b22;

#[derive(Clone, Copy, Default)]
pub(crate) struct Outfit {
    model: u64,
    pub tick: u32,
    playable: bool,
}
impl Outfit {
    pub fn read(models: impl Iterator<Item = u64>, tick: u32, playable: bool) -> Self {
        let (mut model, mut liner) = (0, false);
        for id in models {
            if id == LINER {
                liner = true;
            } else {
                model = id;
            }
        }
        Self {
            model: if liner { model } else { 0 },
            tick,
            playable,
        }
    }
}

pub(crate) use skate2_core::online::effects::PantsPose as Pose;

// Use a fresh process-seeded hasher only on recovery. This leaves the
// simulation's random stream and network determinism alone.
fn wins(chance: u8, tick: u32) -> bool {
    use std::hash::{BuildHasher, RandomState};
    match chance {
        0 => false,
        100.. => true,
        _ => RandomState::new().hash_one(tick) % 100 < u64::from(chance),
    }
}

#[derive(Default)]
pub(crate) struct State {
    pad: Option<usize>,
    model: u64,
    was_pressed: bool,
    consumed: u16,
    down: bool,
    tick: u32,
    phase: u32,
    start: f32,
    pub pose: Pose,
    fall_ticks: u32,
    heavy: bool,
}
fn smooth(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
impl State {
    fn toggle(&mut self) {
        self.start = self.pose.drop;
        self.phase = 0;
        self.down = !self.down;
    }
    pub fn step(
        &mut self,
        outfit: Outfit,
        pad: Option<usize>,
        playing: bool,
        fall: Option<f32>,
        chance: u8,
    ) {
        let Outfit {
            model,
            tick,
            playable,
        } = outfit;
        if self.model != model || tick < self.tick {
            *self = Self {
                model,
                tick,
                ..Default::default()
            };
        }
        self.pad = pad.filter(|_| model != 0 && playing && playable);
        let dt = tick.saturating_sub(self.tick);
        self.tick = tick;
        if self.pad.is_none() {
            self.consumed = 0;
            self.was_pressed = false;
            return;
        }
        if dt == 0 {
            return;
        }
        // Measure the entire fall before deciding. A short first contact
        // on a major crash must never be mistaken for a minor wipeout.
        if let Some(speed) = fall {
            self.fall_ticks = self.fall_ticks.saturating_add(dt);
            self.heavy |= chance == 0 || !speed.is_finite() || speed > 7.5 || self.down;
        } else if self.fall_ticks > 0 {
            if !self.heavy && (6..=180).contains(&self.fall_ticks) && !self.down {
                let won = wins(chance, tick);
                if std::env::var_os("SKATE2_TRACE_SOCKS").is_some() {
                    eprintln!(
                        "Minor wipeout {} ticks chance={chance} drop={won}",
                        self.fall_ticks
                    );
                }
                if won {
                    self.toggle();
                }
            }
            self.fall_ticks = 0;
            self.heavy = false;
        }
        self.phase = self.phase.saturating_add(dt);
        let t = self.phase as f32 / if self.down { 33. } else { 51. };
        let depth = if self.down {
            smooth((t - 0.15) / 0.45)
        } else {
            1. - smooth((t - 0.34) / 0.48)
        };
        let mix = if self.down {
            smooth((t - 0.22) / 0.53)
        } else {
            1. - depth
        };
        self.pose = Pose {
            drop: self.start + (if self.down { 1. } else { 0. } - self.start) * mix,
            raising: !self.down,
            depth,
            reach: if !self.down && self.start == 0. {
                0.
            } else {
                smooth(t / 0.28) * (1. - smooth((t - 0.65) / 0.35))
            },
        };
    }
    pub fn filter(&mut self, index: u32, mut sample: XboxPadSample) -> XboxPadSample {
        if self.pad != Some(index as usize) {
            return sample;
        }
        let pressed = sample.buttons & CHORD == CHORD;
        if pressed && !self.was_pressed {
            self.toggle();
            self.consumed = CHORD;
        }
        self.was_pressed = pressed;
        self.consumed &= sample.buttons;
        sample.buttons &= !self.consumed;
        if self.down {
            sample.right_x = 0;
            sample.right_y = 0;
            sample.left_trigger = 0;
            sample.right_trigger = 0;
            sample.buttons &= !0x0300;
            // A or X alone is still a push. Together they're a hippy jump.
            if sample.buttons & 0x5000 == 0x5000 {
                sample.buttons &= !0x5000;
            }
        }
        sample
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn raw(buttons: u16) -> XboxPadSample {
        XboxPadSample {
            buttons,
            left_x: 800,
            left_y: 1200,
            right_x: 20000,
            right_y: -19000,
            left_trigger: 230,
            right_trigger: 240,
        }
    }
    fn step(s: &mut State, tick: u32, fall: Option<f32>) {
        s.step(
            Outfit::read([1, LINER].into_iter(), tick, true),
            Some(0),
            true,
            fall,
            100,
        );
    }
    #[test]
    fn toggle_preserves_steering_and_single_push_and_consumes_releases() {
        let mut s = State::default();
        step(&mut s, 1, None);
        assert_eq!(s.filter(1, raw(CHORD)), raw(CHORD));
        for _ in 0..4 {
            let p = s.filter(0, raw(CHORD | 0x1000));
            assert_eq!(
                (p.left_x, p.left_y, p.buttons, p.right_x, p.left_trigger),
                (800, 1200, 0x1000, 0, 0)
            );
        }
        step(&mut s, 38, None);
        assert_eq!(s.pose.drop, 1.);
        assert_eq!(s.filter(0, raw(0x5002)).buttons, 0);
        s.filter(0, raw(CHORD));
        step(&mut s, 93, None);
        assert_eq!(s.pose.drop, 0.);
        assert_eq!(s.filter(0, raw(0)), raw(0));
    }
    #[test]
    fn off_still_allows_the_shortcut() {
        let mut s = State::default();
        for tick in 1..=120 {
            let fall = (tick % 20 != 0).then_some(3.);
            s.step(
                Outfit::read([1, LINER].into_iter(), tick, true),
                Some(0),
                true,
                fall,
                0,
            );
            assert!(!s.down);
        }
        s.filter(0, raw(CHORD));
        assert!(s.down);
        assert!(wins(100, 42));
        assert!(!wins(0, 42));
    }
    #[test]
    fn small_wipeouts_only_and_no_invisible_lock() {
        let mut s = State::default();
        step(&mut s, 1, None);
        for (i, v) in [14., 3.].into_iter().enumerate() {
            let t = 10 + i as u32 * 20;
            step(&mut s, t, Some(v));
            step(&mut s, t + 1, None);
            assert_eq!(s.down, i == 1);
        }
        s.step(
            Outfit::read([1].into_iter(), 95, true),
            Some(0),
            true,
            None,
            100,
        );
        assert_eq!(s.filter(0, raw(CHORD)), raw(CHORD));
        assert_eq!(s.pose.drop, 0.);
    }
}
