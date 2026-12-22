//! Unlimited freestyle balance and flip states on the native grounded contact carrier.
use crate::{
    actor_graph_construction::ActorGraphIntents,
    controller_input::RawControllerInput,
    physics_state_ids::*,
    plus::{Trick, trace},
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pose {
    roll: f32,
    pitch: f32,
    lift: f32,
    weight: f32,
    brace: f32,
    hop: f32,
    tail_press: f32,
    casper: f32,
    truck: f32,
    manual: f32,
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    (b - a).mul_add(t, a)
}
fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
fn short_arc(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(TAU) - PI
}

impl Pose {
    fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            roll: mix(self.roll, other.roll, t),
            pitch: mix(self.pitch, other.pitch, t),
            lift: mix(self.lift, other.lift, t),
            weight: mix(self.weight, other.weight, t),
            brace: mix(self.brace, other.brace, t),
            hop: mix(self.hop, other.hop, t),
            tail_press: mix(self.tail_press, other.tail_press, t),
            casper: mix(self.casper, other.casper, t),
            truck: mix(self.truck, other.truck, t),
            manual: mix(self.manual, other.manual, t),
        }
    }

    pub(crate) fn between(
        previous: Option<Self>,
        next: Option<Self>,
        fraction: f32,
    ) -> Option<Self> {
        let reference = next.or(previous)?;
        let idle = Self {
            roll: reference.roll,
            pitch: reference.pitch,
            ..Self::default()
        };
        let previous = previous.unwrap_or(idle);
        let next = next.unwrap_or(idle);
        Some(previous.lerp(
            Self {
                roll: previous.roll + short_arc(previous.roll, next.roll),
                ..next
            },
            fraction,
        ))
    }
}

#[derive(Clone, Copy)]
enum Balance {
    Rail(f32),
    Casper(f32),
    Truck,
}

impl Balance {
    fn pose(self, weight: f32) -> Pose {
        match self {
            Self::Rail(side) => Pose {
                roll: side * FRAC_PI_2,
                lift: 0.035,
                weight,
                brace: weight,
                ..Pose::default()
            },
            Self::Casper(side) => Pose {
                roll: side * PI,
                pitch: 0.25,
                lift: 0.045,
                casper: 1.0,
                weight,
                brace: weight,
                ..Pose::default()
            },
            Self::Truck => Pose {
                roll: -PI,
                pitch: 1.33,
                lift: 0.28,
                truck: 1.0,
                weight,
                brace: weight,
                ..Pose::default()
            },
        }
    }

    fn trick(self) -> Trick {
        match self {
            Self::Rail(_) => Trick::Primo,
            Self::Casper(_) => Trick::Casper,
            Self::Truck => Trick::Truckstand,
        }
    }
}

struct Move {
    from: Pose,
    to: Pose,
    landing: Option<Balance>,
    trick: Option<Trick>,
    elapsed: f32,
    duration: f32,
    hop: f32,
}

impl Move {
    fn pose(&self) -> Pose {
        let t = (self.elapsed / self.duration).clamp(0.0, 1.0);
        let mut pose = self.from.lerp(self.to, ease(t));
        let hop = (PI * t).sin();
        match self.trick {
            Some(Trick::Railflip | Trick::Rollo) => {
                // Load the tail before the board rolls. The back foot leads this motion.
                let rock = (PI * (t / 0.44).min(1.0)).sin();
                let turn = ease(((t - 0.13) / 0.87).clamp(0.0, 1.0));
                pose.roll = mix(self.from.roll, self.to.roll, turn);
                pose.pitch += 0.20 * rock;
                pose.tail_press = rock;
            }
            Some(Trick::TruckstandFingerflip) => {
                // Lift first and hold the nose through the start of the half flip.
                let turn = ease(((t - 0.13) / 0.72).clamp(0.0, 1.0));
                pose.roll = mix(self.from.roll, self.to.roll, turn);
                pose.truck = 1.0 - ease(((t - 0.10) / 0.33).clamp(0.0, 1.0));
            }
            Some(Trick::Pogo) => pose.tail_press = (TAU * t).sin().max(0.),
            None if self.from.casper > self.to.casper => pose.pitch += 0.23 * hop,
            _ => {}
        }
        pose.lift += self.hop * hop;
        pose.hop = self.hop * hop;
        pose
    }
}

#[derive(Default)]
pub(crate) struct State {
    balance: Option<Balance>,
    motion: Option<Move>,
    completed: Option<Trick>,
    blend: f32,
    ready: bool,
    needs_center: bool,
    grounded: bool,
    exiting: bool,
    click_window: f32,
    last_manual: f32,
    held_manual: Option<f32>,
    pending_catch: Option<(Balance, bool)>,
    catch_window: f32,
    catch_was_airborne: bool,
}

impl State {
    pub(crate) fn update(
        &mut self,
        dt: f32,
        physical: i32,
        [previous, pad]: [RawControllerInput; 2],
        manual: bool,
        intents: &mut ActorGraphIntents,
    ) -> Result<(), crate::actor_graph_construction::ActorGraphIntentError> {
        self.completed = None;
        self.grounded = physical == PHYSICS_STATE_PHYSICS_GROUND;
        let clicked = pad.left_stick_in && !previous.left_stick_in;
        let airborne = matches!(
            physical,
            PHYSICS_STATE_GROUND_ANIMATION | PHYSICS_STATE_PHYSICS_AIR | PHYSICS_STATE_KNOWN_AIR
        );
        if (!self.grounded && !airborne) || pad.face_b || pad.face_y {
            *self = Self::default();
            return Ok(());
        }
        let key = ActorGraphIntents::native_name;
        let has = |name: &[u8]| intents.get(&key(name)).is_some();
        let manual_key = key(b"Manual");
        let manual_amount = intents.get(&manual_key).unwrap_or(0.0);
        let entry_manual = (manual && self.last_manual != 0.0).then_some(self.last_manual);
        self.last_manual = if manual_amount.abs() >= 0.25 && manual_amount.abs() < 0.90 {
            manual_amount
        } else if manual {
            self.last_manual
        } else {
            0.0
        };
        if clicked && (self.balance.is_some() || self.motion.is_some()) {
            self.exiting = true;
        }
        self.click_window = if clicked && !self.exiting {
            0.20
        } else {
            (self.click_window - dt).max(0.0)
        };
        let x = pad.right_stick_x;
        let y = pad.right_stick_y;
        let side = (x.abs() >= 0.58 && y.abs() < 0.34).then_some(x.signum());
        let down = y < -0.62 && x.abs() < 0.44;
        let up = y > 0.62 && x.abs() < 0.44;
        let grabbed = pad.right_trigger > 0.50;
        let centered = x.abs() < 0.35 && y.abs() < 0.35;
        self.needs_center &= !centered;
        if self.balance.is_none() && self.motion.is_none() {
            let shuv = has(b"PopShuvit") || has(b"FSPopShuvit");
            let pressure_flip = pad.left_stick_in && has(b"InwardHeelflip");
            if self.grounded && has(b"Trick") && !pressure_flip {
                let edge = if has(b"Heelflip") || has(b"NollieHeelflip") || has(b"FSPopShuvit") {
                    -1.0
                } else {
                    side.unwrap_or(1.0)
                };
                self.pending_catch = Some((
                    if shuv {
                        Balance::Casper(edge)
                    } else {
                        Balance::Rail(edge)
                    },
                    pad.left_stick_in || self.click_window > 0.0,
                ));
                self.held_manual = entry_manual;
                self.catch_window = 1.5;
                self.catch_was_airborne = false;
            }
            if let Some((catch, mut armed)) = self.pending_catch {
                if airborne {
                    self.catch_was_airborne = true;
                    armed |= pad.left_stick_in;
                    self.pending_catch = Some((catch, armed));
                } else if self.catch_was_airborne {
                    self.pending_catch = None;
                    if armed {
                        self.start(catch, "landing");
                        // Keep the catch continuous across the first planted frame.
                        self.blend = 0.30;
                    } else {
                        self.held_manual = None;
                    }
                } else {
                    self.catch_window -= dt;
                    if self.catch_window <= 0.0 {
                        self.pending_catch = None;
                        self.held_manual = None;
                    }
                }
            }
        }
        if let Some(motion) = self.motion.as_mut() {
            // The authored flatground move only scores while the native board stays planted.
            if !self.grounded {
                *self = Self::default();
                return Ok(());
            }
            motion.elapsed += dt;
            if motion.elapsed >= motion.duration {
                self.balance = motion.landing;
                self.completed = motion.trick;
                if let Some(trick) = self.completed {
                    trace(format_args!("freestyle completed {}", trick.name()));
                }
                self.blend = if self.balance.is_some() { 1.0 } else { 0.0 };
                self.needs_center = self.balance.is_none();
                self.motion = None;
                self.ready = false;
                if self.balance.is_none() {
                    self.held_manual = None;
                    self.exiting = false;
                }
            }
        } else if let Some(balance) = self.balance {
            self.ready |= centered;
            if self.grounded && self.blend >= 0.92 && self.ready && !self.exiting {
                match balance {
                    Balance::Rail(_) if down && grabbed => self.enter_balance(Balance::Truck),
                    Balance::Rail(edge) if down => self.enter_balance(Balance::Casper(edge)),
                    Balance::Rail(edge) if side.is_some() => {
                        if side == Some(edge) {
                            self.flip(None, Some(Trick::Railflip), edge * TAU, 0.32, 0.13);
                        } else {
                            self.flip(
                                Some(Balance::Rail(-edge)),
                                Some(Trick::Rollo),
                                edge * 3.0 * FRAC_PI_2,
                                0.28,
                                0.11,
                            );
                        }
                    }
                    Balance::Casper(edge) if up => self.flip(None, None, edge * TAU, 0.30, 0.10),
                    Balance::Truck if pad.face_a && !previous.face_a && centered => {
                        self.flip(Some(Balance::Truck), Some(Trick::Pogo), -PI, 0.35, 0.14);
                    }
                    Balance::Truck if up && grabbed => {
                        self.flip(None, Some(Trick::TruckstandFingerflip), -TAU, 0.47, 0.15)
                    }
                    _ => {}
                }
            }
            if self.exiting
                && self.motion.is_none()
                && self.grounded
                && let Balance::Casper(edge) = balance
            {
                self.flip(None, None, edge * TAU, 0.30, 0.10);
            }
        } else if self.grounded
            && self.click_window > 0.0
            && !self.needs_center
            && self.pending_catch.is_none()
            && !has(b"HoldPattern")
        {
            if down && grabbed {
                self.held_manual = None;
                self.start(Balance::Truck, "flat");
            } else if let Some(edge) = side {
                // A sideways lean from a settled stick is distinct from scooping a flip.
                if previous.right_stick_y.abs() < 0.52 || manual {
                    self.held_manual = entry_manual;
                    self.start(Balance::Rail(edge), "flat");
                }
            }
        }
        if self.motion.is_none() {
            let target = if !self.exiting && self.balance.is_some() {
                1.0
            } else {
                0.0
            };
            self.blend += (target - self.blend).clamp(-dt * 7.0, dt * 9.0);
            if self.blend <= 0.001 && target == 0.0 {
                if self.balance.take().is_some() {
                    self.needs_center = true;
                    self.held_manual = None;
                }
                self.exiting = false;
            }
        }
        if self.grounded && (self.motion.is_some() || self.balance.is_some()) {
            for label in [
                b"Trick".as_slice(),
                b"HoldPattern",
                b"Kickflip",
                b"FSPopShuvit",
                b"PopShuvit",
                b"NewPush",
                b"Pushing",
                b"RightPush",
                b"LeftPush",
                b"Crouch",
                b"AnticMag",
                b"BodySpin",
                b"PhysBodySpin",
                b"KickTurn",
                b"Turn",
                b"Steer",
                b"Manual",
                b"ManualBrake",
                b"RightGroundGrab",
                b"LeftGroundGrab",
                b"RightAirGrab",
                b"LeftAirGrab",
            ] {
                intents.erase(&key(label));
            }
            if let Some(amount) = self.held_manual {
                intents.insert_or_assign(manual_key, amount)?;
            }
        }
        Ok(())
    }

    fn start(&mut self, stance: Balance, entry: &str) {
        self.balance = Some(stance);
        self.click_window = 0.0;
        self.ready = false;
        trace(format_args!("{} entry {entry}", stance.trick().name()));
    }

    fn enter_balance(&mut self, stance: Balance) {
        self.flip(Some(stance), None, stance.pose(1.0).roll, 0.24, 0.06);
        trace(format_args!("{} entry from primo", stance.trick().name()));
    }

    fn flip(
        &mut self,
        landing: Option<Balance>,
        trick: Option<Trick>,
        roll: f32,
        duration: f32,
        hop: f32,
    ) {
        let Some(from) = self.pose() else { return };
        let to = landing.map_or(
            Pose {
                weight: 1.0,
                ..Pose::default()
            },
            |stance| stance.pose(1.0),
        );
        self.motion = Some(Move {
            from,
            to: Pose { roll, ..to },
            landing,
            trick,
            elapsed: 0.0,
            duration,
            hop,
        });
        self.balance = None;
        self.ready = false;
        if let Some(trick) = trick {
            trace(format_args!("freestyle started {}", trick.name()));
        }
    }

    pub(crate) fn pose(&self) -> Option<Pose> {
        self.motion
            .as_ref()
            .map(Move::pose)
            .or_else(|| {
                self.balance
                    .filter(|_| self.blend > 0.001)
                    .map(|stance| stance.pose(ease(self.blend)))
            })
            .map(|mut pose| {
                pose.manual = if self.held_manual.is_some() {
                    pose.brace
                } else {
                    0.0
                };
                pose
            })
    }

    pub(crate) fn scoring_trick(&self) -> Option<Trick> {
        if !self.grounded {
            return None;
        }
        self.completed.or_else(|| {
            self.balance.filter(|_| self.blend > 0.92).map(|balance| {
                if matches!(balance, Balance::Rail(_)) && self.held_manual.is_some() {
                    Trick::ManualPrimo
                } else {
                    balance.trick()
                }
            })
        })
    }

    pub(crate) fn connects_line(&self) -> bool {
        self.grounded
            && (self.motion.is_some()
                || self.completed.is_some()
                || self.balance.is_some() && self.blend > 0.001)
    }
}

use crate::animation::AnimationMatrix;
use glam::{Mat4, Quat, Vec3};

type Anchor = (usize, Vec3);

/// Maps footwear, anatomy, and actual deck hardware once for the active model.
pub(crate) struct PoseRig {
    legs: [Option<[Anchor; 3]>; 2],
    deck: (usize, Mat4),
    ankles: [Anchor; 2],
    toes: [Anchor; 2],
    wheels: Vec<Anchor>,
    leg_weights: Vec<Option<(usize, f32)>>,
    arms: [Option<[Anchor; 3]>; 2],
    head: Option<Anchor>,
    chest: Option<Anchor>,
    children: Vec<Vec<usize>>,
}

impl PoseRig {
    pub(crate) fn new(
        hierarchy: &skate2_formats::andale::AndaleHierarchy,
        inverse: &[AnimationMatrix],
        deck: usize,
        wheels: impl Iterator<Item = usize>,
    ) -> Option<Self> {
        let find = |name: &str| {
            hierarchy
                .bone_names
                .iter()
                .position(|bone| bone.eq_ignore_ascii_case(name))
        };
        let anchor = |bone| {
            Some((
                bone,
                Vec3::from_array(crate::board_size::bind_origin(inverse.get(bone)?)?),
            ))
        };
        let named = |name: &str| anchor(find(name)?);
        let ankles = [named("LeftFoot")?, named("RightFoot")?];
        let toes = [
            named("LeftToeBase").unwrap_or(ankles[0]),
            named("RightToeBase").unwrap_or(ankles[1]),
        ];
        let shin = [find("LeftLeg"), find("RightLeg")];
        let arms = [
            ["LeftArm", "LeftForeArm", "LeftHand"],
            ["RightArm", "RightForeArm", "RightHand"],
        ]
        .map(|[upper, lower, hand]| Some([named(upper)?, named(lower)?, named(hand)?]));
        let mut children = vec![Vec::new(); hierarchy.bone_names.len()];
        let mut leg_weights = vec![None; hierarchy.bone_names.len()];
        for (index, weight) in leg_weights.iter_mut().enumerate() {
            let mut joint = Some(index);
            for _ in 0..hierarchy.parents.len() {
                let Some(bone) = joint else { break };
                children[bone].push(index);
                if weight.is_none() {
                    *weight = ankles
                        .iter()
                        .position(|v| v.0 == bone)
                        .map(|side| (side, 1.0))
                        .or_else(|| {
                            shin.iter()
                                .position(|&id| id == Some(bone))
                                .map(|side| (side, 0.43))
                        });
                }
                joint = hierarchy
                    .parents
                    .get(bone)
                    .and_then(|&id| usize::try_from(id).ok())
                    .filter(|&id| id < children.len() && id != bone);
            }
        }
        let mut wheels = wheels
            .filter(|&bone| bone != deck)
            .filter_map(anchor)
            .collect::<Vec<_>>();
        wheels.sort_unstable_by_key(|wheel| wheel.0);
        wheels.dedup_by_key(|wheel| wheel.0);
        Some(Self {
            deck: (deck, Mat4::from_cols_array(inverse.get(deck)?).inverse()),
            legs: ["Left", "Right"].map(|side| {
                Some([
                    named(&format!("{side}UpLeg"))?,
                    named(&format!("{side}Leg"))?,
                    named(&format!("{side}Foot"))?,
                ])
            }),
            ankles,
            toes,
            wheels,
            leg_weights,
            arms,
            head: named("Head"),
            chest: named("Spine2"),
            children,
        })
    }

    // Work in world space only for the contact solve. Apply a single
    // rigid delta to the whole board including separate truck/wheel meshes.
    pub(crate) fn apply_plus(
        &self,
        matrices: &[AnimationMatrix],
        body: &[AnimationMatrix],
        world: AnimationMatrix,
        pose: crate::plus::Pose,
    ) -> Option<(Vec<AnimationMatrix>, Vec<AnimationMatrix>)> {
        use crate::plus::Pose as Move;
        if let Move::Freestyle(p) = pose {
            return self.apply(matrices, body, world, p);
        }
        let world = Mat4::from_cols_array(&world);
        let inv = world.inverse();
        let deck = world * Mat4::from_cols_array(matrices.get(self.deck.0)?) * self.deck.1;
        let center = deck.w_axis.truncate();
        let z = deck.z_axis.truncate().try_normalize()?;
        let x = Vec3::Y
            .cross(z)
            .try_normalize()
            .or_else(|| deck.x_axis.truncate().try_normalize())?;
        let up = z.cross(x).try_normalize()?;
        let current_roll = deck
            .x_axis
            .truncate()
            .dot(up)
            .atan2(deck.x_axis.truncate().dot(x));
        let mut body = body
            .iter()
            .map(|m| world * Mat4::from_cols_array(m))
            .collect::<Vec<_>>();
        let soles = [0, 1].map(|i| {
            point(&body, self.ankles[i])
                .zip(point(&body, self.toes[i]))
                .map(|(a, b)| a.lerp(b, 0.66))
                .unwrap_or(center)
        });
        let front = usize::from((soles[1] - soles[0]).dot(z) > 0.);
        let mut shift = [Vec3::ZERO; 2];
        let mut rotate = Quat::IDENTITY;
        let mut offset = Vec3::ZERO;
        match pose {
            Move::Freestyle(_) => unreachable!(),
            Move::Foot(amount) => {
                let i = usize::from(amount > 0.);
                let t = ease(amount.abs());
                shift[i] = (up * 0.225
                    + x * (0.14 * amount.signum())
                    + z * if i == front { 0.11 } else { -0.11 })
                    * t;
                let support = soles[1 - i];
                let torso = (support - center) * 0.36 * t;
                for (j, m) in body.iter_mut().enumerate() {
                    if self.leg_weights[j].is_none() {
                        m.w_axis += torso.extend(0.);
                    }
                }
                self.balance_arms(
                    &mut body,
                    up,
                    z,
                    center,
                    front,
                    Pose {
                        brace: t * 0.75,
                        ..Pose::default()
                    },
                );
            }
            Move::Dark(t) => {
                rotate = Quat::from_axis_angle(z, short_arc(current_roll, PI) * ease(t));
                offset = up * (0.027 * t);
                for (i, sole) in soles.iter().enumerate() {
                    let end = if i == front { 1. } else { -1. };
                    shift[i] = (center + offset + z * end * 0.326 + up * 0.115 - *sole) * ease(t);
                }
            }
            Move::Flip(trick, t, sign) => {
                let f = ease(t);
                let arch = (PI * t).sin();
                let no_roll = Quat::from_axis_angle(z, -current_roll);
                match trick {
                    Trick::Impossible => {
                        let wrap = Quat::from_axis_angle(x, -TAU * f);
                        rotate = wrap * no_roll;
                        let heel = soles[1 - front];
                        let pivot = (heel - center).clamp_length_max(0.225) * arch;
                        offset = pivot - wrap * pivot + up * 0.045 * arch;
                        shift[front] = up * 0.165 * arch;
                        shift[1 - front] = up * 0.06 * arch;
                    }
                    Trick::Dolphin => {
                        rotate = Quat::from_axis_angle(x, TAU * f)
                            * Quat::from_axis_angle(z, sign * TAU * f)
                            * no_roll;
                        shift[1 - front] = up * 0.13 * arch;
                        offset = -up * 0.10 * arch;
                    }
                    Trick::Pressure => {
                        rotate =
                            Quat::from_axis_angle(z, sign * TAU * (ease((t * 1.18).min(1.)) - f));
                        shift[1 - front] = x * 0.075 * arch * sign;
                    }
                    _ => {
                        let heel = matches!(trick, Trick::HeelUnder | Trick::NHeelUnder);
                        let nollie = matches!(trick, Trick::NKickUnder | Trick::NHeelUnder);
                        let side = if heel { -sign } else { sign };
                        // S3 OnBoard t_*_hi_uflip out1 skateboard_root extrema.
                        // Stop the return at wheels-down on the S2 landing track.
                        let (peak, contact) = match trick {
                            Trick::KickUnder => (127_f32, 7. / 20.),
                            Trick::HeelUnder => (88_f32, 6. / 22.),
                            Trick::NKickUnder => (97_f32, 7. / 21.),
                            _ => (126_f32, 7. / 21.),
                        };
                        let phase = if t < contact {
                            t / contact
                        } else {
                            (1. - t) / (1. - contact)
                        };
                        let roll = side * peak.to_radians() * ease(phase);
                        rotate = Quat::from_axis_angle(
                            z,
                            short_arc(current_roll, roll) * ease((t * 6.).min(1.)),
                        );
                        let hook = if nollie { 1 - front } else { front };
                        let toe =
                            center + z * if nollie { -0.21 } else { 0.21 } + x * (side * 0.116)
                                - up * 0.043;
                        shift[hook] =
                            (toe - soles[hook]).clamp_length_max(0.26) * ease(phase).powi(5);
                        shift[1 - hook] = up * 0.08 * arch;
                    }
                }
            }
        }
        for (i, delta) in shift.into_iter().enumerate() {
            if let Some(leg) = self.legs[i] {
                let ankle = point(&body, leg[2])?;
                let bend = point(&body, leg[1])? - (point(&body, leg[0])? + ankle) * 0.5;
                let foot = body[leg[2].0].to_scale_rotation_translation().1;
                self.reach(&mut body, leg, ankle + delta, bend, 1.);
                let changed = body[leg[2].0].to_scale_rotation_translation().1;
                self.turn(&mut body, leg[2], foot * changed.inverse());
            } else {
                for (j, m) in body.iter_mut().enumerate() {
                    if let Some((side, w)) = self.leg_weights[j]
                        && side == i
                    {
                        m.w_axis += (w * delta).extend(0.);
                    }
                }
            }
        }
        let delta = inv
            * Mat4::from_rotation_translation(rotate, center + offset - rotate * center)
            * world;
        Some((
            matrices
                .iter()
                .map(|m| (delta * Mat4::from_cols_array(m)).to_cols_array())
                .collect(),
            body.into_iter()
                .map(|m| (inv * m).to_cols_array())
                .collect(),
        ))
    }

    pub(crate) fn apply(
        &self,
        matrices: &[AnimationMatrix],
        body: &[AnimationMatrix],
        world: AnimationMatrix,
        pose: Pose,
    ) -> Option<(Vec<AnimationMatrix>, Vec<AnimationMatrix>)> {
        let world = Mat4::from_cols_array(&world);
        let to_local = world.inverse();
        let current = world * Mat4::from_cols_array(matrices.get(self.deck.0)?) * self.deck.1;
        let center = current.w_axis.truncate();
        let forward = current.z_axis.truncate().try_normalize()?;
        let across = Vec3::Y.cross(forward).try_normalize()?;
        let up = forward.cross(across);
        let x = current.x_axis.truncate();
        let initial = x.dot(up).atan2(x.dot(across));
        let roll = initial + pose.weight * short_arc(initial, pose.roll);
        let pitch = Quat::from_axis_angle(across, -pose.pitch * pose.weight);
        let tilted = pitch * forward;
        let (sine, cosine) = roll.sin_cos();
        let rim = Mat4::from_cols(
            (pitch * (across * cosine + up * sine)).extend(0.0),
            (pitch * (up * cosine - across * sine)).extend(0.0),
            tilted.extend(0.0),
            (center + (up * pose.lift - across * (0.075 * pose.truck)) * pose.weight).extend(1.0),
        );
        let delta = rim * current.inverse();
        let local_delta = to_local * delta * world;
        let board = matrices
            .iter()
            .map(|m| (local_delta * Mat4::from_cols_array(m)).to_cols_array())
            .collect();
        let mut body: Vec<_> = body
            .iter()
            .map(|m| world * Mat4::from_cols_array(m))
            .collect();
        let ankle = [point(&body, self.ankles[0])?, point(&body, self.ankles[1])?];
        let toes = [point(&body, self.toes[0])?, point(&body, self.toes[1])?];
        // Center the loaded part of each sole over the hardware. Using the ankle
        // alone puts the entire front of the shoe past the top wheel.
        let soles = [ankle[0].lerp(toes[0], 0.66), ankle[1].lerp(toes[1], 0.66)];
        let mut contacts = [
            rim.transform_point3(Vec3::new(0.0, 0.15, -0.24)),
            rim.transform_point3(Vec3::new(0.0, 0.15, 0.24)),
        ];
        let mut best = [f32::NEG_INFINITY; 2];
        for &(bone, bind) in &self.wheels {
            if let Some(m) = matrices.get(bone) {
                let wheel = (delta * world * Mat4::from_cols_array(m)).transform_point3(bind);
                let end = usize::from((wheel - center).dot(tilted) >= 0.0);
                if wheel.y > best[end] {
                    best[end] = wheel.y;
                    let axle = rim.w_axis.truncate()
                        + tilted * (wheel - rim.w_axis.truncate()).dot(tilted);
                    let toward_deck = (axle - wheel) - up * (axle - wheel).dot(up);
                    contacts[end] = wheel + toward_deck * 0.37 + up * 0.067;
                }
            }
        }
        let casper = [
            rim.transform_point3(Vec3::new(0.0, -0.045, -0.31)),
            rim.transform_point3(Vec3::new(0.0, 0.132, 0.25)),
        ];
        let truck = [
            rim.transform_point3(Vec3::new(0.0, -0.035, -0.24)) + up * 0.055,
            center + forward * 0.18 - across * 0.17 + up * 0.24,
        ];
        for i in 0..2 {
            contacts[i] = contacts[i]
                .lerp(casper[i], pose.casper)
                .lerp(truck[i], pose.truck);
        }
        contacts[0] -= (forward * 0.08 + up * 0.023) * pose.tail_press;
        let front_foot = usize::from((soles[1] - soles[0]).dot(forward) >= 0.0);
        if front_foot == 0 {
            contacts.swap(0, 1);
        }
        let airborne_clearance = up * (pose.hop * 0.55);
        let extra = [
            (contacts[0] - soles[0]) * pose.brace + airborne_clearance,
            (contacts[1] - soles[1]) * pose.brace + airborne_clearance,
        ];
        let rear_bias = 0.13 * pose.casper + 0.035 * pose.truck + 0.055 * pose.tail_press;
        let torso = (extra[0] + extra[1]) * 0.25
            - (up * (0.035 + 0.23 * pose.truck + 0.035 * pose.tail_press) + forward * rear_bias)
                * pose.brace;
        for (index, m) in body.iter_mut().enumerate() {
            let shift = match self.leg_weights.get(index).copied().flatten() {
                Some((side, weight)) => torso.lerp(extra[side], weight),
                None => torso,
            };
            m.w_axis += shift.extend(0.0);
        }
        // Casper's front toes point toward the nose and support it from underneath.
        if pose.casper > 0.001 {
            let foot = self.ankles[front_foot];
            let toe = self.toes[front_foot];
            if let Some((a, b)) = point(&body, foot).zip(point(&body, toe))
                && let Some(from) = (b - a).try_normalize()
            {
                let rotation = Quat::IDENTITY.slerp(
                    Quat::from_rotation_arc(
                        from,
                        (tilted - rim.y_axis.truncate() * 0.10).normalize_or_zero(),
                    ),
                    pose.casper * pose.brace,
                );
                self.turn_around(&mut body, foot.0, a.lerp(b, 0.66), rotation);
            }
        }
        if let Some(chest) = self.chest {
            self.look_toward(
                &mut body,
                chest,
                up,
                forward,
                (pose.brace - pose.manual) * 0.16,
            );
        }
        self.balance_arms(
            &mut body,
            up,
            forward,
            rim.transform_point3(Vec3::Z * 0.34),
            front_foot,
            pose,
        );
        if let Some(head) = self.head {
            self.look_toward(&mut body, head, up, forward, pose.brace * 0.85);
        }
        trace(format_args!(
            "primo pose blend={:.2} grip_up={:.3} feet={:?}",
            pose.weight,
            rim.y_axis.y,
            [soles[0] + extra[0], soles[1] + extra[1]]
        ));
        let body = body
            .into_iter()
            .map(|m| (to_local * m).to_cols_array())
            .collect();
        Some((board, body))
    }

    fn balance_arms(
        &self,
        body: &mut [Mat4],
        up: Vec3,
        forward: Vec3,
        grip: Vec3,
        grip_side: usize,
        pose: Pose,
    ) {
        let [Some(left), Some(right)] = self.arms else {
            return;
        };
        let Some((a, b)) = point(body, left[0]).zip(point(body, right[0])) else {
            return;
        };
        let across = (b - a).normalize_or_zero();
        let front = across.cross(up).normalize_or_zero();
        let arm_weight = (pose.brace - pose.manual).max(0.0);
        for (side, [shoulder, elbow, hand]) in [left, right].into_iter().enumerate() {
            let outward = if side == 0 { -across } else { across };
            let leading = outward.dot(forward).max(0.0);
            let arm =
                outward * 0.67 - up * (0.49 + leading * 0.19) + front * (0.14 + leading * 0.18);
            let forearm = outward * 0.45 - up * 0.30 + front * (0.30 + leading * 0.18);
            self.aim(body, shoulder, elbow, arm, arm_weight);
            self.aim(body, elbow, hand, forearm, arm_weight * 0.70);
            if side == grip_side && pose.truck > 0.01 {
                self.reach(
                    body,
                    [shoulder, elbow, hand],
                    grip,
                    outward,
                    pose.truck * pose.brace,
                );
            }
        }
    }

    fn look_toward(&self, body: &mut [Mat4], anchor: Anchor, up: Vec3, left: Vec3, weight: f32) {
        let Some(facing) = body.get(anchor.0).map(|m| m.z_axis.truncate()) else {
            return;
        };
        let horizontal = (facing - up * facing.dot(up)).normalize_or_zero();
        let angle = up.dot(horizontal.cross(left)).atan2(horizontal.dot(left));
        self.turn(
            body,
            anchor,
            Quat::from_axis_angle(up, weight * angle.clamp(-1.4, 1.4)),
        );
    }

    fn reach(
        &self,
        body: &mut [Mat4],
        [shoulder, elbow, hand]: [Anchor; 3],
        grip: Vec3,
        bend: Vec3,
        weight: f32,
    ) {
        let Some(((a, b), c)) = point(body, shoulder)
            .zip(point(body, elbow))
            .zip(point(body, hand))
        else {
            return;
        };
        let pull = c.lerp(grip, weight) - a;
        let Some(axis) = pull.try_normalize() else {
            return;
        };
        let upper = a.distance(b);
        let lower = b.distance(c);
        let reach = (upper + lower - 0.001).max(0.002);
        let distance = pull
            .length()
            .clamp(((upper - lower).abs() + 0.001).min(reach), reach);
        let along = (distance * distance + upper * upper - lower * lower) / (2.0 * distance);
        let perpendicular = (bend - axis * bend.dot(axis)).normalize_or_zero();
        let elbow_offset =
            axis * along + perpendicular * (upper * upper - along * along).max(0.0).sqrt();
        self.aim(body, shoulder, elbow, elbow_offset, 1.0);
        if let Some(joint) = point(body, elbow) {
            self.aim(body, elbow, hand, a + axis * distance - joint, 1.0);
        }
    }

    fn aim(&self, body: &mut [Mat4], start: Anchor, end: Anchor, direction: Vec3, weight: f32) {
        if let Some((a, b)) = point(body, start).zip(point(body, end))
            && let Some(current) = (b - a).try_normalize()
            && let Some(target) = direction.try_normalize()
        {
            self.turn(
                body,
                start,
                Quat::IDENTITY.slerp(Quat::from_rotation_arc(current, target), weight),
            );
        }
    }

    fn turn(&self, body: &mut [Mat4], anchor: Anchor, rotation: Quat) {
        let Some(origin) = point(body, anchor) else {
            return;
        };
        self.turn_around(body, anchor.0, origin, rotation);
    }

    fn turn_around(&self, body: &mut [Mat4], anchor: usize, origin: Vec3, rotation: Quat) {
        let rotation = Mat4::from_quat(rotation);
        let turn = Mat4::from_translation(origin) * rotation * Mat4::from_translation(-origin);
        for &index in &self.children[anchor] {
            if let Some(bone) = body.get_mut(index) {
                *bone = turn * *bone;
            }
        }
    }
}

fn point(body: &[Mat4], (index, bind): Anchor) -> Option<Vec3> {
    Some(body.get(index)?.transform_point3(bind))
}
