//! Typed environment and post effects for the legacy SkateLighting presets.
use std::{sync::{Arc, OnceLock}, io};

use skate2_core::skate_lighting::{self, BETA, NEUTRAL, RETAIL, Preferences, Setting as S};
use skate2_formats::mount::MountedBig;
use crate::{gpu_renderer::{FrameEnvironment, RenderResult}, render_postfx::{Assets, Frame}};

pub(crate) struct Preset {
    light: [f32; 4],
    fog_k1: [f32; 4],
    fog_colour: [f32; 4],
    sky: [[f32; 4]; 2],
    sky_textures: [skate2_core::texture::NativeTexture; 3],
    probe: [f32; 4],
    bloom: [f32; 5],
    exposure: [f32; 4],
}

struct Pack {
    skate1: Preset,
    skate3: Preset,
    grades: Vec<Arc<[u8]>>,
}

pub(crate) const GRADE_BASE: u64 = 0x534b_4154_454c_0000;

fn data() -> Option<&'static Pack> {
    static DATA: OnceLock<Option<Pack>> = OnceLock::new();
    DATA.get_or_init(|| {
        let path = skate_lighting::companion().filter(|path| path.is_file())?;
        load(MountedBig::open(path, false).inspect_err(|error| eprintln!("SkateLighting: {error}")).ok()?)
            .inspect_err(|error| eprintln!("SkateLighting: {error}")).ok()
    }).as_ref()
}

fn load(archive: MountedBig) -> RenderResult<Pack> {
    let skate1 = preset(&archive, "skate1", 0x0000_04be_03e3_870a, None)?;
    let skate3 = preset(&archive, "skate3", 0x3931_cd06_9fca_7bf9, Some(0x1541_56f9_9c2c_f59d))?;
    let grades = ["grade", "grades/cc_danny", "grades/cc_oldtown", "grades/cc_outskirts", "grades/cc_park",
        "grades/cc_planb", "grades/cc_suburbs", "grades/cc_urbanrez", "grades/cc_xgames"]
        .into_iter()
        .map(|name| {
            let data = archive.read_path(&format!("skate1/{name}.rgb"))?;
            if data.len() != 32 * 32 * 32 * 3 {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid SkateLighting color cube").into());
            }
            Ok(data.chunks_exact(3).flat_map(|rgb| [rgb[0], rgb[1], rgb[2], 255]).collect())
        })
        .collect::<RenderResult<_>>()?;
    Ok(Pack { skate1, skate3, grades })
}

fn preset(archive: &MountedBig, name: &str, diffuse: u64, sun: Option<u64>) -> RenderResult<Preset> {
    use skate2_core::mounted_character_scene::own_texture_asset;
    use skate2_formats::rw4::Arena;

    let sky_data = Arena::split_file_resources(&archive.read_path(&format!("{name}/sky.rx2"))?)?;
    let arena = Arena::parse(&sky_data)?;
    let sky = own_texture_asset(&arena, &sky_data, diffuse)?;
    let detail = solid_texture("SkateLighting neutral detail", [128, 128, 128, 255]);
    let sun = if let Some(guid) = sun {
        own_texture_asset(&arena, &sky_data, guid)?
    } else {
        solid_texture("SkateLighting clear sun", [0, 0, 0, 255])
    };
    let data = archive.read_path(&format!("{name}/lighting.bin"))?;
    if data.len() != 64 * 4 {
        return Err("invalid SkateLighting frame data".into());
    }
    let words: [f32; 64] = std::array::from_fn(|i| f32::from_le_bytes(data[4 * i..4 * i + 4].try_into().expect("preset words")));
    let range = words[10] - words[8];
    let [x, y, z] = [words[0], words[1], words[2]];
    let length = (x * x + y * y + z * z).sqrt();
    if !words.into_iter().all(f32::is_finite) || range <= 0. || length <= f32::EPSILON || words[11] <= 0. {
        return Err("invalid SkateLighting fog, sun, or sky".into());
    }
    Ok(Preset {
        light: [x / length, y / length, z / length, 0.],
        fog_k1: [1. / range, -words[8] / range, words[7], 0.],
        fog_colour: [words[3] * words[9], words[4] * words[9], words[5] * words[9], -words[9]],
        sky: [words[11..15].try_into()?, words[15..19].try_into()?],
        sky_textures: [sky, detail, sun],
        probe: words[19..23].try_into()?,
        bloom: words[55..60].try_into()?,
        exposure: words[60..64].try_into()?,
    })
}

impl Pack {
    fn source(&self, id: u8) -> Option<&Preset> {
        match id { 0 => Some(&self.skate1), BETA => Some(&self.skate3), _ => None }
    }

    fn grade(&self, id: u8) -> Option<Arc<[u8]>> {
        match id {
            0 => self.grades.first().map(Arc::clone),
            RETAIL => None,
            BETA | NEUTRAL => {
                static NEUTRAL_MAP: OnceLock<Arc<[u8]>> = OnceLock::new();
                Some(Arc::clone(NEUTRAL_MAP.get_or_init(|| crate::render_postfx_math::neutral_cube().into())))
            }
            id => self.grades.get(usize::from(id - NEUTRAL)).map(Arc::clone),
        }
    }
}

pub(crate) fn solid_texture(name: &str, pixel: [u8; 4]) -> skate2_core::texture::NativeTexture {
    use skate2_core::texture::NativeTexture;
    use skate2_formats::material::{LinearTextureLevel, TextureEndian, TextureType, PIXEL_FORMAT_A8R8G8B8};
    NativeTexture {
        dictionary_index: 0, guid: 0, name: name.into(),
        texture_type: TextureType::TwoDimensional, endian: TextureEndian::None,
        width: 1, height: 1, depth: 1, mip_levels: 1, pixel_format: PIXEL_FORMAT_A8R8G8B8,
        packed_mips: false, mip_data_offset: 0, encoded_data: Vec::new(),
        linear_levels: vec![LinearTextureLevel {
            level: 0, face: 0, width: 1, height: 1, width_in_blocks: 1, height_in_blocks: 1,
            bytes_per_block: 4, row_pitch: 4, data: pixel.to_vec(),
        }],
    }
}

pub(crate) fn sky_textures(source: u8) -> Option<&'static [skate2_core::texture::NativeTexture; 3]> {
    Some(&data()?.source(source)?.sky_textures)
}

pub(crate) fn lens(parameters: &mut crate::gpu_renderer::final_pass::FisheyeParameters, prefs: Preferences) {
    match prefs.get(S::Vignette) {
        1 => parameters.vignette[3] = 1.,
        strength @ (2 | 3) => {
            if parameters.warp[2] == 0. {
                parameters.vignette[3] = 0.;
            }
            parameters.warp[2] = if strength == 2 { 0.65 } else { 1.20 };
        }
        _ => {}
    }
    let strength = prefs.factor(S::FisheyeStrength);
    parameters.warp[0] *= strength;
    parameters.warp[1] = (parameters.warp[1] - 1.).mul_add(strength, 1.);
}

static POSTFX: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
pub(crate) fn enable_postfx(enabled: bool) {
    POSTFX.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

pub(crate) fn settings() -> Option<Preferences> {
    if !POSTFX.load(std::sync::atomic::Ordering::Relaxed) {return None;}
    if skate2_core::ui::world_clock::current().dynamic() {return None;}
    data().map(|_| skate_lighting::current())
}

pub(crate) fn sun(stock: [f32; 4], prefs: Preferences) -> [f32; 4] {
    let [x, y, z, w] = data().and_then(|pack| pack.source(prefs.source(S::SunSource))).map_or(stock, |preset| preset.light);
    let (azimuth, elevation) = (f32::from(prefs.get(S::Azimuth)), f32::from(prefs.get(S::Elevation)));
    if azimuth == 0. && elevation == 0. {
        return [x, y, z, w];
    }
    let bearing = z.atan2(x) + azimuth.to_radians();
    let height = (y.atan2(x.hypot(z)) + elevation.to_radians()).clamp(1_f32.to_radians(), 89_f32.to_radians());
    let (s, c) = bearing.sin_cos();
    [c * height.cos(), height.sin(), s * height.cos(), w]
}

pub(crate) fn ambient(ambient: &mut [f32; 4], reference: [f32; 4], prefs: Preferences) {
    let source = data().and_then(|pack| pack.source(prefs.preset()));
    for i in 0..3 {
        let tint = source.filter(|_| reference[i] > 0.001).map_or(1., |preset| preset.probe[i] / reference[i]);
        ambient[i] *= tint * prefs.factor(S::Ambient);
    }
}

pub(crate) fn atmosphere(frame: &mut FrameEnvironment, prefs: Preferences) {
    if prefs.fixed() && frame.exposure.is_some() {
        frame.exposure = Some(prefs.factor(S::FixedExposure));
    }
    if let Some(pack) = data() {
        if let Some(fog) = pack.source(prefs.source(S::FogSource)) {
            frame.fog_k1 = fog.fog_k1;
            frame.fog_colour = fog.fog_colour;
        }
        if let Some(sky) = pack.source(prefs.source(S::SkySource)) {
            frame.sky_params = sky.sky;
        }
    }
    let density = prefs.factor(S::FogDensity);
    let maximum = if frame.fog_colour[3] < -0.001 { -1. / frame.fog_colour[3] } else { density };
    frame.fog_colour = frame.fog_colour.map(|value| value * density.min(maximum));
    frame.fog_k1[0] /= prefs.factor(S::FogDistance);
    frame.sky_params[0][1] *= prefs.factor(S::SkyBrightness);
}

pub(crate) fn postfx(assets: &Assets, frame: &mut Frame, prefs: Preferences) -> Option<Assets> {
    let pack = data()?;
    if !frame.cinematic {
        if prefs.is_beta(S::BloomSource) {
            frame.bloom = pack.skate3.bloom;
        }
        let threshold = prefs.factor(S::BloomThreshold);
        if threshold != 0. {
            frame.bloom[0] = (frame.bloom[0] + threshold).clamp(0., 0.99);
        }
        frame.bloom[1] = ((1. + frame.bloom[1]) * prefs.factor(S::BloomColor)) - 1.;
        let strength = prefs.factor(S::BloomStrength);
        frame.bloom[3] *= strength;
        frame.bloom[4] *= strength;
        if prefs.fixed() {
            let fixed = prefs.factor(S::FixedExposure);
            frame.exposure = [0., fixed, fixed, 0.];
        } else {
            if prefs.is_beta(S::ExposureMode) {
                frame.exposure = pack.skate3.exposure;
            }
            frame.exposure[0] *= prefs.factor(S::ExposureTarget);
        }
    }
    let grade = prefs.source(S::GradeSource);
    let cube = pack.grade(grade);
    let (saturation, contrast) = if frame.cinematic {
        (1., 1.)
    } else {
        (prefs.factor(S::Saturation), prefs.factor(S::Contrast))
    };
    if cube.is_none() && saturation == 1. && contrast == 1. {
        return None;
    }
    let mut assets = assets.clone();
    if let Some(cube) = cube {
        frame.cube = GRADE_BASE | u64::from(grade);
        assets.cubes.insert(frame.cube, cube);
    }
    if saturation != 1. || contrast != 1. {
        let adjustment = crate::render_postfx_math::colour_matrix(contrast, 0.5, saturation, [0.; 3], [1.; 3]);
        let base = assets.matrix;
        assets.matrix = adjustment.map(|row| std::array::from_fn(|i| {
            let value = row[0] * base[0][i] + row[1] * base[1][i] + row[2] * base[2][i];
            if i == 3 { value + row[3] } else { value }
        }));
    }
    Some(assets)
}
