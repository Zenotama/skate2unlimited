use super::super::{Transfer, carry_pose};
use crate::animation::{BoneTransform, compose_pose_matrix, sqt_to_local_matrix};
use glam::{Quat, Vec3};
use skate2_formats::andale::AndaleSqt;

pub(super) fn mirror(pose: &mut [AndaleSqt]) {
    for i in [1, 25] {
        let q = Quat::from_array(pose[i].rotation) * Quat::from_rotation_y(std::f32::consts::PI);
        pose[i].rotation = [q.x, -q.y, -q.z, q.w];
        pose[i].translation[0] *= -1.;
    }
    for b in &mut pose[2..25] {
        b.translation[2] *= -1.;
        b.rotation[0] *= -1.;
        b.rotation[1] *= -1.;
    }
    for j in 0..4 {
        pose.swap(9 + j, 13 + j);
        pose.swap(17 + j, 21 + j);
    }
}

// Keep one native walking clip through contact. Test the same physics buffers
// at four headings, including the reversed heading that crossed the arms.
pub(super) fn check(
    stride: &[AndaleSqt],
    parents: &[i32],
    pass: Transfer,
    scale: f32,
    previous: &mut [Option<Vec3>; 4],
) {
    let mut zero = [Vec3::ZERO; 3];
    for (turn, last) in previous.iter_mut().enumerate() {
        let yaw = Quat::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_2);
        let mut local = vec![sqt_to_local_matrix(BoneTransform::IDENTITY); parents.len()];
        for (i, b) in stride.iter().enumerate().skip(1) {
            let q = if matches!(i, 1 | 25) {
                yaw
            } else {
                Quat::IDENTITY
            };
            local[i] = sqt_to_local_matrix(BoneTransform {
                scale: b.scale,
                rotation: (q * Quat::from_array(b.rotation)).to_array(),
                translation: (q * Vec3::from_slice(&b.translation) * scale)
                    .extend(1.)
                    .to_array(),
            });
        }
        let compose = |local: &[[f32; 16]]| {
            let mut result = local.to_vec();
            for (i, &p) in parents.iter().enumerate() {
                if p > 0 {
                    result[i] = compose_pose_matrix(result[p as usize], local[i]);
                }
            }
            result
        };
        let mut global = compose(&local);
        let before = global.clone();
        let pending = (pass.phase >= 0.5).then_some(!pass.from);
        let motion = (pass.phase < 1.).then_some(pass);
        assert!(carry_pose::apply(
            &mut local,
            &mut global,
            parents,
            motion,
            pending
        ));
        assert_eq!(global, compose(&local));
        assert_eq!(global[..9], before[..9]);
        assert_eq!(global[17..25], before[17..25]);
        let at = |bone: usize| Vec3::from_slice(&global[bone][12..]);
        let hip = at(1);
        let deck = at(25) - hip;
        if let Some(prior) = *last {
            assert!(
                prior.distance(deck) < 0.145,
                "deck snapped at {}",
                pass.phase
            );
        }
        *last = Some(deck);
        for (i, bone) in [12, 16, 25].into_iter().enumerate() {
            if turn == 0 {
                zero[i] = at(bone) - hip;
            }
            assert!((at(bone) - hip).distance(yaw * zero[i]) < 0.001);
        }
        let hand = if pending.unwrap_or(pass.from) { 12 } else { 16 };
        assert!(at(hand).distance(at(25)) < 0.26);
        if (0.43..=0.57).contains(&pass.phase) {
            let right = (at(10) - at(14)).normalize();
            let forward = (at(5) - hip).cross(right).normalize();
            assert!(deck.dot(forward) > 0.20, "board behind torso");
            assert!((at(12) - at(16)).dot(right) > 0.10, "crossed wrists");
        }
    }
}
