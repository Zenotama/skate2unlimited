use super::{FORMAT, Levels, Pass};

#[test]
fn scrgb_separates_scene_highlights_from_white_ui() {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        eprintln!("No GPU for HDR probe");
        return;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST,
        format: wgpu::TextureFormat::Rgba8Unorm,
        color_space: wgpu::SurfaceColorSpace::Auto,
        width: 7,
        height: 1,
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode: wgpu::CompositeAlphaMode::Opaque,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    };
    let pass = Pass::new(
        &device,
        &config,
        Levels {
            white: 180.,
            peak: 775.,
        },
    );
    let pixels: [[u8; 4]; 7] = [
        [0, 0, 0, 0],
        [128, 128, 128, 255],
        [255; 4],
        [255, 255, 255, 128],
        [255, 255, 255, 0],
        [255, 128, 0, 0],
        [10, 10, 10, 0],
    ];
    let layout = wgpu::TexelCopyBufferLayout {
        bytes_per_row: Some(256),
        ..Default::default()
    };
    let size = pass.texture.size();
    queue.write_texture(
        pass.texture.as_image_copy(),
        pixels.as_flattened(),
        layout,
        size,
    );
    let output = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        view_formats: &[],
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    });
    let read = || {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 256,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            output.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout,
            },
            size,
        );
        queue.submit([pass.draw(&device, &output), encoder.finish()]);
        let (send, receive) = std::sync::mpsc::channel();
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |r| send.send(r).unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        receive.recv().unwrap().unwrap();
        let bytes = buffer.slice(..).get_mapped_range().unwrap();
        let nits = |pixel: usize, channel: usize| {
            let offset = pixel * 8 + channel * 2;
            let bits = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
            if bits == 0 {
                return 0.;
            }
            assert!((0x400..0x7c00).contains(&bits));
            (1. + f32::from(bits & 1023) / 1024.) * 2_f32.powi(i32::from(bits >> 10) - 15) * 80.
        };
        std::array::from_fn::<_, 7, _>(|pixel| std::array::from_fn::<_, 4, _>(|ch| nits(pixel, ch)))
    };
    let sample = read();
    let nits = |i: usize, c: usize| sample[i][c];
    let red: [f32; 7] = std::array::from_fn(|i| nits(i, 0));
    eprintln!("scRGB red channel in nits: {red:?}");
    for (actual, expected) in red
        .into_iter()
        .zip([0., 38.85, 180., 476.33, 775., 775., 0.55])
    {
        assert!((actual - expected).abs() < 0.3);
    }
    assert!((nits(5, 1) - 167.3).abs() < 0.3);
    assert_eq!(nits(5, 2), 0.);
    assert_eq!(nits(4, 3), 80.);

    // The scene is 0.5 in FP16. The SDR composite holds the nearest byte.
    // The FP16 path should reconstruct 0.5 and respect opaque HUD coverage.
    let mut rounded = pixels;
    rounded[0] = [128, 128, 128, 0];
    queue.write_texture(
        pass.texture.as_image_copy(),
        rounded.as_flattened(),
        layout,
        size,
    );
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &pass.light,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.5,
                        g: 0.5,
                        b: 0.5,
                        a: 0.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
    }
    queue.submit([encoder.finish()]);
    let set_levels = |values: [f32; 8]| {
        queue.write_buffer(&pass.buffer, 0, &values.map(f32::to_ne_bytes).concat())
    };
    set_levels([180., 775., 1., 0., 0., 1., 0., 0.]);
    let precise = read();
    assert!((precise[0][0] - 38.53).abs() < 0.05);
    assert_eq!(precise[2][0], 180.);
    set_levels([200., 600., 0., 0., 0., 0., 0., 0.]);
    let adjusted = read();
    assert_eq!(adjusted[2][0], 200.);
    assert_eq!(adjusted[4][0], 200.);
    set_levels([200., 600., 1., 0.5, 0., 0., 0., 0.]);
    let lifted = read();
    assert!(lifted[6][0] > adjusted[6][0]);
    assert_eq!(lifted[4][0], 600.);
    set_levels([200., 600., 1., 0., 1., 0., 0., 0.]);
    let chart = read();
    assert_eq!(chart[5][0], 200.);

    // Run the actual HUD fragment over saturated blue. The half-covered
    // scene may boost blue, never the red or midtone green of the overlay.
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            concat!(
                include_str!("marker_ui.wgsl"),
                r"
            @vertex fn overlay(@builtin(vertex_index) i:u32) -> Out {
                let xy=vec2(f32((i<<1u)&2u),f32(i&2u));
                return Out(vec4(xy*2.-1.,0.,1.),vec2(.5),vec4(1.,.5,0.,.5));
            }
        "
            )
            .into(),
        ),
    });
    let format = config.format.add_srgb_suffix();
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("overlay"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    let view = pass.texture.create_view(&wgpu::TextureViewDescriptor {
        format: Some(format),
        ..Default::default()
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    let blue = wgpu::Color {
        r: 0.,
        g: 0.,
        b: 1.,
        a: 0.,
    };
    let attachment = |view, color| {
        Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(color),
                store: wgpu::StoreOp::Store,
            },
        })
    };
    // First use the light buffer as an opaque white texture for the test draw.
    {
        let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[attachment(&pass.light, wgpu::Color::WHITE)],
            ..Default::default()
        });
    }
    let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&pass.light),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(
                    &device.create_sampler(&Default::default()),
                ),
            },
        ],
    });
    {
        let mut hud = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[attachment(&view, blue)],
            ..Default::default()
        });
        hud.set_pipeline(&pipeline);
        hud.set_bind_group(0, &binding, &[]);
        hud.draw(0..3, 0..1);
    }
    {
        let _scene = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[attachment(&pass.light, wgpu::Color { a: 1., ..blue })],
            ..Default::default()
        });
    }
    queue.submit([encoder.finish()]);
    set_levels([180., 775., 1., 0., 0., 1., 0., 0.]);
    let mixed = read()[0];
    eprintln!("Half covered blue highlight in nits: {mixed:?}");
    for (actual, expected) in mixed.into_iter().zip([90., 19.26, 387.5, 80.]) {
        assert!((actual - expected).abs() < 3., "{mixed:?}");
    }

    // With FP16 selected the presentation must not read the packed composite.
    if let Some(overlay) = &pass.overlay {
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[attachment(
                    overlay,
                    wgpu::Color {
                        r: 0.5,
                        g: 0.107,
                        b: 0.,
                        a: 0.5,
                    },
                )],
                ..Default::default()
            });
        }
        queue.submit([encoder.finish()]);
        queue.write_texture(pass.texture.as_image_copy(), &[0; 28], layout, size);
        set_levels([180., 775., 1., 0., 0., 1., 0., 1.]);
        let precise = read()[0];
        for (actual, expected) in precise.into_iter().zip([90., 19.26, 387.5, 80.]) {
            assert!((actual - expected).abs() < 0.4, "{precise:?}");
        }
        // Original opacity blends the authored 0.5 red over black before
        // decoding. Bright blue behind the HUD only leaks by uncovered area.
        set_levels([180., 775., 1., 0., 0., 1., 0., 2.]);
        let authored = read()[0];
        assert!((authored[0] - 38.53).abs() < 0.2, "{authored:?}");
        assert!((authored[2] - (38.53 + (775. - 180.) * 0.5)).abs() < 0.4, "{authored:?}");

        // A half-intensity linear scene with no UI should measure half paper
        // white. Decoding a second time would reduce this to about 38.5 nits.
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[
                    attachment(&pass.light, wgpu::Color { r: 0.5, g: 0., b: 0., a: 0. }),
                    attachment(overlay, wgpu::Color::TRANSPARENT),
                ],
                ..Default::default()
            });
        }
        queue.submit([encoder.finish()]);
        for mode in [1., 2.] {
            set_levels([180., 775., 1., 0., 0., 1., 0., mode]);
            let linear = read()[0];
            assert!((linear[0] - 90.).abs() < 0.3, "{linear:?}");
        }
    }
}
