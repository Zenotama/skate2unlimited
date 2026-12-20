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
    skater: Option<CharacterPaletteIdentity>,
}

impl Default for Sidekick {
    fn default() -> Self {
        Self {
            phase: 0.,
            last_tick: None,
            held: false, buttons:0,tap:0,
            board_hand: pose::BoardHand::Neither,
            screen_open: false,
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
    pub fn tick(&mut self, tick: u32, skater: CharacterPaletteIdentity, held: bool, buttons:u16) {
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
        let angle=angle.or_else(||(skate2_core::hud_theme::current().index(skate2_core::hud_theme::Setting::PhoneZoom)!=0).then_some(pose::InspectionAngle::Shoulder));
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
        if let Some(object) = object {
            renderer.update_character_object(object, &draw)?;
            object.hidden = false;
        } else {
            let texture = renderer.upload_native_texture(&atlas(assets.artwork.as_deref()))?;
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
