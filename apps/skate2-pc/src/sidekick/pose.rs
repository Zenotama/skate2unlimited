use std::ops::{Add, Mul, Sub};

// Share the existing skin-space matrix and joint helpers with the travel overlay.
#[path = "../flight_pose.rs"]
pub(crate) mod flight;

pub const BONES: usize = 148;
pub const HANDSET_SCALE: f32 = 1.24;
pub type Matrix = [f32; 16];
const HAND_JOINTS: usize = 17;
const HAND_PARENTS: [Option<usize>; HAND_JOINTS] = [
    None,
    Some(0),
    Some(1),
    None,
    Some(3),
    Some(4),
    None,
    Some(6),
    Some(7),
    None,
    Some(9),
    Some(10),
    Some(11),
    None,
    Some(13),
    Some(14),
    Some(15),
];
pub type HandGrip = [[f32; 4]; HAND_JOINTS];

#[derive(Clone, Copy, Debug, Default)]
struct Vec3(f32, f32, f32);

impl Add for Vec3 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Mul<f32> for Vec3 {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        Self(self.0 * k, self.1 * k, self.2 * k)
    }
}
impl Vec3 {
    fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    fn cross(self, b: Self) -> Self {
        Self(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    fn unit(self) -> Self {
        self * self.length().max(0.000_001).recip()
    }
    fn lerp(self, b: Self, t: f32) -> Self {
        self + (b - self) * t
    }
    fn array(self) -> [f32; 3] {
        [self.0, self.1, self.2]
    }
}

fn lane(m: &Matrix, col: usize) -> Vec3 {
    Vec3(m[4 * col], m[4 * col + 1], m[4 * col + 2])
}
fn origin(m: &Matrix) -> Vec3 {
    lane(m, 3)
}
fn matrix(x: Vec3, y: Vec3, z: Vec3, p: Vec3) -> Matrix {
    [
        x.0, x.1, x.2, 0., y.0, y.1, y.2, 0., z.0, z.1, z.2, 0., p.0, p.1, p.2, 1.,
    ]
}
fn vector(m: &Matrix, a: Vec3) -> Vec3 {
    lane(m, 0) * a.0 + lane(m, 1) * a.1 + lane(m, 2) * a.2
}
pub fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    matrix(
        vector(a, lane(b, 0)),
        vector(a, lane(b, 1)),
        vector(a, lane(b, 2)),
        vector(a, origin(b)) + origin(a),
    )
}
fn inverse(m: &Matrix) -> Matrix {
    let (x, y, z) = (lane(m, 0), lane(m, 1), lane(m, 2));
    let scale = x.dot(y.cross(z)).recip();
    let (a, b, c) = (y.cross(z) * scale, z.cross(x) * scale, x.cross(y) * scale);
    let p = origin(m);
    matrix(
        Vec3(a.0, b.0, c.0),
        Vec3(a.1, b.1, c.1),
        Vec3(a.2, b.2, c.2),
        Vec3(-a.dot(p), -b.dot(p), -c.dot(p)),
    )
}

fn turn(axis: Vec3, angle: f32, from: Vec3, to: Vec3) -> Matrix {
    let (sin, cos) = angle.sin_cos();
    let rotate = |v: Vec3| v * cos + axis.cross(v) * sin + axis * (axis.dot(v) * (1. - cos));
    matrix(
        rotate(Vec3(1., 0., 0.)),
        rotate(Vec3(0., 1., 0.)),
        rotate(Vec3(0., 0., 1.)),
        to - rotate(from),
    )
}

fn align(from: Vec3, to: Vec3, at: Vec3, new_at: Vec3, weight: f32, fallback: Vec3) -> Matrix {
    let (a, b) = (from.unit(), to.unit());
    let cross = a.cross(b);
    let sine = cross.length();
    let axis = if sine > 0.0001 {
        cross * sine.recip()
    } else {
        a.cross(fallback).unit()
    };
    turn(axis, sine.atan2(a.dot(b)) * weight, at, new_at)
}

pub fn smooth(v: f32) -> f32 {
    let t = v.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

struct Arm {
    upper: usize,
    elbow: usize,
    wrist: usize,
    thumb: usize,
    reparented_hand: usize,
}

const RIGHT: Arm = Arm {
    upper: 10,
    elbow: 11,
    wrist: 12,
    thumb: 49,
    reparented_hand: 68,
};
const LEFT: Arm = Arm {
    upper: 14,
    elbow: 15,
    wrist: 16,
    thumb: 32,
    reparented_hand: 69,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoardHand {
    Neither,
    Left,
    Right,
    Both,
}

pub struct PhonePose {
    pub base: Matrix,
    pub screen: Matrix,
    pub board_hand: BoardHand,
    pub visible: bool,
}

fn board_distance_squared(p: Vec3, board: &Matrix) -> f32 {
    let rel = p - origin(board);
    let width = lane(board, 0).unit();
    let length = lane(board, 2).unit();
    let p = rel
        - width * rel.dot(width).clamp(-0.112, 0.112)
        - length * rel.dot(length).clamp(-0.40, 0.40);
    p.dot(p)
}

fn palm(bones: &[Matrix; BONES], arm: &Arm) -> Vec3 {
    origin(&bones[arm.wrist]).lerp(origin(&bones[arm.thumb + 6]), 0.67)
}

fn hands(bones: &[Matrix; BONES], previous: BoardHand) -> BoardHand {
    let close = |arm, held| {
        let distance = if held { 0.128 } else { 0.092 };
        board_distance_squared(palm(bones, arm), &bones[25]) < distance * distance
    };
    match (
        close(&LEFT, matches!(previous, BoardHand::Left | BoardHand::Both)),
        close(
            &RIGHT,
            matches!(previous, BoardHand::Right | BoardHand::Both),
        ),
    ) {
        (true, true) => BoardHand::Both,
        (true, false) => BoardHand::Left,
        (false, true) => BoardHand::Right,
        _ => BoardHand::Neither,
    }
}

fn apply(skin: &mut [Matrix; BONES], bones: &mut [Matrix; BONES], bone: usize, delta: &Matrix) {
    skin[bone] = multiply(delta, &skin[bone]);
    bones[bone] = multiply(delta, &bones[bone]);
}

fn align_axes(from: &Matrix, x: Vec3, z: Vec3, position: Vec3, weight: f32) -> Matrix {
    let first = lane(from, 0);
    let swing = align(first, x, origin(from), position, weight, z);
    let axis = vector(&swing, first).unit();
    let current = vector(&swing, lane(from, 2));
    let current = (current - axis * current.dot(axis)).unit();
    let target = (z - axis * z.dot(axis)).unit();
    let angle = axis.dot(current.cross(target)).atan2(current.dot(target));
    multiply(&turn(axis, angle * weight, position, position), &swing)
}

fn quaternion_rotation([x, y, z, w]: [f32; 4]) -> Matrix {
    let q = Vec3(x, y, z);
    let rotate = |v| v + q.cross(q.cross(v) + v * w) * 2.;
    matrix(
        rotate(Vec3(1., 0., 0.)),
        rotate(Vec3(0., 1., 0.)),
        rotate(Vec3(0., 0., 1.)),
        Vec3::default(),
    )
}

fn reach(
    skin: &mut [Matrix; BONES],
    bones: &mut [Matrix; BONES],
    arm: &Arm,
    wrist: Vec3,
    hand_x: Vec3,
    hand_z: Vec3,
    pole: Vec3,
    up: Vec3,
    weight: f32,
    grip_extension: f32,
) {
    if weight <= 0. {
        return;
    }
    let (shoulder, elbow, hand) = (
        origin(&bones[arm.upper]),
        origin(&bones[arm.elbow]),
        origin(&bones[arm.wrist]),
    );
    let upper = (elbow - shoulder).length();
    let lower = (hand - elbow).length();
    if upper < 0.05 || lower < 0.05 {
        return;
    }
    // A rigid grip continues the lower arm to the prop's centre. Solve
    // to that point, then move back to the wrist along the same line.
    let lower = lower + grip_extension;
    let reach = hand.lerp(wrist, weight) - shoulder;
    let distance = reach
        .length()
        .clamp((upper - lower).abs() + 0.003, upper + lower - 0.003);
    let direction = reach.unit();
    let current = elbow - shoulder;
    let old_bend = (current - direction * current.dot(direction)).unit();
    let new_bend = (pole - direction * pole.dot(direction)).unit();
    let bend = old_bend.lerp(new_bend, weight).unit();
    let projection = (upper * upper + distance * distance - lower * lower) / (2. * distance);
    let side = (upper * upper - projection * projection).max(0.).sqrt();
    let new_elbow = shoulder + direction * projection + bend * side;
    let tip = shoulder + direction * distance;
    let new_hand = if grip_extension == 0. {
        tip
    } else {
        tip - (tip - new_elbow).unit() * grip_extension
    };
    let deltas = [
        align(
            elbow - shoulder,
            new_elbow - shoulder,
            shoulder,
            shoulder,
            1.,
            up,
        ),
        align(hand - elbow, new_hand - new_elbow, elbow, new_elbow, 1., up),
        align_axes(&bones[arm.wrist], hand_x, hand_z, new_hand, weight),
    ];
    for (bone, delta) in [arm.upper, arm.elbow, arm.wrist].into_iter().zip(&deltas) {
        apply(skin, bones, bone, delta);
    }
    for bone in (arm.thumb..=arm.thumb + 16).chain(std::iter::once(arm.reparented_hand)) {
        apply(skin, bones, bone, &deltas[2]);
    }
    let twist = if arm.upper == RIGHT.upper { 70 } else { 73 };
    apply(skin, bones, twist, &deltas[0]);
    apply(skin, bones, twist + 1, &deltas[1]);
    apply(skin, bones, twist + 2, &deltas[1]);
}

fn pose_fingers(
    skin: &mut [Matrix; BONES],
    bones: &mut [Matrix; BONES],
    inverse_bind: &[Matrix; BONES],
    arm: &Arm,
    grip: &HandGrip,
    weight: f32,
) {
    let stock: [Matrix; HAND_JOINTS] = std::array::from_fn(|i| bones[arm.thumb + i]);
    for (joint, parent) in HAND_PARENTS.into_iter().enumerate() {
        let bone = arm.thumb + joint;
        let before_parent = parent.map_or(bones[arm.wrist], |p| stock[p]);
        let parent = parent.map_or(arm.wrist, |p| arm.thumb + p);
        let local = multiply(&inverse(&before_parent), &stock[joint]);
        let bind = multiply(&inverse_bind[parent], &inverse(&inverse_bind[bone]));
        let authored = multiply(&bind, &quaternion_rotation(grip[joint]));
        let delta = align_axes(
            &local,
            lane(&authored, 0),
            lane(&authored, 2),
            origin(&local),
            weight,
        );
        // The rig retains all joint offsets and scales. The authored pose supplies local rotations.
        bones[bone] = multiply(&bones[parent], &multiply(&delta, &local));
        skin[bone] = multiply(&bones[bone], &inverse_bind[bone]);
    }
}

/// Correct the stock drink reach after skater proportions have been applied.
/// The can centre is recomputed from the solved wrist, including at full reach.
pub(super) fn drink(
    skin: &mut [Matrix; BONES],
    inverse_bind: &[Matrix; BONES],
    action: skate2_core::world_interactions::Snapshot,
    grips: Option<&[HandGrip; 2]>,
) -> Option<Matrix> {
    let mut bones = std::array::from_fn(|i| multiply(&skin[i], &inverse(&inverse_bind[i])));
    let arm = if action.left { &LEFT } else { &RIGHT };
    let sign = if action.left { -1. } else { 1. };
    let side = (origin(&bones[10]) - origin(&bones[14])).unit();
    let front = (origin(&bones[5]) - origin(&bones[1])).cross(side).unit();
    let up = side.cross(front).unit();
    if front.length() < 0.99 || up.length() < 0.99 {
        return None;
    }
    let sip = action.sip();
    let y = (up * (1. - sip * 0.8) - front * sip).unit();
    let z = side.cross(y).unit();
    let x = y.cross(z).unit();
    let hand = origin(&bones[arm.wrist]);
    let mouth = origin(&bones[8]) + front * 0.104 - up * 0.024;
    let weight = smooth(
        f32::from(
            action
                .tick
                .saturating_sub(skate2_core::world_interactions::COLLECT),
        ) / 8.,
    );
    // Let the forearm point into the grip. A fixed chest-forward hand axis
    // folds the wrist back when the elbow comes under the raised can.
    let inward = side * (-sign * 0.039);
    let rim = y * 0.059;
    let pole = side * (sign * 0.50) - up;
    let target = hand.lerp(mouth - rim - inward, sip);
    let grip = bones[arm.wrist];
    reach(
        skin,
        &mut bones,
        arm,
        target,
        lane(&grip, 0),
        lane(&grip, 2),
        pole,
        up,
        weight,
        0.08 * sip,
    );
    let wrist = origin(&bones[arm.wrist]);
    let axis = (wrist - origin(&bones[arm.elbow])).unit();
    if axis.length() < 0.99 {
        return None;
    }
    let offset = axis * 0.08 + inward;
    // Keep the thumb toward the rim as the can tips. Project onto the
    // plane of the palm so the grip stays stable at full flexion.
    let thumb = y - axis * y.dot(axis);
    let roll = if thumb.length() > 0.12 {
        thumb.unit() * -sign
    } else {
        lane(&bones[arm.wrist], 2)
    };
    let delta = align_axes(&bones[arm.wrist], axis, roll, wrist, weight);
    for bone in std::iter::once(arm.wrist)
        .chain(arm.thumb..=arm.thumb + 16)
        .chain(std::iter::once(arm.reparented_hand))
    {
        apply(skin, &mut bones, bone, &delta);
    }
    if let Some(poses) = grips {
        pose_fingers(
            skin,
            &mut bones,
            inverse_bind,
            arm,
            &poses[usize::from(!action.left)],
            weight,
        );
    }
    let center = wrist + offset;
    let transform = matrix(x, y, z, center);
    transform.iter().all(|v| v.is_finite()).then_some(transform)
}

pub(super) fn tug(
    skin: &mut [Matrix; BONES],
    inverse_bind: &[Matrix; BONES],
    pose: crate::pants_drop::Pose,
) -> bool {
    let mut bones = std::array::from_fn(|i| multiply(&skin[i], &inverse(&inverse_bind[i])));
    let hip = origin(&bones[1]);
    let side = (origin(&bones[10]) - origin(&bones[14])).unit();
    let front = (origin(&bones[5]) - hip).unit().cross(side).unit();
    let up = side.cross(front);
    if !up.length().is_finite() || up.length() < 0.9 { return false; }

    // Follow the existing lean and keep the feet and board on their original trajectory.
    let held = hands(&bones, BoardHand::Neither);
    let at = origin(&bones[2]);
    let pitch = if pose.raising { 0.22 + 0.84 * pose.depth } else { 0.16 };
    let delta = turn(side, -pose.reach * pitch, at, at);
    for i in 2..BONES {
        if i >= 78 || matches!(i, 2..=16 | 32..=65 | 68..=75) {
            apply(skin, &mut bones, i, &delta);
        }
    }
    for (arm, sign, busy) in [(&LEFT, -1., BoardHand::Left), (&RIGHT, 1., BoardHand::Right)] {
        if held == busy || held == BoardHand::Both { continue; }
        let amount = if pose.raising { 0.38 } else { 0.19 };
        let wrist = hip + side * (sign * 0.16) + front * 0.12 - up * (amount * pose.depth - 0.05);
        let axis = (front * 0.28 - up).unit();
        let palm = axis.cross(side).unit() * sign;
        reach(
            skin,
            &mut bones,
            arm,
            wrist,
            axis,
            palm,
            side * (sign * 0.55) - up * 0.65 - front * 0.35,
            up,
            pose.reach,
            0.,
        );
    }
    true
}

pub fn gesture(
    skin: &mut [Matrix; BONES],
    inverse_bind: &[Matrix; BONES],
    phase: f32,
    previous: BoardHand,
    grips: Option<&[HandGrip; 2]>,
    tap:f32,
) -> Option<PhonePose> {
    let mut bones =
        std::array::from_fn(|index| multiply(&skin[index], &inverse(&inverse_bind[index])));
    let hip = origin(&bones[1]);
    let chest = origin(&bones[5]);
    let head = origin(&bones[8]);
    let side = (origin(&bones[10]) - origin(&bones[14])).unit();
    let rise = (chest - hip).unit();
    let front = rise.cross(side).unit();
    let up = side.cross(front).unit();
    if !front.length().is_finite() || front.length() < 0.9 || (chest - hip).length() < 0.1 {
        return None;
    }

    let board_hand = hands(&bones, previous);
    let two_handed = board_hand == BoardHand::Neither;
    let left_primary = board_hand == BoardHand::Right;
    let side_sign = if left_primary { -1. } else { 1. };
    let primary = if left_primary { &LEFT } else { &RIGHT };
    let weight = smooth(phase / 0.35);
    let lifted = smooth((phase - 0.16) / 0.72);
    let pocket = hip + side * (0.19 * side_sign) - up * 0.07 + front * 0.09;
    let center =
        chest - up * 0.10 + front * 0.34 + side * if two_handed { 0. } else { side_sign * 0.12 };
    let phone_at = pocket.lerp(center, lifted);
    let phone_y = (front * 0.75 + up * 0.66).unit();
    let phone_x = side;
    let phone_z = phone_x.cross(phone_y).unit();
    // The mirrored grips put the wrist below and outside the shell.
    let wrist_offset = |sign: f32| phone_x * (sign * 0.116) - phone_y * 0.110 - phone_z * 0.018;

    let reach_for_phone = |skin: &mut [Matrix; BONES],
                           bones: &mut [Matrix; BONES],
                           arm: &Arm,
                           sign,
                           center,
                           blend| {
        let wrist = center + wrist_offset(sign);
        let hand_x = (phone_x * (-sign * 0.44) + phone_y - phone_z * 0.13).unit();
        let thumb = phone_x * (-sign * 0.40) + phone_z;
        let hand_z = (thumb - hand_x * thumb.dot(hand_x)).unit() * -sign;
        reach(
            skin,
            bones,
            arm,
            wrist,
            hand_x,
            hand_z,
            side * (sign * 0.45) - up * 0.90,
            up,
            blend,
            0.,
        );
    };
    let mut pos = phone_at;
    if board_hand != BoardHand::Both {
        reach_for_phone(skin, &mut bones, primary, side_sign, phone_at, weight);
        pos = origin(&bones[primary.wrist]) - wrist_offset(side_sign);
        if two_handed {
            reach_for_phone(skin, &mut bones, &LEFT, -1., pos, lifted);
        }
        let down = (pos - head).unit();
        let look = (front + down * 0.8).unit();
        let tilt = align(front, look, head, head, lifted * 0.84, up);
        for bone in std::iter::once(8).chain(78..BONES) {
            apply(skin, &mut bones, bone, &tilt);
        }
        if let Some(grips) = grips {
            let grip_weight = smooth((phase - 0.22) / 0.48);
            pose_fingers(
                skin,
                &mut bones,
                inverse_bind,
                primary,
                &grips[usize::from(!left_primary)],
                grip_weight,
            );
            if two_handed {
                pose_fingers(
                    skin,
                    &mut bones,
                    inverse_bind,
                    &LEFT,
                    &grips[0],
                    grip_weight * lifted,
                );
            }
        }
    }
    if tap>0. && board_hand!=BoardHand::Both {
        let joint=primary.thumb;
        let pivot=origin(&bones[joint]);
        let tip=origin(&bones[joint+2]);
        let press=align(tip-pivot,tip-pivot-phone_z*0.013,pivot,pivot,tap*lifted,phone_x);
        for i in joint..=joint+2 {apply(skin,&mut bones,i,&press);}
    }
    let base = matrix(
        phone_x * HANDSET_SCALE,
        phone_y * HANDSET_SCALE,
        phone_z * HANDSET_SCALE,
        pos,
    );
    let pivot = Vec3(0., 0.016, 0.);
    let sway = smooth((phase - 0.49) / 0.42);
    let screen = multiply(
        &base,
        &turn(
            Vec3(0., 0., 1.),
            std::f32::consts::PI * (1. - sway),
            pivot,
            pivot,
        ),
    );
    let visible = phase > 0.3 && board_hand != BoardHand::Both;
    Some(PhonePose {
        base,
        screen,
        board_hand,
        visible,
    })
}

#[derive(Clone, Copy)]
pub enum InspectionAngle {
    Front,
    Keypad,
    Shoulder,
}

pub fn inspection_camera(
    skin: &[Matrix; BONES],
    inverse_bind: &[Matrix; BONES],
    world: &Matrix,
    [near, far]: [f32; 2],
    angle: InspectionAngle,
) -> (Matrix, [[f32; 3]; 4]) {
    let bone = |index: usize| {
        origin(&multiply(
            world,
            &multiply(&skin[index], &inverse(&inverse_bind[index])),
        ))
    };
    let chest = bone(5);
    let right = (bone(10) - bone(14)).unit();
    let forward = (chest - bone(1)).unit().cross(right).unit();
    let up = right.cross(forward).unit();
    let (target, location) = match angle {
        InspectionAngle::Front => {
            let focus = chest + forward * 0.15 - up * 0.10;
            (focus, focus + forward * 1.35 - right * 0.16 + up * 0.12)
        }
        InspectionAngle::Shoulder => {
            let focus=chest+forward*0.34-up*0.10;
            (focus,focus-forward*0.42+right*0.51+up*0.32)
        }
        InspectionAngle::Keypad => {
            let focus = chest + forward * 0.32 - up * 0.13;
            (focus, focus + forward * 0.13 + up * 0.77 + right * 0.11)
        }
    };
    let aim = (target - location).unit();
    let camera_right = aim.cross(up).unit();
    let camera_up = camera_right.cross(aim).unit();
    let camera = inverse(&matrix(camera_right, camera_up, aim, location));
    let depth = far / (far - near);
    let projection = [
        1.25,
        0.,
        0.,
        0.,
        0.,
        2.22,
        0.,
        0.,
        0.,
        0.,
        depth,
        1.,
        0.,
        0.,
        -near * depth,
        0.,
    ];
    (
        multiply_projective(&projection, &camera),
        [
            location.array(),
            (camera_right * -1.).array(),
            camera_up.array(),
            aim.array(),
        ],
    )
}

fn multiply_projective(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|i| {
        let (col, row) = (i / 4, i % 4);
        (0..4).map(|j| a[4 * j + row] * b[4 * col + j]).sum()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn translated(x: f32, y: f32, z: f32) -> Matrix {
        matrix(
            Vec3(1., 0., 0.),
            Vec3(0., 1., 0.),
            Vec3(0., 0., 1.),
            Vec3(x, y, z),
        )
    }

    #[test]
    fn vending_grip_follows_the_forearm_and_rim_reaches_the_mouth() {
        use skate2_core::world_interactions::{COLLECT, DISCARD, Snapshot};
        let bind = [translated(0., 0., 0.); BONES];
        for (arm, sign) in [(&RIGHT, -1.), (&LEFT, 1.)] {
            let mut rest = bind;
            rest[5] = translated(0., 0.43, 0.);
            rest[8] = translated(0., 0.65, 0.);
            rest[10] = translated(-0.19, 0.41, 0.);
            rest[14] = translated(0.19, 0.41, 0.);
            rest[arm.elbow] = translated(sign * 0.23, 0.135, 0.10);
            rest[arm.wrist] = translated(sign * 0.19, 0.24, 0.32);
            for tick in COLLECT..DISCARD {
                let action = Snapshot {
                    tick,
                    machine: 1,
                    left: sign > 0.,
                    loose: None,
                };
                let mut skin = rest;
                let can = drink(&mut skin, &bind, action, None).unwrap();
                let wrist = origin(&skin[arm.wrist]);
                let forearm = (wrist - origin(&skin[arm.elbow])).unit();
                if tick >= COLLECT + 8 {
                    assert!(lane(&skin[arm.wrist], 0).dot(forearm) > 0.97);
                }
                assert!((origin(&can) - wrist).length() < 0.125);
                if action.sip() > 0.99 {
                    let rim = origin(&can) + lane(&can, 1) * 0.059;
                    assert!((rim - Vec3(0., 0.626, 0.104)).length() < 0.02);
                }
            }
        }
    }

    #[test]
    fn a_deck_hand_and_the_lower_body_keep_their_stock_matrices() {
        let bind = [translated(0., 0., 0.); BONES];
        let mut stock = bind;
        stock[5] = translated(0., 0.43, 0.);
        stock[8] = translated(0., 0.61, 0.);
        for (arm, side) in [(&LEFT, 1.), (&RIGHT, -1.)] {
            stock[arm.upper] = translated(side * 0.19, 0.41, 0.);
            stock[arm.elbow] = translated(side * 0.23, 0.18, 0.035);
            stock[arm.wrist] = translated(side * 0.25, -0.04, 0.06);
            for (digit, finger_z) in [(0, 0.10), (3, 0.08), (6, 0.06), (10, 0.04), (14, 0.02)] {
                for joint in 0..3 {
                    stock[arm.thumb + digit + joint] =
                        translated(side * 0.25, -0.11 - 0.025 * joint as f32, finger_z);
                }
            }
        }
        for (board_x, deck_hand, free) in [
            (0.25, BoardHand::Left, &RIGHT),
            (-0.25, BoardHand::Right, &LEFT),
            (0., BoardHand::Neither, &RIGHT),
        ] {
            stock[25] = translated(board_x, if board_x == 0. { -0.9 } else { -0.12 }, 0.06);
            let mut pose = stock;
            let phone = gesture(&mut pose, &bind, 1., BoardHand::Neither, None,0.).unwrap();
            assert_eq!(phone.board_hand, deck_hand);
            assert!(phone.visible);
            assert_eq!(&pose[..6], &stock[..6]);
            assert_eq!(&pose[17..32], &stock[17..32]);
            assert_ne!(pose[8], stock[8]);
            assert_ne!(pose[free.wrist], stock[free.wrist]);
            match deck_hand {
                BoardHand::Left => assert_eq!(&pose[13..17], &stock[13..17]),
                BoardHand::Right => assert_eq!(&pose[9..13], &stock[9..13]),
                BoardHand::Neither => {
                    assert_ne!(pose[LEFT.wrist], stock[LEFT.wrist]);
                    let posed_side = lane(&phone.base, 0).unit();
                    let wrists = origin(&pose[RIGHT.wrist]) - origin(&pose[LEFT.wrist]);
                    assert!(wrists.dot(posed_side) > 0.20);
                }
                BoardHand::Both => unreachable!(),
            }
        }
    }

    #[test]
    fn local_grip_rotations_keep_finger_lengths_and_wrist_placement() {
        let mut stock = [translated(0., 0., 0.); BONES];
        for (joint, parent) in HAND_PARENTS.into_iter().enumerate() {
            let offset = Vec3(0.03, 0., 0.);
            let point = parent.map_or(Vec3(0.06, 0., joint as f32 * 0.004), |p| {
                origin(&stock[LEFT.thumb + p]) + offset
            });
            stock[LEFT.thumb + joint][12..15].copy_from_slice(&point.array());
        }
        let inverse_bind = stock.map(|bone| inverse(&bone));
        let mut bones = stock;
        let mut skin = [translated(0., 0., 0.); BONES];
        let grip = [[0., 0., 0.26, (1. - 0.26_f32.powi(2)).sqrt()]; HAND_JOINTS];
        pose_fingers(&mut skin, &mut bones, &inverse_bind, &LEFT, &grip, 1.);
        assert_eq!(bones[LEFT.wrist], stock[LEFT.wrist]);
        assert_ne!(bones[LEFT.thumb + 2], stock[LEFT.thumb + 2]);
        for (joint, parent) in HAND_PARENTS.into_iter().enumerate() {
            let p = parent.map_or(LEFT.wrist, |p| p + LEFT.thumb);
            let bone = joint + LEFT.thumb;
            let before = (origin(&stock[bone]) - origin(&stock[p])).length();
            let after = (origin(&bones[bone]) - origin(&bones[p])).length();
            assert!((before - after).abs() < 0.00001);
        }
    }
}
