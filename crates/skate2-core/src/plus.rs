//! Optional Skate 2 extensions. Input remains per actor. Only confirmed contact
//! is allowed to produce a grind or a manual score.
use crate::{
    actor_graph_construction::{ActorGraphIntentError, ActorGraphIntents},
    controller_input::RawControllerInput as Pad,
    physics_state_ids::*,
    ui::gameplay_modes::{self, PhysicsMode},
};

// Park the experiment without deleting its profile value or changing the
// retail Skate 3 catalog. Keep menu, diagnostics, scoring and input in sync.
pub(crate) const AVAILABLE: bool = false;

pub(crate) fn enabled() -> bool {
    AVAILABLE && gameplay_modes::physics() == PhysicsMode::Skate2Plus
}

pub(crate) fn trace(args: std::fmt::Arguments<'_>) {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ENABLED.get_or_init(|| std::env::var_os("SKATE2_TRACE_PLUS").is_some()) {
        eprintln!("Plus {args}");
    }
}

// Reserve the entire combined retail ID range even in builds without TU3.
pub(crate) const FIRST: usize = 601;
macro_rules! moves {
    ($($key:ident, $name:literal, $label:literal, $base:literal, $points:literal, $kind:literal, $help:literal;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(crate) enum Trick { $($key,)* }
        impl Trick {
            pub(crate) const REGISTERED: &'static [Self] = if AVAILABLE { &[$(Self::$key,)*] } else { &[] };
            pub(crate) const fn id(self) -> i32 { (FIRST + self as usize) as i32 }
            pub(crate) const fn name(self) -> &'static str { match self { $(Self::$key => $name,)* } }
            pub(crate) const fn label(self) -> &'static str { match self { $(Self::$key => concat!("#", $label),)* } }
            pub(crate) const fn template(self) -> &'static str { match self { $(Self::$key => $base,)* } }
            pub(crate) const fn points(self) -> i32 { match self { $(Self::$key => $points,)* } }
            pub(crate) const fn kind(self) -> i32 { match self { $(Self::$key => $kind,)* } }
            pub(crate) const fn help(self) -> &'static str { match self { $(Self::$key => concat!("#", $help),)* } }
        }
    }
}
moves! {
    KickUnder,"plus_kickflip_underflip","Kickflip Underflip","kickflip",200,2,"Flick a kickflip, then snap the right stick back across while the board flips.";
    HeelUnder,"plus_heelflip_underflip","Heelflip Underflip","heelflip",200,2,"Start a heelflip, then quickly flick back across the board.";
    NKickUnder,"plus_n_kickflip_underflip","Nollie Kickflip Underflip","n_kickflip",225,2,"Start a nollie kickflip and reverse the right stick sideways.";
    NHeelUnder,"plus_n_heelflip_underflip","Nollie Heelflip Underflip","n_heelflip",225,2,"Start a nollie heelflip and reverse the right stick sideways.";
    DarkBS,"plus_bs_darkslide","BS Darkslide","bs_board",200,5,"Hold RB through a kickflip or heelflip into a backside boardslide. Pop off to flip out.";
    DarkFS,"plus_fs_darkslide","FS Darkslide","fs_board",200,5,"Hold RB through a kickflip or heelflip into a frontside boardslide. Pop off to flip out.";
    OneManual,"plus_manual","One Foot Manual","tailmanual",85,8,"Balance a manual and hold A or X to lift that foot. Release to set it down.";
    OneNose,"plus_nosemanual","One Foot Nose Manual","nosemanual",95,8,"Balance a nose manual and hold A or X to lift that foot.";
    OneGrind,"plus_grind","One Foot Grind","fs_50_50",120,5,"Once locked onto a rail, hold A or X to lift one foot. B still exits.";
    Impossible,"plus_impossible","Impossible","popshuvit",200,2,"Hold R3 through a pop shuvit to wrap the board around the back foot.";
    Dolphin,"plus_dolphin","Dolphin Flip","kickflip",200,2,"Hold R3 through a kickflip to pitch the nose forward and roll the board.";
    Pressure,"plus_pressure","Pressure Flip","inwardheelflip",150,2,"Hold L3 and scoop an inward heelflip.";
    Primo,"plus_primo","Primo","tailmanual",65,8,"Click L3 and lean the right stick sideways. Click again to leave.";
    ManualPrimo,"plus_manual_primo","Manual Primo","tailmanual",85,8,"From a manual, click L3 and lean the right stick sideways.";
    Casper,"plus_casper","Casper","tailmanual",95,8,"In Primo, center the right stick and pull down. Flick up to exit.";
    Truckstand,"plus_truckstand","Truckstand","tailmanual",110,8,"Hold RT and click L3 while pulling the right stick down.";
    Railflip,"plus_railflip","Railflip","kickflip",140,2,"In Primo, center the right stick and flick toward the entry edge.";
    Rollo,"plus_rollo","Rollo","kickflip",155,2,"From Primo, center the stick and flick toward the opposite edge.";
    TruckstandFingerflip,"plus_fingerflip","Truckstand Fingerflip","kickflip",180,2,"In a truckstand, hold RT and flick up.";
    Pogo,"plus_pogo","Pogo","ollie",85,2,"In a truckstand, tap A with the stick centered to hop. Tap again after touching down.";
}

impl Trick {
    pub(crate) fn from_id(id: i32) -> Option<Self> {
        Self::REGISTERED.get((id as usize).checked_sub(FIRST)?).copied()
    }
    pub(crate) fn is_freestyle_flip(self) -> bool {
        matches!(
            self,
            Self::Railflip | Self::Rollo | Self::TruckstandFingerflip | Self::Pogo
        )
    }
    pub(crate) fn retail(self) -> &'static str {
        self.name().strip_prefix("plus_").unwrap_or(self.name())
    }
    pub(crate) fn imported(self) -> bool {
        matches!(
            self,
            Self::KickUnder
                | Self::HeelUnder
                | Self::NKickUnder
                | Self::NHeelUnder
                | Self::DarkBS
                | Self::DarkFS
        )
    }
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Contact {
    pub manual: bool,
    pub grind: Option<i32>,
    pub targeting: bool,
    pub mirror: bool,
    pub landing: Option<f32>,
}

#[derive(Default)]
pub(crate) struct State {
    freestyle: crate::primo::State,
    launch: Option<Trick>,
    flick: f32,
    age: f32,
    air: f32,
    active: Option<Trick>,
    turn: f32,
    progress: f32,
    dark: bool,
    dark_blend: f32,
    catch_time: f32,
    free_foot: f32,
    in_grind: bool,
    revert: RevertInput,
    pub(crate) plant: bool,
    pub(crate) plant_grab: Option<PlantGrab>,
}
// SlideFs180 and SlideBs180 are one-shot left-stick pattern events from
// skaterls.pat. Carry the first direction across the motion wind-up. A
// held stick never generates another request. Cancel on unrelated states.
#[derive(Default)]
struct RevertInput {
    direction: i8,
    age: f32,
    pending: bool,
    consumed: bool,
}

impl RevertInput {
    fn step(&mut self, state: i32, dt: f32, event: i8) -> bool {
        let turning = state == PHYSICS_STATE_REVERT_GROUND;
        self.age += dt;
        if !turning && (self.consumed || self.age > 0.35) {
            *self = Self::default();
        }
        if event != 0 {
            if event == self.direction && self.age >= 0.05 {
                self.pending = true;
            } else if !turning && self.direction != event {
                self.direction = event;
                self.age = 0.;
                self.pending = false;
            }
            trace(format_args!("revert gesture {event} state {state}"));
        }
        if turning && self.pending && !self.consumed {
            self.consumed = true;
            return true;
        }
        false
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum PlantGrab {
    Nose,
    Tail,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum Pose {
    Freestyle(crate::primo::Pose),
    Foot(f32),
    Dark(f32),
    Flip(Trick, f32, f32),
}

impl Pose {
    pub(crate) fn between(a: Option<Self>, b: Option<Self>, t: f32) -> Option<Self> {
        match (a, b) {
            (Some(Self::Freestyle(x)), Some(Self::Freestyle(y))) => {
                crate::primo::Pose::between(Some(x), Some(y), t).map(Self::Freestyle)
            }
            (Some(Self::Foot(x)), Some(Self::Foot(y))) => Some(Self::Foot(x + (y - x) * t)),
            (Some(Self::Dark(x)), Some(Self::Dark(y))) => Some(Self::Dark(x + (y - x) * t)),
            (Some(Self::Flip(k, x, s)), Some(Self::Flip(l, y, _))) if k == l => {
                Some(Self::Flip(k, x + (y - x) * t, s))
            }
            _ => b,
        }
    }
}
impl State {
    pub(crate) fn pose(&self) -> Option<Pose> {
        if let Some(pose) = self.freestyle.pose() {
            return Some(Pose::Freestyle(pose));
        }
        if self.dark_blend > 0.0 {
            return Some(Pose::Dark(self.dark_blend));
        }
        if self.free_foot.abs() > 0.001 {
            return Some(Pose::Foot(self.free_foot));
        }
        self.active
            .filter(|_| self.air > 0. && self.progress < 1.)
            .map(|t| Pose::Flip(t, self.progress, self.turn))
    }
    pub(crate) fn chain_revert(
        &mut self,
        state: i32,
        dt: f32,
        intents: &ActorGraphIntents,
    ) -> bool {
        let has = |name: &[u8]| intents.get(&ActorGraphIntents::native_name(name)).is_some();
        let event = i8::from(has(b"SlideFs180")) - i8::from(has(b"SlideBs180"));
        self.revert.step(state, dt, event)
    }

    pub(crate) fn update(
        &mut self,
        dt: f32,
        state: i32,
        pads: [Pad; 2],
        contact: Contact,
        intents: &mut ActorGraphIntents,
    ) -> Result<(), ActorGraphIntentError> {
        let [prev, pad] = pads;
        let ground = state == PHYSICS_STATE_PHYSICS_GROUND;
        let air = matches!(state, PHYSICS_STATE_PHYSICS_AIR | PHYSICS_STATE_KNOWN_AIR);
        let grind = matches!(
            state,
            PHYSICS_STATE_GRIND_BOARDSLIDE..=PHYSICS_STATE_GRIND_BACKSLASH
        );
        let grind = grind || (state == PHYSICS_STATE_NONSPECIFIC && contact.grind.is_some());
        if state == PHYSICS_STATE_REVERT_GROUND || state == PHYSICS_STATE_SLIDE_GROUND {
            let revert = std::mem::take(&mut self.revert);
            *self = Self {
                revert,
                ..Self::default()
            };
            return Ok(());
        }
        if state == PHYSICS_STATE_FOOTPLANT {
            let grab = self.plant_grab;
            *self = Self {
                plant_grab: grab,
                ..Self::default()
            };
            return Ok(());
        }
        if !(ground || air || grind || state == PHYSICS_STATE_GROUND_ANIMATION) || pad.face_y {
            *self = Self::default();
            return Ok(());
        }
        let key = ActorGraphIntents::native_name;
        let has = |name: &[u8]| intents.get(&key(name)).is_some();
        let push = pad.face_x ^ pad.face_a;
        self.plant = air && push && (pad.left_trigger > 0. || pad.right_trigger > 0.);
        if !air {
            self.plant_grab = None;
        }
        let was_air = self.air > 0.;
        self.age += dt;
        if ground && (was_air || self.in_grind || self.age > 0.65) {
            self.launch = None;
            self.active = None;
            self.dark = false;
        }
        if ground && has(b"Trick") {
            self.age = 0.;
            self.active = None;
            self.dark = false;
            self.flick = if pad.right_stick_x.abs() < 0.25 {
                prev.right_stick_x
            } else {
                pad.right_stick_x
            };
            self.turn = if contact.mirror { -1. } else { 1. };
            self.launch = if has(b"Kickflip") {
                Some(Trick::KickUnder)
            } else if has(b"Heelflip") {
                Some(Trick::HeelUnder)
            } else if has(b"NollieKickflip") || has(b"N_Kickflip") {
                Some(Trick::NKickUnder)
            } else if has(b"NollieHeelflip") || has(b"N_Heelflip") {
                Some(Trick::NHeelUnder)
            } else {
                None
            };
            if pad.right_stick_in && has(b"PopShuvit") {
                self.active = Some(Trick::Impossible);
            }
            if pad.right_stick_in && has(b"Kickflip") {
                self.active = Some(Trick::Dolphin);
            }
            if pad.left_stick_in && has(b"InwardHeelflip") {
                self.active = Some(Trick::Pressure);
            }
            if self.active.is_some() {
                self.launch = None;
            }
            trace(format_args!(
                "start {:?} {:?} x={}",
                self.launch, self.active, self.flick
            ));
        }
        let reverse = pad.right_stick_x.abs() > 0.55 && pad.right_stick_x * self.flick < 0.;
        if self.launch.is_some() && self.active.is_none() && self.age < 0.55 && !grind {
            if reverse && self.age > 0.025 && !pad.right_bumper && (!air || self.progress < 0.75) {
                self.active = self.launch;
                self.progress = self.progress.min(0.18);
                self.dark = false;
                trace(format_args!("reversal {:?} at {}", self.active, self.age));
            } else if pad.right_bumper {
                // OnBoard hi dcatch out1 durations at 60 Hz (intervals, not samples).
                self.catch_time = match self.launch {
                    Some(Trick::HeelUnder) => 8. / 60.,
                    Some(Trick::NHeelUnder) => 10. / 60.,
                    _ => 15. / 60.,
                };
                self.dark = true;
            }
        }
        if air {
            self.air += dt;
            if !was_air {
                self.progress = 0.;
            }
            let length = match self.active {
                Some(Trick::Impossible | Trick::Dolphin) => 0.52,
                Some(Trick::KickUnder) => 20. / 60.,
                Some(Trick::HeelUnder) => 22. / 60.,
                Some(Trick::NKickUnder | Trick::NHeelUnder) => 21. / 60.,
                _ => 0.43,
            };
            let rate = contact
                .landing
                .filter(|t| *t > 0.)
                .map_or(0., |t| (1. - self.progress) / t);
            self.progress = (self.progress + dt * rate.max(1. / length)).min(1.);
        } else {
            self.air = 0.;
        }
        if grind {
            self.launch = None;
            self.active = None;
            self.dark &= match contact.grind {
                Some(9 | 25 | 257..=262) => true,
                Some(id) if id >= 0 => false,
                _ => state == PHYSICS_STATE_GRIND_BOARDSLIDE,
            };
        } else if self.in_grind {
            self.dark = false;
        }
        self.in_grind = grind;
        let invert = self.dark && (grind || air && contact.targeting);
        // Keep the slide inverted until a real exit. Allow a faster
        // recovery when a pop has less airtime than the 23-sample straight out.
        let out_time = if air {
            contact
                .landing
                .unwrap_or(22. / 60.)
                .clamp(dt.clamp(0.001, 0.36), 22. / 60.)
        } else {
            0.12
        };
        if invert {
            let entry = self.catch_time.max(0.001);
            let speed = if grind { 10. } else { 1. / entry };
            self.dark_blend = (self.dark_blend + dt * speed).min(1.);
        } else {
            self.dark_blend = (self.dark_blend - dt / out_time).max(0.);
        }
        let one = push
            && (grind || ground && contact.manual)
            && !pad.face_b
            && !invert
            && pad.left_trigger == 0.
            && pad.right_trigger == 0.;
        let target = if one {
            if pad.face_a { 1. } else { -1. }
        } else {
            0.
        };
        self.free_foot += (target - self.free_foot).clamp(-dt * 8., dt * 8.);
        if one {
            for name in [
                b"ExitGrind".as_slice(),
                b"NewPush",
                b"Pushing",
                b"RightPush",
                b"LeftPush",
            ] {
                intents.erase(&key(name));
            }
        }
        self.freestyle
            .update(dt, state, pads, contact.manual, intents)?;
        if self.freestyle.connects_line() {
            intents.erase(&key(b"PCPlayIdle"));
        }
        Ok(())
    }

    pub(crate) fn publish(
        &self,
        data: &mut crate::physical_player_phys_out::trick::AnimOutTrickData,
    ) {
        if let Some(grab) = self.plant_grab {
            // Use the original S2 nose/tail scoring records on the shared plant branch.
            let key = ActorGraphIntents::native_name;
            let fs = data.name == key(b"bsgrab_fs_footplant")
                || data.name == key(b"fsgrab_fs_footplant");
            let bs = data.name == key(b"bsgrab_bs_footplant")
                || data.name == key(b"fsgrab_bs_footplant");
            if fs || bs {
                data.name = match (grab, fs) {
                    (PlantGrab::Nose, true) => key(b"nosegrab_fs_footplant"),
                    (PlantGrab::Nose, false) => key(b"nosegrab_bs_footplant"),
                    (PlantGrab::Tail, true) => key(b"tailgrab_fs_footplant"),
                    (PlantGrab::Tail, false) => key(b"tailgrab_bs_footplant"),
                };
            }
        }
        if self.freestyle.connects_line() {
            data.bits |= 0x0400_0000;
        }
        let score = if let Some(t) = self.freestyle.scoring_trick() {
            Some(t)
        } else if self.in_grind && self.dark {
            Some(Trick::DarkBS)
        } else if self.free_foot.abs() > 0.6 && self.in_grind {
            Some(Trick::OneGrind)
        } else if self.free_foot.abs() > 0.6 && data.bits & 0x0c00_0000 != 0 {
            Some(if data.bits & 0x0800_0000 != 0 {
                Trick::OneNose
            } else {
                Trick::OneManual
            })
        } else if self.air > 0. && data.bits & 0x0300_0000 != 0 {
            self.active
        } else {
            None
        };
        data.plus = score;
        if let Some(t) = score {
            trace(format_args!(
                "publish {:?} at {:.3} air {:.3} bits {:08x}",
                t, self.progress, self.air, data.bits
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical_player_phys_out::trick::AnimOutTrickData;

    fn tick(
        s: &mut State,
        state: i32,
        pad: Pad,
        contact: Contact,
        names: &[&[u8]],
        bits: u32,
    ) -> Option<Trick> {
        let mut intents = ActorGraphIntents::try_new::<()>().unwrap();
        for name in names {
            intents
                .insert_unique(ActorGraphIntents::native_name(name), 1.)
                .unwrap();
        }
        s.update(
            1. / 60.,
            state,
            [Pad::default(), pad],
            contact,
            &mut intents,
        )
        .unwrap();
        let mut data = AnimOutTrickData::reset_values();
        data.bits = bits;
        s.publish(&mut data);
        data.plus
    }
    #[test]
    fn chain_needs_two_matching_gestures_and_only_fires_once() {
        let mut input = RevertInput::default();
        let dt = 1. / 60.;
        assert!(!input.step(100, dt, 1));
        for _ in 0..7 {
            assert!(!input.step(102, dt, 0));
        }
        assert!(!input.step(102, dt, -1));
        assert!(input.step(102, dt, 1));
        assert!(!input.step(102, dt, 1));
        assert!(!input.step(100, dt, 0));
        assert!(!input.step(102, dt, 1));
        let mut early = RevertInput::default();
        assert!(!early.step(100, dt, -1));
        assert!(!early.step(100, 0.1, -1));
        assert!(early.step(102, dt, 0));
    }

    #[test]
    fn reversal_requires_a_fresh_flip_and_air() {
        for (name, expected) in [
            (b"Kickflip".as_slice(), Trick::KickUnder),
            (b"Heelflip", Trick::HeelUnder),
            (b"N_Kickflip", Trick::NKickUnder),
            (b"N_Heelflip", Trick::NHeelUnder),
        ] {
            let mut s = State::default();
            let c = Contact::default();
            let mut pad = Pad {
                right_stick_x: 1.,
                ..Pad::default()
            };
            assert_eq!(tick(&mut s, 100, pad, c, &[b"Trick", name], 0), None);
            for _ in 0..4 {
                assert_eq!(tick(&mut s, 200, pad, c, &[], 0x0200_0000), None);
            }
            pad.right_stick_x = -1.;
            assert_eq!(tick(&mut s, 200, pad, c, &[], 0x0200_0000), Some(expected));
            assert_eq!(tick(&mut s, 100, pad, c, &[], 0x0200_0000), None);
            assert_eq!(tick(&mut s, 200, pad, c, &[], 0x0200_0000), None);
        }
    }
    #[test]
    fn dark_catch_needs_boardslide_contact() {
        for (state, expected) in [
            (400, Some(Trick::DarkBS)),
            (100, None),
            (401, None),
            (300, None),
        ] {
            let mut s = State::default();
            let pad = Pad {
                right_bumper: true,
                right_stick_x: 1.,
                ..Pad::default()
            };
            let c = Contact {
                targeting: true,
                ..Contact::default()
            };
            tick(&mut s, 100, pad, c, &[b"Trick", b"Kickflip"], 0);
            for _ in 0..8 {
                assert_eq!(tick(&mut s, 200, pad, c, &[], 0), None);
            }
            assert!(matches!(s.pose(), Some(Pose::Dark(_))));
            assert_eq!(tick(&mut s, state, pad, c, &[], 0), expected);
            assert_eq!(tick(&mut s, 300, pad, c, &[], 0), None);
            assert!(s.pose().is_none());
        }
    }
    #[test]
    fn foot_lift_requires_balance_and_releases() {
        for (state, manual, bits, expected) in [
            (100, true, 0x0800_0000, Some(Trick::OneNose)),
            (100, true, 0x0400_0000, Some(Trick::OneManual)),
            (401, false, 0, Some(Trick::OneGrind)),
            (100, false, 0, None),
        ] {
            for face_a in [true, false] {
                let mut s = State::default();
                let pad = Pad {
                    face_a,
                    face_x: !face_a,
                    ..Pad::default()
                };
                let c = Contact {
                    manual,
                    ..Contact::default()
                };
                for _ in 0..9 {
                    tick(&mut s, state, pad, c, &[], bits);
                }
                assert_eq!(tick(&mut s, state, pad, c, &[], bits), expected);
                for _ in 0..9 {
                    tick(&mut s, state, Pad::default(), c, &[], bits);
                }
                assert!(s.pose().is_none());
            }
        }
    }
    #[test]
    fn plant_keeps_original_grab_during_absorption() {
        let mut s = State {
            plant_grab: Some(PlantGrab::Nose),
            ..State::default()
        };
        tick(&mut s, 601, Pad::default(), Contact::default(), &[], 0);
        let mut output = AnimOutTrickData::reset_values();
        let key = ActorGraphIntents::native_name;
        output.name = key(b"bsgrab_fs_footplant");
        s.publish(&mut output);
        assert_eq!(output.name, key(b"nosegrab_fs_footplant"));
        tick(&mut s, 100, Pad::default(), Contact::default(), &[], 0);
        assert!(s.plant_grab.is_none());
    }

    #[test]
    fn plant_needs_one_free_foot_and_grab() {
        let mut s = State::default();
        for (a, x, trigger, expect) in [
            (true, false, 1., true),
            (false, true, 1., true),
            (false, false, 1., false),
            (true, true, 1., false),
            (true, false, 0., false),
        ] {
            let pad = Pad {
                face_a: a,
                face_x: x,
                left_trigger: trigger,
                ..Pad::default()
            };
            tick(&mut s, 200, pad, Contact::default(), &[], 0);
            assert_eq!(s.plant, expect);
        }
    }
}
