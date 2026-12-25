//! Re-pose only the presented passenger. The simulation, carried board
//! and streaming handoff remain owned by the normal travel system.
use super::{BONES, Matrix, Vec3, align, apply, inverse, multiply, origin, smooth, turn, vector};

pub(crate) fn board(
    skin: &mut [Matrix; BONES],
    bind: &[Matrix; BONES],
    world: &Matrix,
    ([x, y, z], p, distance, exit, right): ([f32; 3], f32, f32, bool, bool),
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
    let t = ((p - 0.21) / 0.34).clamp(0., 1.);
    if let Some(dirs) = frame(
        2 * usize::from(exit) + usize::from(right),
        if exit { 1. - t } else { t },
    ) {
        retarget(
            skin,
            &mut bones,
            dirs,
            side,
            up,
            front,
            smooth(t * 5.),
            true,
        );
    }
    true
}

fn frame(id: usize, phase: f32) -> Option<[[f32; 3]; 9]> {
    let clip = skate2_core::stilwater::pack()?.clips.get(id)?;
    let t = phase.clamp(0., 1.) * (clip.len() - 1) as f32;
    let a = t as usize;
    let b = (a + 1).min(clip.len() - 1);
    Some(std::array::from_fn(|i| {
        std::array::from_fn(|j| clip[a][i][j] + (clip[b][i][j] - clip[a][i][j]) * t.fract())
    }))
}

// The donor's pelvis heading is removed in the converter. Reconstruct directions
// in the receiving frame so the live board and the taxi path keep their heading.
fn retarget(
    skin: &mut [Matrix; BONES],
    bones: &mut [Matrix; BONES],
    dirs: [[f32; 3]; 9],
    side: Vec3,
    up: Vec3,
    front: Vec3,
    w: f32,
    legs: bool,
) {
    let axis = |[x, y, z]: [f32; 3]| side * x + up * y + front * z;
    let at = origin(&bones[2]);
    let lean = align(origin(&bones[7]) - at, axis(dirs[0]), at, at, w, front);
    for i in (2..=16).chain(32..66).chain(68..76).chain(78..BONES) {
        apply(skin, bones, i, &lean);
    }
    for n in 0..2 {
        let arm = 10 + 4 * n;
        let leg = 17 + 4 * n;
        let fingers = 49 - 17 * n;
        let twist = 70 + 3 * n;
        let first = 1 + 4 * (1 - n);
        for (k, joint) in [arm, arm + 1, leg, leg + 1]
            .into_iter()
            .enumerate()
            .take(if legs { 4 } else { 2 })
        {
            let at = origin(&bones[joint]);
            let source = origin(&bones[joint + 1]) - at;
            let target = axis(dirs[first + k]);
            if source.length() < 0.001 || target.length() < 0.01 {
                continue;
            }
            let delta = align(source, target, at, at, w, front);
            if k < 2 {
                for i in (joint..=arm + 2)
                    .chain(fingers..fingers + 17)
                    .chain([68 + n])
                    .chain(twist + k..twist + 3)
                {
                    apply(skin, bones, i, &delta);
                }
            } else {
                for i in (joint..=leg + 3)
                    .chain([66 + n])
                    .chain((joint == leg).then_some(76 + n))
                {
                    apply(skin, bones, i, &delta);
                }
            }
        }
    }
}

pub(crate) fn social(
    skin: &mut [Matrix; BONES],
    bind: &[Matrix; BONES],
    world: &Matrix,
    id: usize,
    t: f32,
) -> bool {
    let Some(dirs) = frame(4 + id, t) else {
        return false;
    };
    let mut bones = std::array::from_fn(|i| multiply(&skin[i], &inverse(&bind[i])));
    let up = vector(&inverse(world), Vec3(0., 1., 0.)).unit();
    let front = up.cross(origin(&bones[10]) - origin(&bones[14])).unit();
    let side = front.cross(up).unit();
    if !(front.length() > 0.9) {
        return false;
    }
    // Do not add the donor's torso inclination to the existing skating lean.
    // Keep the board stance and limit lumbar extension on upright emotes.
    let mut dirs = dirs;
    dirs[0][2] = dirs[0][2].max(-0.055);
    let w = smooth(t * 9.) * smooth((1. - t) * 7.);
    retarget(skin, &mut bones, dirs, side, up, front, w, false);
    if let Some(clip) = skate2_core::stilwater::pack().and_then(|p| p.hands.get(id)) {
        let frame = t.clamp(0., 1.) * (clip.len() - 1) as f32;
        let a = frame as usize;
        let b = (a + 1).min(clip.len() - 1);
        for n in 0..2 {
            let hand = std::array::from_fn(|j| {
                let i = 15 * (1 - n) + j;
                let v = |[x, y, z]: [f32; 3]| side * x + up * y + front * z;
                v(clip[a][i]).lerp(v(clip[b][i]), frame.fract()).unit()
            });
            pose_hand(skin, &mut bones, n, hand, w);
        }
    }
    true
}

// Preserve Skate's finger lengths and metacarpal offsets. First swing and
// roll the palm using the middle and index knuckles, then flex each digit.
fn pose_hand(
    skin: &mut [Matrix; BONES],
    bones: &mut [Matrix; BONES],
    n: usize,
    hand: [Vec3; 15],
    w: f32,
) {
    let wrist = 12 + 4 * n;
    let root = 49 - 17 * n;
    let at = origin(&bones[wrist]);
    let mid = origin(&bones[root + 6]) - at;
    let swing = align(mid, hand[3], at, at, w, hand[0]);
    let along = vector(&swing, mid).unit();
    let project = |v: Vec3| (v - along * v.dot(along)).unit();
    let across = project(vector(
        &swing,
        origin(&bones[root + 3]) - origin(&bones[root + 14]),
    ));
    let target = project(hand[0] - hand[9]);
    let twist = along.dot(across.cross(target)).atan2(across.dot(target));
    let palm = multiply(&turn(along, twist * w, at, at), &swing);
    for i in (root..root + 17).chain([wrist, 68 + n]) {
        apply(skin, bones, i, &palm);
    }
    for (d, start) in [3, 6, 10, 14, 0].into_iter().enumerate() {
        for k in 0..2 {
            let joint = root + start + k;
            let p = origin(&bones[joint]);
            let delta = align(
                origin(&bones[joint + 1]) - p,
                hand[3 * d + 1 + k],
                p,
                p,
                w,
                along,
            );
            for i in joint..root + start + 3 {
                apply(skin, bones, i, &delta);
            }
        }
    }
}

pub(crate) fn head(palette: &skate2_core::character::palette::CharacterPalette) -> Option<Matrix> {
    let skin = palette.skater_pose()?;
    let bind = &palette.skinning().hierarchy_inverse_bind_pose;
    if bind.len() != BONES || skin.len() != BONES {
        return None;
    }
    // The converted geometry uses Skate 2 model-space bind coordinates.
    // The skin matrix already contains the inverse bind for the head.
    let local = super::matrix(
        Vec3(1., 0., 0.),
        Vec3(0., 1., 0.),
        Vec3(0., 0., 1.),
        Vec3(0., 1.63, 0.),
    );
    Some(multiply(
        &palette.world_transform()?,
        &multiply(&skin[8], &local),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_clips_preserve_limb_lengths_and_gesture_footing() {
        if std::env::var_os("SKATE2_STILWATER").is_none() {
            return;
        }
        let translate = |x, y, z| {
            super::super::matrix(
                Vec3(1., 0., 0.),
                Vec3(0., 1., 0.),
                Vec3(0., 0., 1.),
                Vec3(x, y, z),
            )
        };
        let bind = [translate(0., 0., 0.); BONES];
        let mut source = bind;
        source[5] = translate(0., 0.42, 0.);
        source[7] = translate(0., 0.58, 0.);
        for n in 0..2 {
            let sign = 2. * n as f32 - 1.;
            for (d, offset) in [0, 3, 6, 10, 14].into_iter().enumerate() {
                for k in 0..3 {
                    source[49 - 17 * n + offset + k] =
                        translate(0.19 * sign, -0.21 - 0.03 * k as f32, 0.04 - 0.02 * d as f32);
                }
            }
            for j in 0..3 {
                source[10 + 4 * n + j] = translate(0.19 * sign, 0.42 - j as f32 * 0.27, 0.);
                source[17 + 4 * n + j] = translate(0.09 * sign, -0.43 * j as f32, 0.);
            }
        }
        for id in 0..12 {
            let mut moved = false;
            for step in 1..20 {
                let t = step as f32 / 20.;
                let mut skin = source;
                if id < 4 {
                    assert!(board(
                        &mut skin,
                        &bind,
                        &bind[0],
                        ([1., 0., 0.], 0.21 + t * 0.34, 2.2, id >= 2, id % 2 == 1)
                    ));
                } else {
                    assert!(social(&mut skin, &bind, &bind[0], id - 4, t));
                    for root in [32, 49] {
                        for i in [0, 3, 6, 10, 14] {
                            for j in root + i..root + i + 2 {
                                let delta = origin(&skin[j + 1]) - origin(&skin[j]);
                                assert!((delta.length() - 0.03).abs() < 0.0001);
                            }
                        }
                    }
                    assert_eq!(&skin[17..25], &source[17..25]);
                }
                assert!(skin.iter().flatten().all(|v| v.is_finite()));
                moved |= skin[12] != source[12] || skin[16] != source[16];
                for i in [10, 11, 14, 15, 17, 18, 21, 22] {
                    let length = |m: &[Matrix; BONES]| (origin(&m[i + 1]) - origin(&m[i])).length();
                    assert!((length(&skin) - length(&source)).abs() < 0.0001);
                }
            }
            assert!(moved);
        }
    }
}
