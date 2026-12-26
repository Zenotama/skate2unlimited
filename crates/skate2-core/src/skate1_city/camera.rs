//! Use Skate's tuning in the shared follow-camera shots.
use super::settings::{self, Setting};
use crate::camera_shot::CameraShot;
use skate2_formats::mount::MountedBig;
use std::{collections::BTreeMap, sync::OnceLock};

const SOURCE: &str = r"data\skate1\camera\Default_definitions.lua";
const FIELDS: [&str; 6] = [
    "ArmLength", "LensLength", "DirectionSmoothing", "ElevationSmoothing",
    "PanSmoothing", "TiltSmoothing",
];
static SHOTS: OnceLock<BTreeMap<String, [f32; FIELDS.len()]>> = OnceLock::new();

fn authored_name(name: &str) -> &str {
    match name {
        "low_ollie" => "lowollie",
        "low_air" => "lowair",
        "ollie_anticipation" => "ollieanticipation",
        "wipe_out" => "wipeout",
        "chase_flat_slow_left" => "flat_chaseslowleft",
        "chase_flat_slow" => "flat_chaseslowstraight",
        "chase_flat_slow_right" => "flat_chaseslowright",
        "chase_flat_fast_left" => "flat_chasefastleft",
        "chase_flat_fast" => "roadfaststraight",
        "chase_flat_fast_right" => "flat_chasefastright",
        "chase_down_slow_left" => "downhill_chaseslowleft",
        "chase_down_slow" => "downhill_chaseslowstraight",
        "chase_down_slow_right" => "downhill_chaseslowright",
        "chase_down_fast_left" => "downhill_chasefastleft",
        "chase_down_fast_right" => "downhill_chasefastright",
        "chase_up_slow_left" => "uphill_chaseslowleft",
        "chase_up_slow" => "uphill_chaseslowstraight",
        "chase_up_slow_right" => "uphill_chaseslowright",
        "chase_up_fast_left" => "uphill_chasefastleft",
        "chase_up_fast_right" => "uphill_chasefastright",
        _ => name,
    }
}

pub(super) fn load(archive: &MountedBig) {
    let Ok(bytes) = archive.read_path(SOURCE) else { return };
    load_shots(&bytes);
}

pub(crate) fn load_shots(bytes: &[u8]) {
    let source = String::from_utf8_lossy(bytes);
    let shots = source.lines().filter_map(|line| {
        let row = line.trim_start().strip_prefix("Shot{")?.split_once('}')?.0;
        let fields: BTreeMap<_, _> = row.split(',').filter_map(|field| field.trim().split_once('='))
            .map(|(name, value)| (name.trim(), value.trim())).collect();
        let name = fields.get("name")?.trim_matches('"').to_ascii_lowercase();
        if fields.get("ShotType") != Some(&"0") || name.starts_with("replay") {
            return None;
        }
        let mut values = [0.; FIELDS.len()];
        for (value, field) in values.iter_mut().zip(FIELDS) {
            *value = fields.get(field)?.parse::<f32>().ok().filter(|number| number.is_finite())?;
        }
        Some((name, values))
    }).collect();
    let _ = SHOTS.set(shots);
}

pub(crate) fn tune(shot: &mut CameraShot, name: &str) {
    if !(super::active() || crate::skate1::active()) || settings::value(Setting::FollowCamera) != 0 || shot.shot_type != 0 {
        return;
    }
    let Some(&[distance, lens, direction, elevation, yaw, pitch]) =
        SHOTS.get().and_then(|shots| shots.get(authored_name(name))) else { return };
    shot.distance = distance;
    shot.lens_length = lens;
    shot.smoothing_direction = direction;
    shot.smoothing_elevation = elevation;
    shot.smoothing_yaw = yaw;
    shot.smoothing_pitch = pitch;
}
