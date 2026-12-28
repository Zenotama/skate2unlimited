//! Seamless paper sweeps in the linear scene pass, under the character.
pub(super) fn pipeline(device: &wgpu::Device, samples: u32) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Edit Skater sweep"),
        source: wgpu::ShaderSource::Wgsl(include_str!("studio_backdrop.wgsl").into()),
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Edit Skater sweep"),
        cache: None,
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
            entry_point: Some("fs"),
            targets: &[Some(super::SCENE_FORMAT.into())],
        }),
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: super::DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: super::multisample(samples),
        multiview_mask: None,
    })
}
