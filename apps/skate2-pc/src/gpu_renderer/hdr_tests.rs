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
}
