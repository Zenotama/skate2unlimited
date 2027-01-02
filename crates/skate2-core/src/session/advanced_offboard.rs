//! Unlimited local control policy between the mapped pad and PlayerInput.
//! The existing action graph still owns release, free-board retrieval and mounting.
use crate::actor_construction::ActorConstruction;
use std::sync::atomic::{AtomicU8, Ordering};

#[path = "carry_pose.rs"]
pub(crate) mod carry_pose;
#[path = "hand_transfer.rs"]
mod motion;
#[cfg(test)]
#[path = "advanced_offboard_tests.rs"]
mod tests;

static KEYS: AtomicU8 = AtomicU8::new(0);
/// Desktop trigger equivalents. Menus retain their own input and repeat rules.
pub fn key(right: bool, pressed: bool) {
    let bit = 1 << u8::from(right);
    if pressed {
        KEYS.fetch_or(bit, Ordering::Relaxed);
    } else {
        KEYS.fetch_and(!bit, Ordering::Relaxed);
    }
}
pub fn release_keys() {
    KEYS.store(0, Ordering::Relaxed);
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    #[default]
    Ready,
    Press {
        right: bool,
        elapsed: f64,
    },
    Pass {
        from: bool,
        elapsed: f64,
        release: Option<Release>,
    },
    Locked,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Release {
    Drop,
    Throw,
}
impl Release {
    fn triggers(self) -> [f32; 2] {
        match self {
            Self::Drop => [1., 0.],
            Self::Throw => [0., 1.],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Transfer {
    from: bool,
    phase: f32,
}
#[derive(Default, Debug)]
pub(crate) struct Controls {
    phase: Phase,
    down: [bool; 2],
    player: Option<u32>,
    online: Option<u32>,
}
#[derive(Default, Debug, PartialEq)]
pub(crate) struct Output {
    pub(crate) triggers: Option<[f32; 2]>,
    pub(crate) motion: Option<Transfer>,
    change: Option<bool>,
}
// Both hands are on the deck across the hand-drive change at half time.
const PASS_MS: f64 = 540.;
const CONTACT: f64 = PASS_MS * 0.5;
const NEUTRAL: [f32; 2] = [0.; 2];

pub(crate) fn stance(natural: u32, flags: u32, right: bool) -> (u32, u32) {
    let switch = u32::from((natural == 1) != right);
    let bits = if right { 0 } else { 0xc000_0000 };
    (switch, (flags & 0x3fff_ffff) | bits)
}

impl Controls {
    pub(crate) fn interrupt(&mut self) {
        self.phase = Phase::Locked;
    }
    // dt is the simulation interval, independent of window presentation rate.
    // Treat a crossing on the release sample as a hold. Test the chord first,
    // including the sample on which a hold would otherwise fire.
    fn advance(
        &mut self,
        pressure: [f32; 2],
        hand: Option<bool>,
        threshold: u32,
        dt: f64,
    ) -> Output {
        for (down, value) in self.down.iter_mut().zip(pressure) {
            *down = value.is_finite() && value >= if *down { 0.16 } else { 0.40 };
        }
        let [left, right] = self.down;
        let idle = !left && !right;
        let mut out = Output {
            triggers: Some(NEUTRAL),
            ..Default::default()
        };
        let Some(held) = hand else {
            let consume = matches!(
                self.phase,
                Phase::Locked | Phase::Pass { .. } | Phase::Press { .. }
            );
            self.phase = if idle || !consume {
                Phase::Ready
            } else {
                Phase::Locked
            };
            if !consume {
                out.triggers = None;
            }
            return out;
        };
        let after = if idle { Phase::Ready } else { Phase::Locked };
        let mut decide = None;
        match self.phase {
            Phase::Locked => self.phase = after,
            Phase::Ready if idle => {}
            Phase::Ready if left && right => decide = Some((!held, None)),
            Phase::Ready => self.phase = Phase::Press { right, elapsed: 0. },
            Phase::Press {
                right: first,
                elapsed,
            } => {
                let age = elapsed + dt;
                // Any overlap up to the decision wins. Also accept a change
                // of sides in one poll within 75 ms for short staggered pulls.
                if self.down[usize::from(!first)] && (self.down[usize::from(first)] || age <= 75.) {
                    decide = Some((!held, None));
                } else if age + 0.0001 >= f64::from(threshold) {
                    decide = Some((first, Some(Release::Throw)));
                } else if !self.down[usize::from(first)] {
                    decide = Some((first, Some(Release::Drop)));
                } else {
                    self.phase = Phase::Press {
                        right: first,
                        elapsed: age,
                    };
                }
            }
            Phase::Pass {
                from,
                elapsed,
                release,
            } => {
                if held != (from ^ (elapsed >= CONTACT)) {
                    self.interrupt();
                    return out;
                }
                let age = elapsed + dt;
                if elapsed < CONTACT && age >= CONTACT {
                    out.change = Some(!from);
                }
                if age >= PASS_MS {
                    self.phase = after;
                    if let Some(action) = release {
                        out.triggers = Some(action.triggers());
                    }
                } else {
                    out.motion = Some(Transfer {
                        from,
                        phase: (age / PASS_MS) as f32,
                    });
                    self.phase = Phase::Pass {
                        from,
                        elapsed: age,
                        release,
                    };
                }
            }
        }
        if let Some((target, release)) = decide {
            if target == held {
                self.phase = after;
                out.triggers = release.map(Release::triggers);
            } else {
                self.phase = Phase::Pass {
                    from: held,
                    elapsed: 0.,
                    release,
                };
                out.motion = Some(Transfer {
                    from: held,
                    phase: 0.,
                });
            }
        }
        out
    }

    pub(crate) fn sample(
        &mut self,
        actor: Option<&ActorConstruction>,
        player: u32,
        online: Option<u32>,
        pressure: Option<[f32; 2]>,
        eligible: bool,
        holding: bool,
        threshold: Option<u32>,
        seconds: f32,
    ) -> Output {
        let Some(threshold) = threshold else {
            *self = Self::default();
            return Output::default();
        };
        if self.player.is_some() && (self.player != Some(player) || self.online != online) {
            self.interrupt();
        }
        self.player = Some(player);
        self.online = online;
        let Some(mut pressure) = pressure else {
            self.interrupt();
            return Output::default();
        };
        let keys = KEYS.load(Ordering::Relaxed);
        for (i, value) in pressure.iter_mut().enumerate() {
            if keys & (1 << i) != 0 {
                *value = 1.;
            }
        }
        if !eligible || !seconds.is_finite() || seconds <= 0. || seconds > 0.25 {
            self.phase = if pressure.iter().all(|v| *v < 0.16) {
                Phase::Ready
            } else {
                Phase::Locked
            };
            return Output::default();
        }
        if !holding {
            return self.advance(pressure, None, threshold, 0.);
        }
        let Some(actor) = actor else {
            self.interrupt();
            return Output::default();
        };
        let Ok(allocation) = actor.cached_physical_allocation() else {
            self.interrupt();
            return Output::default();
        };
        let Ok(mut board) = allocation.owner().skateboard_controller().lock() else {
            self.interrupt();
            return Output::default();
        };
        let Some(slot @ 0..=1) = board.hand().filter(|_| board.state() == Some(1)) else {
            self.interrupt();
            return Output::default();
        };
        let mut out = self.advance(
            pressure,
            Some(slot == 1),
            threshold,
            f64::from(seconds) * 1000.,
        );
        if out.motion.is_some() || out.change.is_some() {
            let changed = actor
                .retained_animation()
                .ok()
                .flatten()
                .is_some_and(|anim| {
                    let Ok(mut anim) = anim.lock() else {
                        return false;
                    };
                    if let Some(right) = out.change {
                        if anim.player().is_none() || !board.transfer_grip(right) {
                            return false;
                        }
                        anim.set_carry_foot(right);
                    }
                    anim.carry_motion = out.motion;
                    true
                });
            if !changed {
                self.interrupt();
                out.motion = None;
                out.triggers = Some(NEUTRAL);
            }
        }
        out
    }
}
