use super::Ground;

// Draw a 10 cm depth step in front of a planar receiver. Move the
// directional light to the other side without changing the depth image.
#[test]
fn horizon_and_light_direction_preserve_open_ground_and_coverage() {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        return;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let single = depth_step(&device, &queue, 1);
    let msaa = depth_step(&device, &queue, 4);
    for (a, b) in single.into_iter().zip(msaa) {
        assert!((a - b).abs() < 0.001, "1x {a}, 4x {b}");
    }
}

fn depth_step(device: &wgpu::Device, queue: &wgpu::Queue, samples: u32) -> [f32; 3] {
    use wgpu::TextureUsages as U;
    let size = wgpu::Extent3d {
        width: 256,
        height: 128,
        depth_or_array_layers: 1,
    };
    let make = |format, usage, sample_count| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            dimension: wgpu::TextureDimension::D2,
            mip_level_count: 1,
            sample_count,
            format,
            usage,
            view_formats: &[],
        })
    };
    let depth = make(
        wgpu::TextureFormat::Depth32Float,
        U::RENDER_ATTACHMENT | U::TEXTURE_BINDING,
        samples,
    );
    let view = depth.create_view(&Default::default());
    let target = make(
        super::super::SCENE_FORMAT,
        U::COPY_DST | U::COPY_SRC | U::RENDER_ATTACHMENT,
        1,
    );
    let rgb = target.create_view(&Default::default());
    let mut effect = Ground::with_settings(
        device,
        &view,
        size.width,
        size.height,
        samples > 1,
        skate2_core::ui::graphics::Settings::default(),
    )
    .unwrap();
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            r"
        @vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4<f32>{
            let xy=vec2<f32>(f32(i&1u),f32(i>>1u));
            return vec4(xy*4.-1.,1.-.1/1.9,1.);
        }"
            .into(),
        ),
    });
    let plane = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: None,
        depth_stencil: Some(wgpu::DepthStencilState {
            format: depth.format(),
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: samples,
            // Only the last sample sees the step. Sample zero and averaged
            // depth would both give incorrect contact lighting here.
            mask: 1 << (samples - 1),
            ..Default::default()
        },
        primitive: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    let mut render = |quality, direction| {
        effect.quality = quality;
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &rgb,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 1.,
                            g: 1.,
                            b: 1.,
                            a: 0.25,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.insert_debug_marker("Clear lighting");
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.95),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&plane);
            pass.set_scissor_rect(128, 0, 128, 128);
            pass.draw(0..3, 0..1);
        }
        effect.record(
            device,
            &mut encoder,
            &rgb,
            [
                1., 0., 0., 0., 0., 2., 0., 0., 0., 0., 1., 1., 0., 0., -0.1, 0.,
            ],
            [direction, 0., -0.4, 0.],
            1.,
        );
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 2048,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut source = target.as_image_copy();
        source.origin.y = 64;
        encoder.copy_texture_to_buffer(
            source,
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: Default::default(),
            },
            wgpu::Extent3d { height: 1, ..size },
        );
        queue.submit([encoder.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |r| tx.send(r).unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        rx.recv().unwrap().unwrap();
        let bytes = buffer.slice(..).get_mapped_range().unwrap();
        let read =
            |offset: usize| half::f16::from_le_bytes([bytes[offset], bytes[offset + 1]]).to_f32();
        assert_eq!(read(8 * 20), 1.);
        assert_eq!(read(8 * 150), 1.);
        assert!((0..256).all(|x| read(x * 8 + 6) == 0.25));
        (112..128).map(|x| read(x * 8)).fold(1., f32::min)
    };
    let ao = render([3, 0, 0, 0], 1.);
    let shadow = render([0, 9, 0, 0], 1.);
    let away = render([0, 9, 0, 0], -1.);
    eprintln!("GTAO {ao}, directional contact {shadow}, facing away {away}");
    assert!(ao < 0.99 && shadow < 0.99 && away == 1.);
    [ao, shadow, away]
}
