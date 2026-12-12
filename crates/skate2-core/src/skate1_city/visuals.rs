//! Authored exposure, bloom and lens parameters from Skate's local vault.
use super::settings::{self, Setting};
use crate::challenge::attrib_db::AttribDb;
use skate2_formats::{attrib::string_hash64, mount::MountedBig};
use std::sync::OnceLock;

static LENS: OnceLock<Lens> = OnceLock::new();
static GRUNGE_RGBA: OnceLock<Vec<u8>> = OnceLock::new();
pub const GRUNGE_SIZE: [u32; 2] = [64, 36];

pub(super) fn load_grunge(archive: &MountedBig) {
    let Ok(rgb) = archive.read_path(r"data\skate1\postfx\grunge.rgb") else { return };
    let [width, height] = GRUNGE_SIZE;
    if rgb.len() != (width * height * 3) as usize {
        return;
    }
    let rgba = rgb.chunks_exact(3).flat_map(|pixel| [pixel[0], pixel[1], pixel[2], 255]).collect();
    let _ = GRUNGE_RGBA.set(rgba);
}

pub fn grunge_rgba() -> Option<&'static [u8]> {
    GRUNGE_RGBA.get().map(Vec::as_slice)
}

#[derive(Clone, Copy, Debug)]
pub struct Lens {
    pub far_ramp: [f32; 2],
    pub circle_of_confusion: f32,
    pub vignette: [f32; 4],
    pub radial: [f32; 4],
    pub radial_scale: [f32; 2],
    pub warp: [f32; 4],
    pub exposure: [f32; 4],
    pub x_games_exposure: [f32; 4],
    pub bloom_threshold: f32,
    pub bloom_scales: [f32; 2],
}

pub(super) fn load_lens(vault: &AttribDb) {
    let value = |class, collection, field, word: usize| {
        let bytes = vault.attribute(string_hash64(class), collection, string_hash64(field))?.value_bytes(0)?;
        Some(f32::from_be_bytes(bytes.get(word * 4..word * 4 + 4)?.try_into().ok()?)).filter(|x| x.is_finite())
    };
    let main = 0x316a_0393_1530_b5e6;
    let plane = |index| value("postfx", main, "DOF_planes", index);
    let game = 0x55bf_8d81_7fd2_0157;
    let curve_start = |field| value("postfx_animation", game, field, 8);
    let read_exposure = |profile, fallback| {
        let fields = ["tonemap_desiredluminance", "tonemap_MinExposure", "tonemap_MaxExposure", "tonemap_damping"];
        let values: Option<Vec<_>> = fields.into_iter().map(|field| value("rendering", profile, field, 0)).collect();
        let Some([target, low, high, damping]) = values.and_then(|values| <[f32; 4]>::try_from(values).ok()) else { return fallback };
        if low > 0.0 && high >= low && target >= 0.0 && damping >= 0.0 { [target, low, high, damping] } else { fallback }
    };
    let near = plane(2).filter(|&near| near > 0.0).unwrap_or(60.0);
    let far = plane(3).filter(|&far| far > near).unwrap_or(300.0);
    let coc = value("postfx", main, "maxCoC", 0).filter(|&coc| coc > 0.0).unwrap_or(2.0);
    let radius = curve_start("common_grunge_vignette_radius").unwrap_or(0.625);
    let feather = curve_start("common_grunge_vignette_width").unwrap_or(0.6328125).max(0.001);
    let center_x = curve_start("common_grunge_vignette_centreX").unwrap_or(0.5);
    let center_y = curve_start("common_grunge_vignette_centreY").unwrap_or(0.39375);
    let fisheye = string_hash64("fisheye");
    let fish = |field, fallback| value("rendering", fisheye, field, 0).unwrap_or(fallback);
    let warp_multiplier = fish("FishEye_warp_multiplier", 0.0);
    let radial = [fish("FishEye_vignette_power", 4.0) * 0.5, fish("FishEye_vignette_multiplier", 0.0),
        fish("FishEye_warp_power", 2.0) * 0.5, 0.0];
    let radial_scale = [fish("FishEye_adjust_h_ratio", 0.5) * 2.0, fish("FishEye_adjust_v_ratio", 0.5) * 2.0];
    let warp = [fish("FishEye_h_warp_multiplier", 0.0) * warp_multiplier,
        fish("FishEye_v_warp_multiplier", 0.0) * warp_multiplier,
        fish("FishEye_h_upscaler", 2.0) * 0.5, fish("FishEye_v_upscaler", 2.0) * 0.5];
    let exposure = read_exposure(0x8d22_2c04_395b_48cc, [0.3, 0.89, 1.31, 0.2]);
    let x_games_exposure = read_exposure(0x5133_ea95_720c_d990, exposure);
    let bloom_threshold = curve_start("bloom_threshold").filter(|&x| (0.0..1.0).contains(&x)).unwrap_or(0.15625);
    let bloom_scales = ["bloom_multiply_low", "bloom_multiply_med"]
        .map(|field| curve_start(field).unwrap_or(1.0));
    let _ = LENS.set(Lens {
        far_ramp: [near, far], circle_of_confusion: coc,
        vignette: [radius, 1.0 / feather, center_x, center_y], radial, radial_scale, warp, exposure, x_games_exposure,
        bloom_threshold, bloom_scales,
    });
}

pub const fn cube_key(key: u64) -> u64 {
    key ^ 0x5331_4c55_5400_0000
}

pub fn lens() -> Option<Lens> {
    LENS.get().copied()
}

pub fn lens_enabled() -> bool {
    settings::value(Setting::Lens) == 0
}

pub fn exposure_enabled() -> bool {
    settings::value(Setting::Exposure) == 0
}
