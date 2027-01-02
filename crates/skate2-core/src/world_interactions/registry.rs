//! Unlimited world actions. The session owns time, input edges and delivery.
//! Renderers and network peers consume snapshots and never execute purchases.
use crate::hud_theme::{self, Setting};
use glam::Vec3;

#[path = "animation.rs"]
pub(crate) mod animation;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Vending,
}

impl Kind {
    pub(crate) fn from_entity(key: u64) -> Option<Self> {
        (key == skate2_formats::attrib::string_hash64("waypoint_vendingmachine"))
            .then_some(Self::Vending)
    }
    fn price(self, career: bool) -> i32 {
        match self {
            Self::Vending if career => 2,
            Self::Vending => 0,
        }
    }
}

// Keep the player experiment dormant independently of old preference files.
// Pedestrian plugins and their native reservations do not consult this gate.
pub const AVAILABLE: bool = false;

pub fn enabled() -> bool {
    if !AVAILABLE {
        return false;
    }
    let p = hud_theme::current();
    p.index(Setting::Interactions) == 0 && p.index(Setting::Vending) == 0
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Target {
    pub kind: Kind,
    pub id: u64,
    pub point: Vec3,
    pub forward: Vec3,
}
impl Target {
    // The waypoint faces the cabinet. Leave room for the skater's head and hat.
    pub(crate) fn stance(self) -> Vec3 {
        self.point - self.forward * 0.18
    }

    pub(crate) fn accessible(self, feet: Vec3, heading: Vec3) -> bool {
        let d = feet - self.point;
        let depth = d.dot(self.forward);
        d.y.abs() < 0.55
            && (-1.18..=0.19).contains(&depth)
            && d.dot(self.forward.cross(Vec3::Y)).abs() < 0.64
            && heading.dot(self.forward) > 0.32
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub machine: u64,
    pub tick: u16,
    pub left: bool,
    pub loose: Option<[f32; 3]>,
}
// The right hand enters grip pose 3 at normalized 0.492 on the stock
// collection track. No TurnBranchWindow tag is present in this bank.
pub const COLLECT: u16 = 350;
pub const DRINK: u16 = 431;
pub const DISCARD: u16 = 536;
pub const FINISH: u16 = 575;
const LIFETIME: u16 = 240;
pub const LAST: u16 = DISCARD + LIFETIME;

impl Snapshot {
    /// A visible earlier session wins. During the first half second of
    /// network jitter, both sides break simultaneous claims by player ID.
    pub(crate) fn yields_to(self, peer: Self, ours: u64, theirs: u64) -> bool {
        peer.active()
            && self.machine == peer.machine
            && (!self.active()
                || peer.tick > self.tick.saturating_add(30)
                || (self.tick.abs_diff(peer.tick) <= 30 && theirs < ours))
    }
    pub fn active(self) -> bool {
        self.machine != 0 && self.tick < FINISH
    }
    pub fn holding(self) -> bool {
        self.active() && (COLLECT..DISCARD).contains(&self.tick)
    }
    pub fn sip(self) -> f32 {
        let t = (f32::from(self.tick) - f32::from(DRINK)) / 100.;
        smooth((t - 0.12) * 4.) * smooth((0.85 - t) * 4.)
    }
    pub fn sound(self) -> usize {
        if self.machine == 0 {
            return 0;
        }
        [90, 202, 248, COLLECT, DRINK, DRINK + 36, DISCARD + 23]
            .iter()
            .take_while(|&&t| self.tick >= t)
            .count()
    }
}
pub(crate) fn smooth(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

#[derive(Default, Clone, Copy)]
pub struct View {
    pub prompt: Option<&'static str>,
    pub opacity: f32,
    pub action: Snapshot,
}
#[derive(Clone, Copy)]
pub(crate) struct Offer {
    pub target: Target,
    pub feet: Vec3,
    pub online: Option<u32>,
    pub balance: Option<i32>,
    pub carrying: bool,
    pub board_right: bool,
}

const PASS_TICKS: u32 = 54;
const STOP_DISTANCE: f32 = 0.105;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Board {
    Empty,
    Left,
    Pass,
    Drop,
}

impl Board {
    fn choose(offer: Offer, coin: impl FnOnce() -> bool) -> Self {
        if !offer.carrying {
            Self::Empty
        } else if !offer.board_right {
            Self::Left
        } else if coin() {
            Self::Pass
        } else {
            Self::Drop
        }
    }
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Approach {
    pub stick: [i16; 2],
    pub release: bool,
}

// Invert the horizontal camera basis used by OffBoardStickFrames. The
// camera's first axis points left. The physical walker supplies the steps.
fn walk(delta: Vec3, camera: [[f32; 3]; 3]) -> [i16; 2] {
    let [l, _, f] = camera.map(Vec3::from_array);
    let det = l.x * f.z - l.z * f.x;
    if det.abs() < 0.01 {
        return [0; 2];
    }
    let x = (f.x * delta.z - f.z * delta.x) / det;
    let y = (l.x * delta.z - l.z * delta.x) / det;
    let stick = glam::Vec2::new(x, y).normalize_or_zero() * 22500.;
    [stick.x.round() as i16, stick.y.round() as i16]
}

#[derive(Clone, Copy)]
struct Use {
    offer: Offer,
    charge: i32,
    delivered: bool,
    start: u32,
    board: Board,
    release_sent: bool,
    vend: Option<u32>,
}

impl Use {
    fn ready(&self, now: u32, held: bool) -> bool {
        let age = now.wrapping_sub(self.start);
        match self.board {
            Board::Drop => self.release_sent && !held && age >= 32,
            Board::Pass => age >= PASS_TICKS,
            _ => true,
        }
    }
}

#[derive(Default)]
pub(crate) struct Session {
    pub view: View,
    active: Option<Use>,
    held: bool,
    failed: u8,
    drop: Option<Discard>,
}

impl Session {
    pub fn current(&self) -> Option<Target> {
        self.active.map(|u| u.offer.target)
    }
    pub fn compatible(&self, online: Option<u32>) -> bool {
        self.active.is_none_or(|u| u.offer.online == online)
    }

    pub fn walking(&self) -> bool {
        self.active.is_some_and(|u| u.delivered)
    }

    pub fn attached(&self, tick: u32) -> bool {
        self.active.is_some_and(|u| {
            !u.delivered
                && u.vend
                    .is_none_or(|start| tick.wrapping_sub(start) < u32::from(COLLECT))
        })
    }

    pub fn approach(&mut self, offer: Option<Offer>, tick: u32, camera: [[f32; 3]; 3]) -> Approach {
        let mut drive = Approach::default();
        if let (Some(u), Some(o)) = (&mut self.active, offer)
            && u.vend.is_none()
            && u.offer.target == o.target
        {
            if u.board == Board::Drop && o.carrying && !u.release_sent {
                // Leave a neutral sample before the one full RT edge.
                if tick.wrapping_sub(u.start) >= 2 {
                    drive.release = true;
                    u.release_sent = true;
                }
            } else if u.ready(tick, o.carrying) {
                let delta = (o.target.stance() - o.feet).with_y(0.);
                if delta.length() > STOP_DISTANCE {
                    drive.stick = walk(delta, camera);
                }
            }
        }
        drive
    }

    pub fn handoff(&self, tick: u32) -> f32 {
        let Some(u) = self.active.filter(|u| u.board == Board::Pass) else {
            return 0.;
        };
        let incoming = tick.wrapping_sub(u.start) as f32 / PASS_TICKS as f32;
        let outgoing =
            f32::from(FINISH.saturating_sub(self.view.action.tick)) / f32::from(FINISH - DISCARD);
        incoming.min(outgoing).clamp(0., 1.)
    }

    pub fn reset(&mut self) {
        *self = Self {
            held: self.held,
            ..Self::default()
        };
    }
    pub fn accept(
        &mut self,
        offer: Option<Offer>,
        tick: u32,
        buttons: u16,
        cancel: bool,
        prompts: bool,
    ) -> Option<i32> {
        self.accept_with(offer, tick, buttons, cancel, prompts, || {
            // Draw once, only for an accepted right-hand purchase. Do not
            // advance simulation RNG or ask remote clients to flip again.
            use std::hash::BuildHasher;
            std::collections::hash_map::RandomState::new().hash_one(tick) & 1 != 0
        })
    }

    fn accept_with(
        &mut self,
        offer: Option<Offer>,
        tick: u32,
        buttons: u16,
        cancel: bool,
        prompts: bool,
        coin: impl FnOnce() -> bool,
    ) -> Option<i32> {
        let pressed = buttons == 1 && !self.held;
        self.held = buttons & 1 != 0;
        if cancel {
            self.reset();
            return None;
        }
        // Delivery ends the dependency on the streamed prop, its lock,
        // the player's original position and the career balance.
        let delivered = self.active.filter(|u| u.delivered);
        let Some(offer) = delivered.map(|u| u.offer).or(offer) else {
            if self.active.is_some() {
                self.reset()
            }
            self.view.prompt = None;
            self.view.opacity = 0.;
            self.failed = 0;
            return None;
        };
        let cost = offer.target.kind.price(offer.balance.is_some());
        if self.active.is_none() {
            self.failed = self.failed.saturating_sub(1);
            if pressed {
                if offer.balance.is_some_and(|v| v < cost) {
                    self.failed = 90;
                } else {
                    self.active = Some(Use {
                        offer,
                        charge: cost,
                        delivered: false,
                        start: tick,
                        board: Board::choose(offer, coin),
                        release_sent: false,
                        vend: None,
                    });
                    self.drop = None;
                    self.view.action = Snapshot::default();
                }
            }
            self.view.prompt = (prompts && self.active.is_none()).then_some(if self.failed != 0 {
                "Not enough cash"
            } else if cost == 0 {
                "Get Drink"
            } else {
                "Buy Drink  —  $2"
            });
            self.view.opacity = (self.view.opacity + 0.12).min(1.);
        }
        let action = self.active.as_mut()?;
        let original = action.offer;
        let delta = (offer.feet - offer.target.stance()).with_y(0.);
        let preparing = action.vend.is_none();
        let dropping = action.board == Board::Drop && action.release_sent;
        if !action.delivered
            && (original.target != offer.target
                || original.online != offer.online
                || action.charge != cost
                || (!dropping && original.carrying != offer.carrying)
                || (dropping && !preparing && offer.carrying)
                || (preparing && tick.wrapping_sub(action.start) > 180)
                || (!preparing && delta.length_squared() > 0.14))
        {
            self.reset();
            return None;
        }
        if preparing && action.ready(tick, offer.carrying) && delta.length() <= STOP_DISTANCE {
            action.vend = Some(tick);
        }
        let age = action.vend.map_or(0, |start| tick.wrapping_sub(start));
        if age >= u32::from(FINISH) {
            self.active = None;
            if self.drop.is_none() {
                self.view.action = Snapshot::default()
            }
            return None;
        }
        self.view.prompt = None;
        self.view.opacity = 0.;
        self.view.action = Snapshot {
            machine: offer.target.id,
            tick: age as u16,
            // Keep the stock right-hand track. A right-hand deck has
            // already been passed to the left or physically released.
            left: false,
            loose: self.view.action.loose,
        };
        if !action.delivered && age >= u32::from(COLLECT) {
            if offer.balance.is_some_and(|v| v < cost) {
                self.reset();
                return None;
            }
            action.delivered = true;
            return (cost > 0).then_some(cost);
        }
        None
    }

    // A single non-authoritative object per player. Use the session's swept
    // world query so it cannot affect scoring, challenges or network DMOs.
    pub fn debris(
        &mut self,
        now: u32,
        release: Option<(Vec3, Vec3)>,
        mut sweep: impl FnMut(Vec3, Vec3) -> Result<Option<(Vec3, f32)>, ()>,
    ) {
        let view = &mut self.view.action;
        if !view.active() && self.drop.is_none() {
            *view = Snapshot::default();
            return;
        }
        if let Some((origin, heading)) = release
            && view.tick == DISCARD
            && self.drop.is_none()
            && let Some(action) = self.active
        {
            let f = heading
                .with_y(0.)
                .try_normalize()
                .unwrap_or(action.offer.target.forward);
            let side = if view.left { -1. } else { 1. };
            self.drop = Some(Discard {
                position: origin,
                velocity: f.cross(Vec3::Y) * side * 0.82 - f * 0.58 + Vec3::Y * 0.32,
                start: now,
                last: now,
            });
        }
        if let Some(can) = self.drop.as_mut() {
            let age = now.wrapping_sub(can.start);
            if age >= u32::from(LIFETIME) || !can.step(now, &mut sweep) {
                self.drop = None;
            } else {
                view.tick = DISCARD + age as u16;
                view.loose = Some(can.position.to_array());
                return;
            }
        }
        view.loose = None;
        if self.active.is_none() {
            *view = Snapshot::default()
        }
    }
}

struct Discard {
    position: Vec3,
    velocity: Vec3,
    start: u32,
    last: u32,
}
impl Discard {
    fn step(
        &mut self,
        tick: u32,
        sweep: &mut impl FnMut(Vec3, Vec3) -> Result<Option<(Vec3, f32)>, ()>,
    ) -> bool {
        if self.last == tick || self.velocity == Vec3::ZERO {
            return true;
        }
        self.last = tick;
        self.velocity.y -= 9.81 / 60.;
        let end = self.position + self.velocity / 60.;
        match sweep(self.position, end) {
            Ok(Some((normal, t))) if normal.is_normalized() && t.is_finite() => {
                self.position = self.position.lerp(end, t.clamp(0., 1.)) + normal * 0.002;
                let v = self.velocity.dot(normal).min(0.);
                self.velocity = (self.velocity - normal * v) * 0.92 - normal * v * 0.36;
                if normal.y > 0.65 && self.velocity.length_squared() < 0.016 {
                    self.velocity = Vec3::ZERO;
                }
            }
            Ok(None) => self.position = end,
            _ => return false,
        }
        true
    }
}

// A spawned pedestrian owns its native lock. Retain just the streamed point
// when its NPC factory elects not to instantiate a prop.
use crate::living_world_grind_services::waypoints::{PropMan, WaypointAsset};

#[derive(Default)]
pub(crate) struct Registry(Vec<(u64, Target)>);

fn unoccupied(group: &crate::living_world_grind_services::waypoints::WaypointGroup) -> bool {
    group.points.iter().all(|v| v.locking_entity.is_none())
}

impl Registry {
    pub(crate) fn unload(&mut self, chunk: u64) {
        self.0.retain(|(k, _)| *k != chunk);
    }
    pub(crate) fn load(&mut self, chunk: u64, asset: &WaypointAsset) {
        self.unload(chunk);
        if !AVAILABLE {
            return;
        }
        for i in 0..asset.count().unwrap_or(0) {
            let Ok(group) = asset.group(i) else { break };
            let Ok(key) = group.entity_key() else {
                continue;
            };
            let Some(kind) = Kind::from_entity(key) else {
                continue;
            };
            let Ok(id) = group.local_guid() else { continue };
            let Ok((_, location, direction)) = group.point_with_id(0) else {
                continue;
            };
            let point = Vec3::from_slice(&location);
            let Some(forward) = Vec3::new(direction[0], 0., direction[2]).try_normalize() else {
                continue;
            };
            if id != 0 && point.is_finite() {
                self.0.push((
                    chunk,
                    Target {
                        kind,
                        id,
                        point,
                        forward,
                    },
                ));
            }
        }
    }
    pub(crate) fn nearest(
        &self,
        props: &PropMan,
        feet: Vec3,
        heading: Vec3,
        current: Option<Target>,
    ) -> Option<Target> {
        self.0
            .iter()
            .map(|(_, t)| *t)
            .filter(|t| {
                if let Some(owner) = current {
                    if *t != owner {
                        return false;
                    }
                } else if !t.accessible(feet, heading) {
                    return false;
                }
                props.waypoint_guids.get(&t.id).is_none_or(|id| {
                    props.entities.get(*id).is_some_and(|p| {
                        p.behaviour_sinks.is_empty() && p.waypoint.as_ref().is_some_and(unoccupied)
                    })
                })
            })
            .min_by(|a, b| {
                feet.distance_squared(a.point)
                    .total_cmp(&feet.distance_squared(b.point))
            })
    }
}
