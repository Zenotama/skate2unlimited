//! Live front-end shots. Rotate the native lens into a new camera basis.
use skate2_core::ui::main_menu::Frame;
type Vec3 = [f32; 3];
pub(super) type Destination = (String, Option<u64>, [f32; 16]);
pub(super) struct Shot {
    pub focus: Vec3,
    pub world: String,
    pub render: Option<u64>,
    yaw: f32,
}
pub(super) fn choices(mode: usize, locations: Vec<Destination>) -> Vec<Shot> {
    // Diagnostic captures may pin a mounted district without changing saves.
    let requested = std::env::var("SKATE2_DIAGNOSTIC_STUDIO_WORLD").ok();
    let mut groups = std::collections::BTreeMap::new();
    // Native San Van is mounted separately from the legacy city archive.
    let one = skate2_core::skate1::linked();
    let native = one.iter().flat_map(|data| data.district.spots.iter().map(|spot|
        (skate2_core::skate1::SPEC.stream.to_owned(), Some(data.district.render_location), spot.transform)));
    for (world, render, m) in locations.into_iter().chain(native) {
        if requested
            .as_ref()
            .is_some_and(|name| !world.eq_ignore_ascii_case(name))
        {
            continue;
        }
        let base = world.eq_ignore_ascii_case("BAM");
        if (mode == 1 && !base) || (mode == 2 && base)
            || (mode == 3 && !skate2_core::skate1_city::is_city(&world))
            || (mode == 4 && (!skate2_core::skate3::is_district_world(&world) || skate2_core::skate1::is_world(&world)))
            || !m.iter().all(|v| v.is_finite()) {
            continue;
        }
        let focus = [m[12], m[13], m[14]];
        if dot(focus, focus) < 1. {
            continue;
        }
        // The San Van spawn backs the orbit into a bright wall.
        if skate2_core::skate1::is_world(&world)
            && (focus[0] - 326.09).abs() < 1.
            && (focus[2] - 1190.02).abs() < 1.
        {
            continue;
        }
        // The Industrial pier points out of the loaded district, exposing
        // a flat clear colour beyond the boat. Only skip this menu shot.
        if world.eq_ignore_ascii_case("DIST_Industrial")
            && (focus[0] + 440.58).abs() < 1.
            && (focus[2] - 36.45).abs() < 1.
        {
            continue;
        }
        groups
            .entry(world.clone())
            .or_insert_with(Vec::new)
            .push(Shot {
                focus,
                world,
                render,
                yaw: m[8].atan2(m[10]),
            });
    }
    let mut seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize % n
    };
    let mut worlds: Vec<_> = groups.into_values().collect();
    let mut shots = Vec::new();
    while !worlds.is_empty() && shots.len() < 4 {
        let mut spots = worlds.swap_remove(pick(worlds.len()));
        shots.push(spots.swap_remove(pick(spots.len())));
    }
    // Keep a known native shot if a pack isn't mounted or has no usable tiles.
    shots.push(Shot {
        focus: [954.32, -58.20, 921.55],
        world: "BAM".into(),
        render: None,
        yaw: -1.34,
    });
    shots
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(super) fn view(scene: &Shot, t: f32, frame: &Frame) -> ([f32; 16], [f32; 16]) {
    let anchor = scene.focus;
    // Stay close to the authored spawn so indoor shots stay inside walls.
    let (yaw, pitch, radius, height) = (scene.yaw + 0.46 * (t * 0.085).sin(), -0.13, 0.35, 1.85);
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
        anchor[1] + height + 0.12 * (t * 0.18).sin(),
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
