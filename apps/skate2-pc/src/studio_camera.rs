//! Live front-end shots. Rotate the native lens into a new camera basis.
use skate2_core::ui::main_menu::Frame;
type Vec3 = [f32; 3];
pub(super) fn focus(scene: usize) -> Vec3 {
    match scene {
        1 => [887.0, -58.2, 912.0],
        2 => [786.05, -58.45, 882.47],
        _ => [954.32, -58.20, 921.55],
    }
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(super) fn view(scene: usize, t: f32, frame: &Frame) -> ([f32; 16], [f32; 16]) {
    let anchor = focus(scene);
    let (yaw, pitch, radius, height) = match scene {
        // Keep the towers in frame. Farther south the front-end scene
        // ends before the terrain beneath the mountain backdrop.
        1 => (-1.61 - 0.12 * (t * 0.11).cos(), -0.24, 9., 41.),
        2 => (0.52 + 0.68 * (t * 0.072).sin(), -0.16, 3., 2.5),
        _ => (-1.34 + 0.58 * (t * 0.069).sin(), -0.20, 4., 4.5),
    };
    let (s, c) = yaw.sin_cos();
    let (p, q) = (pitch as f32).sin_cos();
    let mut camera = frame.camera;
    let m = frame.clip;
    let basis: [Vec3; 3] = std::array::from_fn(|j| std::array::from_fn(|i| camera[4 * j + i]));
    let sign = dot(basis[2], [m[3], m[7], m[11]]).signum();
    let axes = [
        [sign * c, 0., -sign * s],
        [-s * p, q, -c * p],
        [sign * s * q, sign * p, sign * c * q],
    ];
    let eye = [
        anchor[0] - radius * s,
        anchor[1] + height + 0.38 * (t * 0.18).sin(),
        anchor[2] - radius * c,
    ];
    let old = [camera[12], camera[13], camera[14]];
    let mut clip = m;
    for r in 0..4 {
        let a = [m[r], m[4 + r], m[8 + r]];
        let b: Vec3 = std::array::from_fn(|i| (0..3).map(|j| axes[j][i] * dot(a, basis[j])).sum());
        for j in 0..3 {
            clip[r + 4 * j] = b[j];
        }
        clip[12 + r] = m[12 + r] + dot(old, a) - dot(eye, b);
    }
    for i in 0..3 {
        camera[4 * i..4 * i + 3].copy_from_slice(&axes[i]);
    }
    camera[12..15].copy_from_slice(&eye);
    (camera, clip)
}
