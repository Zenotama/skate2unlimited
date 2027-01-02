//! Off-board carry exchange in skater space. Only the two arms and deck
//! are written. Locomotion, height, turns and board ownership stay live.
use super::Transfer;
use glam::{Mat3, Quat, Vec3};
use skate2_formats::andale::AndaleSqt;

const RIGHT: usize = 12;
const LEFT: usize = 16;
const DECK: usize = 25;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * t * (10. + t * (-15. + 6. * t))
}

#[derive(Clone, Copy)]
struct Joint {
    pos: Vec3,
    rot: Quat,
}

#[cfg(test)]
pub(super) fn position(p: &[AndaleSqt], parents: &[i32], n: usize) -> Vec3 {
    joint(p, parents, n).unwrap().pos
}

fn joint(p: &[AndaleSqt], parents: &[i32], mut n: usize) -> Option<Joint> {
    let mut pos = Vec3::ZERO;
    let mut rot = Quat::IDENTITY;
    loop {
        let b = p.get(n)?;
        let q = Quat::from_array(b.rotation);
        if !(0.80..1.2).contains(&q.length_squared()) {
            return None;
        }
        let q = q.normalize();
        pos = q * pos + Vec3::from_slice(&b.translation);
        rot = q * rot;
        let parent = *parents.get(n)?;
        if parent < 0 {
            return pos.is_finite().then_some(Joint {
                pos,
                rot: rot.normalize(),
            });
        }
        if parent as usize >= n {
            return None;
        }
        n = parent as usize;
    }
}
fn set_orientation(p: &mut [AndaleSqt], parents: &[i32], i: usize, world: Quat) -> Option<()> {
    let parent = *parents.get(i)?;
    let basis = if parent < 0 {
        Quat::IDENTITY
    } else {
        joint(p, parents, parent as usize)?.rot
    };
    let q = (basis.conjugate() * world).normalize();
    if !q.is_finite() {
        return None;
    }
    p[i].rotation = q.to_array();
    Some(())
}

fn reach(
    p: &mut [AndaleSqt],
    parents: &[i32],
    end: usize,
    target: Vec3,
    pole: Vec3,
    weight: f32,
) -> Option<()> {
    if weight <= 0. {
        return Some(());
    }
    let a = joint(p, parents, end - 2)?;
    let b = joint(p, parents, end - 1)?;
    let c = joint(p, parents, end)?;
    let upper = b.pos.distance(a.pos);
    let lower = c.pos.distance(b.pos);
    if upper.min(lower) < 0.025 {
        return None;
    }
    let step = target - a.pos;
    let dir = step.try_normalize()?;
    // Keep slack at extension and reject the folded-back elbow solution.
    let length = upper + lower;
    let d = step
        .length()
        .clamp((upper - lower).abs().max(length * 0.39), length * 0.985);
    let z = (upper * upper - lower * lower + d * d) / (2. * d);
    let normal = (pole - dir * dir.dot(pole)).try_normalize()?;
    let elbow = dir * z + normal * (upper * upper - z * z).max(0.).sqrt();
    let forearm = (dir * d - elbow).try_normalize()?;
    let swing = Quat::from_rotation_arc((b.pos - a.pos).normalize(), elbow.normalize());
    let bend = Quat::from_rotation_arc(swing * (c.pos - b.pos).normalize(), forearm);
    let upper_q = swing * a.rot;
    let lower_q = bend * swing * b.rot;
    // Use the shortest swing to align the palm with the forearm. Preserve
    // the carried wrist roll and bound the correction at either grip.
    let wrist = bend * swing * c.rot;
    let straight = Quat::from_rotation_arc(wrist * Vec3::X, forearm);
    let correction = Quat::IDENTITY.slerp(
        straight,
        (0.65 / straight.to_axis_angle().1.max(0.65)).min(1.),
    );
    for (index, old, goal) in [
        (end - 2, a.rot, upper_q),
        (end - 1, b.rot, lower_q),
        (end, c.rot, correction * wrist),
    ] {
        set_orientation(p, parents, index, old.slerp(goal.normalize(), weight))?;
    }
    Some(())
}

fn reflected(q: Quat) -> Quat {
    Quat::from_xyzw(-q.x, -q.y, q.z, q.w)
}

// The walking clip still belongs to the original foot. Exchange just the arm
// rotations in the chest frame and keep the grip offset on the receiving wrist.
pub(super) fn carry(p: &mut [AndaleSqt], parents: &[i32], right: bool) -> Option<()> {
    let (source, target) = if right { (LEFT, RIGHT) } else { (RIGHT, LEFT) };
    let deck = joint(p, parents, DECK)?;
    let offset = deck.pos - joint(p, parents, source)?.pos;
    let side = (joint(p, parents, 10)?.pos - joint(p, parents, 14)?.pos).try_normalize()?;
    for i in 9..=12 {
        let a = Quat::from_array(p[i].rotation);
        let b = Quat::from_array(p[i + 4].rotation);
        p[i].rotation = reflected(b).to_array();
        p[i + 4].rotation = reflected(a).to_array();
    }
    let reflect = |v: Vec3| v - 2. * v.dot(side) * side;
    let position = joint(p, parents, target)?.pos + reflect(offset);
    let q = deck.rot;
    let rotation = Quat::from_mat3(&Mat3::from_cols(
        reflect(q * Vec3::X),
        reflect(q * Vec3::Y),
        -reflect(q * Vec3::Z),
    ))
    .normalize();
    p[DECK].translation[..3].copy_from_slice(&position.to_array());
    set_orientation(p, parents, DECK, rotation)
}

impl Transfer {
    pub(crate) fn apply(self, pose: &mut [AndaleSqt], parents: &[i32]) -> bool {
        let Some(original) = pose.get(..=DECK) else {
            return false;
        };
        let mut result: [AndaleSqt; 26] = std::array::from_fn(|i| original[i]);
        if self.solve(&mut result, parents).is_none() {
            return false;
        }
        pose[9..=16].copy_from_slice(&result[9..=16]);
        pose[DECK] = result[DECK];
        true
    }

    fn solve(self, p: &mut [AndaleSqt], parents: &[i32]) -> Option<()> {
        let t = self.phase;
        if !(0.0..=1.).contains(&t) {
            return None;
        }
        if t == 0. || t == 1. {
            return Some(());
        }
        let hip = joint(p, parents, 1)?.pos;
        let chest = joint(p, parents, 5)?.pos;
        // The skater root may face any heading. Pelvis and shoulders
        // counter-rotate as the skater walks. Use both to follow that heading.
        let up = Vec3::Y
            .lerp((chest - hip).try_normalize()?, 0.30)
            .try_normalize()?;
        let right = if t < 0.5 { self.from } else { !self.from };
        let grip = if right { RIGHT } else { LEFT };
        let native = joint(p, parents, DECK)?;
        let wrist = joint(p, parents, grip)?.pos;
        let native_offset = native.pos - wrist;
        let axis = joint(p, parents, 10)?.pos - joint(p, parents, 14)?.pos;
        let width = axis.length().clamp(0.25, 0.60);
        let hips = joint(p, parents, 17)?.pos - joint(p, parents, 21)?.pos;
        let axis = hips.try_normalize()?.lerp(axis.try_normalize()?, 0.25);
        let side = (axis - up * axis.dot(up)).try_normalize()?;
        let front = up.cross(side).try_normalize()?;
        let scale = ((chest - hip).length() / 0.47).clamp(0.77, 1.3);
        let lift = ease(t / 0.43);
        let settle = ease((t - 0.57) / 0.43);
        let support = lift * (1. - settle);
        // The native mirror swaps the swinging arm with the loaded arm.
        // Ease each local roll toward the reflected pair's midpoint first.
        // The subsequent reaches still use the live shoulder positions.
        for i in 9..=12 {
            let a = Quat::from_array(p[i].rotation);
            let b = reflected(Quat::from_array(p[i + 4].rotation));
            let mix = 0.5 * support;
            p[i].rotation = a.slerp(b, mix).normalize().to_array();
            p[i + 4].rotation = reflected(b.slerp(a, mix)).normalize().to_array();
        }
        let clearance = (width * 0.34 + 0.20).clamp(0.30, 0.405);
        let center = hip + up * (0.115 * scale) + front * clearance;
        let span = (width * 0.25).clamp(0.085, 0.125);
        let wrist_target = |sign: f32| center + side * (span * sign);
        for (end, sign) in [(RIGHT, 1.), (LEFT, -1.)] {
            let donor = (end == RIGHT) == self.from;
            let (a, b) = if donor {
                (lift, ease((t - 0.57) / 0.33))
            } else {
                (ease((t - 0.10) / 0.33), settle)
            };
            let mix = a * (1. - b);
            let start = joint(p, parents, end)?.pos;
            let arc = 4. * mix * (1. - mix);
            // Leading edge clears the hip before crossing the centreline.
            // Separate the wrist lanes and keep the two elbows outboard.
            let mut target =
                start.lerp(wrist_target(sign), mix) + front * (0.115 * arc) + up * (0.035 * arc);
            let rel = target - hip;
            let lane = rel.dot(side) * sign;
            if lane < span * 0.70 {
                target += side * sign * (span * 0.70 - lane);
            }
            let pole = side * (sign * 0.82) - up - front * 0.30;
            reach(p, parents, end, target, pole, ease(mix / 0.24))?;
        }
        let r = joint(p, parents, RIGHT)?.pos;
        let l = joint(p, parents, LEFT)?.pos;
        let exchange = if self.from {
            ease((t - 0.43) / 0.14)
        } else {
            1. - ease((t - 0.43) / 0.14)
        };
        // Two points along the top rail, then settle back into the exact
        // native deck frame of the new carrying hand as the walk continues.
        let rail = (r - side * span).lerp(l + side * span, exchange) - up * 0.144 + front * 0.022;
        let anchor = if right { r } else { l };
        let position = (anchor + native_offset).lerp(rail, support);
        let horizontal = Quat::from_mat3(&Mat3::from_cols(-up, front, side)).normalize();
        let orientation = native.rot.slerp(horizontal, support);
        let parent = parents[DECK];
        let local = if parent < 0 {
            position
        } else {
            let parent = joint(p, parents, parent as usize)?;
            parent.rot.conjugate() * (position - parent.pos)
        };
        if !local.is_finite() {
            return None;
        }
        p[DECK].translation[..3].copy_from_slice(&local.to_array());
        set_orientation(p, parents, DECK, orientation)
    }
}
