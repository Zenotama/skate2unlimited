//! Vulkan regression for the Dynamic meter using the production shader.
#[test]
fn adapt_between_shadow_and_open_sky() {
    let program = include_str!("../src/gpu_renderer/eye_adaptation.wgsl");
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        eprintln!("No adapter available for the exposure probe");
        return;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("exposure regression"),
        source: wgpu::ShaderSource::Wgsl(program.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        cache: None,
        compilation_options: Default::default(),
        label: None,
        layout: None,
        module: &shader,
        entry_point: Some("meter"),
    });
    let output = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let timing = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        mapped_at_creation: false,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let size = wgpu::Extent3d {
        width: 64,
        height: 32,
        depth_or_array_layers: 1,
    };
    let scene = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        view_formats: &[],
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
    });
    let view = scene.create_view(&Default::default());
    let entries = [
        wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(&view),
        },
        wgpu::BindGroupEntry {
            binding: 1,
            resource: output.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 2,
            resource: timing.as_entire_binding(),
        },
    ];
    let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });

    let meter = |value: u8, reset: bool, patch: bool| {
        let mut pixels = vec![value; 64 * 32 * 4];
        if patch {
            pixels[16 * 256 + 120..16 * 256 + 136].fill(255);
        }
        queue.write_texture(
            scene.as_image_copy(),
            &pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: None,
            },
            size,
        );
        let data: Vec<_> = [0.05_f32, 1., if reset { 1. } else { 0. }, 0.]
            .into_iter()
            .flat_map(f32::to_ne_bytes)
            .collect();
        queue.write_buffer(&timing, 0, &data);
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &binding, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, 16);
        queue.submit(Some(encoder.finish()));
        let (send, receive) = std::sync::mpsc::channel();
        readback
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |r| send.send(r).unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        receive.recv().unwrap().unwrap();
        let bytes = readback.slice(..).get_mapped_range().unwrap();
        let actual: Vec<_> = bytes
            .chunks_exact(4)
            .map(|b| f32::from_ne_bytes(b.try_into().unwrap()))
            .collect();
        drop(bytes);
        readback.unmap();

        actual
    };
    let shade = meter(18, true, false);
    let lamp = meter(18, true, true);
    let leaving = meter(234, false, false);
    let bright = meter(234, true, false);
    let entering = meter(18, false, false);
    if let Some(error) = pollster::block_on(error_scope.pop()) {
        panic!("{error}");
    }
    eprintln!(
        "shade {shade:?} small lamp {lamp:?} into sun {leaving:?} sky {bright:?} into shade {entering:?}"
    );
    assert!((1.1..1.4).contains(&shade[0]) && (0.79..0.98).contains(&bright[0]));
    assert!(lamp[1] > shade[1] && (lamp[0] - shade[0]).abs() < 0.01);
    assert!(leaving[0] < lamp[0] && leaving[0] > bright[0]);
    assert!(entering[0] > bright[0] && entering[0] < shade[0]);
    assert!(lamp[0] - leaving[0] > entering[0] - bright[0]);
    assert!(bright[2] > 0.8_f32 && shade[2] == 0.);
}

/// Probe the actual filter chain at an odd size. A single 4x4 lamp should
/// retain its core, light pixels outside the old blur and leave far black alone.
#[test]
fn glare_has_a_finite_skirt() {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        return;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            include_str!("../src/gpu_renderer/eye_adaptation.wgsl").into(),
        ),
    });
    let image = |side, format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | usage,
            view_formats: &[],
        })
    };
    let scene = image(
        127,
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureUsages::COPY_DST,
    );
    let mut lamp = vec![0; 127 * 127 * 4];
    for y in 64..68 {
        lamp[(127 * y + 64) * 4..(127 * y + 68) * 4].fill(255);
    }
    let layout = wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(127 * 4),
        rows_per_image: None,
    };
    queue.write_texture(scene.as_image_copy(), &lamp, layout, scene.size());
    let ping = || {
        image(
            32,
            wgpu::TextureFormat::Rgba16Float,
            wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
        )
    };
    let (a, b) = (ping(), ping());
    let mut encoder = device.create_command_encoder(&Default::default());
    for (name, src, dst) in [
        ("extract_glare", &scene, &a),
        ("blur_glare", &a, &b),
        ("diffuse_glare", &b, &a),
    ] {
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            module: &shader,
            entry_point: Some(name),
            cache: None,
            layout: None,
            compilation_options: Default::default(),
        });
        let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(
                        &src.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(
                        &dst.create_view(&Default::default()),
                    ),
                },
            ],
        });
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &binding, &[]);
        pass.dispatch_workgroups(4, 4, 1);
    }
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 8192,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        a.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                bytes_per_row: Some(256),
                ..layout
            },
        },
        a.size(),
    );
    queue.submit(Some(encoder.finish()));
    let (send, receive) = std::sync::mpsc::channel();
    buffer
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |r| send.send(r).unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    receive.recv().unwrap().unwrap();
    let bytes = buffer.slice(..).get_mapped_range().unwrap();
    // Half-float positive finite values sort in unsigned bit order.
    let red = |x: usize| u16::from_le_bytes([bytes[4096 + x * 8], bytes[4097 + x * 8]]);
    assert!(red(16) < 0x7c00 && red(16) > red(20) && red(20) > 0);
    assert_eq!(red(20), red(12));
    assert_eq!(red(31), 0);
}
