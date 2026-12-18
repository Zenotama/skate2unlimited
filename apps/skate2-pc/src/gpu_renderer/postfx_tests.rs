use super::*;
use std::collections::BTreeMap;

#[test]
fn gpu_native_cube_channels_and_bloom_composition() {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
        .expect("PostFX GPU adapter");
    let (device, queue) =
        pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("NIS grade depth"),
        size: wgpu::Extent3d { width: 64, height: 32, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24PlusStencil8,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let depth = depth.create_view(&wgpu::TextureViewDescriptor {
        aspect: wgpu::TextureAspect::DepthOnly,
        ..Default::default()
    });
    let stencil = device.create_texture(&wgpu::TextureDescriptor {
        label: None, size: wgpu::Extent3d { width: 64, height: 32, depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Stencil8, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[],
    }).create_view(&Default::default());
    let overlay = Target::new(&device,64,32,wgpu::TextureFormat::Rgba8Unorm);
    let format = super::super::SCENE_FORMAT;
    let mut post = PostFx::new(&device, format, 64, 32, &depth, &stencil, &overlay.view, false);
    if let Some(error) = pollster::block_on(error_scope.pop()) {
        panic!("{error}");
    }
    let mut error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let output = Target::new(&device, 64, 32, format);
    let capture = Target::new(&device, 64, 32, wgpu::TextureFormat::Rgba8Unorm);
    let blit = wgpu::util::TextureBlitter::new(&device, capture.texture.format());
    assert_eq!(post.targets[4].texture.format(), wgpu::TextureFormat::Rgba16Float);
    assert_eq!(post.targets[8].texture.format(), wgpu::TextureFormat::Rgba16Float);
    let mut neutral = Vec::new();
    for z in 0..32 {
        for y in 0..32 {
            for x in 0..32 {
                neutral.extend_from_slice(&[
                    ((31 - y) * 255 / 31) as u8,
                    (x * 255 / 31) as u8,
                    (z * 255 / 31) as u8,
                    255,
                ]);
            }
        }
    }
    let mut assets = Assets {
        cubes: BTreeMap::from([(DEFAULT_CUBE, neutral.into())]),
        city_cubes: BTreeMap::new(),
        blooms: BTreeMap::new(),
        exposures: BTreeMap::new(),
        location: [0; 3],
        matrix: math::colour_matrix(1., 0.5, 1., [0.; 3], [1.; 3]),
        hom: Default::default(),
        bloom_sample_offset: 0.,
        watermark_position: [0.;2],
        deck_ao: [0.; 4],
    };
    for (cinematic, red, white_fade, bloom, expected) in [
        (false, 0.2, 0., [1., 0., 0., 0., 0.], [72i32, 144, 216]),
        (true, 0.2, 0., [1., 0., 0., 0., 0.], [72, 144, 216]),
        // Neutral LUT: sqrt(1.41^2 * light + glare * (fine + medium)
        // * max(light - .02, 0) / .98). Full fade uses glare 1 instead of .65.
        (false, 0.2, 0., [0.02, 0., 0., 0.5, 0.25], [76, 159, 240]),
        (true, 0.2, 0., [0.02, 0., 0., 0.5, 0.25], [76, 159, 240]),
        (false, 0.2, 1., [0.02, 0., 0., 0.5, 0.25], [79, 166, 252]),
        (true, 0.2, 1., [0.02, 0., 0., 0.5, 0.25], [79, 166, 252]),
        // Red exceeds the LUT domain. The SDR output stays saturated,
        // while the graded light buffer carries the excess separately.
        (false, 1.25, 0., [1., 0., 0., 0., 0.], [255, 228, 216]),
        // Uniform HDR source exercises extraction, reduction, blur and add.
        (false, 3.5, 0., [0., 0., 0., 0.5, 0.25], [255, 254, 241]),
    ] {
        let frame = Frame {
            bloom,
            exposure: [0.25, 0.1, 2., 0.15],
            cube: DEFAULT_CUBE,
            dt: 1. / 60.,
            updated_at: std::time::Instant::now(),
            cinematic, camera_planes: None,
            final_mult: [1.; 4],
            keep_matrices: false, tazer: false, hom: None,
            // Default ICE values: both grades the identity, nothing rolled.
            ice: cinematic.then(|| crate::render_postfx::IceInputs {
                radial_blur: 0.,
                scanline: 0.,
                fisheye: 1.,
                matrices: [math::colour_matrix(1., 0.5, 1., [0.; 3], [1.; 3]); 2],
                lerp: [40., 150.],
                tonemap: 0.,
                planes: [0.2, 1000.],
            }),
            fe_online_menu: false,
            luminance_scale: 1.0, city: None, lighting: None,
            white_fade,
        };
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                multiview_mask: None,
                label: Some("known linear-light scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    depth_slice: None,
                    view: post.scene_view(),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: if red > 1. { red } else { red * red },
                            g: if red > 1. { 0.401 } else { 0.4 * 0.4 },
                            b: 0.6 * 0.6,
                            a: 1.,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        }
        post.record(&device, &queue, &mut encoder, &output.view, &assets, &frame, None, None, false)
            .unwrap();
        let read = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 256 * 33,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        blit.copy(&device, &mut encoder, &output.view, &capture.view);
        encoder.copy_texture_to_buffer(
            capture.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &read,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(256),
                    rows_per_image: Some(32),
                },
            },
            capture.texture.size(),
        );
        for (offset, src) in [
            (0, &post.scene.texture),
            (8, &output.texture),
            (16, &post.targets[0].texture),
            (24, &post.targets[7].texture),
        ] {
            encoder.copy_texture_to_buffer(
                src.as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: &read,
                    layout: wgpu::TexelCopyBufferLayout { offset: 256 * 32 + offset, ..Default::default() },
                },
                wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            );
        }
        queue.submit(Some(encoder.finish()));
        post.after_submit();
        read.slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        if let Some(error) = pollster::block_on(error_scope.pop()) {
            panic!("{error}");
        }
        error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let pixels = read.slice(..).get_mapped_range().unwrap();
        let (sdr, fp16) = pixels.split_at(256 * 32);
        let half = |i: usize| u16::from_le_bytes([fp16[i], fp16[i + 1]]);
        if red > 1. {
            // 0.401 is between adjacent byte values. Allow half-float rounding.
            assert!((0x366a..=0x366b).contains(&half(2)));
            if red > 3. {
                assert_eq!(half(16), 0x4300); // 3.5 after extraction
                let combined = half::f16::from_bits(half(24)).to_f32();
                // The truncated Gaussian loses a little energy on both axes.
                let axis: f32 = math::blur_samples(32).iter().map(|tap| tap[2]).sum();
                let predicted = 3.5 * 0.75 * 0.65 * axis * axis;
                assert!((combined - predicted).abs() < 0.005, "{combined} vs {predicted}");
                assert!(half(22) <= 0x3c00); // normalized meter alpha
            } else {
                assert_eq!(half(0), 0x3d00); // red 1.25
            }
            assert!((0x3e00..=0x4000).contains(&half(14))); // excess above 1.5
        } else if !cinematic && bloom[0] > 0.99 {
            assert_eq!(half(14), 0x3c00); // no excess
        }
        for pixel in sdr.chunks_exact(4) {
            for (actual, expected) in pixel[..3].iter().zip(expected) {
                assert!(
                    // The lens now receives light. Convert the reference display values.
                    (f64::from(*actual) - f64::from(expected).powi(2) / 255.).abs() <= 3.,
                    "cinematic={cinematic}, bloom={bloom:?}: {pixel:?}"
                );
            }
        }
        drop(pixels);
        read.unmap();
    }
    // A retained scene is rendered multiple times between 60Hz updates.
    // Neither exposure feedback nor an in-progress LUT transition may consume
    // its presentation delta again on those extra redraws.
    assets.cubes.insert(1, assets.cubes[&DEFAULT_CUBE].clone());
    let frame = Frame {
        bloom: [1., 0., 0., 0., 0.],
        exposure: [0.25, 0.1, 2., 0.15],
        cube: 1,
        dt: 1. / 60.,
        updated_at: std::time::Instant::now(),
        cinematic: false, camera_planes: None,
        final_mult: [1.; 4],
        keep_matrices: false, tazer: false, hom: None,
        ice: None, fe_online_menu: false, luminance_scale: 1.0, city: None, lighting: None, white_fade: 0.0,
    };
    post.exposure = 1.;
    post.exposure_time = 0.;
    post.luminance = Some(0.);
    let mut first = None;
    for _ in 0..4 {
        let mut encoder = device.create_command_encoder(&Default::default());
        post.record(&device, &queue, &mut encoder, &output.view, &assets, &frame, None, None, false).unwrap();
        queue.submit(Some(encoder.finish()));
        post.after_submit();
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let state = (post.exposure, post.cube_blend);
        if first.is_none() {
            assert_eq!(post.exposure, math::adapt(1., post.luminance.unwrap(), frame.exposure));
        }
        assert_eq!(*first.get_or_insert(state), state);
    }
    assert!((post.cube_blend - 1. / 360.).abs() < 1e-7);
    assert_ne!(post.exposure, 1.);

    // Blend black to white. A halfway step must store linear 0.5 (roughly
    // 180 on the native display scale), instead of a byte-truncated 127/255.
    assets.cubes.insert(2, vec![0; 32*32*32*4].into());
    assets.cubes.insert(3, vec![255; 32*32*32*4].into());
    post.update_cube(&queue, &assets, 1, 6., &frame, false).unwrap();
    post.update_cube(&queue, &assets, 2, 6., &frame, false).unwrap();
    post.update_cube(&queue, &assets, 3, 3., &frame, false).unwrap();
    let midpoint = half::f16::from_le_bytes([post.cube_pixels[0], post.cube_pixels[1]]);
    assert_eq!(midpoint.to_f32(), 0.5);
    assert_eq!(&post.cube_pixels[6..8], &half::f16::ONE.to_le_bytes());
    assert!(pollster::block_on(error_scope.pop()).is_none());
}
