//! Outdoor main-view resolve. History stores linear scene RGB and metric depth,
//! never UI, lens effects or the material coverage channel.
use super::{
    CameraRelativeClip, GpuMap, SCENE_FORMAT, final_pass, shadow_map::ShadowMaps, stereoscopy,
};
use std::time::Instant;
use wgpu::util::DeviceExt;

struct Camera {
    clip: [f32; 16],
    position: [f32; 3],
    projection: [f32; 4],
    hour: Option<f32>,
    postfx: bool,
    weather: crate::weather::Mode,
    time: Instant,
}

impl Camera {
    fn continuous(&self, prev: &Self) -> bool {
        let offset = (0..3)
            .map(|i| (self.position[i] - prev.position[i]).powi(2))
            .sum::<f32>();
        let facing = [3, 7, 11]
            .map(|i| self.clip[i] * prev.clip[i])
            .into_iter()
            .sum::<f32>();
        let scale = self.projection[1] / prev.projection[1];
        offset < 9.
            && facing > 0.94
            && (0.9..1.1).contains(&scale)
            && self.postfx == prev.postfx
            && self.weather == prev.weather
            && self.time.duration_since(prev.time).as_secs_f32() < 0.25
            && super::reflection_history::continuous_time(prev.hour, self.hour)
    }
}

// Centred eight-phase pattern in raster pixels. The main camera, culling
// and all screen UI keep their original unjittered projections.
fn jitter(index: usize, size: [u32; 2]) -> [f32; 2] {
    let [x, y] = [
        [-7., 1.],
        [1., -3.],
        [-3., -7.],
        [5., 5.],
        [-5., -1.],
        [3., -5.],
        [-1., 7.],
        [7., 3.],
    ][index % 8];
    [x / (8. * size[0] as f32), y / (8. * size[1] as f32)]
}

pub(super) struct Resolve {
    size: [u32; 2],
    samples: u32,
    quality: skate2_core::ui::graphics::Settings,
    field: wgpu::TextureView,
    volume: wgpu::RenderPipeline,
    resolve: wgpu::RenderPipeline,
    histories: Option<[wgpu::TextureView; 2]>,
    sampler: wgpu::Sampler,
    location: String,
    previous: Option<Camera>,
    phase: usize,
    shift: [f32; 2],
    active: bool,
    trace: bool,
}

fn field_quality(quality: skate2_core::ui::graphics::Settings) -> u8 {
    let [fog, shafts, _] = quality.atmosphere();
    fog.max(shafts)
}

impl Resolve {
    pub(super) fn begin(
        slot: &mut Option<Self>,
        device: &wgpu::Device,
        depth: &wgpu::TextureView,
        eligible: bool,
    ) {
        let quality = skate2_core::ui::graphics::active();
        if !eligible || (quality.temporal_aa() == 0 && quality.atmosphere() == [0; 3]) {
            if let Some(state) = slot {
                state.active = false;
                state.previous = None;
                state.phase = 0;
            }
            return;
        }
        let source = depth.texture();
        let size = [source.width(), source.height()];
        let samples = source.sample_count();
        if !slot
            .as_ref()
            .is_some_and(|s| s.size == size && s.samples == samples
                && field_quality(s.quality) == field_quality(quality))
        {
            *slot = Some(Self::new(device, size, samples, quality));
        }
        let state = slot.as_mut().unwrap();
        if state.quality != quality {
            state.quality = quality;
            state.previous = None;
            state.phase = 0;
        }
        state.active = true;
        state.shift = if state.histories.is_some() {
            jitter(state.phase, size)
        } else {
            [0.; 2]
        };
    }

    fn new(
        device: &wgpu::Device,
        size: [u32; 2],
        samples: u32,
        quality: skate2_core::ui::graphics::Settings,
    ) -> Self {
        let [fog, shafts, aerial] = quality.atmosphere();
        let taa = quality.temporal_aa();
        let divisor = [1, 6, 4, 3][usize::from(fog.max(shafts))];
        let field_size = if fog.max(shafts) == 0 {
            [1, 1]
        } else {
            size.map(|s| s.div_ceil(divisor))
        };
        let target = |label, [width, height]: [u32; 2]| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: SCENE_FORMAT,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING
                        | wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let field = target("Outdoor scattering", field_size);
        let histories =
            (taa > 0).then(|| std::array::from_fn(|_| target("Temporal RGB and depth", size)));
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            min_filter: wgpu::FilterMode::Linear,
            mag_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let mut shader = concat!(
            include_str!("scene_tone.wgsl"),
            include_str!("outdoor.wgsl")
        )
        .to_owned();
        if samples > 1 {
            shader = shader
                .replace("depth:texture_depth_2d;", "depth:texture_depth_multisampled_2d;")
                .replace("texture_2d<u32>", "texture_multisampled_2d<u32>")
                .replace("1u /*samples*/", "textureNumSamples(depth)");
        }
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Outdoor light and temporal resolve"),
            source: wgpu::ShaderSource::Wgsl(shader.into()),
        });
        let pipeline = |entry, count| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &vec![Some(SCENE_FORMAT.into()); count],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let volume = pipeline("scatter", 1);
        let resolve = if taa == 0 {
            pipeline("spatial", 1)
        } else {
            pipeline("temporal", 2)
        };
        let trace = std::env::var_os("SKATE2_TRACE_POSTFX").is_some();
        if trace {
            eprintln!(
                "Outdoor resolve {size:?} samples={samples} TAA={taa} fog={fog} shafts={shafts} aerial={aerial} field={field_size:?}"
            );
        }
        Self {
            size,
            samples,
            quality,
            field,
            volume,
            resolve,
            histories,
            sampler,
            location: String::new(),
            previous: None,
            phase: 0,
            shift: [0.; 2],
            active: false,
            trace,
        }
    }

    pub(super) fn correction(&self) -> Option<stereoscopy::Eye> {
        if !self.active || self.histories.is_none() {
            return None;
        }
        let mut correction = stereoscopy::IDENTITY;
        correction[12] = f64::from(self.shift[0]);
        correction[13] = f64::from(self.shift[1]);
        // Only the correction matrix is used by world-space vertex uploads.
        Some(stereoscopy::Eye {
            correction,
            clip: [0.; 16],
            field: 1,
            planes: [0.; 2],
        })
    }

    pub(super) fn shift_map(&self, bytes: &mut [u8]) {
        if !self.active || self.histories.is_none() {
            return;
        }
        for column in bytes[..64].chunks_exact_mut(16) {
            let w = f32::from_ne_bytes(column[12..].try_into().unwrap());
            for (part, offset) in column.chunks_exact_mut(4).zip(self.shift) {
                let v = f32::from_ne_bytes(part[..].try_into().unwrap());
                part.copy_from_slice(&offset.mul_add(w, v).to_ne_bytes());
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn record(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        map: &GpuMap,
        shadows: &ShadowMaps,
        lamps: &super::light_grid::LampPlan,
        source: &wgpu::TextureView,
        destination: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        stencil: &wgpu::TextureView,
        postfx: bool,
    ) -> bool {
        if !self.active {
            return false;
        }
        let position = map.camera();
        let clip = CameraRelativeClip::new(&map.view_clip(None), position).clip_from_camera;
        let projection = final_pass::contact_projection(clip);
        let Ok(inverse) = stereoscopy::inverse(clip.map(f64::from)) else {
            self.previous = None;
            return false;
        };
        if projection[0] <= 0. || projection[1] <= 0. {
            self.previous = None;
            return false;
        }
        let hour = crate::weather::hour().filter(|_| crate::weather::visible());
        let current = Camera {
            position,
            clip,
            projection,
            hour,
            postfx,
            weather: crate::weather::current(),
            time: Instant::now(),
        };
        let location = map.lighting_location();
        let valid = self
            .previous
            .as_ref()
            .is_some_and(|prev| self.location == location && current.continuous(prev));
        if self.trace && self.histories.is_some() && (!valid || self.phase == 1) {
            eprintln!(
                "Temporal history valid={valid} phase={} postfx={postfx} hour={hour:?} map={location}",
                self.phase
            );
        }
        let prev = self.previous.as_ref().filter(|_| valid).unwrap_or(&current);
        // Use the same snapshot that selected this frame's scattering field.
        // PostFX density and distance belong only to the original material fog.
        let quality = self.quality;
        let [fog, shafts, aerial] = quality.atmosphere();
        let steps = [0., 8., 16., 28.][usize::from(fog.max(shafts))];
        let [x, y, z, _] = map.contact_direction();
        let day = hour.map_or(1., |h| {
            (((h - 12.) * std::f32::consts::TAU / 24.).cos() * 4. + 0.25).clamp(0., 1.)
        });
        let [density, detail, lamp_gain] = quality.mist();
        let lamp_count = if hour.is_some() && lamp_gain > 0. {
            lamps.count
        } else {
            0
        };
        let data: Vec<u8> = inverse
            .map(|v| v as f32)
            .into_iter()
            .chain(prev.clip)
            .chain(projection)
            .chain([
                position[0],
                position[1],
                position[2],
                f32::from(hour.is_some()),
            ])
            .chain([
                position[0] - prev.position[0],
                position[1] - prev.position[1],
                position[2] - prev.position[2],
                f32::from(valid),
            ])
            .chain([x, y, z, day])
            .chain([steps, f32::from(fog), f32::from(shafts), f32::from(aerial)])
            .chain([
                self.shift[0],
                self.shift[1],
                f32::from(quality.temporal_aa()),
                crate::weather::cloud_cover().clamp(0., 1.),
            ])
            .chain([
                self.field.texture().width() as f32,
                self.field.texture().height() as f32,
                0., // reserved
                hour.unwrap_or(12.),
            ])
            .chain([density, detail, lamp_gain, lamp_count as f32])
            .chain(lamps.positions.iter().zip(lamps.mist_weights).flat_map(
                |(&[x, y, z], weight)| [x, y, z, weight],
            ))
            .flat_map(f32::to_ne_bytes)
            .collect();
        let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Outdoor view"),
            contents: &data,
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let mut draw = |pipeline: &wgpu::RenderPipeline,
                        resources: &[(u32, wgpu::BindingResource<'_>)],
                        views: &[&wgpu::TextureView]| {
            let entries: Vec<_> = resources
                .iter()
                .map(|(binding, r)| wgpu::BindGroupEntry {
                    binding: *binding,
                    resource: r.clone(),
                })
                .collect();
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &entries,
            });
            let colors: Vec<_> = views
                .iter()
                .map(|view| {
                    Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    })
                })
                .collect();
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Outdoor resolve"),
                color_attachments: &colors,
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        };
        use wgpu::BindingResource::{Sampler, TextureView as View};
        if steps > 0. {
            draw(
                &self.volume,
                &[
                    (0, params.as_entire_binding()),
                    (1, View(depth)),
                    (2, View(shadows.world_map())),
                    (3, shadows.world_rows().as_entire_binding()),
                    (9, View(&shadows.street.depth)),
                ],
                &[&self.field],
            );
        }
        let mut inputs = vec![
            (0, params.as_entire_binding()),
            (1, View(depth)),
            (4, View(source)),
            (5, View(&self.field)),
        ];
        let mut outputs = vec![destination];
        if let Some(pair) = &self.histories {
            let index = self.phase % 2;
            inputs.extend([
                (6, View(&pair[1 - index])),
                (7, Sampler(&self.sampler)),
                (8, View(stencil)),
            ]);
            outputs.push(&pair[index]);
        }
        draw(&self.resolve, &inputs, &outputs);
        if self.location != location {
            location.clone_into(&mut self.location);
        }
        self.previous = Some(current);
        self.phase = (self.phase + 1) % 8;
        true
    }
}

#[test]
fn temporal_samples_are_centred_and_subpixel() {
    let mut total = [0.; 2];
    for phase in 0..8 {
        let sample = jitter(phase, [1920, 1080]);
        assert_eq!(sample, jitter(phase + 8, [1920, 1080]));
        for axis in 0..2 {
            assert!(sample[axis].abs() * [1920., 1080.][axis] < 1.);
            total[axis] += sample[axis];
        }
    }
    assert!(total.iter().all(|v| v.abs() < 1e-8));
}

#[test]
fn temporal_history_rejects_discontinuities() {
    let mut current = Camera {
        position: [0.; 3],
        clip: stereoscopy::IDENTITY.map(|v| v as f32),
        projection: [1., 1., 1., -0.1],
        hour: None,
        postfx: false,
        weather: crate::weather::Mode::Vanilla,
        time: Instant::now(),
    };
    current.clip[11] = 1.;
    let prev = Camera { ..current };
    current.position[0] = 0.2;
    assert!(current.continuous(&prev));
    current.position[0] = 5.;
    assert!(!current.continuous(&prev));
    current.position[0] = 0.;
    current.clip[11] = -1.;
    assert!(!current.continuous(&prev));
    current.clip[11] = 1.;
    current.postfx = true;
    assert!(!current.continuous(&prev));
    current.postfx = false;
    current.time += std::time::Duration::from_millis(300);
    assert!(!current.continuous(&prev));
}
