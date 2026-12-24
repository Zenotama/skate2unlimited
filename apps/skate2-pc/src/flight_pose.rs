//! Pose the rider in the launch camera only. Use the animated rig as the
//! starting point and rotate whole joint branches, including twist helpers.
use super::{BONES, Matrix, align, apply, inverse, multiply, origin, turn};

pub(crate) fn flail(
    skin: &mut [Matrix; BONES],
    bind: &[Matrix; BONES],
    (weight, time, phase): (f32, f32, f32),
) -> bool {
    if weight <= 0. {
        return false;
    }
    let mut bones = std::array::from_fn(|i| multiply(&skin[i], &inverse(&bind[i])));
    let side = (origin(&bones[10]) - origin(&bones[14])).unit();
    let rise = origin(&bones[5]) - origin(&bones[1]);
    let front = rise.unit().cross(side).unit();
    let up = side.cross(front);
    if !up.length().is_finite() || up.length() < 0.9 || rise.length() < 0.1 {
        return false;
    }
    // Air time continues even while the map handoff holds the flight at
    // its apex. The slower pitch follows the arc, the limbs trail it.
    let lift = (phase * std::f32::consts::TAU).cos();
    for (pivot, bend, roll) in [
        (
            2,
            0.17 * lift + 0.13 * (time * 3.1).sin(),
            0.15 * (time * 2.8).cos(),
        ),
        (
            6,
            -0.23 * lift + 0.19 * (time * 3.1 - 0.7).sin(),
            0.19 * (time * 2.8 - 0.6).cos(),
        ),
    ] {
        let at = origin(&bones[pivot]);
        let delta = multiply(
            &turn(front, roll * weight, at, at),
            &turn(side, bend * weight, at, at),
        );
        for i in pivot..BONES {
            if i >= 78 || i <= 8 || (pivot == 2 && matches!(i,9..=16|32..=65|68..=75)) {
                apply(skin, &mut bones, i, &delta);
            }
        }
    }
    for n in 0..2 {
        let sign = 1. - 2. * n as f32;
        let t = time * (3.6 + n as f32 * 0.52) + 2.3 * n as f32;
        let arm = 10 + 4 * n;
        let fingers = 49 - 17 * n;
        let twist = 70 + 3 * n;
        let leg = 17 + 4 * n;
        let outward = side * sign;
        let reach = outward * (0.82 + 0.14 * t.sin())
            + up * (-0.23 - 0.48 * lift + 0.47 * t.cos())
            + front * (0.38 * (t * 0.76).sin());
        let forearm = outward * 0.54
            + front * (0.53 + 0.4 * (t - 0.7).sin())
            + up * (-0.47 - 0.34 * lift + 0.63 * (t - 0.85).cos());
        let thigh = up * -0.92
            + outward * (0.29 + 0.19 * (t + 0.6).sin())
            + front * (0.35 + 0.32 * (t * 0.86).cos());
        let calf = up * -0.69 + outward * 0.16 - front * (0.66 + 0.42 * (t * 0.86 - 0.9).cos());

        for (joint, target) in [
            (arm, reach),
            (arm + 1, forearm),
            (leg, thigh),
            (leg + 1, calf),
        ] {
            let at = origin(&bones[joint]);
            let from = origin(&bones[joint + 1]) - at;
            if from.length() < 0.001 {
                continue;
            }
            let delta = align(from, target, at, at, weight, front);
            if joint < leg {
                for i in (joint..=arm + 2)
                    .chain(fingers..fingers + 17)
                    .chain([68 + n])
                    .chain(twist + (joint - arm)..twist + 3)
                {
                    apply(skin, &mut bones, i, &delta);
                }
            } else {
                for i in (joint..=leg + 3)
                    .chain([66 + n])
                    .chain((joint == leg).then_some(76 + n))
                {
                    apply(skin, &mut bones, i, &delta);
                }
            }
        }
        let at = origin(&bones[arm + 2]);
        let delta = turn(
            front,
            sign * weight * (0.35 + 0.27 * (t - 1.2).cos()),
            at,
            at,
        );
        for i in (fingers..fingers + 17).chain([arm + 2, 68 + n]) {
            apply(skin, &mut bones, i, &delta);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::{Vec3, matrix};
    use super::*;

    #[test]
    fn flight_keeps_limb_lengths_and_leaves_board_behind() {
        let identity = matrix(
            Vec3(1., 0., 0.),
            Vec3(0., 1., 0.),
            Vec3(0., 0., 1.),
            Vec3::default(),
        );
        let mut rest = [identity; BONES];
        for (i, p) in [
            (2, [0., 0.1, 0.]),
            (5, [0., 0.5, 0.]),
            (6, [0., 0.6, 0.]),
            (8, [0., 0.72, 0.]),
            (10, [0.2, 0.5, 0.]),
            (11, [0.2, 0.2, 0.]),
            (12, [0.2, -0.1, 0.]),
            (14, [-0.2, 0.5, 0.]),
            (15, [-0.2, 0.2, 0.]),
            (16, [-0.2, -0.1, 0.]),
            (17, [0.1, 0., 0.]),
            (18, [0.1, -0.46, 0.]),
            (19, [0.1, -0.9, 0.]),
            (21, [-0.1, 0., 0.]),
            (22, [-0.1, -0.46, 0.]),
            (23, [-0.1, -0.9, 0.]),
        ] {
            rest[i][12..15].copy_from_slice(&p);
        }
        let bind = rest.map(|m| inverse(&m));
        for step in 0..=120 {
            let phase = step as f32 / 120.;
            let weight = (phase.min(1. - phase) * 8.).min(1.);
            let mut skin = [identity; BONES];
            assert_eq!(
                flail(&mut skin, &bind, (weight, phase * 6., phase)),
                weight > 0.
            );
            if weight == 0. {
                assert_eq!(skin, [identity; BONES]);
            }
            if weight == 1. {
                assert_ne!(skin[12], identity);
                assert_ne!(skin[18], identity);
            }
            assert_eq!(&skin[25..32], &[identity; 7]);
            for joint in [10, 11, 14, 15, 17, 18, 21, 22] {
                let pos = |i: usize| origin(&multiply(&skin[i], &rest[i]));
                let before = (origin(&rest[joint]) - origin(&rest[joint + 1])).length();
                let after = (pos(joint) - pos(joint + 1)).length();
                assert!((before - after).abs() < 0.00001);
            }
        }
    }
}
