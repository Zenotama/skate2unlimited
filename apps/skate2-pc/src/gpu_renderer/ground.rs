//! Per-eye horizon integration and short directional visibility rays.
//! Both effects use the resolved scene before weather, tone mapping and UI.
use wgpu::util::DeviceExt;

pub(super) struct Ground {
    resolve: Option<(wgpu::RenderPipeline, wgpu::TextureView)>,
    evaluate: wgpu::RenderPipeline,
    apply: wgpu::RenderPipeline,
    field: wgpu::TextureView,
    depth: wgpu::TextureView,
    quality: [u32; 4],
}

impl Ground {
    pub(super) fn new(
        device: &wgpu::Device,
        depth: &wgpu::TextureView,
        width: u32,
        height: u32,
        ms: bool,
    ) -> Option<Self> {
        Self::with_settings(
            device,
            depth,
            width,
            height,
            ms,
            skate2_core::ui::graphics::active(),
        )
    }

    fn with_settings(
        device: &wgpu::Device,
        depth: &wgpu::TextureView,
        width: u32,
        height: u32,
        ms: bool,
        settings: skate2_core::ui::graphics::Settings,
    ) -> Option<Self> {
        let slices = [0, 2, 3, 5][usize::from(settings.occlusion())];
        let steps = [0, 5, 9, 16][usize::from(settings.contacts())];
        if slices == 0 && steps == 0 {
            return None;
        }
        let source = include_str!("ground.wgsl");
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("GTAO and contact shadows"),
            source: wgpu::ShaderSource::Wgsl(if ms {
                source
                    .replace("texture_depth_2d", "texture_depth_multisampled_2d")
                    .replace("1u /*samples*/", "textureNumSamples(depth)")
                    .replace("return source_z(p);", "return textureLoad(resolved,p,0).x;")
                    .replace("textureDimensions(depth)", "textureDimensions(resolved)")
                    .into()
            } else {
                source.into()
            }),
        });
        let pipeline = |entry: &'static str, target| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    targets: &[Some(target)],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let target = |label, format, divisor| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: width.div_ceil(divisor),
                    height: height.div_ceil(divisor),
                    depth_or_array_layers: 1,
                },
                format,
                dimension: wgpu::TextureDimension::D2,
                mip_level_count: 1,
                sample_count: 1,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default())
        };
        // Keep full depth precision for the millimetre-scale contact bias.
        let resolve = ms.then(|| {
            let format = wgpu::TextureFormat::R32Float;
            (
                pipeline("resolve", format.into()),
                target("Nearest MSAA depth in metres", format, 1),
            )
        });
        let format = wgpu::TextureFormat::Rg16Float;
        let field = target("Half-size contact depth and obscurance", format, 2);
        let evaluate = pipeline("evaluate", format.into());
        let apply = pipeline(
            "apply",
            wgpu::ColorTargetState {
                format: super::SCENE_FORMAT,
                write_mask: wgpu::ColorWrites::COLOR,
                blend: Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Zero,
                        dst_factor: wgpu::BlendFactor::Src,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent::REPLACE,
                }),
            },
        );
        Some(Self {
            resolve,
            evaluate,
            apply,
            field,
            depth: depth.clone(),
            quality: [slices, steps, 0, 0],
        })
    }

    pub(super) fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        scene: &wgpu::TextureView,
        clip: [f32; 16],
        light: [f32; 4],
        strength: f32,
    ) {
        let proj = super::final_pass::contact_projection(clip);
        if proj[0] <= 0. || proj[1] <= 0. {
            return;
        }
        let axis = |r: usize| clip[r] * light[0] + clip[r + 4] * light[1] + clip[r + 8] * light[2];
        let direction = [axis(0) / proj[0], -axis(1) / proj[1], axis(3)];
        let len = direction.iter().map(|x| x * x).sum::<f32>().sqrt();
        let mut sun = [0.; 4];
        if len.is_finite() && len > 0.0001 {
            sun = [
                direction[0] / len,
                direction[1] / len,
                direction[2] / len,
                strength,
            ];
        }
        // Immutable per draw, including when two eyes share a submission.
        let bytes: Vec<u8> = proj
            .into_iter()
            .chain(sun)
            .flat_map(f32::to_ne_bytes)
            .chain(self.quality.into_iter().flat_map(u32::to_ne_bytes))
            .collect();
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Contact projection and sun direction"),
            contents: &bytes,
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let mut draw = |pipeline: &wgpu::RenderPipeline, view: &wgpu::TextureView,
                        load, entries: &[wgpu::BindGroupEntry<'_>]| {
            let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Ground lighting"),
                layout: &pipeline.get_bind_group_layout(0),
                entries,
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Ground lighting"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &binding, &[]);
            pass.draw(0..3, 0..1);
        };
        let clear = wgpu::LoadOp::Clear(wgpu::Color::BLACK);
        let mut inputs = [
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&self.depth),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&self.field),
            },
        ];
        if let Some((resolve, depth)) = &self.resolve {
            draw(resolve, depth, clear, &inputs[..2]);
            inputs[1] = wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(depth),
            };
        }
        draw(&self.evaluate, &self.field, clear, &inputs[..2]);
        // Only raw depth needs the projection uniform during upsampling.
        let apply = if self.resolve.is_some() { &inputs[1..] } else { &inputs[..] };
        draw(&self.apply, scene, wgpu::LoadOp::Load, apply);
    }
}

#[cfg(test)]
#[path = "ground_tests.rs"]
mod tests;
