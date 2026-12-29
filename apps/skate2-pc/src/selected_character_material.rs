//! Bind selected character materials to the shared native material shader paths.
use crate::gpu_renderer::{
    CameraRelativeClip, GpuObject, GpuRenderer, RenderResult,
    character::{CharacterGhostState, CharacterShaderFamily},
    character_palette::{CharacterMeshAdmission, SelectedCharacterGpuBinding},
};
use skate2_core::character::{
    material_admission::CharacterMaterialAdmission, palette::CharacterPalette,
};
use skate2_formats::mount::MountSet;
use std::collections::BTreeSet;

/// Builds real GPU objects; caller retains returned bindings beside stable object
/// indices in its existing window-owned object vector.
pub(crate) fn create_objects(
    renderer: &GpuRenderer,
    mounts: &MountSet,
    palette: &CharacterPalette,
    materials: &CharacterMaterialAdmission,
    camera: &CameraRelativeClip,
    ghost: CharacterGhostState,
    environment: &crate::render_environment::EnvironmentLighting,
    frame: crate::gpu_renderer::FrameEnvironment,
    irradiance: skate2_formats::irradiance::Coefficients,
) -> RenderResult<Vec<(SelectedCharacterGpuBinding, GpuObject)>> {
    create_objects_with_decals(renderer, mounts, palette, materials, camera, ghost, environment, frame, irradiance, None, None)
}

// Scope uploads to one room and the most recent outfit. A GUID alone is
// insufficient since tattoos and imported graphics change the pixel data.
pub(crate) type WardrobeTextures = std::collections::BTreeMap<u64,
    (skate2_core::texture::NativeTexture, crate::gpu_renderer::GpuTexture)>;

pub(crate) fn create_objects_with_decals(
    renderer: &GpuRenderer,
    mounts: &MountSet,
    palette: &CharacterPalette,
    materials: &CharacterMaterialAdmission,
    camera: &CameraRelativeClip,
    ghost: CharacterGhostState,
    environment: &crate::render_environment::EnvironmentLighting,
    frame: crate::gpu_renderer::FrameEnvironment,
    irradiance: skate2_formats::irradiance::Coefficients,
    mut retained_decals: Option<&mut std::collections::BTreeMap<u64, Vec<crate::gpu_renderer::GpuTexture>>>,
    mut cache: Option<&mut WardrobeTextures>,
) -> RenderResult<Vec<(SelectedCharacterGpuBinding, GpuObject)>> {
    // `CreateEffectListFromMaterialKey` 0x82e203f8: each material's
    // `DrawOrder` RefSpec GUID is the first `InstanceSortKey` byte.
    // Use one untattooed face reference for the entire skater. The native
    // colour multiplier, animated ink and damage remain independent.
    let mut reference = None;
    let keys = materials
        .meshes()
        .map(|(part, mesh)| {
            let view = materials.view(palette, part, mesh)?;
            if view.effect == "cacstamp_face" && view.texture.width >= 256 {
                reference = Some(view.texture);
            }
            Ok(view.material_key)
        })
        .collect::<RenderResult<BTreeSet<_>>>()?;
    let bindings = crate::load_material_attribute_bindings(mounts, &keys)?;
    let trace = (cache.is_some() && std::env::var_os("SKATE2_DIAGNOSTIC_CAS_MORPH").is_some())
        .then(std::time::Instant::now);
    let (mut reused, mut uploaded) = (0, 0);
    let mut used = BTreeSet::new();
    // Share a stream between all meshes sampling the same private texture.
    // Animated targets must never enter the static wardrobe cache.
    let mut animated = std::collections::BTreeMap::<u64, crate::gpu_renderer::GpuTexture>::new();
    let mut playback = Vec::new();
    let mut upload = |source: &skate2_core::texture::NativeTexture| -> RenderResult<crate::gpu_renderer::GpuTexture> {
        if let Some(plan) = materials.animation(source) {
            if let Some(texture) = animated.get(&source.guid) {
                return Ok(texture.clone());
            }
            let texture = renderer.upload_native_texture(source)?;
            if let Some(worker) = crate::animated_graphics::Playback::start(plan.clone()) {
                playback.push((source.guid, texture.clone(), worker));
            }
            animated.insert(source.guid, texture.clone());
            return Ok(texture);
        }
        if let Some(cache) = cache.as_deref_mut() {
            used.insert(source.guid);
            if let Some((previous, gpu)) = cache.get(&source.guid) && previous == source {
                reused += 1;
                return Ok(gpu.clone());
            }
            uploaded += 1;
            let gpu = renderer.upload_native_texture(source)?;
            cache.insert(source.guid, (source.clone(), gpu.clone()));
            return Ok(gpu);
        }
        renderer.upload_native_texture(source)
    };
    let face = reference.map(&mut upload).transpose()?;
    let mut output = Vec::new();
    for (part, mesh) in materials.meshes() {
        let mut view = materials.view(palette, part, mesh)?;
        let family = family(view.effect)?;
        let order = bindings
            .get(&view.material_key)
            .ok_or("character material has no attribute binding")?
            .draw_order;
        let draw_order = u8::try_from(order)
            .map_err(|_| format!("character draw order {order} is not a sort-key byte"))?;
        let texture = match (&face, reference) {
            (Some(gpu), Some(source)) if std::ptr::eq(source, view.texture) => gpu.clone(),
            _ => upload(view.texture)?,
        };
        if let Some(retained) = &mut retained_decals {
            // Torso, face, neck, and hand tattoos are painted on diffuse textures.
            retained.entry(view.texture.guid).or_default().push(texture.clone());
        }
        // PC port: a linked Skate 3 data folder's clothing can leave out the alpha map its
        // program samples (`character_material_admission`): hair drawn whole, CAS skin, face and
        // shift with no tattoo regions.
        let alpha = match view.alpha {
            Some(alpha) => Some(upload(alpha)?),
            None if matches!(view.effect, "defaulthair" | "defaulthair_ropa" | "cac_hair" | "cac_hair_ropa") => {
                Some(upload(&crate::render_inspection::solid_texture("hair alpha", [255; 4]))?)
            }
            None if matches!(view.effect, "cacstamp_skin" | "cacstamp_face" | "cacstamp_shift") => {
                Some(upload(&crate::render_inspection::solid_texture("CAS alpha", [0; 4]))?)
            }
            None => None,
        };
        let object = renderer.create_selected_character_object(
            palette,
            materials,
            CharacterMeshAdmission {
                part,
                mesh,
                family,
                draw_order,
            },
            camera,
            &texture,
            if family.is_hair() {
                alpha.as_ref()
            } else {
                None
            },
            ghost,
            living_world_constants(&view, environment, frame)?,
        )?;
        let (binding, mut object) = object.into_parts();
        fit_layers(palette, &binding, &mut view);
        if family == CharacterShaderFamily::LivingWorld {
            renderer.bind_living_world_lighting(&mut object, &texture, &cas_inputs(&view, environment, frame, irradiance, camera)?)?;
        } else if let Some(mode) = crate::gpu_renderer::character::cas::mode(view.effect) {
            if std::env::var_os("SKATE2_DIAGNOSTIC_CAS_TEXTURES").is_some() {
                log_cas_textures(&view);
            }
            // PC port: a linked Skate 3 data folder's clothing can leave a map out
            // (`character_material_admission`): a flat normal (the CAS programs read its alpha
            // and green), no decal or dirt, and skin's tattoo layer white.
            let normal = match view.normal {
                Some(t) => upload(t)?,
                None => upload(&crate::render_inspection::solid_texture("CAS normal", [128, 128, 128, 128]))?,
            };
            let decal = match view.decal {
                Some(t) => Some(upload(t)?),
                None if mode == 1. => Some(upload(&crate::render_inspection::solid_texture("CAS tattoo", [255; 4]))?),
                None => Some(upload(&crate::render_inspection::solid_texture("CAS decal", [0; 4]))?),
            };
            if let (Some(retained), Some(texture), Some(source)) = (&mut retained_decals, &decal, view.decal) {
                retained.entry(source.guid).or_default().push(texture.clone());
            }
            let decal2 = match view.decal2 {
                Some(t) => Some(upload(t)?),
                None => Some(upload(&crate::render_inspection::solid_texture("CAS dirt", [0; 4]))?),
            };
            let inputs = cas_inputs(&view, environment, frame, irradiance, camera)?;
            renderer.bind_cas_surface(
                &mut object,
                &view.geometry.geometry,
                &normal,
                alpha.as_ref(),
                decal.as_ref(),
                decal2.as_ref(),
                &inputs,
                cas_custom(&view, mode, palette.bail_appearance()),
                face.as_ref().unwrap_or(&texture),
            )?;
        } else {
            let normal=upload(view.normal.ok_or("character normal channel absent")?)?;
            let inputs = cas_inputs(&view, environment, frame, irradiance, camera)?;
            renderer.bind_character_surface(&mut object, &view.geometry.geometry, &normal, alpha.as_ref(), &inputs)?;
            // PC port: a deck's griptape colour (`surface_custom`).
            if view.ce_motion.is_some() || view.ce_surface || view.grip.is_some() || view.finish.iter().flatten().any(|&value| value != 0.0) {
                renderer.update_character_surface_constants(&object, &inputs, surface_custom(&view))?;
            }
        }
        renderer.set_character_fog(&object, frame)?;
        output.push((binding, object));
    }
    // All draws in this character are replaced together on an outfit change.
    if let Some((_, owner)) = output.first_mut() {
        owner.graphics = playback;
    }
    if let Some(cache) = cache {
        cache.retain(|id, _| used.contains(id));
    }
    if let Some(start) = trace {
        eprintln!("Wardrobe GPU setup {:.2} ms, {reused} texture hits, {uploaded} uploads", start.elapsed().as_secs_f64()*1000.);
    }
    Ok(output)
}
pub(crate) fn update_object(
    renderer: &GpuRenderer,
    binding: &SelectedCharacterGpuBinding,
    object: &mut GpuObject,
    palette: &CharacterPalette,
    materials: &CharacterMaterialAdmission,
    camera: &CameraRelativeClip,
    ghost: CharacterGhostState,
    environment: &crate::render_environment::EnvironmentLighting,
    frame: crate::gpu_renderer::FrameEnvironment,
    irradiance: skate2_formats::irradiance::Coefficients,
) -> RenderResult<()> {
    let (part, mesh) = binding.part_mesh();
    let mut view = materials.view(palette, part, mesh)?;
    fit_layers(palette, binding, &mut view);
    renderer.update_selected_character_binding(
        binding,
        object,
        palette,
        materials,
        camera,
        ghost,
        living_world_constants(&view, environment, frame)?,
    )?;
    if let Some(mode) = crate::gpu_renderer::character::cas::mode(view.effect) {
        renderer.update_character_cas_constants(
            object,
            &cas_inputs(&view, environment, frame, irradiance, camera)?,
            cas_custom(&view, mode, palette.bail_appearance()),
        )?;
    } else {
        renderer.update_character_surface_constants(object,
            &cas_inputs(&view, environment, frame, irradiance, camera)?, surface_custom(&view))?;
    }
    renderer.set_character_fog(object, frame)?;
    Ok(())
}

// Use the worn meshes, including imported and remote outfits, rather than
// guessing from catalogue names. Positions use the half-scale CAS bind space.
fn fit_layers(
    palette: &CharacterPalette,
    binding: &SelectedCharacterGpuBinding,
    view: &mut skate2_core::character::material_admission::CharacterMaterialView<'_>,
) {
    let scene = palette.scene();
    let top = |name: &str| *binding.layer_height.get_or_init(|| {
        scene.components.iter().filter(|c| c.name == name)
            .flat_map(|c| &c.models)
            .filter_map(|m| m.lods.iter().min_by_key(|l| l.level))
            .flat_map(|l| &l.arena.meshes)
            .flat_map(|m| &m.geometry.positions)
            .map(|p| 2. * p[1] + 0.8)
            .fold(0_f32, f32::max)
    });
    // The Skate 2 head includes a broad skirt of neck skin. Its outer
    // corners protrude through the linked women's crew neck in idle poses.
    const SWEATSHIRT: u64 = 0xe578_7203_4703_ff47;
    const SKATE3_HEAD: u64 = 0xf2fd_b9aa_8ec6_271c;
    if view.effect == "cacstamp_face"
        && scene.customizations.as_ref().is_some_and(|c| !c.is_male)
        && scene.components.iter().any(|part| {
            part.name == "OuterTorso" && part.models.iter().any(|m| m.asset_id == SWEATSHIRT)
        })
        && !scene.components.iter().any(|part| {
            part.name == "Rostral" && part.models.iter().any(|m| m.asset_id == SKATE3_HEAD)
        })
    {
        view.finish[13][3] = 24.;
    }
    match view.finish[13][3] {
        15. => {
            let hood = top("OuterTorso");
            if (1.65..1.95).contains(&hood) {
                view.finish[14][0] = hood;
            }
        }
        18. if view.finish[14][0] == 1.
            || scene.customizations.as_ref().is_some_and(|c| !c.is_male) => {
            // A cut without the adjustable waist still needs to clear the
            // waistband. Keep the original leg and torso meshes untouched.
            view.finish[14][2] = top("Pants").clamp(0., 1.06);
        }
        _ => {}
    }
}

/// Diagnostic (`SKATE2_DIAGNOSTIC_CAS_TEXTURES`): a CAS material's maps, each with its format, size
/// and the mean of its largest level's alpha and alpha squared (DXT5 decoded, opaque for DXT1).
fn log_cas_textures(view: &skate2_core::character::material_admission::CharacterMaterialView<'_>) {
    fn describe(texture: Option<&skate2_core::texture::NativeTexture>) -> String {
        let Some(texture) = texture else { return "none".into() };
        let alphas: Vec<f64> = texture.linear_levels.iter().find(|level| level.level == 0).map_or_else(Vec::new, |level| {
            match texture.pixel_format {
                skate2_formats::material::PIXEL_FORMAT_DXT5 | skate2_formats::material::PIXEL_FORMAT_LIN_DXT5 => {
                    level.data.chunks_exact(16).flat_map(dxt5_alphas).collect()
                }
                skate2_formats::material::PIXEL_FORMAT_A8R8G8B8 => level.data.chunks_exact(4).map(|texel| f64::from(texel[3]) / 255.).collect(),
                _ => vec![1.0],
            }
        });
        let count = alphas.len().max(1) as f64;
        let mean = alphas.iter().sum::<f64>() / count;
        let squares = alphas.iter().map(|alpha| alpha * alpha).sum::<f64>() / count;
        format!("{} {:#x} {}x{} alpha {mean:.3} squared {squares:.4}", texture.name, texture.pixel_format, texture.width, texture.height)
    }
    /// A DXT5 block's sixteen alphas (0 to 1).
    fn dxt5_alphas(block: &[u8]) -> [f64; 16] {
        let (a0, a1) = (f64::from(block[0]), f64::from(block[1]));
        let palette = if a0 > a1 {
            [a0, a1, (6. * a0 + a1) / 7., (5. * a0 + 2. * a1) / 7., (4. * a0 + 3. * a1) / 7., (3. * a0 + 4. * a1) / 7., (2. * a0 + 5. * a1) / 7., (a0 + 6. * a1) / 7.]
        } else {
            [a0, a1, (4. * a0 + a1) / 5., (3. * a0 + 2. * a1) / 5., (2. * a0 + 3. * a1) / 5., (a0 + 4. * a1) / 5., 0., 255.]
        };
        let bits = u64::from_le_bytes([block[2], block[3], block[4], block[5], block[6], block[7], 0, 0]);
        std::array::from_fn(|texel| palette[((bits >> (3 * texel)) & 7) as usize] / 255.)
    }
    eprintln!(
        "cas textures: {} material {:#018x}/{:#018x} diffuse [{}] normal [{}] alpha [{}] decal [{}] decal2 [{}]",
        view.effect,
        view.material_key.0,
        view.material_key.1,
        describe(Some(view.texture)),
        describe(view.normal),
        describe(view.alpha),
        describe(view.decal),
        describe(view.decal2),
    );
}

fn family(effect: &str) -> RenderResult<CharacterShaderFamily> {
    match effect {
        "defaultcharacter" | "cacstamp_cloth" | "cacstamp_skin" | "cacstamp_face"
        | "cacstamp_shift" => Ok(CharacterShaderFamily::Character),
        "defaulthair" | "cac_hair" | "cac_hair_ropa" => Ok(CharacterShaderFamily::Hair),
        "defaulthair_ropa" => Ok(CharacterShaderFamily::HairRopa),
        "defaultcharacter_ropa" | "cacstamp_cloth_ropa" => Ok(CharacterShaderFamily::Ropa),
        "defaultlivingworld" => Ok(CharacterShaderFamily::LivingWorld),
        other => Err(format!("unsupported actual character material effect {other:?}").into()),
    }
}

/// `i_colorize_red`/`i_colorize_blue` of a skater mesh with the pedestrian effect: a plain
/// `SkaterPresEntity` binds neither (`BindConstants` 0x827dcf50) and `cScope::DispatchParamsHelper`
/// 0x82e14aa0 uploads only bound params, so the native register keeps the previous draw's
/// value. The port uses the `ColorizedSkaterPresEntity` constructor's colour (0x827e5e20).
const UNBOUND_COLORIZE: [f32; 4] = [0.5, 0.5, 0.5, 1.0];

/// The `defaultlivingworld` constants of a skater mesh: the colorize pair, the fog, then the
/// material gain, the exposure and the `m_params[5].w`/`[7].w` factors.
fn living_world_constants(
    view: &skate2_core::character::material_admission::CharacterMaterialView<'_>,
    environment: &crate::render_environment::EnvironmentLighting,
    frame: crate::gpu_renderer::FrameEnvironment,
) -> RenderResult<Option<[[f32; 4]; 5]>> {
    if view.effect != "defaultlivingworld" {
        return Ok(None);
    }
    let rows = environment
        .material_parameter_array(view.material_key.0, view.material_key.1)
        .and_then(|rows| rows.get(..8))
        .ok_or("livingworld eight material rows absent")?;
    let exposure = environment.frame_character_attributes(frame)?[2][2];
    Ok(Some([
        UNBOUND_COLORIZE,
        UNBOUND_COLORIZE,
        frame.fog_k1,
        frame.actor_fog_colour(),
        [rows[0][1], exposure, rows[5][3], rows[7][3]],
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn effect_mapping_has_no_substitution() {
        assert_eq!(
            family("defaultcharacter").unwrap(),
            CharacterShaderFamily::Character
        );
        assert_eq!(family("defaulthair").unwrap(), CharacterShaderFamily::Hair);
        assert_eq!(
            family("defaultcharacter_ropa").unwrap(),
            CharacterShaderFamily::Ropa
        );
        assert!(family("default").is_err());
        assert!(family("marquee_cloth").is_err());
    }
}

fn cas_custom(
    view: &skate2_core::character::material_admission::CharacterMaterialView<'_>,
    mode: f32,
    bail: skate2_core::character::palette::BailAppearance,
) -> [[f32; 4]; 22] {
    // PC port: the cloth and shift programs read no tattoo rows; a deck's griptape colour takes
    // their place (`grip_rows`).
    let [third, fourth] = if mode == 0. || mode == 3. { grip_rows(view) } else { view.tattoos };
    let [damage_a, damage_b] = match mode {
        1.0 => bail.skin_rows(),
        2.0 => [bail.face_row(), [0.0; 4]],
        _ => [[0.0; 4]; 2],
    };
    let mut custom = [[0.0; 4]; 22];
    custom[..7].copy_from_slice(&[
        view.colours[0],
        view.colours[1],
        third,
        fourth,
        [mode, bail.dirt(), skin_specular_mask(view, mode), if mode == 2. && view.decal2.is_some() { 1. } else { 0. }],
        damage_a,
        damage_b,
    ]);
    custom[7..].copy_from_slice(&view.finish);
    if let Some([top,inv,k])=view.ce_motion {custom[6]=[top,inv,k,-78.];}
    if view.ce_surface {custom[6][3] = -77.; if view.ce_motion.is_none(){custom[6][2]=0.;}}
    custom
}

/// PC port: Edit Griptape's colour as two custom rows: what the diffuse squared is multiplied by
/// over the deck's top face, its fourth lane the most of the diffuse squared that counts (above
/// none on a deck with a colour), then the rectangle of the first texture coordinate set that
/// holds that face. Both zero on any other mesh and on a deck with none.
fn grip_rows(view: &skate2_core::character::material_admission::CharacterMaterialView<'_>) -> [[f32; 4]; 2] {
    view.grip.map_or([[0.; 4], view.grip_bounds], |(gain, rectangle)| [gain, rectangle])
}

/// PC port: the custom rows of a character surface (`defaultcharacter`), which reads a deck's
/// griptape colour from them and nothing else.
fn surface_custom(view: &skate2_core::character::material_admission::CharacterMaterialView<'_>) -> [[f32; 4]; 22] {
    let mut custom = [[0.0; 4]; 22];
    custom[2..4].copy_from_slice(&grip_rows(view));
    custom[7..].copy_from_slice(&view.finish);
    if let Some([top,inv,k])=view.ce_motion {custom[6]=[top,inv,k,-78.];}
    if view.ce_surface {custom[6][3] = -77.; if view.ce_motion.is_none(){custom[6][2]=0.;}}
    custom
}

/// The specular mask `cacstamp_skin` reads from its diffuse's alpha (squared), as Skate 2's skin
/// textures hold it on average (`SKATE2_DIAGNOSTIC_CAS_TEXTURES`'s mean of alpha squared over its
/// arms' and legs' diffuse maps).
const SKATE2_SKIN_SPECULAR_MASK: f32 = 0.038;

/// PC port: the specular mask a skin material takes in place of its diffuse's alpha, or 0 for its
/// own. A linked Skate 3 data folder's arms and legs (`crate::skate3`) keep no mask in their
/// diffuse (DXT1, opaque), which Skate 2's program reads as the whole highlight on every texel:
/// they take Skate 2's skin's, so they shine as Skate 2's arms and legs do.
fn skin_specular_mask(view: &skate2_core::character::material_admission::CharacterMaterialView<'_>, mode: f32) -> f32 {
    use skate2_formats::material::{PIXEL_FORMAT_DXT1, PIXEL_FORMAT_R5G6B5};
    let skin = mode == 1.;
    // SKATE2_DIAGNOSTIC_SKIN_MASK_OFF: every skin takes its mask from its diffuse alpha, for
    // comparison.
    if std::env::var_os("SKATE2_DIAGNOSTIC_SKIN_MASK_OFF").is_some() {
        return 0.;
    }
    if skin && matches!(view.texture.pixel_format, PIXEL_FORMAT_DXT1 | PIXEL_FORMAT_R5G6B5) { SKATE2_SKIN_SPECULAR_MASK } else { 0. }
}
fn cas_inputs(
    view: &skate2_core::character::material_admission::CharacterMaterialView<'_>,
    environment: &crate::render_environment::EnvironmentLighting,
    frame: crate::gpu_renderer::FrameEnvironment,
    irradiance: skate2_formats::irradiance::Coefficients,
    camera: &CameraRelativeClip,
) -> RenderResult<crate::gpu_renderer::character::stamp::Inputs> {
    let mut attributes = environment.frame_character_attributes(frame)?;
    // Reserve the unused lane next to exposure for the close-up shadow filter.
    attributes[2][3] = if frame.frontend { 1.0 } else { 0.0 };
    Ok(crate::gpu_renderer::character::stamp::Inputs {
        material: environment
            .material_parameter_array(view.material_key.0, view.material_key.1)
            .and_then(|rows| rows.get(..7))
            .ok_or("CAS character seven material rows absent")?
            .try_into()?,
        irradiance,
        attributes,
        light: frame.light_direction,
        csm: frame.shadows.globals(),
        camera: camera.camera,
        material_lod: 0.,
    })
}
