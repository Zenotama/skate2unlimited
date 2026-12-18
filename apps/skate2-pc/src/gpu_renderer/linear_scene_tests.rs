use super::super::SCENE_FORMAT;
use super::{Encode, Output};

#[test]
fn blend_and_resolve_before_gamma_preserving_alpha_and_headroom() {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        eprintln!("No GPU for linear scene probe");
        return;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let byte = wgpu::TextureFormat::Rgba8Unorm;
    let encode = Encode::new(&device, byte);
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            r"
        @vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
            let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
            return vec4<f32>(p * 2. - 1., 0., 1.);
        }
        @fragment fn fs() -> @location(0) vec4<f32> {
            return vec4<f32>(1., 0., 0., 0.5);
        }"
            .into(),
        ),
    });
    let size = wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
    };
    let attachment = wgpu::TextureUsages::RENDER_ATTACHMENT;
    let texture = |format, sample_count, extra| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: attachment | extra,
            view_formats: &[],
        })
    };
    let raw = texture(SCENE_FORMAT, 1, wgpu::TextureUsages::TEXTURE_BINDING)
        .create_view(&Default::default());
    for count in [1, 4] {
        let ms = (count > 1).then(|| {
            texture(SCENE_FORMAT, count, wgpu::TextureUsages::empty())
                .create_view(&Default::default())
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: SCENE_FORMAT,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count,
                mask: 0b0101,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: ms.as_ref().unwrap_or(&raw),
                    depth_slice: None,
                    resolve_target: ms.as_ref().map(|_| &raw),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.,
                            g: 26.,
                            b: 1.,
                            a: 0.,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&pipeline);
            pass.draw(0..3, 0..1);
        }
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 1024,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        for (format, offset, output, dynamic) in [
            (byte, 0, Output::Startup, false),
            (SCENE_FORMAT, 256, Output::PostFx, false),
            (SCENE_FORMAT, 512, Output::PostFx, true),
            (SCENE_FORMAT, 768, Output::Ungraded, false),
        ] {
            let target = texture(format, 1, wgpu::TextureUsages::COPY_SRC);
            encode.record(
                &device,
                &mut encoder,
                &raw,
                &target.create_view(&Default::default()),
                output,
                dynamic,
            );
            encoder.copy_texture_to_buffer(
                target.as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset,
                        ..Default::default()
                    },
                },
                size,
            );
        }
        queue.submit([encoder.finish()]);
        let (send, receive) = std::sync::mpsc::channel();
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |r| send.send(r).unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        receive.recv().unwrap().unwrap();
        let bytes = buffer.slice(..).get_mapped_range().unwrap();
        // Half transparent red over blue, covering half the samples at 4x.
        let expected = if count == 1 {
            [156, 255, 156, 128]
        } else {
            [119, 255, 175, 64]
        };
        for (actual, wanted) in bytes[..4].iter().zip(expected) {
            assert!(actual.abs_diff(wanted) <= 1, "{count}x: {:?}", &bytes[..4]);
        }
        let half = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
        if count == 1 {
            // Tone after blending gives 0.375 red, versus 0.25 if
            // each surface had already been compressed before blending.
            assert_eq!(half(256), 0x3600);
            assert_eq!(half(258), 0x4000); // 13 * 0.125 + 0.375
            assert!((0x3d80..=0x3d90).contains(&half(514))); // Dynamic knee at 13
            assert_eq!(half(518), 0x3800);
            assert!((0x3da7..=0x3da9).contains(&half(770))); // ungraded sqrt(2)
            assert_eq!(half(262), 0x3800); // alpha = 0.5
        } else {
            assert_eq!(half(262), 0x3400); // alpha = 0.25
        }
    }
}
