//! Exposure history is local to the final pass and reset on resize or
//! leaving dynamic gameplay. No per-frame readback or CPU scene copies.
use std::time::Instant;

pub(super) struct Adaptation {
    pub state: wgpu::Buffer,
    timing: wgpu::Buffer,
    pipeline: wgpu::ComputePipeline,
    binding: wgpu::BindGroup,
    last: Option<Instant>,
}

impl Adaptation {
    pub fn new(device: &wgpu::Device, scene: &wgpu::TextureView) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Dynamic exposure meter"),
            source: wgpu::ShaderSource::Wgsl(include_str!("eye_adaptation.wgsl").into()),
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
        Self {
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
        day: Option<f32>,
    ) {
        let Some(day) = day else {
            self.last = None;
            return;
        };
        let now = Instant::now();
        let elapsed = self
            .last
            .replace(now)
            .map_or(1., |last| now.duration_since(last).as_secs_f32());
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
    }
}
