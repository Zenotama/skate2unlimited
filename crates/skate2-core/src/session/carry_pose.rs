//! Project the pass onto the synchronized physics targets, never the source
//! animation, foot targets or trajectory. The deck and both grips then travel
//! together before the board controller steps and the replay pose is sampled.
use super::{Transfer, motion};
use crate::animation::{AnimationMatrix, BoneTransform, compose_pose_matrix, sqt_to_local_matrix};
use glam::{Mat3, Quat, Vec3};
use skate2_formats::andale::AndaleSqt;

fn unpack(m: &AnimationMatrix) -> Option<AndaleSqt> {
    let x = Vec3::from_slice(m);
    let y = Vec3::from_slice(&m[4..]);
    let z = Vec3::from_slice(&m[8..]);
    let basis = Mat3::from_cols(x.try_normalize()?, y.try_normalize()?, z.try_normalize()?);
    if basis.determinant() < 0.99 || !Vec3::from_slice(&m[12..]).is_finite() {
        return None;
    }
    Some(AndaleSqt {
        scale: [x.length(), y.length(), z.length(), 1.],
        rotation: Quat::from_mat3(&basis).normalize().to_array(),
        translation: [m[12], m[13], m[14], 1.],
    })
}

pub(crate) fn apply(
    local: &mut [AnimationMatrix],
    global: &mut [AnimationMatrix],
    parents: &[i32],
    transfer: Option<Transfer>,
    pending: Option<bool>,
) -> bool {
    // Native body hierarchies have a trajectory parent. It contributes no
    // transform to the hip or deck in the physics pose.
    const BODY: [i32; 26] = [
        -1, -1, 1, 2, 3, 4, 5, 6, 7, 5, 9, 10, 11, 5, 13, 14, 15, 1, 17, 18, 19, 1, 21, 22, 23, -1,
    ];
    let count = local.len();
    if (pending.is_none() && transfer.is_none())
        || !(26..=64).contains(&count)
        || count != global.len()
        || parents.len() != count
        || !matches!(parents[1], -1 | 0)
        || !matches!(parents[25], -1 | 0)
        || parents[2..25] != BODY[2..25]
        || (26..count).any(|i| parents[i] >= i as i32)
    {
        return false;
    }
    let mut pose = [AndaleSqt {
        scale: [1.; 4],
        rotation: [0., 0., 0., 1.],
        translation: [0.; 4],
    }; 26];
    for i in 1..26 {
        let Some(bone) = unpack(&local[i]) else {
            return false;
        };
        pose[i] = bone;
    }
    if pending.is_some_and(|right| motion::carry(&mut pose, &BODY, right).is_none())
        || transfer.is_some_and(|pass| !pass.apply(&mut pose, &BODY))
    {
        return false;
    }
    // Compose only changed subtrees, including deck children, from the same
    // local transforms. Leave all other global matrices bit-for-bit intact.
    let mut changed = 0u64;
    for i in (9..=16).chain(25..count) {
        let parent = BODY.get(i).copied().unwrap_or(parents[i]);
        if i <= 25 {
            let AndaleSqt {
                scale,
                rotation,
                translation,
            } = pose[i];
            local[i] = sqt_to_local_matrix(BoneTransform {
                scale,
                rotation,
                translation,
            });
        } else if parent < 0 || changed & (1 << parent) == 0 {
            continue;
        }
        global[i] = if parent < 0 {
            local[i]
        } else {
            compose_pose_matrix(global[parent as usize], local[i])
        };
        changed |= 1 << i;
    }
    true
}
