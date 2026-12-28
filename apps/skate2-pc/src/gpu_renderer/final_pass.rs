//! Original final colour blit, including actual image distortion and snow.
//! `PostFX::Blit_ToDeviceRT` 0x82831c18 and the shipped pixel programs at
//! 0x8212cda8 / 0x8212cff0. The existing scene renderer and texture uploader
//! retain ownership; this module adds the native sampled final target.
use super::{GpuTexture, RenderResult};
use crate::render_environment::with_vault;
use skate2_core::respawn_noise::{NOISE_TEXTURE_SIZE, RespawnNoise, create_noise_texture_rgba};
use skate2_formats::mount::MountSet;

/// `SetParameters` 0x8284bc74..bd24 reads `postfx/main` every render; the
/// mounted immutable Vault is sampled when the live view is initialized.
/// Native debug edits, ICE/replay overrides and challenge bloom are separate
/// presentation producers and are not synthesized by this freeroam reader.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FisheyeParameters {
    pub(crate) warp: [f32; 4],
    pub(crate) vignette: [f32; 4],
    pub(crate) widescreen: bool,
    /// PC presentation adjustment, separate from original tuning: the lift without PostFX and
    /// Display Settings' Brightness.
    pub(crate) brightness: f32,
    /// PC: the scene is larger than the target (Resolution Scale above 100%), so each target
    /// pixel averages it rather than taking one sample. The renderer sets it from the sizes.
    pub(crate) supersample: bool,
}
pub(super) const UNGRADED_LIFT: f32 = 1.22 * 1.15 * 1.10;
impl FisheyeParameters {
    /// PC preference: identity sampling and a white lens mask. Noise and
    /// frontend fades retain their separate owners. The warp magnifies the image, so the game
    /// camera narrows instead while the fisheye is off ([`Self::edge_scale`]).
    pub(super) fn for_display(mut self, settings: skate2_core::ui::options::PcDisplaySettings) -> Self {
        if !settings.fisheye { self.warp = [0., 1., 0., 0.]; self.vignette = [0., 0.25, 0., 1.]; }
        // Explicit PC preferences: compensate the ungraded scene by +22%
        // (October 2), a further +15% (October 6), then +10% (October 12).
        // Applied once before the later HUD/fade/FPS passes.
        if !settings.postfx { self.brightness *= UNGRADED_LIFT; }
        // Display Settings' Brightness, over either: at 100% the scene is as before.
        self.brightness *= f32::from(settings.brightness) / 100.;
        self
    }
    /// The warp's factor `y + x r^4` (r the UV radius) at the middle of each screen edge
    /// (r^2 = 0.25): with it the game camera's field of view reaches, undistorted, as far as the
    /// fisheye's view does (the projection is linear in the angle).
    pub(crate) fn edge_scale(&self) -> f32 {
        self.warp[0].mul_add(0.0625, self.warp[1])
    }
    pub(crate) fn load(mounts: &MountSet) -> RenderResult<Self> {
        let brightness = match std::env::var("SKATE2_BRIGHTNESS") {
            Ok(value) => value.parse::<f32>()?,
            // Native PostFX now supplies exposure and grading. The former
            // 1.08*1.10 compensation clipped its highlights after the LUT.
            Err(_) => 1.0,
        };
        if !brightness.is_finite() || brightness <= 0.0 {
            return Err("SKATE2_BRIGHTNESS must be a positive finite multiplier".into());
        }
        with_vault(mounts, |vault| {
            const CLASS: u64 = 0x46f4_3159_bc82_72ab;
            const COLLECTION: u64 = 0x316a_0393_1530_b5e6;
            // Preserve the source getter order: z, y, x.
            let [z] = vault.floats::<1>(CLASS, COLLECTION, 0xd35e_9a01_5df6_c989)?;
            let [y] = vault.floats::<1>(CLASS, COLLECTION, 0xc83e_225b_09fc_3d00)?;
            let [x] = vault.floats::<1>(CLASS, COLLECTION, 0x03d4_19b2_5e35_e90c)?;
            Ok(Self {
                warp: [x, y, z, 0.0],
                // VisualFX_Animation82847610 initializes this every render.
                // Blit_ToDeviceRT sets w to max(bloomCoefficient[0], 0).
                // Ordinary freeroam's no-positive-bloom branch leaves zero.
                vignette: [0.0, 0.25, 0.0, 0.0],
                widescreen: true,
                brightness,
                supersample: false,
            })
        })
    }
}

#[path = "eye_adaptation.rs"]
mod eye_adaptation;

pub(super) struct FinalPass {
    pub(super) ground: Option<super::ground::Ground>,
    adaptation: eye_adaptation::Adaptation,
    postfx: super::postfx::PostFx,
    standard: wgpu::RenderPipeline,
    noisy: wgpu::RenderPipeline,
    hdr_standard: wgpu::RenderPipeline,
    hdr_noisy: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    binding: wgpu::BindGroup,
    scene_texture: wgpu::Texture,
    party_frame: Option<(wgpu::Texture, std::time::Instant)>,
    scene: wgpu::TextureView,
    /// `scene` as the main target's copy reads it.
    main_source: super::main_target::MainTargetSource,
    noise_texture: wgpu::TextureView,
    earth: Option<wgpu::TextureView>,
    vignette: GpuTexture,
    overlay: GpuTexture,
    clamp: wgpu::Sampler,
    repeat: wgpu::Sampler,
    format: wgpu::TextureFormat,
    noise: RespawnNoise,
    multisampled: bool,
    /// PC weather's pass, made for the scene format of the first weather frame, and what a
    /// new one needs.
    weather: Option<(super::weather::Weather, wgpu::TextureFormat, bool)>,
    weather_depth: wgpu::TextureView,
    weather_stencil: wgpu::TextureView,
    weather_size: (u32, u32),
}
// Match map_draw's sky vector and the current eye, including replay FOV.
// Ignore translation and suppress shafts behind the camera and at night.
pub(super) fn project_sun(m: [f32; 16], hour: f32) -> [f32; 4] {
    let (s, c) = ((hour - 12.) * std::f32::consts::TAU / 24.).sin_cos();
    let project = |r: usize| -s*m[r] + 0.9*c*m[r+4] - 0.43589*c*m[r+8];
    let w = project(3);
    if c <= 0. || w <= 0.01 { return [0.; 4]; }
    let x = project(0) / w;
    let y = project(1) / w;
    let fade = ((1.22 - x.abs().max(y.abs())) / 0.32).clamp(0., 1.);
    if !fade.is_finite() || fade <= 0. { return [0.; 4]; }
    [0.5+0.5*x, 0.5-0.5*y, c, fade * (1.-crate::weather::cloud_cover())]
}

// Perspective depth is A + B / z. Derive both from the actual per-eye
// clip matrix, including replay FOV and changes to the near plane.
pub(super) fn contact_projection(m: [f32; 16]) -> [f32; 4] {
    let dot = |i: usize, j: usize| m[i]*m[j]+m[i+4]*m[j+4]+m[i+8]*m[j+8];
    let ww = dot(3,3);
    if ww < 1e-6 {return [0.;4];}
    let a = dot(2,3)/ww;
    let b = (-a).mul_add(m[15],m[14]);
    let focal = |i| ((dot(i,i)-dot(i,3).powi(2)/ww)/ww).sqrt();
    let values = [focal(0),focal(1),a,b];
    if b < 0. && values.iter().all(|v| v.is_finite()) {values} else {[0.;4]}
}

impl FinalPass {
    pub(super) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        vignette: &GpuTexture,
        depth: &wgpu::TextureView,
        stencil: &wgpu::TextureView,
        overlay: &GpuTexture,
        multisampled: bool,
        main_target: &super::main_target::MainTarget,
    ) -> RenderResult<Self> {
        if vignette.cube {
            return Err("native vignette_gradient.Texture must be 2D".into());
        }
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("original final-blit constants"),
            size: 15 * 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut entries = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }];
        for binding in [1, 2, 3, 8, 9] {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
        }
        for binding in 4..=5 {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            });
        }
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 6,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Depth,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled,
            },
            count: None,
        });
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 7, visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("original final blit"),
            entries: &entries,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("original final blit"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("basictex_fisheye and basictex_fisheye_noise"),
            source: wgpu::ShaderSource::Wgsl(include_str!("final_pass.wgsl")
                .replace("texture_depth_2d", if multisampled {"texture_depth_multisampled_2d"} else {"texture_depth_2d"})
                .replace("1u /*depth_count*/", if multisampled {"textureNumSamples(scene_depth)"} else {"1u"}).into()),
        });
        let pipeline = |entry_point, precise: bool| {
            let targets = [Some(format.into()), Some(wgpu::TextureFormat::Rgba16Float.into())];
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                cache: None,
                label: Some(entry_point),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    compilation_options: Default::default(),
                    module: &shader,
                    entry_point: Some("vs"),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    compilation_options: Default::default(),
                    module: &shader,
                    entry_point: Some(entry_point),
                    targets: if precise { &targets } else { &targets[..1] },
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
            })
        };
        let standard = pipeline("fs_standard", false);
        let hdr_standard = pipeline("fs_hdr", true);
        let noisy = pipeline("fs_noise", false);
        let hdr_noisy = pipeline("fs_hdr_noise", true);
        let sampler = |mode| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("original final-blit linear sampler"),
                address_mode_u: mode,
                address_mode_v: mode,
                address_mode_w: mode,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            })
        };
        let clamp = sampler(wgpu::AddressMode::ClampToEdge);
        let repeat = sampler(wgpu::AddressMode::Repeat);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("CreateNoiseTexture_ARGB32"),
            size: wgpu::Extent3d {
                width: NOISE_TEXTURE_SIZE,
                height: NOISE_TEXTURE_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            texture.as_image_copy(),
            &create_noise_texture_rgba()?,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(NOISE_TEXTURE_SIZE * 4),
                rows_per_image: Some(NOISE_TEXTURE_SIZE),
            },
            texture.size(),
        );
        let noise_texture = texture.create_view(&wgpu::TextureViewDescriptor::default());
        // The pipeline above writes the capture surface. Its inputs and all
        // passes feeding them share the floating-point world format.
        let format = super::SCENE_FORMAT;
        let scene_texture = scene_target(device, format, width, height);
        let scene = scene_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let main_source = main_target.source(device, &scene, width, height);
        let adaptation=eye_adaptation::Adaptation::new(device,&scene,width,height);
        let binding = binding(
            device,
            &layout,
            &uniform,
            [&scene, &noise_texture, &vignette.view, &noise_texture],
            [&clamp, &repeat], depth, &adaptation.state, &adaptation.glow,
        );
        Ok(Self {
            ground: super::ground::Ground::new(device, depth, width, height, multisampled),
            adaptation,
            postfx: super::postfx::PostFx::new(device,format,width,height,depth,stencil,&overlay.view,multisampled),
            standard,
            noisy,
            hdr_standard,
            hdr_noisy,
            layout,
            uniform,
            binding,
            scene_texture,
            party_frame: None,
            scene,
            main_source,
            noise_texture,
            earth: None,
            vignette: vignette.clone(),
            overlay: overlay.clone(),
            clamp,
            repeat,
            format,
            noise: RespawnNoise::default(),
            multisampled,
            weather: None,
            weather_depth: depth.clone(),
            weather_stencil: stencil.clone(),
            weather_size: (width, height),
        })
    }

    pub(super) fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32, depth: &wgpu::TextureView, stencil: &wgpu::TextureView,
        main_target: &super::main_target::MainTarget) {
        let exposure=self.postfx.exposure;
        self.postfx=super::postfx::PostFx::new(device,self.format,width,height,depth,stencil,&self.overlay.view,self.multisampled);
        self.postfx.exposure=exposure;
        self.party_frame = None;
        self.scene_texture = scene_target(device, self.format, width, height);
        self.scene = self.scene_texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.weather = None;
        self.weather_depth = depth.clone();
        self.weather_stencil = stencil.clone();
        self.ground = super::ground::Ground::new(device, depth, width, height, self.multisampled);
        self.weather_size = (width, height);
        self.main_source = main_target.source(device, &self.scene, width, height);
        self.adaptation=eye_adaptation::Adaptation::new(device,&self.scene,width,height);
        self.binding = binding(
            device,
            &self.layout,
            &self.uniform,
            [&self.scene, &self.noise_texture, &self.vignette.view, self.earth.as_ref().unwrap_or(&self.noise_texture)],
            [&self.clamp, &self.repeat], depth, &self.adaptation.state, &self.adaptation.glow,
        );
    }

    // Keep one graded frame without the HUD or a readback. The replay can
    // end with the camera and its exposure still on a cut to white.
    pub(super) fn party_backdrop(&mut self, device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder, state: super::PartyBackdrop) {
        use super::PartyBackdrop;
        let source = &self.scene_texture;
        match state {
            PartyBackdrop::Idle => self.party_frame = None,
            PartyBackdrop::Hold => {}
            PartyBackdrop::Sample => {
                if self.party_frame.as_ref().is_some_and(|(_, at)| at.elapsed().as_millis() < 650) {
                    return;
                }
                let (frame, at) = self.party_frame.get_or_insert_with(|| {
                    let texture = device.create_texture(&wgpu::TextureDescriptor {
                        label: Some("Last Party Play turn"),
                        size: source.size(), format: source.format(),
                        mip_level_count: 1, sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        usage: wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
                        view_formats: &[],
                    });
                    (texture, std::time::Instant::now())
                });
                encoder.copy_texture_to_texture(source.as_image_copy(), frame.as_image_copy(), source.size());
                *at = std::time::Instant::now();
            }
            PartyBackdrop::Results => {
                if let Some((frame, _)) = &self.party_frame {
                    encoder.copy_texture_to_texture(frame.as_image_copy(), source.as_image_copy(), source.size());
                }
            }
        }
    }

    pub(super) fn scene_view(&self,postfx:bool) -> &wgpu::TextureView {
        if postfx {self.postfx.scene_view()} else {&self.scene}
    }

    /// The texture this frame's graded scene ends in, as the main target copies it.
    pub(super) fn main_target_source(&self) -> &super::main_target::MainTargetSource {
        &self.main_source
    }

    /// PC weather over the radiance buffer before the shared tone curve, bloom,
    /// cinematic flashes and colour grading.
    pub(super) fn record_weather(&mut self,device:&wgpu::Device,queue:&wgpu::Queue,
        encoder:&mut wgpu::CommandEncoder,map:&super::GpuMap,frame:super::weather::Frame,use_fx_buffer:bool,
        probe:&wgpu::TextureView,probe_active:bool)->RenderResult<()> {
        let texture=if use_fx_buffer {self.postfx.scene_texture()} else {&self.scene_texture};
        let view=if use_fx_buffer {self.postfx.scene_view()} else {&self.scene};
        let format=texture.format();
        if !self.weather.as_ref().is_some_and(|(_,made,made_fx_buffer)| *made==format && *made_fx_buffer==use_fx_buffer) {
            let (width,height)=self.weather_size;
            let effect=super::weather::Weather::new(device,format,width,height,view,&self.weather_depth,&self.weather_stencil,self.multisampled);
            self.weather=Some((effect,format,use_fx_buffer));
        }
        let (effect,_,_)=self.weather.as_ref().expect("weather pass made");
        effect.record(device,queue,encoder,map,frame,probe,probe_active)?;
        encoder.copy_texture_to_texture(effect.texture.as_image_copy(),texture.as_image_copy(),texture.size());
        Ok(())
    }

    pub(super) fn release_weather(&mut self) { self.weather = None; }

    pub(super) fn exposure(&self)->f32 {self.postfx.exposure}
    pub(super) fn after_submit(&mut self){self.postfx.after_submit();}
    #[expect(clippy::too_many_arguments, reason = "the frame's PostFX inputs")]
    pub(super) fn record_postfx(&mut self,device:&wgpu::Device,queue:&wgpu::Queue,
        encoder:&mut wgpu::CommandEncoder,assets:&crate::render_postfx::Assets,frame:&crate::render_postfx::Frame,
        deck_ao:Option<&super::deck_ao::DeckAoFrame>,eye:Option<&super::stereoscopy::Eye>,
        lighting_preview:bool)->RenderResult<()> {
        self.postfx.record(device,queue,encoder,&self.scene,assets,frame,deck_ao,eye,lighting_preview)
    }

    /// `RenderAOBoxes` on the scene a frame drew without PostFX.
    pub(super) fn record_deck_ao(&mut self,device:&wgpu::Device,queue:&wgpu::Queue,encoder:&mut wgpu::CommandEncoder,
        assets:&crate::render_postfx::Assets,frame:&crate::render_postfx::Frame,deck_ao:&super::deck_ao::DeckAoFrame) {
        self.postfx.record_deck_ao(device,queue,encoder,&self.scene,assets,frame,deck_ao);
    }

    /// One call for each submitted scene frame; phase/RNG advance only when
    /// the native final-noise branch is selected, never during resize.
    #[expect(
        clippy::too_many_arguments,
        reason = "explicit native final-blit inputs"
    )]
    pub(super) fn record(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        parameters: &FisheyeParameters,
        boundary: Option<f32>,
        white_noise: f32,
        paused: bool,
        projection: [f32; 4],
        sun_screen: [f32; 4],
        travel: [f32; 4],
        hdr: bool,
        graded: bool,
        float_hud: bool,
        light: Option<&wgpu::TextureView>,
    ) -> RenderResult<()> {
        // Use the actual session-marker noise texture, scrolling samples and
        // SDR/HDR pipelines. Keep a genuine online boundary at higher priority.
        let (boundary, travel) = if travel[0] == 6. {
            (boundary.or(Some(travel[2])), [0.; 4])
        } else {
            (boundary, travel)
        };
        // Decode the satellite mosaic only for the orbital view. Non-orbit
        // sessions bind the existing placeholder and use no extra texture RAM.
        if travel[0] == 8. && self.earth.is_none() {
            let jpeg = include_bytes!("../../assets/blue-marble-200408.jpg");
            let map = image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg)?;
            let limit = device.limits().max_texture_dimension_2d.min(8192);
            let pixels = if limit < map.width() {
                map.resize_exact(limit, limit/2, image::imageops::FilterType::Triangle).into_rgba8()
            } else { map.into_rgba8() };
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("NASA Blue Marble August 2004"),
                size: wgpu::Extent3d {width:pixels.width(), height:pixels.height(), depth_or_array_layers:1},
                dimension:wgpu::TextureDimension::D2,
                format:wgpu::TextureFormat::Rgba8UnormSrgb,
                usage:wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                mip_level_count:1, sample_count:1, view_formats:&[],
            });
            queue.write_texture(texture.as_image_copy(), pixels.as_raw(),
                wgpu::TexelCopyBufferLayout {offset:0,bytes_per_row:Some(pixels.width()*4),rows_per_image:None},texture.size());
            let globe = texture.create_view(&wgpu::TextureViewDescriptor::default());
            self.binding = binding(device,&self.layout,&self.uniform,
                [&self.scene,&self.noise_texture,&self.vignette.view,&globe],
                [&self.clamp,&self.repeat],&self.weather_depth,&self.adaptation.state,&self.adaptation.glow);
            self.earth=Some(globe);
        }
        let noise = self.noise.frame(boundary, white_noise, paused)?;
        let uv_transform = if parameters.widescreen {
            [1.0, 1.0, 0.0, 0.0]
        } else {
            [0.75, 1.0, 0.125, 0.0]
        };
        // Reuse the PostFX colour math without selecting an authored sky,
        // LUT, cinematic blend or exposure history from the Vanilla pass.
        let hour = if projection[0]>0. {crate::weather::hour()} else {None};
        let daylight = hour.map_or(0., |h| ((h-12.)*std::f32::consts::TAU/24.).cos().clamp(0.,1.));
        self.adaptation.record(encoder,queue,hour);
        let mut grade = crate::render_postfx_math::colour_matrix(1.+0.05*daylight, 0.25*0.25,
            1.+0.13*daylight, [0.;3], [(1.+0.025*daylight).powi(2),1.,(1.-0.025*daylight).powi(2)]);
        // The first colour row has no bias. Carry the same night gain as the map.
        grade[0][3] = skate2_core::ui::world_clock::current().night_fill();
        let mut fade = noise.map_or([1.0, 0.0, 0.0, 0.0], |n| n.fade);
        fade[3] = if hdr { 1.0 } else { 0.0 };
        let values = [
            parameters.warp,
            parameters.vignette,
            noise.map_or([0.0; 4], |n| n.scroll),
            fade,
            noise.map_or([0.0; 4], |n| n.dot1),
            noise.map_or([0.0; 4], |n| n.dot2),
            uv_transform,
            [parameters.brightness, if parameters.supersample { 1.0 } else { 0.0 }, rain_desaturation(), hour.map_or(0.,|h|1.+h)],
            projection, grade[0], grade[1], grade[2], sun_screen,
            [f32::from(hdr && graded), f32::from(float_hud),
                f32::from(skate2_core::ui::graphics::active().dither()),
                skate2_core::ui::graphics::active().sharpening()],
            travel,
        ];
        let bytes: Vec<u8> = values
            .into_iter()
            .flatten()
            .flat_map(f32::to_ne_bytes)
            .collect();
        queue.write_buffer(&self.uniform, 0, &bytes);
        let colour = wgpu::RenderPassColorAttachment {
            depth_slice: None,
            view: target,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
        };
        let attachments = [Some(colour.clone()), light.map(|view| wgpu::RenderPassColorAttachment {view, ..colour})];
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            multiview_mask: None,
            label: Some("Blit_ToDeviceRT"),
            color_attachments: if light.is_some() { &attachments } else { &attachments[..1] },
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
        });
        pass.set_pipeline(match (light.is_some(), noise.is_some()) {
            (true, true) => &self.hdr_noisy,
            (true, false) => &self.hdr_standard,
            (false, true) => &self.noisy,
            (false, false) => &self.standard,
        });
        pass.set_bind_group(0, &self.binding, &[]);
        pass.draw(0..3, 0..1);
        Ok(())
    }
}

pub(super) fn scene_target(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
) -> wgpu::Texture {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("final-blit scene colour"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
}

/// PC weather: how far the rain greys the final image; none for any other weather.
fn rain_desaturation() -> f32 {
    match crate::weather::current() {
        crate::weather::Mode::Drizzle => 0.16,
        crate::weather::Mode::Rain => 0.74,
        crate::weather::Mode::Storm => 1.,
        _ => 0.,
    }
}

fn binding(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniform: &wgpu::Buffer,
    textures: [&wgpu::TextureView; 4],
    samplers: [&wgpu::Sampler; 2],
    depth: &wgpu::TextureView,
    exposure: &wgpu::Buffer,
    glow: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("original final-blit inputs"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(textures[0]),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(textures[1]),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(textures[2]),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::Sampler(samplers[0]),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::Sampler(samplers[1]),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: wgpu::BindingResource::TextureView(depth),
            },
            wgpu::BindGroupEntry {binding:9, resource:wgpu::BindingResource::TextureView(textures[3])},
            wgpu::BindGroupEntry {binding:8, resource:wgpu::BindingResource::TextureView(glow)},
            wgpu::BindGroupEntry {binding:7, resource:exposure.as_entire_binding()},
        ],
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn perspective_contact_depth_round_trip() {
        for near in [0.025_f32, 0.5] {
            let a = 600. / (600. - near);
            let m = [0.,0.,a,1., 0.,1.8,0.,0., -0.78,0.,0.,0., 0.,0.,-a*near,0.];
            let [x,y,k,b] = super::contact_projection(m);
            assert!((x-0.78).abs()<0.0001 && (y-1.8).abs()<0.0001);
            for z in [0.8, 5., 60.] {
                let depth = a*(z-near)/z;
                assert!((b/(depth-k)-z).abs()<0.001*z);
            }
        }
        assert_eq!(super::contact_projection([0.;16]), [0.;4]);
    }

    #[test]
    fn display_preferences_gain_and_lens_are_independent() {
        let base = super::FisheyeParameters { warp: [0.2, 0.9, 0.3, 0.],
            vignette: [0., 0.25, 0., 0.], widescreen: true, brightness: 1., supersample: false };
        for postfx in [false, true] {
            for fisheye in [false, true] {
                let actual = base.for_display(skate2_core::ui::options::PcDisplaySettings {
                    postfx, fisheye, ..Default::default() });
                assert_eq!(actual.brightness, if postfx { 1. } else { 1.22 * 1.15 * 1.10 });
                assert_eq!(actual.warp, if fisheye { base.warp } else { [0., 1., 0., 0.] });
                assert_eq!(base.edge_scale(), 0.2f32.mul_add(0.0625, 0.9));
            }
        }
        assert_eq!(base.brightness, 1.); // retained source values never compound
        for (brightness, postfx, expected) in [(75, true, 0.75), (150, true, 1.5), (150, false, 1.22 * 1.15 * 1.10 * 1.5)] {
            let actual = base.for_display(skate2_core::ui::options::PcDisplaySettings { postfx, brightness, ..Default::default() });
            assert_eq!(actual.brightness, expected);
        }
    }
    /// Uses wgpu's production Naga validation and backend compilation for
    /// both native branches, without consuming the shared gameplay RNG.
    #[test]
    fn original_fisheye_and_noise_shaders_compile() {
        let instance = wgpu::Instance::default();
        let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default()))
        else {
            eprintln!("no adapter; final-blit GPU shader check skipped");
            return;
        };
        let (device, _) = pollster::block_on(adapter.request_device(&Default::default()))
            .expect("final-blit test device");
        let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("original final-blit validation"),
            source: wgpu::ShaderSource::Wgsl(include_str!("final_pass.wgsl").into()),
        });
        for entry_point in ["fs_standard", "fs_noise"] {
            let _pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                cache: None,
                label: Some(entry_point),
                layout: None,
                vertex: wgpu::VertexState {
                    compilation_options: Default::default(),
                    module: &shader,
                    entry_point: Some("vs"),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    compilation_options: Default::default(),
                    module: &shader,
                    entry_point: Some(entry_point),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
            });
        }
        assert!(
            pollster::block_on(error_scope.pop()).is_none(),
            "original final-blit shader failed GPU validation"
        );
    }
}
