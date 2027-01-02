//! PC presentation feature driven by the existing phone HUD's gameplay input.
use crate::gpu_renderer::{
    CameraRelativeClip, GpuObject, GpuRenderer, RenderResult,
    character::{CharacterGhostState, CharacterPoseRows, CharacterShaderFamily},
};
use skate2_core::{
    character::palette::{CharacterPalette, CharacterPaletteIdentity},
    presentation_restore::camera::CameraView,
    texture::NativeTexture,
};
use skate2_formats::{
    andale::AndaleDatabase,
    material::{LinearTextureLevel, PIXEL_FORMAT_A8R8G8B8, TextureEndian, TextureType},
    mount::{MountSet, MountedBig},
};
use std::sync::{Arc, OnceLock};

#[path = "sidekick/model.rs"]
mod model;
#[path = "sidekick/pose.rs"]
mod pose;

pub(super) fn drink(
    palette: &CharacterPalette,
    mounts: &MountSet,
    action: skate2_core::world_interactions::Snapshot,
) -> RenderResult<Option<(CharacterPalette, [f32; 16])>> {
    if !action.holding() {
        return Ok(None);
    }
    let Some((skin, world)) = palette.skater_pose().zip(palette.world_transform()) else {
        return Ok(None);
    };
    let Ok(mut skin) = <[pose::Matrix; pose::BONES]>::try_from(skin) else {
        return Ok(None);
    };
    let Ok(bind) = palette
        .skinning()
        .hierarchy_inverse_bind_pose
        .as_ref()
        .try_into()
    else {
        return Ok(None);
    };
    let Some(m) = pose::drink(&mut skin, bind, action, handset_grips(mounts)) else {
        return Ok(None);
    };
    Ok(Some((
        palette.with_skater_body_pose(&skin)?,
        pose::multiply(&world, &m),
    )))
}

pub(super) fn tug_pose(
    palette: &CharacterPalette,
    motion: crate::pants_drop::Pose,
) -> RenderResult<Option<CharacterPalette>> {
    if motion.reach <= 0. || palette.world_transform().is_none() {
        return Ok(None);
    }
    let Some(source) = palette.skater_pose() else { return Ok(None) };
    let Ok(mut skin) = <[pose::Matrix; pose::BONES]>::try_from(source) else {
        return Ok(None);
    };
    let Ok(bind) = palette.skinning().hierarchy_inverse_bind_pose.as_ref().try_into() else {
        return Ok(None);
    };
    if !pose::tug(&mut skin, bind, motion) {
        return Ok(None);
    }
    Ok(Some(palette.with_skater_body_pose(&skin)?))
}

pub(super) fn loose_pose(
    palette: &CharacterPalette,
    motion: (f32, f32, f32),
) -> RenderResult<Option<CharacterPalette>> {
    if motion.0 <= 0. || palette.world_transform().is_none() {
        return Ok(None);
    }
    let Some(source) = palette.skater_pose() else { return Ok(None) };
    let Ok(mut skin) = <[pose::Matrix; pose::BONES]>::try_from(source) else {
        return Ok(None);
    };
    let Ok(bind) = palette.skinning().hierarchy_inverse_bind_pose.as_ref().try_into() else {
        return Ok(None);
    };
    if !pose::flight::flail(&mut skin, bind, motion) {
        return Ok(None);
    }
    Ok(Some(palette.with_skater_body_pose(&skin)?))
}


const SWIVEL_POINT: f32 = 0.62;
const HANDSET_ATLAS: &[u8; model::ATLAS_BYTES] = include_bytes!("sidekick/assets/handset.bgra");
const SWIVEL_SAMPLES: [&[u8]; 2] = [
    include_bytes!("sidekick/assets/swivel-open.pcm"),
    include_bytes!("sidekick/assets/swivel-close.pcm"),
];
const DONOR_ARCHIVE: &str = "Sidekick Skate 1.big";
const DONOR_ATLAS_BYTES: usize = model::DONOR_ATLAS_SIDE * model::DONOR_ATLAS_SIDE * 4;
const MAX_SWIVEL_BYTES: usize = 48_000 * 2 * 2 * 3;

struct Assets {
    artwork: Option<Vec<u8>>,
    sounds: [Arc<[f32]>; 2],
}

impl Assets {
    fn get() -> &'static Self {
        static ASSETS: OnceLock<Assets> = OnceLock::new();
        ASSETS.get_or_init(|| {
            let archive = std::env::current_exe().ok().and_then(|exe| {
                MountedBig::open(exe.parent()?.join("custom").join(DONOR_ARCHIVE), false).ok()
            });
            let read = |name| archive.as_ref()?.read_path(name).ok();
            let artwork =
                read("sidekick/handset.bgra").filter(|data| data.len() == DONOR_ATLAS_BYTES);
            let paths = ["sidekick/swivel-open.pcm", "sidekick/swivel-close.pcm"];
            let original_audio = paths.map(|name| {
                read(name).filter(|data| {
                    (4..=MAX_SWIVEL_BYTES).contains(&data.len()) && data.len().is_multiple_of(4)
                })
            });
            if trace() {
                eprintln!(
                    "Sidekick: Skate 1 texture {}, open {}, close {}",
                    artwork.is_some(),
                    original_audio[0].is_some(),
                    original_audio[1].is_some(),
                );
            }
            let sounds = std::array::from_fn(|index| {
                if let Some(pcm) = &original_audio[index] {
                    pcm.chunks_exact(2)
                        .map(|sample| decode_sample(sample))
                        .collect()
                } else {
                    SWIVEL_SAMPLES[index]
                        .chunks_exact(2)
                        .flat_map(|sample| [decode_sample(sample) * 0.56; 2])
                        .collect()
                }
            });
            Assets { artwork, sounds }
        })
    }
}

fn decode_sample(sample: &[u8]) -> f32 {
    f32::from(i16::from_le_bytes([sample[0], sample[1]])) / 32768.
}

pub(crate) struct Sidekick {
    phase: f32,
    last_tick: Option<u32>,
    held: bool,
    buttons:u16,
    tap:u32,
    board_hand: pose::BoardHand,
    screen_open: bool,
    idle_ticks:u32,
    cover:Option<Arc<image::RgbaImage>>,
    art_view:bool,
    skater: Option<CharacterPaletteIdentity>,
}

impl Default for Sidekick {
    fn default() -> Self {
        Self {
            phase: 0.,
            last_tick: None,
            held: false, buttons:0,tap:0,
            board_hand: pose::BoardHand::Neither,
            screen_open: false, idle_ticks:0, cover:None, art_view:false,
            skater: None,
        }
    }
}

pub(crate) struct Frame {
    pub palette: CharacterPalette,
    pub phone: Option<[pose::Matrix; 2]>,
}

fn trace() -> bool {
    static TRACE: OnceLock<bool> = OnceLock::new();
    *TRACE.get_or_init(|| std::env::var_os("SKATE2_TRACE_SIDEKICK").is_some())
}

fn handset_grips(mounts: &MountSet) -> Option<&'static [pose::HandGrip; 2]> {
    static GRIPS: OnceLock<Option<[pose::HandGrip; 2]>> = OnceLock::new();
    GRIPS
        .get_or_init(|| {
            let read = |side| {
                let bytes = mounts
                    .read_path(&format!("data/anim/Skater{side}Hand.abin"))
                    .ok()?;
                let hand = AndaleDatabase::parse(&bytes).ok()?;
                let poses = hand
                    .clips
                    .iter()
                    .find(|c| c.name.eq_ignore_ascii_case("Poses"))?;
                // Pose 16 curls the fingertips toward the palm and leaves the thumb opposed.
                let frame = poses.sample_raw_frame_sqt(&hand.hierarchy, 16).ok()?;
                let frame = <[_; 17]>::try_from(frame).ok()?;
                Some(frame.map(|joint| joint.rotation))
            };
            let grips = read("Left")
                .zip(read("Right"))
                .map(|(left, right)| [left, right]);
            if trace() {
                eprintln!("Sidekick: authored hand poses {}", grips.is_some());
            }
            grips
        })
        .as_ref()
}

impl Sidekick {
    pub fn tick(&mut self, tick: u32, skater: CharacterPaletteIdentity, held: bool, buttons:u16, idle:bool) {
        if self.skater.as_ref() != Some(&skater) {
            *self = Self {
                skater: Some(skater),
                ..Self::default()
            };
        }
        if self.held != held && trace() {
            eprintln!("Sidekick tick {tick}: LB {held}");
        }
        self.held = held;
        let elapsed = self
            .last_tick
            .replace(tick)
            .map_or(1, |last| tick.saturating_sub(last));
        self.idle_ticks=if held && idle {self.idle_ticks.saturating_add(elapsed)}else{0};
        self.tap=self.tap.saturating_sub(elapsed);
        if held && buttons & !self.buttons & 0xf00f != 0 { self.tap=12; }
        self.buttons=buttons;
        for _ in 0..elapsed.min(17) {
            self.phase = if held {
                (self.phase + 1. / 17.).min(1.)
            } else {
                (self.phase - 1. / 14.).max(0.)
            };
        }
    }

    pub fn pose(
        &mut self,
        palette: &CharacterPalette,
        mounts: &MountSet,
    ) -> RenderResult<Option<Frame>> {
        if self.phase <= 0. || self.skater != Some(palette.identity()) {
            return Ok(None);
        }
        let Some((skin, world)) = palette.skater_pose().zip(palette.world_transform()) else {
            return Ok(None);
        };
        let Ok(mut skin) = <[pose::Matrix; pose::BONES]>::try_from(skin) else {
            return Ok(None);
        };
        let Ok(bind) = palette
            .skinning()
            .hierarchy_inverse_bind_pose
            .as_ref()
            .try_into()
        else {
            return Ok(None);
        };
        let Some(gesture) = pose::gesture(
            &mut skin,
            bind,
            self.phase,
            self.board_hand,
            handset_grips(mounts),
            (std::f32::consts::PI*self.tap as f32/12.).sin(),
        ) else {
            return Ok(None);
        };
        if gesture.board_hand != self.board_hand && trace() {
            eprintln!("Sidekick: deck hand {:?}", gesture.board_hand);
        }
        self.board_hand = gesture.board_hand;
        if self.board_hand == pose::BoardHand::Both {
            return Ok(None);
        }
        let phone = gesture.visible.then(|| {
            [
                pose::multiply(&world, &gesture.base),
                pose::multiply(&world, &gesture.screen),
            ]
        });
        Ok(Some(Frame {
            palette: palette.with_skater_body_pose(&skin)?,
            phone,
        }))
    }

    /// Opt-in inspection of the thumb contact and supporting fingers through the live renderer.
    pub(super) fn inspection_view(
        &self,
        palette: &CharacterPalette,
        mut view: CameraView,
    ) -> Option<CameraView> {
        static ANGLE: OnceLock<Option<pose::InspectionAngle>> = OnceLock::new();
        let angle = *ANGLE.get_or_init(|| {
            match std::env::var("SKATE2_DIAGNOSTIC_SIDEKICK_CAMERA").as_deref() {
                Ok("front") => Some(pose::InspectionAngle::Front),
                Ok("keypad") => Some(pose::InspectionAngle::Keypad),
                _ => None,
            }
        });
        let angle=angle.or_else(||(self.held && (skate2_core::phone_music::art() || self.idle_ticks>=12 && skate2_core::hud_theme::current().index(skate2_core::hud_theme::Setting::PhoneZoom)!=0)).then_some(pose::InspectionAngle::Shoulder));
        if self.phase < 0.9 || self.skater != Some(palette.identity()) {
            return None;
        }
        let (clip, [position, right, up, forward]) = pose::inspection_camera(
            palette.skater_pose()?.try_into().ok()?,
            palette
                .skinning()
                .hierarchy_inverse_bind_pose
                .as_ref()
                .try_into()
                .ok()?,
            &palette.world_transform()?,
            view.planes,
            angle?,
        );
        view.clip_from_world = clip;
        view.position = position;
        view.right = right;
        view.up = up;
        view.forward = forward;
        Some(view)
    }

    pub fn draw(
        &mut self,
        renderer: &GpuRenderer,
        object: &mut Option<GpuObject>,
        camera: &CameraRelativeClip,
        ghost: CharacterGhostState,
        frame: Option<&Frame>,
        local: bool,
    ) -> RenderResult<Option<Arc<[f32]>>> {
        let Some(world) = frame.and_then(|frame| frame.phone.as_ref()) else {
            if let Some(object) = object {
                object.hidden = true;
            }
            self.screen_open = false;
            return Ok(None);
        };

        let rows: [[f32; 4]; 6] = std::array::from_fn(|index| {
            let m = &world[index / 3];
            let row = index % 3;
            [m[row], m[4 + row], m[8 + row], m[12 + row]]
        });
        let draw = CharacterPoseRows {
            living_world: None,
            rows: &rows,
            shadow_root: None,
            world_to_clip: &camera.clip_from_camera,
            camera_origin: camera.camera,
            source_generation: 0,
            ropa_vertex_params_x: None,
            ghost,
        };
        let assets = Assets::get();
        // Replace the texture only when the media session changes artwork.
        let art=local && self.held && skate2_core::phone_music::art();
        let cover=if art {crate::studio_media::current().cover}else{None};
        if self.art_view!=art || self.cover.as_ref().map(Arc::as_ptr)!=cover.as_ref().map(Arc::as_ptr){
            self.art_view=art;
            self.cover=cover;
            *object=None;
        }
        if let Some(object) = object {
            renderer.update_character_object(object, &draw)?;
            object.hidden = false;
        } else {
            let mut phone=atlas(assets.artwork.as_deref());
            if art {
                paint_cover(&mut phone,self.cover.as_deref());
            }
            let texture = renderer.upload_native_texture(&phone)?;
            *object = Some(renderer.create_character_object(
                &model::geometry(assets.artwork.is_some()),
                2,
                CharacterShaderFamily::Character,
                &draw,
                &texture,
                None,
            )?);
            if trace() {
                eprintln!("Sidekick: created the handset draw");
            }
        }

        let open = self.phase >= SWIVEL_POINT;
        if std::mem::replace(&mut self.screen_open, open) == open {
            return Ok(None);
        }
        if trace() {
            eprintln!("Sidekick: swivel {}", if open { "open" } else { "close" });
        }
        if !skate2_core::ui::components::Component::PhoneSound.enabled() {
            return Ok(None);
        }
        Ok(Some(Arc::clone(&assets.sounds[usize::from(!open)])))
    }
}

fn atlas(donor: Option<&[u8]>) -> NativeTexture {
    let (width, pixels) = donor.map_or(
        (model::ATLAS_SIDE as u32, HANDSET_ATLAS.as_slice()),
        |pixels| (model::DONOR_ATLAS_SIDE as u32, pixels),
    );
    NativeTexture {
        dictionary_index: 0,
        guid: 0,
        name: "Sidekick 3".to_owned(),
        texture_type: TextureType::TwoDimensional,
        endian: TextureEndian::None,
        width,
        height: width,
        depth: 1,
        mip_levels: 1,
        pixel_format: PIXEL_FORMAT_A8R8G8B8,
        packed_mips: false,
        mip_data_offset: 0,
        encoded_data: Vec::new(),
        linear_levels: vec![LinearTextureLevel {
            level: 0,
            face: 0,
            width,
            height: width,
            width_in_blocks: width,
            height_in_blocks: width,
            bytes_per_block: 4,
            row_pitch: width * 4,
            data: pixels.to_vec(),
        }],
    }
}

// Display UVs cover 160 x 80 pixels, doubled in the donor atlas.
// The physical LCD is 69 x 33 mm. Fit in physical space, then sample
// the matching atlas rectangle, keeping transparent pixels black.
fn paint_cover(phone: &mut NativeTexture, cover: Option<&image::RgbaImage>) {
    let stride = phone.width as usize;
    let scale = if stride == model::DONOR_ATLAS_SIDE { 2 } else { 1 };
    let pixels = &mut phone.linear_levels[0].data;
    let w = 160 * scale;
    let h = 80 * scale;
    let aspect = cover.map_or(1., |img| img.width() as f32 / img.height() as f32);
    let ratio = aspect * 33. / 69.;
    let width = (w as f32 * ratio.min(1.)).round().max(1.) as usize;
    let height = (h as f32 / ratio.max(1.)).round().max(1.) as usize;
    for y in 0..h {
        for x in 0..w {
            let off = 4 * ((40 * scale + y) * stride + 8 * scale + x);
            let dx = x.wrapping_sub((w - width) / 2);
            let dy = y.wrapping_sub((h - height) / 2);
            let color = if let Some(img) = cover
                && dx < width
                && dy < height
            {
                let [r, g, b, a] = img
                    .get_pixel(
                        (dx * img.width() as usize / width) as u32,
                        (dy * img.height() as usize / height) as u32,
                    )
                    .0;
                let blend = |v: u8| (u16::from(v) * u16::from(a) / 255) as u8;
                [blend(b), blend(g), blend(r), 255]
            } else if cover.is_none()
                && ((x.abs_diff(w / 2) < 2 * scale && y.abs_diff(h / 2) < 14 * scale)
                    || (x.abs_diff(w / 2 - 5 * scale).pow(2) + y.abs_diff(h / 2 + 14 * scale).pow(2)
                        < 40 * scale * scale)
                    || (x >= w / 2 && x < w / 2 + 12 * scale && y.abs_diff(h / 2 - 12 * scale) < 3 * scale))
            {
                [210, 220, 230, 255]
            } else {
                [0, 0, 0, 255]
            };
            pixels[off..off + 4].copy_from_slice(&color);
        }
    }
}

#[test]
fn square_cover_has_black_sides_in_both_atlases() {
    for donor in [None, Some(vec![0; DONOR_ATLAS_BYTES])] {
        let mut tex = atlas(donor.as_deref());
        let scale = if donor.is_some() { 2 } else { 1 };
        paint_cover(
            &mut tex,
            Some(&image::RgbaImage::from_pixel(
                20,
                20,
                image::Rgba([250, 10, 20, 255]),
            )),
        );
        let color = |x: usize| {
            let i = (80 * tex.width as usize + x) * 4 * scale;
            &tex.linear_levels[0].data[i..i + 4]
        };
        assert_eq!(color(18), [0, 0, 0, 255]);
        assert_eq!(color(88), [20, 10, 250, 255]);
        assert_eq!(color(150), [0, 0, 0, 255]);
    }
}
