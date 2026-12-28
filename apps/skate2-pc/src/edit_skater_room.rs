//! Original loose CAS world, kept separate from the retained freeroam scene.
//! LoadLooseWorld827e3510 registers texture arena before geometry arena.
use crate::{
    gpu_renderer::{
        CameraRelativeClip, GpuRenderer, GpuScene, RenderResult, character::CharacterGhostState,
        character_palette::SelectedCharacterGpuBinding,
    },
    render_environment::EnvironmentLighting,
    render_inspection::Inspection,
    render_window::RenderWindowClient,
    selected_character_material,
};
use skate2_core::{
    edit_skater_character::EditSkaterCharacter,
    ui::{
        edit_skater::{EditSkaterView, TattooPreviewCamera},
        edit_skater_presentation::{EditSkaterAnimation, EditSkaterCamera, EditSkaterPresentationAttributes},
    },
};
use skate2_core::{
    mounted_character_scene::{own_presentation_arena, own_texture_arena},
    presentation::{PresentationCollection, PresentationScene},
    streaming::StreamFocusState,
    texture::{TextureCollection, TextureScene},
};
use skate2_formats::{mount::MountSet, rw4::Arena};
use std::{sync::Arc, time::Instant};

/// Owns the loose-world draw list independently of retained gameplay owners.
pub(crate) struct EditSkaterRoomView {
    room: Inspection,
    lighting: crate::render_irradiance::SkaterLighting,
    attributes: EditSkaterPresentationAttributes,
    animation: EditSkaterAnimation,
    bindings: Vec<SelectedCharacterGpuBinding>,
    wardrobe_textures: selected_character_material::WardrobeTextures,
    live_decals: std::collections::BTreeMap<u64, Vec<crate::gpu_renderer::GpuTexture>>,
    morph_streams: std::collections::BTreeMap<(usize, usize), Vec<u8>>,
    recipe: Option<Arc<skate2_formats::recipe::CharacterRecipe>>,
    previous: Instant,
    capture_gestures: Vec<u8>,
    captured: Option<(u8, u32)>,
    camera_blend: Option<StandingCameraBlend>,
    male: bool,
    csm: std::collections::BTreeMap<u64, crate::render_shadows::CsmAttributes>,
    local_bounds: Option<[[f32; 3]; 2]>,
}
impl EditSkaterRoomView {
    pub(crate) fn load(mounts: &MountSet, male: bool, now: Instant) -> RenderResult<Self> {
        let (animation, assets) = crate::live_skating_view::load_pair(
            || EditSkaterAnimation::load(mounts, male, if male { "CAC_male" } else { "CAC_female" }),
            || EditSkaterRoom::load(mounts),
        )?;
        let room = Inspection::from_assets(
            mounts,
            assets.scene,
            assets.textures,
            EnvironmentLighting::load_location(mounts, CAS_RENDER_LOCATION)?,
        )?;
        Ok(Self {
            lighting: crate::render_irradiance::SkaterLighting::new(room.environment().default_irradiance),
            room,
            attributes: EditSkaterPresentationAttributes::load(mounts)?,
            animation,
            bindings: vec![],
            wardrobe_textures: Default::default(),
            live_decals: Default::default(),
            morph_streams: Default::default(),
            recipe: None,
            previous: now,
            capture_gestures: std::env::var("SKATE2_DIAGNOSTIC_GESTURE_CAPTURE")
                .unwrap_or_default().split(',').filter_map(|s| s.trim().parse().ok()).collect(),
            captured: None,
            camera_blend: None,
            male,
            csm: Default::default(),
            local_bounds: None,
        })
    }
    pub(crate) fn room_for_upload(&mut self) -> &mut Inspection {
        &mut self.room
    }

    pub(crate) fn activate(&mut self, now: Instant) {
        self.previous = now;
    }

    pub(crate) fn initialize(&mut self, renderer: &GpuRenderer) -> RenderResult<GpuScene> {
        self.room.initialize(renderer)
    }
    pub(crate) fn update(
        &mut self,
        renderer: &GpuRenderer,
        scene: &mut GpuScene,
        mounts: &MountSet,
        now: Instant,
        character: &mut EditSkaterCharacter,
        male: bool,
        body_key: u64,
        camera_key: u64,
        gesture: Option<skate2_core::ui::edit_skater_presentation::GesturePreview>,
        turn: f32,
        editor_view: &EditSkaterView,
        near: f32,
    ) -> RenderResult<()> {
        if male != self.male || self.animation.idle_bank_changed() {
            self.animation = EditSkaterAnimation::load(
                mounts,
                male,
                if male { "CAC_male" } else { "CAC_female" },
            )?;
            self.male = male;
        }
        self.animation.set_gesture_preview(gesture)?;
        self.animation.set_board_grip_view(editor_view.grip_view);
        self.animation.set_face_preview(editor_view.face_preview);
        self.animation.set_push_preview(editor_view.push_preview);
        let board = editor_view.grip_view || camera_key == 0xa9a4_a1c4_34a3_e055;
        let preview = crate::desktop::preview();
        let turn = turn + preview.yaw;
        self.animation.set_board_rotation(if board { turn } else { 0.0 });
        const STANDING: u64 = 0xad45_4a0e_cd0e_2edf;
        let standing = !board && matches!(body_key, 0xb5c3_cac4_b3dc_0165 | 0xe986_20ed_39c8_3b7a);
        let mut body = self.attributes.body(if standing { STANDING } else { body_key })?;
        if !board {
            // Animations.asi adds preview yaw before composing the clip's trajectory and hips.
            body.rotation_radians += turn;
        }
        let pack_gesture = matches!(gesture, Some(skate2_core::ui::edit_skater_presentation::GesturePreview::Unlimited(..)));
        let shot = if board { None } else if pack_gesture {
            Some([2.55, 1.27, 0.04])
        } else if editor_view.push_preview.is_some() {
            Some([2.40, 0.93, 0.10])
        } else {
            standing_shot(camera_key, editor_view.face_preview, editor_view.tattoo_camera)
        };
        let shot = if board { None } else { preview.shot().or(shot) };
        let mut camera = self.attributes.camera(if standing || shot.is_some() { STANDING } else { camera_key })?;
        if let Some([distance, height, pitch]) = shot {
            let dx = camera.look_position[0] - camera.position[0];
            let dz = camera.look_position[2] - camera.position[2];
            let length = dx.hypot(dz);
            if length > 0.0 {
                let [forward_x, forward_z] = [dx / length, dz / length];
                let side = 0.14 * distance;
                camera.look_position = [0.5 + side * forward_z, height, 0.3 - side * forward_x];
                camera.position = [camera.look_position[0] - distance * forward_x, height + pitch, camera.look_position[2] - distance * forward_z];
            }
        }
        if !board {
            StandingCameraBlend::sample(&mut self.camera_blend, &mut camera, now);
        }
        // Apply direct manipulation after shot easing. Scale the lateral
        // composition offset with the lens distance, keeping the model in frame.
        if preview.zoom != 0. || preview.height != 0. {
            let mut pivot = camera.look_position;
            if shot.is_some() { pivot[0] = 0.5; pivot[2] = 0.3; }
            let distance = (camera.position[0] - camera.look_position[0])
                .hypot(camera.position[2] - camera.look_position[2]);
            let factor = (-preview.zoom).exp().max((0.36 / distance.max(0.01)).min(1.));
            let pan = if board { preview.height.clamp(-0.45, 0.45) }
                else { (pivot[1] + preview.height).clamp(0.06, 1.91) - pivot[1] };
            for p in [&mut camera.position, &mut camera.look_position] {
                for k in 0..3 { p[k] = pivot[k] + (p[k] - pivot[k]) * factor; }
                p[1] += pan;
            }
        }
        let projection = self.attributes.project_camera(&camera, near)?;
        // Sample the actual selected preview at 30 fps for offline diagnostics,
        // independently of readback latency. Normal play uses presentation time.
        let mut dt = now.saturating_duration_since(self.previous).as_secs_f32();
        if let Some(skate2_core::ui::edit_skater_presentation::GesturePreview::Unlimited(id, _)) = gesture
            && self.capture_gestures.contains(&id)
        {
            let frame = self.captured.filter(|(clip, _)| *clip == id).map_or(0, |(_, n)| n);
            if frame < 96 {
                eprintln!("Gesture capture clip={id} frame={frame}");
                crate::render_window::request_diagnostic_capture();
                self.captured = Some((id, frame + 1));
                dt = 1.0 / 30.0;
            }
        } else {
            self.captured = None;
        }
        let root = self.animation
            .update(dt, &body, &self.attributes, &mut character.palette)?;
        self.previous = now;
        if !self.recipe.as_ref().is_some_and(|r| Arc::ptr_eq(r, &character.recipe)) {
            // SkaterPresEntity constructor827e5a30..5b2c lowers local bounds
            // by one metre; SceneRenderView::Cull828501c0 adds LtoW translation.
            let bounds = character.palette.scene().level_bounds(0)?
                .ok_or("CAS LOD0 bounds absent")?;
            let mut bounds = [std::array::from_fn(|i|bounds.minimum[i]),
                std::array::from_fn(|i|bounds.maximum[i])];
            bounds[0][1] -= 1.;
            bounds[1][1] -= 1.;
            self.local_bounds = Some(bounds);
        }
        let hips = [root[12], root[13], root[14]];
        let bounds = self.local_bounds.ok_or("CAS retained bounds absent")?
            .map(|v|std::array::from_fn(|i|v[i] + hips[i]));
        if !self.csm.contains_key(&camera.postfx_csm_collection) {
            self.csm.insert(camera.postfx_csm_collection,
                EnvironmentLighting::load_frontend_csm(mounts, camera.postfx_csm_collection)?);
        }
        let mut clip = crate::live_skating_view::window_clip_from_world(
            projection.clip_from_world,
            renderer.dimensions(),
        );
        // Reframe the whole room and preview together without flipping the skater.
        if skate2_core::hud_theme::current().right() {
            let (width,height) = renderer.dimensions();
            let shift = 0.34 * (height as f32 * 16. / (9. * width.max(1) as f32)).min(1.);
            for column in clip.chunks_exact_mut(4) {
                column[0] -= shift * column[3];
            }
        }
        self.room
            .set_loose_world_view(clip, camera.position, projection.axes,
                crate::render_shadows::ShadowCasterInputs {
                    camera_position: camera.position, camera_forward: projection.axes[2],
                    skater_hips: hips, skater_bounds: bounds,
                }, self.csm[&camera.postfx_csm_collection]);
        self.room.frame(renderer, scene, now)?;
        scene.studio_backdrop = preview.background;
        scene.studio = match preview.background { 0 => editor_view.studio, 1 => false, _ => true };
        self.lighting.update_frontend(self.room.light_probe_at(hips), dt);
        let lighting = preview.coefficients(self.lighting.coefficients);
        let relative = CameraRelativeClip::new(&clip, camera.position);
        let ghost = CharacterGhostState {
            opacity: 1.0,
            ghosted: false,
        };
        if !self
            .recipe
            .as_ref()
            .is_some_and(|r| Arc::ptr_eq(r, &character.recipe))
        {
            if let Some(path) = std::env::var_os("SKATE2_DIAGNOSTIC_CAS_DUMP") {
                use std::fmt::Write;
                let mut output = format!("clip={clip:?}\nrelative={relative:?}\nbones={:?}\nbody={body:?}\ncamera={camera:?}\ncustom={:?}\n",
                    self.animation.hierarchy().bone_names, character.recipe.customizations);
                for (part, mesh) in character.materials.meshes() {
                    let view = character.materials.view(&character.palette, part, mesh)?;
                    let geometry = &view.geometry.geometry;
                    writeln!(output, "mesh={part},{mesh},{}", view.effect)?;
                    writeln!(output, "rows={:?}", character.palette.mesh_rows(part, mesh)?.rows)?;
                    writeln!(output, "positions={:?}", geometry.positions)?;
                    writeln!(output, "indices={:?}", geometry.indices)?;
                    for a in &geometry.attributes {
                        writeln!(output, "{:?}={:?}", a.semantic, a.values)?;
                    }
                }
                std::fs::write(path, output)?;
            }
            self.live_decals.clear();
            self.morph_streams.clear();
            let created = selected_character_material::create_objects_with_decals(
                renderer,
                mounts,
                &character.palette,
                &character.materials,
                &relative,
                ghost,
                self.room.environment(),
                self.room.frame_environment(),
                    lighting,
                Some(&mut self.live_decals),
                Some(&mut self.wardrobe_textures),
            )?;
            if created.is_empty() {
                return Err("CAS material admitted no GPU objects".into());
            }
            self.bindings.clear();
            scene.objects.clear();
            for (binding, object) in created {
                self.bindings.push(binding);
                scene.objects.push(object);
            }
            self.recipe = Some(Arc::clone(&character.recipe));
        } else {
            static TRACE_MORPHS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            let trace_morphs = *TRACE_MORPHS.get_or_init(|| std::env::var_os("SKATE2_DIAGNOSTIC_CAS_MORPH").is_some());
            let started = trace_morphs.then(std::time::Instant::now);
            let morphs = character.take_morph_updates()?;
            let updated_meshes = morphs.len();
            for update in morphs {
                let key = (update.part, update.mesh);
                let index = self.bindings.iter().position(|binding| binding.part_mesh() == key)
                    .ok_or("CAS morph has no retained draw")?;
                let geometry = &character.materials.view(&character.palette, key.0, key.1)?.geometry.geometry;
                let object = scene.objects.get(index).ok_or("CAS morph draw is missing")?;
                renderer.update_editor_morph_vertices(
                    object, geometry, &update.positions, self.morph_streams.entry(key).or_default(),
                )?;
                if trace_morphs {
                    let changed = geometry.positions.iter().zip(&update.positions)
                        .filter(|(original, current)| original != current).count();
                    eprintln!("CAS live morph: part {} mesh {} moved {} of {} vertices", key.0, key.1, changed, update.positions.len());
                }
            }
            if let Some(started) = started.filter(|_| updated_meshes != 0) {
                eprintln!("CAS live morph frame: {updated_meshes} mesh uploads in {:.3} ms", started.elapsed().as_secs_f64() * 1000.0);
            }
            for update in character.decal_updates.drain(..) {
                // A live adjustment owns the texture until the new placement is built.
                if let Some(owner) = scene.objects.first_mut() {
                    owner.graphics.retain(|(guid, _, _)| *guid != update.asset);
                }
                self.wardrobe_textures.remove(&update.asset);
                if let Some(textures) = self.live_decals.get(&update.asset) {
                    for texture in textures {
                        renderer.update_decal(texture, &update);
                    }
                    if character.active_tattoo.is_some()
                        && std::env::var_os("SKATE2_TRACE_TATTOOS").is_some()
                    {
                        eprintln!("Tattoo editor: live decal {:016x} on {} texture bindings", update.asset, textures.len());
                    }
                }
            }
            if self.bindings.len() != scene.objects.len() {
                return Err("CAS GPU object ownership mismatch".into());
            }
            for (binding, object) in self.bindings.iter().zip(&mut scene.objects) {
                selected_character_material::update_object(
                    renderer,
                    binding,
                    object,
                    &character.palette,
                    &character.materials,
                    &relative,
                    ghost,
                    self.room.environment(),
                    self.room.frame_environment(),
                    lighting,
                )?;
            }
        }
        Ok(())
    }
}

pub(crate) const CAS_RENDER_LOCATION: u64 = 0x664b_0d04_8078_fe31;
pub(crate) const TEXTURES: &str = "data/content/world/models/DIST_petes_Textures.rx2";
pub(crate) const GEOMETRY: &str = "data/content/world/models/DIST_petes.rx2";

pub(crate) struct EditSkaterRoom {
    pub(crate) scene: PresentationScene,
    pub(crate) textures: TextureScene,
}

impl EditSkaterRoom {
    pub(crate) fn load(mounts: &MountSet) -> Result<Self, Box<dyn std::error::Error>> {
        Self::load_paths(mounts,TEXTURES,GEOMETRY)
    }
    pub(crate) fn load_paths(mounts:&MountSet,textures_path:&str,geometry_path:&str)->Result<Self,Box<dyn std::error::Error>> {
        let bytes = mounts.read_path(textures_path)?;
        let resources = Arena::split_file_resources(&bytes)?;
        let arena = Arena::parse(&resources)?;
        let textures = own_texture_arena(&arena, &resources)?;
        let bytes = mounts.read_path(geometry_path)?;
        let resources = Arena::split_file_resources(&bytes)?;
        let arena = Arena::parse(&resources)?;
        let geometry = own_presentation_arena(&arena, &resources)?;
        if geometry.instances.is_empty() || geometry.models.is_empty() {
            return Err(format!("{geometry_path} contains no renderable original room instances").into());
        }
        // These are host collection envelopes, not invented native stream
        // collections: native loose-world instances retain their RX2 transforms.
        let origin = [0.0; 3];
        let mut scene = PresentationScene {
            location_name: geometry_path.to_owned(),
            focus: origin,
            stream_focus: StreamFocusState::new(origin, true),
            collections: vec![],
            dependencies: vec![],
            proxies: vec![],
            hulls: vec![],
            loose: vec![PresentationCollection {
                light_probes: Vec::new(),
                id: u64::from(geometry.id),
                name: geometry_path.to_owned(),
                position: origin,
                distance_xz: 0.0,
                arenas: vec![geometry],
                navigation: vec![],
            }],
        };
        // Loose-world registration uses the same native material manager as
        // the streamed world (CreateEffectListFromPegasusMaterialUnSkinned
        // 82e20948). Owning RX2 bytes alone leaves every effect unbound.
        // Resolve original Vault effects/draw orders before queue admission.
        crate::bind_runtime_material_attributes(mounts, &mut scene)?;
        let textures = TextureScene {
            location_name: textures_path.to_owned(),
            focus: origin,
            stream_focus: StreamFocusState::new(origin, true),
            collections: vec![TextureCollection {
                id: u64::from(textures.id),
                name: textures_path.to_owned(),
                position: origin,
                distance_xz: 0.0,
                arenas: vec![textures],
            }],
        };
        Ok(Self { scene, textures })
    }
}

struct StandingCameraBlend {
    from: [[f32; 3]; 2],
    target: [[f32; 3]; 2],
    shown: [[f32; 3]; 2],
    started: Instant,
    last_frame: Instant,
}

impl StandingCameraBlend {
    /// The Animations ASI blends position and aim over 200 ms. A room
    /// re-entry or a gap over 450 ms starts directly at the selected shot.
    fn sample(state: &mut Option<Self>, camera: &mut EditSkaterCamera, now: Instant) {
        let target = [camera.position, camera.look_position];
        if state.as_ref().is_none_or(|blend| now.saturating_duration_since(blend.last_frame).as_millis() > 450) {
            *state = Some(Self { from: target, target, shown: target, started: now, last_frame: now });
        }
        let blend = state.as_mut().expect("standing camera blend initialized");
        if blend.target != target {
            if std::env::var_os("SKATE2_TRACE_EDITOR_CAMERA").is_some() {
                eprintln!("Edit Skater standing camera target: position {:?}, aim {:?}", target[0], target[1]);
            }
            blend.from = blend.shown;
            blend.target = target;
            blend.started = now;
        }
        blend.last_frame = now;
        let t = (now.saturating_duration_since(blend.started).as_secs_f32() / 0.20).min(1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        blend.shown = if t >= 1.0 { blend.target } else {
            std::array::from_fn(|row| std::array::from_fn(|axis| {
                let from = blend.from[row][axis];
                from + (blend.target[row][axis] - from) * eased
            }))
        };
        [camera.position, camera.look_position] = blend.shown;
    }
}

fn standing_shot(camera: u64, face: bool, tattoo: Option<TattooPreviewCamera>) -> Option<[f32; 3]> {
    if camera == 0x613e_62f9_184d_d337 { return Some([0.63, 1.61, 0.01]); }
    let face_shot = [0.95, 1.60, 0.02];
    let leg_shot = [1.67, 0.57, 0.23];
    if let Some(tattoo) = tattoo {
        return Some(match tattoo {
            TattooPreviewCamera::Face => face_shot,
            TattooPreviewCamera::Legs => leg_shot,
            TattooPreviewCamera::Neck => [1.05, 1.41, 0.04],
            TattooPreviewCamera::Hands => [1.23, 0.92, 0.05],
        });
    }
    if face {
        return Some(face_shot);
    }
    Some(match camera {
        0x2567_99dc_a03f_926d => [1.19, 1.66, 0.20],
        0x1cdb_c33d_837b_77bf => [1.64, 1.20, 0.03],
        0xdb2f_5ed8_1cbd_0eeb => leg_shot,
        0xbfa9_1a11_ec02_8d11 => [0.99, 0.20, 0.26],
        0x1b01_2076_1b96_12cb | 0x3eab_49a4_31ab_6160 => [1.57, 0.95, 0.06],
        0x3d35_b410_f999_f142 => [1.10, 1.38, 0.07],
        0x379c_adec_e541_e342 | 0x7112_4c3f_5ace_75ad | 0xda76_0787_3f42_d5b9 |
        0x7881_f8cc_4470_218c | 0x0409_daae_c282_e767 | 0xac1a_6f46_2418_a291 |
        0xdd27_eeb6_0dd0_c9e0 | 0x1d2b_d97f_603c_84ce | 0x3d43_79d3_8e4e_834e |
        0x2768_32c2_190b_b63e | 0xbc0b_d0d7_b560_df0f | 0xfcaa_f08a_6fa8_be00 |
        0xcf2b_1252_6927_baca | 0xd99e_3068_bf71_3c37 | 0x3e90_675c_017c_b7eb => face_shot,
        _ => return None,
    })
}
