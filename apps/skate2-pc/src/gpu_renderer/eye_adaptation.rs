//! Exposure history is local to the final pass and reset on resize or
//! leaving dynamic gameplay. No per-frame readback or CPU scene copies.
use std::time::Instant;

pub(super) struct Adaptation {
    pub state: wgpu::Buffer,
    timing: wgpu::Buffer,
    pipeline: wgpu::ComputePipeline,
    binding: wgpu::BindGroup,
    pub glow: wgpu::TextureView,
    filters: [(wgpu::ComputePipeline, wgpu::BindGroup); 3],
    groups: [u32; 2],
    last: Option<(Instant, f32)>,
}

impl Adaptation {
    pub fn new(device: &wgpu::Device, scene: &wgpu::TextureView, width: u32, height: u32) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Dynamic exposure meter"),
            source: wgpu::ShaderSource::Wgsl(include_str!("eye_adaptation.wgsl")
                .replace("const GLARE_RADIUS:i32=2;", match skate2_core::ui::graphics::active().bloom_grid() {
                    4 => "const GLARE_RADIUS:i32=3;",
                    8 => "const GLARE_RADIUS:i32=6;",
                    _ => "const GLARE_RADIUS:i32=2;",
                }).into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Dynamic exposure"),
            module: &module,
            layout: None,
            entry_point: Some("meter"),
            cache: None,
            compilation_options: Default::default(),
        });
        let buffer = |usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Dynamic adaptation"),
                size: 16,
                mapped_at_creation: false,
                usage: wgpu::BufferUsages::UNIFORM | usage,
            })
        };
        let state = buffer(wgpu::BufferUsages::STORAGE);
        let timing = buffer(wgpu::BufferUsages::COPY_DST);
        let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Exposure meter inputs"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(scene),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: state.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: timing.as_entire_binding(),
                },
            ],
        });
        // Keep glare separate from the legacy scene alpha and the HUD.
        let width = width.div_ceil(4);
        let height = height.div_ceil(4);
        let image = || {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("Dynamic glare"),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba16Float,
                    usage: wgpu::TextureUsages::STORAGE_BINDING
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let highlights = image();
        let glow = image();
        let filter = |name: &str, src: &wgpu::TextureView, dst: &wgpu::TextureView| {
            let pipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(name),
                module: &module,
                layout: None,
                entry_point: Some(name),
                cache: None,
                compilation_options: Default::default(),
            });
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(name),
                layout: &pipe.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(src),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(dst),
                    },
                ],
            });
            (pipe, group)
        };
        Self {
            filters: [
                filter("extract_glare", scene, &highlights),
                filter("blur_glare", &highlights, &glow),
                filter("diffuse_glare", &glow, &highlights),
            ],
            groups: [width.div_ceil(8), height.div_ceil(8)],
            glow: highlights,
            state,
            timing,
            pipeline,
            binding,
            last: None,
        }
    }

    pub fn record(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        queue: &wgpu::Queue,
        hour: Option<f32>,
    ) {
        let Some(hour) = hour else {
            self.last = None;
            return;
        };
        let now = Instant::now();
        let day = (((hour - 12.) * std::f32::consts::TAU / 24.).cos() * 3.).clamp(0., 1.);
        let elapsed = self.last.replace((now, hour)).map_or(1., |(last, h)| {
            let step = (hour - h).abs();
            if step.min(24. - step) > 1. {
                1.
            } else {
                now.duration_since(last).as_secs_f32()
            }
        });
        let data: Vec<_> = [
            elapsed.min(0.08),
            day,
            if elapsed > 0.5 { 1. } else { 0. },
            0.,
        ]
        .into_iter()
        .flat_map(f32::to_ne_bytes)
        .collect();
        queue.write_buffer(&self.timing, 0, &data);
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.binding, &[]);
        pass.dispatch_workgroups(1, 1, 1);
        for (pipeline, group) in &self.filters {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(self.groups[0], self.groups[1], 1);
        }
    }
}
