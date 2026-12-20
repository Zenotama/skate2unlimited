//! Timing and feedback for a manual revert followed by a pop.

pub(crate) struct PopSample {
    pub heading: f32,
    pub speed: f32,
    pub height: f32,
    pub physics_state: i32,
    pub manual: bool,
    pub reverting: bool,
    pub airborne: bool,
    pub starting_jump: bool,
    pub wiping_out: bool,
}

// Start the cue before the board reaches the end of its 180-degree pivot, so
// the player can begin the flick while the native revert flag is still set.
const CUE_ANGLE: f32 = 2.095; // About 120 degrees.
const MANUAL_GRACE: u32 = 8;
const LATE_WAIT: u32 = 24;
const EARLY_BAIL_TICKS: u32 = 12;
const FEEDBACK_TICKS: u32 = 100;
// An ordinary flat-ground flip's rise from the launch flag, measured in the same
// centre-of-mass coordinates as the practiced pop.
const NORMAL_FLIP_RISE: f32 = 0.25;
const HIGH_POP_RISE: f32 = 1.65;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Message {
    Wait,
    PopNow,
    HighPop,
    MediumPop,
    LowPop,
    EarlyBail,
    Bailed,
    LatePop,
    NoPop,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LaunchTiming {
    Early,
    EndOfRevert,
    Late,
}

struct Revert {
    first: u32,
    heading: f32,
    rotation: f32,
    last: Option<u32>,
    jump: Option<Jump>,
}

struct Jump {
    frame: u32,
    base: f32,
    rise: f32,
    took_air: bool,
    timing: LaunchTiming,
}

impl Jump {
    fn outcome(&self) -> Message {
        if !self.took_air {
            Message::NoPop
        } else if self.timing == LaunchTiming::Late {
            Message::LatePop
        } else if self.rise >= HIGH_POP_RISE {
            Message::HighPop
        } else if self.rise >= NORMAL_FLIP_RISE {
            Message::MediumPop
        } else {
            Message::LowPop
        }
    }
}

pub(crate) struct RevertPop {
    manual: Option<u32>,
    reverting: bool,
    revert: Option<Revert>,
    feedback: Option<(Message, u32)>,
}

impl RevertPop {
    pub const fn new() -> Self {
        Self {
            manual: None,
            reverting: false,
            revert: None,
            feedback: None,
        }
    }

    pub fn overlay(&self, frame: u32) -> Option<(Message, f32)> {
        if let Some(revert) = &self.revert {
            if self.reverting && revert.jump.is_none() {
                let progress = (revert.rotation.abs() / CUE_ANGLE).clamp(0., 1.);
                if progress >= 1. {
                    return Some((Message::PopNow, 1.));
                }
                return Some((Message::Wait, progress));
            }
        }
        self.feedback
            .filter(|&(_, until)| frame < until)
            .map(|(message, _)| (message, 1.))
    }

    fn finish(&mut self, frame: u32, message: Message) {
        self.feedback = Some((message, frame.saturating_add(FEEDBACK_TICKS)));
        self.revert = None;
        self.manual = None;
    }

    pub fn sample(&mut self, frame: u32, sample: PopSample) {
        let was_reverting = self.reverting;
        self.reverting = sample.reverting;
        let heading = sample.heading;
        if sample.manual
            && sample.speed > 1.0
            && !self.reverting
            && !sample.wiping_out
            && !sample.airborne
        {
            self.manual = Some(frame);
        }
        if self.reverting
            && !was_reverting
            && self
                .manual
                .is_some_and(|manual| frame - manual <= MANUAL_GRACE)
        {
            self.revert = Some(Revert {
                first: frame,
                heading,
                rotation: 0.,
                last: None,
                jump: None,
            });
            self.feedback = None;
        }
        if let Some(revert) = &mut self.revert {
            if self.reverting || was_reverting {
                let delta = heading - revert.heading;
                let turn = delta.sin().atan2(delta.cos());
                revert.rotation += turn;
                revert.heading = heading;
            }
            // The audio revert flag can clear before the physics state exits.
            // A pop on the exit tick is still in time.
            let in_revert_state = self.reverting || sample.physics_state == 102;
            if !in_revert_state && revert.last.is_none() {
                revert.last = Some(frame);
            }
            let jumping = sample.starting_jump || matches!(sample.physics_state, 200 | 201);
            let height = sample.height;
            let message = if sample.wiping_out {
                Some(
                    if revert.jump.as_ref().is_some_and(|jump| {
                        jump.timing == LaunchTiming::Early && frame - jump.frame <= EARLY_BAIL_TICKS
                    }) {
                        Message::EarlyBail
                    } else {
                        Message::Bailed
                    },
                )
            } else if let Some(jump) = &mut revert.jump {
                jump.rise = jump.rise.max(height - jump.base);
                let grounded = jump.took_air && !sample.airborne && !jumping;
                jump.took_air |= sample.airborne;
                if grounded
                    || frame - jump.frame >= 70
                    || (jump.took_air
                        && jump.timing != LaunchTiming::Late
                        && jump.rise >= HIGH_POP_RISE)
                {
                    Some(jump.outcome())
                } else {
                    None
                }
            } else if jumping {
                let timing = if in_revert_state {
                    LaunchTiming::Early
                } else if revert.last.is_some_and(|last| frame > last) {
                    LaunchTiming::Late
                } else {
                    LaunchTiming::EndOfRevert
                };
                revert.jump = Some(Jump {
                    frame,
                    base: height,
                    rise: 0.,
                    took_air: sample.airborne,
                    timing,
                });
                None
            } else if revert.last.is_some_and(|last| frame - last >= LATE_WAIT)
                || frame - revert.first > 120
            {
                // Just completing a manual revert is not a failed pop.
                self.revert = None;
                None
            } else {
                None
            };
            if let Some(message) = message {
                self.finish(frame, message);
            }
        }
    }
}

use super::{Batch, assets::{Assets, Font}, glyph_quads};
use std::time::{Duration, Instant};

pub(super) struct Tracker {
    last: Option<(u32, Instant)>,
    pop: RevertPop,
}

impl Default for Tracker {
    fn default() -> Self {
        Self { last: None, pop: RevertPop::new() }
    }
}

impl Tracker {
    pub(super) fn sample(
        &mut self,
        state: &skate2_audio::system::GameAudioState,
        world: Option<&crate::game_audio::AudioWorldInput>,
    ) {
        let world = world.filter(|world| {
            !world.front_end && !world.is_rewinding && !state.paused && state.is_fe == 0
                && !state.exiting_to_main_menu && !state.presentation.is_some_and(|(replay, _)| replay)
        });
        let Some((frame, phys)) = world.and_then(|world| {
            let player = world.skaters.as_ref()?.iter().find(|skater| skater.local)?;
            (!player.phys_out.skate3_physics).then_some((world.frame, &player.phys_out))
        }) else {
            *self = Self::default();
            return;
        };
        if let Some((previous, _)) = self.last {
            if frame == previous {
                return;
            }
            if frame < previous || frame - previous > 10 {
                self.pop = RevertPop::new();
            }
        }
        let [x, _, z, _] = phys.deck_nose_dir;
        self.last = Some((frame, Instant::now()));
        self.pop.sample(frame, PopSample {
            heading: x.atan2(z),
            speed: phys.skateboard_surface_speed,
            height: phys.centre_of_mass[1],
            physics_state: phys.physics_state,
            manual: phys.is_manual,
            reverting: phys.is_reverting,
            airborne: phys.is_skateboard_airborne,
            starting_jump: phys.is_starting_to_jump,
            wiping_out: phys.is_wiping_out,
        });
    }

    pub(super) fn draw(&self, assets: &Assets, font: &Font, size: (u32, u32), out: &mut Vec<Batch>) {
        let Some((frame, time)) = self.last else { return };
        if time.elapsed() >= Duration::from_millis(350) || size.0 == 0 || size.1 == 0 {
            return;
        }
        let Some((message, progress)) = self.pop.overlay(frame) else { return };
        let Ok(atlas) = assets.texture(&font.texture) else { return };
        let Some(cap) = font.metrics.mapped_glyph(u16::from(b'P')) else { return };
        const GOLD: [f32; 4] = [0.91, 0.81, 0.45, 1.];
        const GREEN: [f32; 4] = [0.76, 0.9, 0.32, 1.];
        const ORANGE: [f32; 4] = [0.92, 0.56, 0.35, 1.];
        let (label, accent) = match message {
            Message::Wait => ("Wait", GOLD),
            Message::PopNow => ("Pop Now", GREEN),
            Message::HighPop => ("High Pop", GREEN),
            Message::MediumPop => ("Medium Pop", GOLD),
            Message::LowPop => ("Low Pop", ORANGE),
            Message::EarlyBail => ("Early: Bailed", ORANGE),
            Message::Bailed => ("Bailed", ORANGE),
            Message::LatePop => ("Late: Normal Pop", GOLD),
            Message::NoPop => ("No Pop", GOLD),
        };
        if skate2_core::hud_theme::current().menus() {
            super::studio_screens::gameplay::pop(assets,size,out,label,progress);
            return;
        }
        let [width, height] = [size.0 as f32, size.1 as f32];
        let scale = (height / 720.).min(width / 380.);
        let text_scale = 22. * scale / cap.height;
        let width_of_label = label.encode_utf16()
            .filter_map(|unit| font.metrics.mapped_glyph(unit))
            .map(|glyph| glyph.advance * text_scale).sum::<f32>();
        let panel_width = (width_of_label + 48. * scale).max(156. * scale);
        let left = (width - panel_width) * 0.5;
        let top = height * 0.80;
        let right = left + panel_width;
        let lower = top + 47. * scale;
        let mut panel = Vec::with_capacity(18);
        append_quad(&mut panel, size,
            [[left + 12. * scale, top], [right, top], [right - 11. * scale, lower], [left, lower]],
            [0.; 4], [0.14, 0.12, 0.07, 0.85]);
        let rail_left = left + 17. * scale;
        let rail_top = top + 38. * scale;
        let rail_bottom = rail_top + 3. * scale;
        let rail_width = panel_width - 34. * scale;
        for (fraction, colour) in [(1., [0.43, 0.36, 0.20, 0.74]), (progress, accent)] {
            let rail_right = rail_left + rail_width * fraction;
            append_quad(&mut panel, size,
                [[rail_left, rail_top], [rail_right, rail_top], [rail_right, rail_bottom], [rail_left, rail_bottom]],
                [0.; 4], colour);
        }
        out.push(Batch { texture: None, wrapped: false, vertices: panel });
        let units: Vec<_> = label.encode_utf16().collect();
        let x = left + (panel_width - width_of_label) * 0.5;
        let y = top + 31. * scale - font.metrics.ascent * text_scale;
        let mut vertices = Vec::with_capacity(units.len() * 12);
        for (shift, colour) in [(1.6 * scale, [0.08, 0.06, 0.03, 0.9]), (0., [1., 0.98, 0.85, 1.])] {
            for ([l, t, r, b], uv) in glyph_quads(font, atlas, &units, [text_scale; 2], [x + shift * 0.5, y + shift]) {
                append_quad(&mut vertices, size, [[l, t], [r, t], [r, b], [l, b]], uv, colour);
            }
        }
        out.push(Batch { texture: Some(atlas.name.clone()), wrapped: false, vertices });
    }
}

fn append_quad(out: &mut Vec<[f32; 10]>, size: (u32, u32), corners: [[f32; 2]; 4], uv: [f32; 4], colour: [f32; 4]) {
    let uv = [[uv[0], uv[1]], [uv[2], uv[1]], [uv[2], uv[3]], [uv[0], uv[3]]];
    out.extend([0, 1, 2, 0, 2, 3].map(|i| [
        corners[i][0] * 2. / size.0 as f32 - 1.,
        1. - corners[i][1] * 2. / size.1 as f32,
        0., 1., uv[i][0], uv[i][1], colour[0], colour[1], colour[2], colour[3],
    ]));
}
