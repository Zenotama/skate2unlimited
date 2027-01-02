//! Client-only world interaction presentation. One reusable draw per visible skater.
use crate::gpu_renderer::{
    CameraRelativeClip, GpuObject, GpuRenderer, RenderResult,
    character::{CharacterGhostState, CharacterPoseRows, CharacterShaderFamily},
};
use skate2_core::{
    texture::NativeTexture,
    world_interactions::{DISCARD, Snapshot},
};
use skate2_formats::{
    mount::MountSet,
    render::{
        NativeMeshGeometry, NativeVertexAttributeValues, OptimizedRenderMeshData,
        R_OPTI_MESH_DATA_TYPE_ID, VertexSemantic,
    },
    rw4::Arena,
};
use std::sync::{Arc, OnceLock};

struct Can {
    mesh: NativeMeshGeometry,
    diffuse: NativeTexture,
}
fn bounds(points: &[[f32; 3]]) -> Option<([f32; 3], [f32; 3])> {
    let mut lo = *points.first()?;
    let mut hi = lo;
    for p in points {
        for i in 0..3 {
            if !p[i].is_finite() {
                return None;
            }
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    Some((lo, hi))
}

impl Can {
    fn load(mounts: &MountSet) -> Option<Self> {
        // zprop_pop_can.recipe, Accessory LOD 0 and its diffuse sampler.
        let bytes = mounts
            .read_path(
                "data/content/livingworld/model/zprop_pop_can/accessory/0x00000cf303e387df.rx2",
            )
            .ok()?;
        let data = Arena::split_file_resources(&bytes).ok()?;
        let arena = Arena::parse(&data).ok()?;
        let entry = arena
            .dictionary
            .iter()
            .find(|e| e.type_id == R_OPTI_MESH_DATA_TYPE_ID)?;
        let mut mesh = OptimizedRenderMeshData::parse(arena.object_bytes(&data, entry)?)
            .ok()?
            .decode_geometry(&arena, &data)
            .ok()?;
        // Character skin_world decodes 2 * position + (0, 0.8, 0).
        // Centre the decoded accessory on its grip, then encode it exactly once.
        let (lo, hi) = bounds(&mesh.positions)?;
        let height = hi[1] - lo[1];
        if !(0.02..0.2).contains(&height) {
            return None;
        }
        for p in &mut mesh.positions {
            for axis in 0..3 {
                let metres = (p[axis] - (lo[axis] + hi[axis]) * 0.5) * (0.122 / height);
                p[axis] = (metres - if axis == 1 { 0.8 } else { 0. }) * 0.5;
            }
        }
        for a in &mut mesh.attributes {
            if let NativeVertexAttributeValues::UnsignedByte4(v) = &mut a.values {
                match a.semantic {
                    VertexSemantic::BlendIndices(0) => v.fill([0; 4]),
                    VertexSemantic::BlendWeight(0) => v.fill([255, 0, 0, 0]),
                    _ => {}
                }
            }
        }
        let bytes = mounts
            .read_path("data/content/livingworld/texture/0x0000469c03e387e6.rx2")
            .ok()?;
        let data = Arena::split_file_resources(&bytes).ok()?;
        let arena = Arena::parse(&data).ok()?;
        let diffuse = skate2_core::mounted_character_scene::own_texture_arena(&arena, &data)
            .ok()?
            .textures
            .into_iter()
            .next()?;
        Some(Self { mesh, diffuse })
    }
}

fn released(action: Snapshot) -> Option<[f32; 16]> {
    let [x, y, z] = action.loose?;
    let age = f32::from(action.tick.saturating_sub(DISCARD));
    let tilt = (age * 0.08).min(std::f32::consts::FRAC_PI_2);
    let (s, c) = tilt.sin_cos();
    let (u, v) = (6. * (1. - (-age * 0.065).exp())).sin_cos();
    Some([
        c * v,
        -s * v,
        u,
        0.,
        s,
        c,
        0.,
        0.,
        -c * u,
        s * u,
        v,
        0.,
        x,
        y,
        z,
        1.,
    ])
}

pub(super) fn draw(
    renderer: &GpuRenderer,
    mounts: &MountSet,
    slot: &mut Option<GpuObject>,
    camera: &CameraRelativeClip,
    ghost: CharacterGhostState,
    action: Snapshot,
    held: Option<[f32; 16]>,
) -> RenderResult<()> {
    let Some(m) = held.or_else(|| released(action)) else {
        if let Some(prop) = slot {
            prop.hidden = true;
        }
        return Ok(());
    };
    static CAN: OnceLock<Option<Can>> = OnceLock::new();
    let Some(can) = CAN.get_or_init(|| Can::load(mounts)) else {
        return Ok(());
    };
    let rows: [[f32; 4]; 3] = std::array::from_fn(|i| [m[i], m[i + 4], m[i + 8], m[i + 12]]);
    let pose = CharacterPoseRows {
        living_world: None,
        rows: &rows,
        shadow_root: None,
        world_to_clip: &camera.clip_from_camera,
        camera_origin: camera.camera,
        source_generation: 0,
        ropa_vertex_params_x: None,
        ghost,
    };
    if let Some(object) = slot {
        renderer.update_character_object(object, &pose)?;
        object.hidden = false;
    } else {
        let texture = renderer.upload_native_texture(&can.diffuse)?;
        *slot = Some(renderer.create_character_object(
            &can.mesh,
            1,
            CharacterShaderFamily::Character,
            &pose,
            &texture,
            None,
        )?);
    }
    Ok(())
}

// Short original mechanical and liquid foley. The mounted banks expose no
// standalone vending cues. Use the existing 48 kHz stereo gameplay SFX bus.
pub(super) fn cue(event: usize) -> Arc<[f32]> {
    static SOUNDS: OnceLock<[Arc<[f32]>; 7]> = OnceLock::new();
    let sounds = SOUNDS.get_or_init(|| {
        std::array::from_fn(|id| {
            let (length, freq, noise, decay) = [
                (0.19, 2710., 0.14, 26.),
                (0.09, 770., 0.22, 49.),
                (0.49, 89., 0.64, 7.),
                (0.17, 560., 0.31, 27.),
                (0.4, 2080., 1., 11.),
                (0.55, 287., 0.23, 6.),
                (0.27, 1370., 0.38, 25.),
            ][id];
            let mut samples = Vec::new();
            let mut seed = 3697u32;
            let mut low = 0.;
            for i in 0..(48000. * length) as usize {
                let t = i as f32 / 48000.;
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let white = (seed >> 8) as f32 / 8388608. - 1.;
                low += 0.16 * (white - low);
                let pulse = if id == 5 { (t * 18.).sin().powi(4) } else { 1. };
                let angle = t * freq * std::f32::consts::TAU;
                let tone = (angle + (if id == 5 { 6. * (t * 39.).sin() } else { 0. })).sin()
                    + 0.4 * (angle * 2.43).sin();
                let grain = if id == 4 { white - low } else { low * 2. };
                let sample = (tone * (1. - noise) + grain * noise)
                    * (-t * decay).exp()
                    * 0.15
                    * pulse
                    * (t * 900.).min(1.);
                samples.extend([sample, sample]);
            }
            Arc::from(samples)
        })
    });
    Arc::clone(&sounds[event - 1])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn foley_is_bounded_and_stereo() {
        for i in 1..=7 {
            let s = cue(i);
            assert!(!s.is_empty() && s.len() % 2 == 0 && s.iter().all(|v| v.abs() < 1.));
        }
    }
    #[test]
    #[ignore = "requires mounted owner media"]
    fn stock_pop_can_has_a_drawable_mesh_and_diffuse() {
        let mut mounts = MountSet::new();
        let root = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").unwrap());
        mounts.push(
            skate2_formats::mount::MountedBig::open(
                root.join("data/content/livingworld.big"),
                false,
            )
            .unwrap(),
        );
        let can = Can::load(&mounts).unwrap();
        assert!(!can.mesh.indices.is_empty() && !can.diffuse.linear_levels.is_empty());
        let (lo, hi) = bounds(&can.mesh.positions).unwrap();
        for i in 0..3 {
            let centre = lo[i] + hi[i] + if i == 1 { 0.8 } else { 0. };
            assert!(centre.abs() < 0.0001);
            let size = (hi[i] - lo[i]) * 2.;
            if i == 1 {
                assert!((size - 0.122).abs() < 0.0001);
            } else {
                assert!((0.055..0.075).contains(&size));
            }
        }
        assert_eq!(
            can.mesh.position_format,
            skate2_formats::render::VERTEX_FORMAT_SHORT4N
        );
        for semantic in [
            VertexSemantic::BlendWeight(0),
            VertexSemantic::BlendIndices(0),
        ] {
            assert!(can.mesh.attributes.iter().any(|a|a.semantic==semantic&&matches!(&a.values,NativeVertexAttributeValues::UnsignedByte4(v) if v.len()==can.mesh.positions.len())));
        }
    }
}
