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
}

fn pivot(pose: &[AndaleSqt], parents: &[i32], mut bone: usize) -> Option<Vec3> {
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
        let local = Mat4::from_cols_array(&root).inverse();
        let offset = local.transform_point3(self.target.point);
        let facing = local.transform_vector3(self.target.forward);
        if !offset.is_finite() || offset.x.hypot(offset.z) > 1.85 || !facing.is_finite() {
            return None;
        }
        let weight =
            smooth(f32::from(tick) / 32.) * smooth(f32::from(FINISH.saturating_sub(tick)) / 36.);
        let yaw = Quat::from_rotation_y(facing.x.atan2(facing.z));
        let side = if self.action.left { -1. } else { 1. };
        let carry = if self.action.left { 12 } else { 16 };
        let step = f32::from(tick.min(FINISH.saturating_sub(tick))) / 32.;
        let stride = (step.min(1.) * std::f32::consts::TAU).sin() * 0.23;
        for i in 1..25 {
            if self.carrying && (carry - 3..=carry).contains(&i) {
                continue;
            }
            let j = if self.action.left {
                match i {
                    9..=12 | 17..=20 => i + 4,
                    13..=16 | 21..=24 => i - 4,
                    _ => i,
                }
            } else {
                i
            };
            let [x, y, z, w] = source[j].rotation;
            let delta = unit([x, y * side, z * side, w])?;
            let mut target = unit(rest[i].rotation)? * delta;
            if i == 1 {
                target = yaw * target;
            }
            let mut result = unit(body[i].rotation)?.slerp(target.normalize(), weight);
            if i == 17 || i == 21 {
                result *= Quat::from_rotation_x(if i == 17 { stride } else { -stride });
            }
            if i == 18 || i == 22 {
                result *= Quat::from_rotation_x(if i == 18 {
                    stride.max(0.)
                } else {
                    (-stride).max(0.)
                });
            }
            // Short outward wrist release, mirrored away from the carried deck.
            if i == if self.action.left { 15 } else { 11 } {
                let flick =
                    smooth((f32::from(tick) - 514.) / 22.) * smooth((562. - f32::from(tick)) / 26.);
                result *= Quat::from_rotation_y(-side * 0.34 * flick);
            }
            body[i].rotation = result.normalize().to_array();
        }
        let hips = xyz(&source[1]) * Vec3::new(side, 1., 1.);
        let horizontal = Vec3::new(offset.x, 0., offset.z);
        let mut delta = horizontal * weight + yaw * hips * weight;
        // Preserve floor contact for the actual skater's leg lengths.
        let floor = |p: &[AndaleSqt]| -> Option<f32> {
            Some(pivot(p, parents, 19)?.y.min(pivot(p, parents, 23)?.y))
        };
        delta.y = (floor(pose)? - floor(&body)?).clamp(-0.65, 0.65);
        let hip = xyz(&body[1]) + delta;
        body[1].translation[..3].copy_from_slice(&hip.to_array());
        if self.carrying {
            let shift = pivot(&body, parents, carry)? - pivot(pose, parents, carry)?;
            let deck = xyz(&body[25]) + shift;
            body[25].translation[..3].copy_from_slice(&deck.to_array());
        }
        Some(body)
    }
}
