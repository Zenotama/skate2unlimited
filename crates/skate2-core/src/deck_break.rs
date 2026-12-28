//! Local deck impacts. Shards have independent axle-centred transforms and
//! integrate on the fixed simulation tick, never on presentation frames.
use crate::SkaterAudioPhysOut;

type V = [f32; 3];
type Sweep = Result<Option<(V, f32)>, ()>;
fn xyz([x, y, z, _]: [f32; 4]) -> V {
    [x, y, z]
}
fn delta(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn mag(a: V) -> f32 {
    dot(a, a).sqrt()
}

pub(crate) struct Contact {
    pub p: SkaterAudioPhysOut,
    pub force: f32,
    pub wheels: [Option<V>; 4],
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Pose {
    pub pieces: [[f32; 4]; 2], // axle xyz and heading
    pub angles: [f32; 4],      // pitch, roll
    pub split: f32,
    pub broken: bool,
    pub wear: f32,
}
impl Pose {
    pub(crate) fn interpolate(self, next: Self, t: f32) -> Self {
        // Never interpolate a shard from or to a nonexistent axle.
        if !self.broken || !next.broken || self.split != next.split {
            return if t < 1. { self } else { next };
        }
        let lerp = |a: f32, b: f32| (b - a).mul_add(t, a);
        Self {
            pieces: std::array::from_fn(|i| std::array::from_fn(|j| lerp(self.pieces[i][j], next.pieces[i][j]))),
            angles: std::array::from_fn(|i| lerp(self.angles[i], next.angles[i])),
            ..next
        }
    }
}

#[derive(Default)]
pub(crate) struct BreakState {
    visual: Pose,
    wear: f32,
    last: Option<V>,
    pending: Option<(u8, f32, f32, V)>,
    velocities: [V; 2],
    spin: [f32; 2],
    force_ticks: u8,
    forced_held: bool,
}
impl BreakState {
    pub(crate) fn pose(&self) -> Pose {
        self.visual
    }
    pub(crate) fn force_input(&mut self, pressed: bool) {
        if pressed && !self.forced_held && !self.visual.broken {
            self.force_ticks = 20;
        }
        self.forced_held = pressed;
    }
    pub(crate) fn advance_with_world(&mut self, input: Option<Contact>, mut sweep: impl FnMut(V, V, f32) -> Sweep) {
        let breakage = crate::ui::components::Component::DeckBreak.enabled();
        if !breakage {
            self.force_ticks = 0;
            self.pending = None;
            if self.visual.broken {
                self.visual = Pose { wear: self.wear, ..Pose::default() };
                self.last = None;
            }
        }
        let Some(Contact { p, force, wheels }) = input else {
            // A stream or actor reset does not replace the deck.
            self.force_ticks = 0;
            if self.visual.broken { self.fly(&mut sweep); }
            self.last = None;
            self.pending = None;
            return;
        };
        let pos = xyz(p.deck_position);
        let vel = xyz(p.deck_velocity);
        let previous = self.last.replace(vel);
        let nose = xyz(p.deck_nose_dir);
        if self.visual.broken {
            if p.is_wiping_out {
                self.fly(&mut sweep)
            } else {
                *self = Self::default()
            }
            return;
        }
        if self.force_ticks > 0 && p.is_wiping_out {
            self.force_ticks = 0;
            self.snap(pos, nose[0].atan2(nose[2]), 0., 11., previous.unwrap_or(vel));
            self.fly(&mut sweep);
            return;
        }
        self.force_ticks = self.force_ticks.saturating_sub(1);
        let Some(old) = previous else { return };
        let shock = mag(delta(old, vel));
        let contact = p.is_deck_in_contact
            || p.is_front_truck_in_contact
            || p.is_back_truck_in_contact
            || wheels.iter().any(Option::is_some);
        {
            let slide = if p.is_grinding { 1.0 } else if p.is_deck_in_contact { 0.6 } else { 0.0 };
            let scraped = slide * mag(vel).min(25.) / (60. * 620.);
            let impact = if contact && (p.wheel_landed.contains(&true) || p.is_deck_in_contact) {
                (shock - 2.5).clamp(0., 12.) * 0.0015
            } else { 0. };
            self.wear = (self.wear + scraped + impact).min(1.);
            self.visual.wear = self.wear;
        }
        if !breakage { return; }
        // A velocity change is only an impact when the board touched the world.
        // Retain a landing for four ticks while the wipeout state catches up.
        if contact && mag(old) > 5.5 && shock > 4.2 && shock + force * 2.4 > 6.7 - 1.2 * self.visual.wear {
            let hit = wheels.into_iter().flatten().min_by(|a, b| {
                let score = |q: V| q[1] - dot(delta(q, pos), old) * 0.018;
                score(*a).total_cmp(&score(*b))
            });
            let at = if p.is_front_truck_in_contact != p.is_back_truck_in_contact {
                if p.is_front_truck_in_contact {
                    0.18
                } else {
                    -0.18
                }
            } else if let Some(q) = hit {
                dot(delta(q, pos), nose) * 0.68
            } else {
                -nose[1] * 0.22 + dot(old, nose) * 0.014
            };
            self.pending = Some((5, at.clamp(-0.187, 0.187), shock, old));
        }
        if let Some((age, at, shock, incoming)) = self.pending.take() {
            if p.is_wiping_out && contact {
                self.snap(pos, nose[0].atan2(nose[2]), at, shock, incoming);
                self.fly(&mut sweep);
            } else if age > 1 {
                self.pending = Some((age - 1, at, shock, incoming))
            }
        }
    }
    fn snap(&mut self, pos: V, yaw: f32, at: f32, shock: f32, velocity: V) {
        let (s, c) = yaw.sin_cos();
        self.visual = Pose {
            broken: true,
            wear: self.visual.wear,
            split: at,
            ..Default::default()
        };
        let energy = (shock * 0.16).clamp(0.95, 2.8);
        for i in 0..2 {
            let sign = 2. * i as f32 - 1.;
            let boost = energy * (1. + sign * at * 1.8);
            self.visual.pieces[i] = [
                pos[0] + s * sign * 0.24,
                pos[1] - 0.05,
                pos[2] + c * sign * 0.24,
                yaw,
            ];
            self.velocities[i] = [
                velocity[0].clamp(-13., 13.) * 0.37 + sign * s * boost,
                boost,
                velocity[2].clamp(-13., 13.) * 0.37 + sign * c * boost,
            ];
            self.spin[i] = sign * boost * 1.9;
        }
    }
    fn fly(&mut self, sweep: &mut impl FnMut(V, V, f32) -> Sweep) {
        for i in 0..2 {
            let v = &mut self.velocities[i];
            let p = &mut self.visual.pieces[i];
            let previous = p[1];
            v[1] -= 9.81 / 60.;
            for j in 0..3 {
                p[j] += v[j] / 60.
            }
            p[3] += self.spin[i] / 60.;
            // Probe at the new axle position. Cover the full fall this tick
            // plus a small step up, so a ledge cannot become an infinite plane.
            let top = previous.max(p[1]) + 0.12;
            let bottom = p[1] - 0.15;
            let hit = sweep([p[0], top, p[2]], [p[0], bottom, p[2]], 0.);
            let mut height = f32::INFINITY;
            let mut slope = 0.;
            if let Ok(Some((n, t))) = hit
                && (0.0..=1.0).contains(&t) && n[1] > 0.35 && n.iter().all(|v| v.is_finite())
            {
                let surface = top + (bottom - top) * t + 0.032;
                height = p[1] - surface;
                let (s, c) = p[3].sin_cos();
                slope = ((n[0]*s + n[2]*c) / n[1]).atan();
                if height < 0. {
                    p[1] = surface;
                    let closing = dot(*v, n).min(0.);
                    let impulse = -closing * if closing < -0.7 { 1.31 } else { 1. };
                    for j in 0..3 { v[j] += impulse * n[j]; }
                }
            }
            if height < 0. {
                // Let the trucks coast along their wheels while a sideways skid loses speed.
                let (s,c) = p[3].sin_cos();
                let slow = |speed: f32, drag: f32| speed.signum() * (speed.abs()-drag/60.).max(0.);
                let along = slow(v[0]*s + v[2]*c, 1.25);
                let across = slow(v[0]*c - v[2]*s, 3.8);
                v[0] = s*along + c*across;
                v[2] = c*along - s*across;
                self.spin[i] = slow(self.spin[i], 2.4);
            }
            if std::env::var_os("SKATE2_TRACE_DECK_GROUND").is_some() {
                eprintln!("Deck axle {i}: {p:?} clearance={height:.4} velocity={v:?} hit={hit:?}");
            }
            // Pivot on the remaining axle toward the longer overhang.
            let side = 2. * i as f32 - 1.;
            let inside = 0.24 - side * self.visual.split;
            let resting = if inside >= 0.18 {
                -side * (0.075 / inside).atan()
            } else {
                side * (0.11_f32 / 0.18).atan()
            };
            let free = (self.visual.angles[i] + self.spin[i] * 0.02).clamp(-0.78, 0.78);
            let contact = (1. - height * 9.).clamp(0., 1.);
            self.visual.angles[i] = free + ((resting + slope).clamp(-1.25, 1.25) - free) * contact * 0.34;
            self.visual.angles[i + 2] = free * 0.6 * (1. - contact);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ground(a: V, b: V, h: f32) -> Sweep {
        Ok((a[1] >= h && b[1] <= h).then(|| ([0.,1.,0.], (a[1]-h)/(a[1]-b[1]))))
    }
    impl BreakState {
        fn advance(&mut self, input: Option<Contact>) {
            self.advance_with_world(input, |a,b,_| ground(a,b,0.));
        }
    }
    #[test]
    fn pieces_can_leave_a_ledge_and_land_at_different_heights() {
        let mut deck = BreakState::default();
        deck.snap([0., 3., 0.], 0., 0., 11., [0.;3]);
        let mut terrain = |a:V,b:V,_| ground(a,b, if a[2] > 1.45 {-2.} else {0.});
        for _ in 0..360 { deck.fly(&mut terrain); }
        let [left, right] = deck.pose().pieces;
        assert!((left[1]-0.032).abs() < 0.001);
        assert!((right[1]+1.968).abs() < 0.001);
        for _ in 0..30 { deck.advance_with_world(None, |_,_,_| Ok(None)); }
        assert!(deck.pose().pieces[0][1] < -1.);
    }
    fn input(v: V, bail: bool, wheel: Option<f32>) -> Contact {
        let mut p = SkaterAudioPhysOut::default();
        p.is_wiping_out = bail;
        p.deck_velocity = [v[0], v[1], v[2], 0.];
        p.deck_nose_dir = [0., 0., 1., 0.];
        p.deck_position = [0., 0.09, 0., 0.];
        Contact {
            p,
            wheels: [wheel.map(|z| [0., 0., z]), None, None, None],
            force: 0.,
        }
    }
    #[test]
    fn forced_bail_splits_then_coasts_after_touchdown() {
        let mut deck = BreakState::default();
        deck.force_input(true);
        deck.advance(Some(input([0.,0.,5.], false, None)));
        assert!(!deck.pose().broken);
        for _ in 0..70 {
            deck.advance(Some(input([0.,0.,5.], true, None)));
        }
        let before = deck.pose();
        assert!(before.broken);
        for _ in 0..10 { deck.advance(Some(input([0.;3], true, None))); }
        assert_ne!(before.pieces, deck.pose().pieces);
        deck.advance(Some(input([0.;3], false, None)));
        assert!(!deck.pose().broken);
    }
    #[test]
    fn rests_towards_the_longer_overhang() {
        for split in [-0.18,0.,0.18] {
            let mut deck=BreakState::default();
            deck.snap([0.,1.,0.],0.,split,11.,[0.;3]);
            for _ in 0..360 {deck.fly(&mut |a,b,_|ground(a,b,0.));}
            for i in 0..2 {
                let side=2.*i as f32-1.;
                let angle=deck.pose().angles[i];
                let arm=0.24-side*split;
                let (z,h)=if arm>=0.18 {(-side*arm,0.075)} else {(side*0.18,0.11)};
                assert!((h-z*angle.tan()).abs()<0.001);
                assert_eq!(deck.pose().angles[i+2],0.);
            }
        }
    }
    #[test]
    fn no_break_without_contact_or_shock() {
        for (v, hit) in [([0., 0., 0.], None), ([0., -9., 0.], Some(0.24))] {
            let mut state = BreakState::default();
            state.advance(Some(input([0., -10., 0.], false, None)));
            state.advance(Some(input(v, true, hit)));
            assert!(!state.pose().broken);
        }
    }
    #[test]
    fn separates_at_hit_end_then_resets() {
        for z in [-0.24, 0.24] {
            let mut state = BreakState::default();
            state.advance(Some(input([0., -10., 0.], false, None)));
            state.advance(Some(input([0.; 3], true, Some(z))));
            let pose = state.pose();
            assert!(pose.broken);
            assert!(pose.split * z > 0.);
            assert!(pose.pieces[1][2] - pose.pieces[0][2] > 0.48);
            state.advance(Some(input([0.; 3], false, None)));
            assert!(!state.pose().broken);
        }
    }
    #[test]
    fn supported_landing_without_a_bail_stays_intact() {
        let mut state = BreakState::default();
        state.advance(Some(input([0., -10., 0.], false, None)));
        for _ in 0..6 {
            state.advance(Some(input([0.; 3], false, Some(0.24))));
            assert!(!state.pose().broken);
        }
        state.advance(Some(input([0.; 3], true, Some(0.24))));
        assert!(!state.pose().broken);
    }
}
