//! Local, rigid head accessories share one draw and follow the final head pose.
use super::*;
use skate2_core::stilwater::{Style, pack};

#[derive(Default)]
pub(crate) struct Social {
    last: u8,
    started: Option<(u32, usize)>,
}

impl Social {
    pub(crate) fn update(
        &mut self,
        tick: u32,
        style: Style,
        palette: &CharacterPalette,
    ) -> RenderResult<Option<CharacterPalette>> {
        let buttons = skate2_core::stilwater::direction();
        let edge = buttons & !self.last;
        self.last = buttons;
        let Some(set) = style.social else {
            self.started = None;
            return Ok(None);
        };
        if edge.count_ones() == 1 {
            let id = set[edge.trailing_zeros() as usize];
            self.started = Some((tick, id));
            if std::env::var_os("SKATE2_TRACE_DRAWN_SKATER").is_some() {
                eprintln!("Stilwater gesture {} at {tick}", skate2_core::stilwater::SOCIAL[id]);
            }
        }
        let Some((start, id)) = self.started else {
            return Ok(None);
        };
        let seconds = tick.wrapping_sub(start) as f32 / 60.;
        let result = animate(palette, id, seconds, false)?;
        if result.is_none() { self.started = None; }
        Ok(result)
    }
}

pub(crate) fn animate(
    palette: &CharacterPalette,
    id: usize,
    seconds: f32,
    preview: bool,
) -> RenderResult<Option<CharacterPalette>> {
    let Some(pack) = pack() else { return Ok(None) };
    let duration = (pack.clips[id + 4].len() - 1) as f32 / 30.;
    let t = if preview {
        seconds % (duration + 0.45)
    } else {
        seconds
    };
    if t >= duration {
        return Ok(None);
    }
    let Some(source) = palette.skater_pose() else {
        return Ok(None);
    };
    let Ok(mut skin) = <[pose::Matrix; pose::BONES]>::try_from(source) else {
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
    if !pose::taxi::social(&mut skin, bind, id, t / duration) {
        return Ok(None);
    }
    Ok(Some(palette.with_skater_body_pose(&skin)?))
}

pub(crate) fn replaces(style: Style, name: &str) -> bool {
    match name {
        "Hair" => style.hair != 0,
        "FacialHair" | "Facial Hair" | "Beard" => style.beard != 0,
        _ => false,
    }
}

pub(crate) fn draw(
    renderer: &GpuRenderer,
    scene: &mut crate::gpu_renderer::GpuScene,
    camera: &CameraRelativeClip,
    palette: &CharacterPalette,
    mut style: Style,
    ghost: CharacterGhostState,
) -> RenderResult<Style> {
    let Some(pack) = pack().filter(|_| style.hair != 0 || style.beard != 0) else {
        scene.hair_piece = None;
        return Ok(Style::default());
    };
    let Some(world) = pose::taxi::head(palette) else {
        scene.hair_piece = None;
        return Ok(Style::default());
    };
    if style.hair as usize > pack.hair.len() {
        style.hair = 0;
    }
    if style.beard as usize > pack.beard.len() {
        style.beard = 0;
    }
    if style.hair == 0 && style.beard == 0 {
        scene.hair_piece = None;
        return Ok(Style::default());
    }
    let Some(surfaces) = surfaces(pack) else {
        scene.hair_piece = None;
        return Ok(Style::default());
    };
    let rows: [[f32; 4]; 3] =
        std::array::from_fn(|i| [world[i], world[i + 4], world[i + 8], world[i + 12]]);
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
    if let Some(obj) = scene
        .hair_piece
        .as_mut()
        .filter(|_| scene.hair_style == style)
    {
        renderer.update_character_object(obj, &draw)?;
        obj.hidden = false;
    } else {
        let [r, g, b] = style.tint.map(|v| v.sqrt().max(0.08) * 235.);
        let mut colour = vec![0; 512 * 512 * 4];
        let mut alpha = vec![0; 512 * 512 * 4];
        let mut uv = Vec::new();
        let n = pack.hair.len();
        let start = if style.hat { n + pack.beard.len() } else { 0 };
        for (slot, base, layer) in [(style.hair, start, 0), (style.beard, n, 1)] {
            if slot == 0 {
                continue;
            }
            let surface = &surfaces[base + usize::from(slot) - 1];
            uv.extend(
                surface
                    .uv
                    .iter()
                    .map(|&[u, v]| [u, (v + layer as f32) * 0.5]),
            );
            for (i, la) in surface.pixels.chunks_exact(2).enumerate() {
                let p = 4 * (i + layer * 512 * 256);
                let k = la[0] as f32 / 145.;
                colour[p..p + 4].copy_from_slice(&[
                    (b * k) as u8,
                    (g * k) as u8,
                    (r * k) as u8,
                    255,
                ]);
                alpha[p..p + 4].fill(la[1]);
            }
        }
        let geometry = model::hair(style, pack, &uv);
        let tex = renderer.upload_native_texture(&atlas(colour))?;
        let mask = renderer.upload_native_texture(&atlas(alpha))?;
        scene.hair_piece = Some(renderer.create_character_object(
            &geometry,
            1,
            CharacterShaderFamily::Hair,
            &draw,
            &tex,
            Some(&mask),
        )?);
        scene.hair_style = style;
        if std::env::var_os("SKATE2_TRACE_DRAWN_SKATER").is_some() {
            eprintln!("Stilwater head {style:?} {world:?}");
        }
    }
    Ok(style)
}

struct Surface {
    uv: Vec<[f32; 2]>,
    pixels: Vec<u8>,
}
fn surfaces(pack: &skate2_core::stilwater::Pack) -> Option<&'static [Surface]> {
    static DATA: OnceLock<Option<Vec<Surface>>> = OnceLock::new();
    DATA.get_or_init(|| {
        use std::io::Read;
        let path = std::env::var_os("SKATE2_STILWATER")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                Some(
                    std::env::current_exe()
                        .ok()?
                        .parent()?
                        .join("custom/Stilwater.bin"),
                )
            })?;
        let mut file =
            std::io::BufReader::new(std::fs::File::open(path.with_extension("tex")).ok()?);
        let mut header = [0; 8];
        file.read_exact(&mut header).ok()?;
        if &header != b"STILUV02" {
            return None;
        }
        let mut result = Vec::new();
        for m in pack.hair.iter().chain(&pack.beard).chain(&pack.hat) {
            let mut bytes = [0; 4];
            file.read_exact(&mut bytes).ok()?;
            if m.vertices.len() != u32::from_le_bytes(bytes) as usize {
                return None;
            }
            let mut uv = Vec::new();
            for _ in &m.vertices {
                file.read_exact(&mut bytes).ok()?;
                uv.push([
                    u16::from_le_bytes([bytes[0], bytes[1]]) as f32 / 65535.,
                    u16::from_le_bytes([bytes[2], bytes[3]]) as f32 / 65535.,
                ]);
            }
            let mut pixels = vec![0; 512 * 256 * 2];
            file.read_exact(&mut pixels).ok()?;
            result.push(Surface { uv, pixels });
        }
        Some(result)
    })
    .as_deref()
}

fn atlas(data: Vec<u8>) -> NativeTexture {
    let mut texture = crate::render_inspection::solid_texture("Stilwater", [0; 4]);
    let level = &mut texture.linear_levels[0];
    texture.width = 512;
    texture.height = 512;
    level.width = 512;
    level.width_in_blocks = 512;
    level.height = 512;
    level.height_in_blocks = 512;
    level.row_pitch = 2048;
    level.data = data;
    texture.encoded_data.clear();
    texture
}
