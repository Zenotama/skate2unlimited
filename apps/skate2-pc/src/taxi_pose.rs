//! Re-pose only the presented passenger. The simulation, carried board
//! and streaming handoff remain owned by the normal travel system.
use super::{BONES, Matrix, Vec3, align, apply, inverse, multiply, origin, smooth, turn, vector};

pub(crate) fn board(
    skin: &mut [Matrix; BONES],
    bind: &[Matrix; BONES],
    world: &Matrix,
    ([x, y, z], p, distance, exit): ([f32; 3], f32, f32, bool),
) -> bool {
    let mut bones = std::array::from_fn(|i| multiply(&skin[i], &inverse(&bind[i])));
    let up = vector(&inverse(world), Vec3(0., 1., 0.)).unit();
    let toward = vector(&inverse(world), Vec3(x, y, z)).unit();
    let side0 = (origin(&bones[10]) - origin(&bones[14])).unit();
    let front0 = up.cross(side0).unit();
    if !front0.length().is_finite() || front0.length() < 0.9 {
        return false;
    }
    let weight = smooth((p - 0.07) / 0.075);
    let walk = smooth((p - 0.11) / 0.21);
    let sit = smooth((p - 0.36) / 0.18);
    let pull = smooth((p - 0.215) / 0.06) * smooth((0.405 - p) / 0.075);
    let duck = smooth((p - 0.31) / 0.108) * smooth((0.57 - p) / 0.09);
    let hips = origin(&bones[1]);
    let outward = if exit { smooth((0.36 - p) / 0.11) } else { 0. };
    let yaw = up.dot(front0.cross(toward)).atan2(front0.dot(toward))
        + std::f32::consts::PI * (outward + sit);
    let twist = turn(up, yaw * weight, hips, hips);
    let front = vector(&twist, front0);
    let side = front.cross(up);
    for i in (0..25).chain(32..BONES) {
        apply(skin, &mut bones, i, &twist);
    }
    let spine = origin(&bones[2]);
    let lean = turn(side, -0.56 * duck - 0.13 * pull, spine, spine);
    for i in (2..=16).chain(32..66).chain(68..76).chain(78..BONES) {
        apply(skin, &mut bones, i, &lean);
    }
    // Alternate steps by distance, lift the leading leg across the sill,
    // then fold both calves as the hips lower into the seat.
    let stride = walk * (distance - 1.55).hypot(0.52);
    let cycle = stride * 4.6 + sit * 3.14;
    let walking = smooth(walk * 6.) * smooth((1. - walk) * 5.);
    for n in 0..2 {
        let sign = 1. - 2. * n as f32;
        let arm = 10 + 4 * n;
        let fingers = 49 - 17 * n;
        let twist = 70 + 3 * n;
        let leg = 17 + 4 * n;
        let outward = side * sign;
        let step = sign * cycle.sin() * walking;
        let lift = (sign * cycle.cos()).max(0.) * walking;
        let knee = if n == 0 {
            smooth((p - 0.33) / 0.105)
        } else {
            smooth((p - 0.435) / 0.098)
        };
        let extend = if n == 0 { pull } else { 0. };
        let reach = outward * 0.12 - up * (1. - 0.72 * extend)
            + front * (0.88 * extend - 0.39 * step + sit * 0.4);
        let forearm = front * (0.33 + 0.75 * extend - 0.28 * step + sit)
            - up * (0.92 - 0.87 * extend - 0.71 * sit);
        let thigh = front * (0.46 * step + 0.32 * lift + knee) + outward * (0.09 + 0.15 * duck)
            - up * (1. - 0.85 * knee);
        let calf = up * (-0.97) + front * (0.24 * step - 0.65 * lift - 0.44 * duck + 0.15 * sit);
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
    }
    true
}
