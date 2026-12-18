//! Resolve exposed linear light after blending, MSAA and weather. The
//! graded path keeps linear RGB through bloom and colour transforms.

#[cfg(test)]
#[path = "linear_scene_tests.rs"]
mod tests;

pub(super) enum Output {
    PostFx,
    Ungraded,
    Startup,
}

const SHADER: &str = concat!(
    include_str!("scene_tone.wgsl"),
    r"
@group(0) @binding(0) var light: texture_2d<f32>;
struct Vertex {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) flags: u32,
}
@vertex fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) flags: u32) -> Vertex {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return Vertex(vec4<f32>(p * 2. - 1., 0., 1.), flags);
}
@fragment fn encode(v: Vertex) -> @location(0) vec4<f32> {
    let pixel = textureLoad(light, vec2<i32>(v.position.xy), 0);
    let rgb = scene_tone(pixel.rgb, (v.flags & 1u) != 0u);
    if (v.flags & 2u) != 0u { return vec4<f32>(rgb, pixel.a); }
    return vec4<f32>(sqrt(rgb), pixel.a);
}
"
);

pub(super) struct Encode {
    scene: wgpu::RenderPipeline,
    direct: wgpu::RenderPipeline,
}

impl Encode {
    pub(super) fn new(device: &wgpu::Device, composite: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Resolved material tone"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline = |format: wgpu::TextureFormat| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Resolved material tone"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("encode"),
                    compilation_options: Default::default(),
                    targets: &[Some(format.into())],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            scene: pipeline(super::SCENE_FORMAT),
            direct: pipeline(composite),
        }
    }

    pub(super) fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::TextureView,
        destination: &wgpu::TextureView,
        output: Output,
        dynamic: bool,
    ) {
        let pipeline = if matches!(output, Output::Startup) {
            &self.direct
        } else {
            &self.scene
        };
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Linear scene input"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(source),
            }],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Resolved material tone"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: destination,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        // Encode the two per-draw flags in first_instance so recorded eyes
        // and preview frames never share a late-written uniform.
        let flags = u32::from(dynamic) | (u32::from(matches!(output, Output::PostFx)) << 1);
        pass.draw(0..3, flags..flags + 1);
    }
}
