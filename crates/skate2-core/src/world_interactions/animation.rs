//! Sample the five shared body parts. The remaining pedestrian parts
//! (hand props, fingers, face and helpers) are not skater bone indices.
use super::{DISCARD, DRINK, FINISH, Snapshot, Target, smooth};
use glam::{Mat4, Quat, Vec3};
use skate2_formats::{
    andale::{AndaleClip, AndaleDatabase, AndaleSqt},
    mount::MountSet,
};
use std::sync::Arc;

const TRACKS: [&str; 4] = [
    "npc_vend_insert_n_0_n",
    "npc_vend_select_n_0_n",
    "npc_vend_collect_n_0_n",
    "npc_drink_coffee_n_0_n",
];
const START: [u16; 5] = [35, 157, 271, DRINK, DISCARD];

pub(crate) struct Bank {
    clips: Vec<AndaleClip>,
}
impl Bank {
    pub(crate) fn load(mounts: &MountSet) -> Option<Arc<Self>> {
        let bytes = mounts
            .read_path("data/anim/PedestrianSkeletonPres.abin")
            .ok()?;
        let mut db = AndaleDatabase::parse(&bytes).ok()?;
        let mut clips = Vec::new();
        for name in TRACKS {
            let i = db.clips.iter().position(|c| c.name == name)?;
            let clip = db.clips.swap_remove(i);
            if clip.frame_count < 2. || clip.frame_count > 600. || clip.parts.len() < 5 {
                return None;
            }
            for (i, (offset, len)) in [(0, 1), (1, 5), (6, 3), (9, 8), (17, 8)]
                .into_iter()
                .enumerate()
            {
                let part = db.hierarchy.parts.get(i)?;
                if (part.bone_offset, part.bone_count) != (offset, len)
                    || clip.parts[i].bone_count() != len as usize
                {
                    return None;
                }
            }
            clips.push(clip);
        }
        let result = Arc::new(Self { clips });
        for i in 0..4 {
            result.sample(i, 0.)?;
            result.sample(i, 1.)?;
        }
        Some(result)
    }

    fn sample(&self, slot: usize, time: f32) -> Option<Vec<AndaleSqt>> {
        let clip = self.clips.get(slot)?;
        let p = time.clamp(0., 1.) * (clip.frame_count - 1.);
        let i = p as usize;
        let j = (i + 1).min(clip.frame_count as usize - 1);
        let mut out = Vec::with_capacity(25);
        for part in clip.parts.iter().take(5) {
            out.extend(part.sample_vbr_sqt_interpolated(i, j, p.fract()).ok()?);
        }
        (out.len() == 25).then_some(out)
    }

    fn frame(&self, tick: u16) -> Option<Vec<AndaleSqt>> {
        let i = START[..4].partition_point(|&s| s <= tick).saturating_sub(1);
        let elapsed = tick.saturating_sub(START[i]);
        let mut pose = self.sample(i, f32::from(elapsed) / f32::from(START[i + 1] - START[i]))?;
        if i > 0 && elapsed < 7 {
            let weight = smooth(f32::from(elapsed) / 7.);
            for (b, a) in pose.iter_mut().zip(self.sample(i - 1, 1.)?) {
                b.rotation = unit(a.rotation)?
                    .slerp(unit(b.rotation)?, weight)
                    .to_array();
                let v = xyz(&a).lerp(xyz(b), weight);
                b.translation[..3].copy_from_slice(&v.to_array());
            }
        }
        Some(pose)
    }
}
fn xyz(b: &AndaleSqt) -> Vec3 {
    Vec3::from_slice(&b.translation)
}
fn unit(q: [f32; 4]) -> Option<Quat> {
    let q = Quat::from_array(q);
    (0.85..1.15)
        .contains(&q.length_squared())
        .then(|| q.normalize())
}

pub(crate) struct Motion {
    pub bank: Arc<Bank>,
    pub action: Snapshot,
    pub target: Target,
    pub carrying: bool,
    pub pass: f32,
}

pub(super) fn pivot(pose: &[AndaleSqt], parents: &[i32], mut bone: usize) -> Option<Vec3> {
    let mut p = Vec3::ZERO;
    loop {
        let joint = pose.get(bone)?;
        p = unit(joint.rotation)? * p + xyz(joint);
        let parent = *parents.get(bone)?;
        if parent < 0 {
            return p.is_finite().then_some(p);
        }
        if parent as usize >= bone {
            return None;
        }
        bone = parent as usize;
    }
}

// Solve in skater space. Rotate each joint in its parent's frame so the
// chain retains the skater's measured upper/lower lengths and bind axes.
fn orientation(p: &[AndaleSqt], parents: &[i32], mut i: usize) -> Option<Quat> {
    let mut q = Quat::IDENTITY;
    loop {
        q = unit(p.get(i)?.rotation)? * q;
        let parent = *parents.get(i)?;
        if parent < 0 {
            return Some(q.normalize());
        }
        if parent as usize >= i {
            return None;
        }
        i = parent as usize;
    }
}

fn rotate(p: &mut [AndaleSqt], parents: &[i32], i: usize, q: Quat) -> Option<()> {
    let parent = parents[i];
    let basis = if parent < 0 {
        Quat::IDENTITY
    } else {
        orientation(p, parents, parent as usize)?
    };
    p[i].rotation = (basis.conjugate() * q * basis * unit(p[i].rotation)?)
        .normalize()
        .to_array();
    Some(())
}

fn bend(p: &mut [AndaleSqt], parents: &[i32], end: usize, target: Vec3, pole: Vec3) -> Option<()> {
    let upper = pivot(p, parents, end - 2)?;
    let mid = pivot(p, parents, end - 1)?;
    let tip = pivot(p, parents, end)?;
    let a = mid.distance(upper);
    let b = tip.distance(mid);
    let Some(dir) = (target - upper).try_normalize() else {
        return Some(());
    };
    let Some(plane) = (pole - dir * pole.dot(dir)).try_normalize() else {
        return Some(());
    };
    if a.min(b) < 0.01 {
        return Some(());
    }
    let d = target
        .distance(upper)
        .clamp((a - b).abs() + 0.001, a + b - 0.001);
    let along = (a * a - b * b + d * d) / (2. * d);
    let elbow = upper + dir * along + plane * (a * a - along * along).max(0.).sqrt();
    let swing = Quat::from_rotation_arc((mid - upper).normalize(), (elbow - upper).normalize());
    rotate(p, parents, end - 2, swing)?;
    let fold = Quat::from_rotation_arc(
        (swing * (tip - mid)).normalize(),
        (upper + dir * d - elbow).normalize(),
    );
    rotate(p, parents, end - 1, fold)
}

// Bring both hands together in front of the belt, then let the left
// take the load. Reverse the exchange after disposal if still carrying.
fn pass_board(
    body: &mut [AndaleSqt],
    pose: &[AndaleSqt],
    parents: &[i32],
    phase: f32,
) -> Option<()> {
    let right = pivot(pose, parents, 12)?;
    let left = pivot(body, parents, 16)?;
    let hip = pivot(body, parents, 1)?;
    let centre = hip + Vec3::new(0., 0.08, 0.34);
    let across = smooth(phase * 2.);
    let away = smooth(phase * 2. - 1.);
    let grip = centre - Vec3::X * 0.047;
    let take = centre + Vec3::X * 0.047;
    let right_tip = right
        .lerp(grip, across)
        .lerp(pivot(body, parents, 12)?, away);
    let left_tip = left
        .lerp(take, across)
        .lerp(hip + Vec3::new(0.32, -0.035, 0.09), away);
    for (wrist, tip, weight, sign) in [
        (12, right_tip, across * (1. - away), -1.),
        (16, left_tip, across, 1.),
    ] {
        if weight <= 0. {
            continue;
        }
        let before = [body[wrist - 2], body[wrist - 1], body[wrist]];
        bend(
            body,
            parents,
            wrist,
            tip,
            Vec3::new(sign * 0.65, -1., -0.15),
        )?;
        let axis =
            (pivot(body, parents, wrist)? - pivot(body, parents, wrist - 1)?).normalize_or_zero();
        if axis.is_normalized() {
            let hand = orientation(body, parents, wrist)? * Vec3::X;
            rotate(body, parents, wrist, Quat::from_rotation_arc(hand, axis))?;
        }
        // Limit pole correction near the ends of the handoff.
        for (old, new) in before.iter().zip(&mut body[wrist - 2..=wrist]) {
            new.rotation = unit(old.rotation)?
                .slerp(unit(new.rotation)?, smooth(weight * 4.))
                .to_array();
        }
    }
    let r = pivot(body, parents, 12)?;
    let l = pivot(body, parents, 16)?;
    let anchor = r.lerp(l - Vec3::X * 0.094, smooth((phase - 0.41) / 0.18));
    let shift = anchor - right + Vec3::X * (0.094 * away);
    let deck = xyz(&pose[25]) + shift;
    body[25].translation[..3].copy_from_slice(&deck.to_array());
    Some(())
}

impl Motion {
    pub fn apply(
        &self,
        pose: &mut [AndaleSqt],
        bind: &[AndaleSqt],
        parents: &[i32],
        root: [f32; 16],
    ) -> bool {
        let Some(body) = self.adapt(pose, bind, parents, root) else {
            return false;
        };
        pose[..body.len()].copy_from_slice(&body);
        true
    }

    fn adapt(
        &self,
        pose: &[AndaleSqt],
        bind: &[AndaleSqt],
        parents: &[i32],
        root: [f32; 16],
    ) -> Option<Vec<AndaleSqt>> {
        let mut body = pose.get(..26)?.to_vec();
        let rest = bind.get(..26)?;
        let tick = self.action.tick;
        let source = self.bank.frame(tick)?;
        let release = smooth(f32::from(tick.saturating_sub(super::COLLECT)) / 16.);
        let weight =
            smooth(f32::from(tick) / 30.) * smooth(f32::from(FINISH.saturating_sub(tick)) / 30.);
        let planted = weight * (1. - release);
        // The stance comes from the physical walker. Never drag the visual
        // root to the waypoint or pull it back when control returns.
        let local = Mat4::from_cols_array(&root).inverse();
        let facing = local
            .transform_vector3(self.target.forward)
            .with_y(0.)
            .try_normalize()?;
        let yaw = Quat::from_rotation_y(facing.x.atan2(facing.z));
        for i in 1..25 {
            if self.carrying && (13..=16).contains(&i) {
                continue;
            }
            let mix = match i {
                1 | 17..=24 => planted,
                2..=8 if tick < DRINK => planted,
                _ => weight,
            };
            if mix <= 0. {
                continue;
            }
            let mut target = unit(rest[i].rotation)? * unit(source[i].rotation)?;
            if i == 1 {
                target = yaw * target;
            }
            let mut result = unit(body[i].rotation)?.slerp(target.normalize(), mix);
            if i == 11 {
                let flick =
                    smooth((f32::from(tick) - 514.) / 22.) * smooth((562. - f32::from(tick)) / 26.);
                result *= Quat::from_rotation_y(-0.34 * flick);
            }
            body[i].rotation = result.normalize().to_array();
        }
        if planted > 0. {
            let floor = |p: &[AndaleSqt]| -> Option<f32> {
                Some(pivot(p, parents, 19)?.y.min(pivot(p, parents, 23)?.y))
            };
            let mut hip = xyz(&body[1]);
            hip.y += (floor(pose)? - floor(&body)?).clamp(-0.65, 0.65);
            body[1].translation[..3].copy_from_slice(&hip.to_array());

            // Clamp the forward sweep of the head in machine space. Hinge
            // at the lumbar joint, keeping feet and the cabinet stationary.
            let limit = local.transform_point3(self.target.point).dot(facing) + 0.20;
            let head = pivot(&body, parents, 8)?;
            let base = pivot(&body, parents, 2)?;
            let reach = head - base;
            let depth = reach.dot(facing);
            if head.dot(facing) > limit && reach.y > 0. {
                let radius = reach.y.hypot(depth);
                let angle = depth.atan2(reach.y)
                    - ((limit - base.dot(facing)) / radius).clamp(-1., 1.).asin();
                rotate(
                    &mut body,
                    parents,
                    2,
                    Quat::from_axis_angle(
                        facing.cross(Vec3::Y),
                        angle.clamp(0., 1.2) * smooth(planted * 4.),
                    ),
                )?;
            }
        }
        if self.carrying {
            if self.pass > 0. {
                pass_board(&mut body, pose, parents, self.pass)?;
            } else {
                let shift = pivot(&body, parents, 16)? - pivot(pose, parents, 16)?;
                let deck = xyz(&body[25]) + shift;
                body[25].translation[..3].copy_from_slice(&deck.to_array());
            }
        }
        Some(body)
    }
}
