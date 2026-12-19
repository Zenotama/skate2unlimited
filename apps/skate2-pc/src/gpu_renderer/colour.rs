//! Separate colour and data views of the same native texture. Generate a
//! chain only on first use by a material, never for UI or packed masks.
use super::GpuTexture;
use std::sync::{Arc, OnceLock};
use wgpu::{Device, Queue, TextureFormat, TextureView, TextureViewDescriptor};

pub(super) type Generator = Arc<OnceLock<Filter>>;

pub(super) struct Filter {
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
}

impl Filter {
    fn new(device: &Device, format: TextureFormat) -> Self {
        // The blitter helper sets only mag_filter. Reducing a mip needs
        // linear minification even when sampling a single-level view.
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            min_filter: wgpu::FilterMode::Linear,
            mag_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Linear colour reduction"),
            source: wgpu::ShaderSource::Wgsl(
                r"
                struct Corner { @builtin(position) pos:vec4<f32>, @location(0) uv:vec2<f32> }
                @vertex fn vs(@builtin(vertex_index) i:u32)->Corner {
                    let uv=vec2<f32>(f32(i&1u),f32(i>>1u))*2.;
                    return Corner(vec4(uv*vec2(2.,-2.)+vec2(-1.,1.),0.,1.),uv);
                }
                @group(0) @binding(0) var src:texture_2d<f32>;
                @group(0) @binding(1) var s:sampler;
                @fragment fn fs(c:Corner)->@location(0) vec4<f32> {
                    return textureSampleLevel(src,s,c.uv,0.);
                }"
                .into(),
            ),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Linear colour reduction"),
            layout: None,
            cache: None,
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
                targets: &[Some(format.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
        });
        Self { pipeline, sampler }
    }
    fn copy(
        &self,
        device: &Device,
        encoder: &mut wgpu::CommandEncoder,
        src: &TextureView,
        dest: &TextureView,
    ) {
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Colour mip"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(src),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: dest,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
}
pub(super) const SAMPLE: &str = include_str!("colour.wgsl");

pub(super) fn configure(source: &str) -> String {
    let source = if skate2_core::ui::graphics::active().materials() {
        source.to_owned()
    } else {
        source.replace("const LINEAR_MATERIALS:bool=true;", "const LINEAR_MATERIALS:bool=false;")
    };
    source.replace(
        "const LINEAR_DIFFUSE:bool=true;",
        if skate2_core::ui::graphics::active().linear() {
            "const LINEAR_DIFFUSE:bool=true;"
        } else {
            "const LINEAR_DIFFUSE:bool=false;"
        },
    )
}

impl GpuTexture {
    // Dynamic objects and effects keep their authored mip chains. Cube
    // faces must stay a cube, never a generated 2D array view.
    pub(super) fn native_colour(&self) -> &TextureView {
        if !skate2_core::ui::graphics::active().linear() {
            return &self.view;
        }
        self.colour[0].get_or_init(|| {
            let texture = self.view.texture();
            texture.create_view(&TextureViewDescriptor {
                format: Some(texture.format().add_srgb_suffix()),
                dimension: self.cube.then_some(wgpu::TextureViewDimension::Cube),
                ..Default::default()
            })
        })
    }

    pub(super) fn colour_view(
        &self,
        device: &Device,
        queue: &Queue,
        generator: &Generator,
    ) -> &TextureView {
        self.filtered_view(
            device,
            queue,
            generator,
            skate2_core::ui::graphics::active(),
        )
    }

    fn filtered_view(
        &self,
        device: &Device,
        queue: &Queue,
        generator: &Generator,
        prefs: skate2_core::ui::graphics::Settings,
    ) -> &TextureView {
        // Streamed proxies can outlive a lighting change. Never reuse a
        // generated chain for a profile requesting the native texture.
        if !prefs.linear() && !prefs.mips() {
            return &self.view;
        }
        let slot = if prefs.mips() { 1 + usize::from(prefs.linear()) } else { 0 };
        self.colour[slot].get_or_init(|| {
            let tex = self.view.texture();
            let srgb = tex.format().add_srgb_suffix();
            let original = tex.create_view(&TextureViewDescriptor {
                format: Some(srgb),
                ..Default::default()
            });
            let side = tex.width().max(tex.height());
            // Never replace authored chains or render-to-texture feeds.
            // Bound the additional allocation for uncompressed copies.
            if !prefs.mips()
                || tex.mip_level_count() != 1
                || !(16..=1024).contains(&side)
                || tex.usage().contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
            {
                return if prefs.linear() {
                    original
                } else {
                    (*self.view).clone()
                };
            }
            let count = side.ilog2() + 1;
            let format = TextureFormat::Rgba8UnormSrgb;
            let chain = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Linear colour mip chain"),
                size: tex.size(),
                dimension: wgpu::TextureDimension::D2,
                format,
                mip_level_count: count,
                sample_count: 1,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[format.remove_srgb_suffix()],
            });
            let mut encoder = device.create_command_encoder(&Default::default());
            let blit = generator.get_or_init(|| Filter::new(device, format));
            let mut source = original;
            for level in 0..count {
                let dest = chain.create_view(&TextureViewDescriptor {
                    base_mip_level: level,
                    mip_level_count: Some(1),
                    ..Default::default()
                });
                blit.copy(device, &mut encoder, &source, &dest);
                source = dest;
            }
            queue.submit([encoder.finish()]);
            chain.create_view(&TextureViewDescriptor {
                format: Some(if prefs.linear() {
                    format
                } else {
                    format.remove_srgb_suffix()
                }),
                ..Default::default()
            })
        })
    }
}

#[test]
fn generated_mips_average_light_without_replacing_native_data() {
    use wgpu::{TextureDimension, TextureUsages as Usage};
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        return;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let format = TextureFormat::Rgba8Unorm;
    let make = |side, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 1,
            },
            dimension: TextureDimension::D2,
            format,
            mip_level_count: 1,
            sample_count: 1,
            usage,
            view_formats: &[format.add_srgb_suffix()],
        })
    };
    let original = make(16, Usage::TEXTURE_BINDING | Usage::COPY_DST);
    let checker: [[u8; 4]; 256] =
        std::array::from_fn(|i| [if (i + i / 16) % 2 == 0 { 0 } else { 255 }; 4]);
    queue.write_texture(
        original.as_image_copy(),
        checker.as_flattened(),
        wgpu::TexelCopyBufferLayout {
            bytes_per_row: Some(64),
            ..Default::default()
        },
        original.size(),
    );
    let image = GpuTexture {
        view: Arc::new(original.create_view(&Default::default())),
        colour: Default::default(),
        cube: false,
        binding: None,
    };
    let generator = Generator::default();
    let sample = || image.filtered_view(&device, &queue, &generator, Default::default());
    assert!(std::ptr::eq(sample(), sample()));
    assert_eq!(image.view.texture().mip_level_count(), 1);
    assert_eq!(sample().texture().mip_level_count(), 5);
    let last = sample().texture().create_view(&TextureViewDescriptor {
        base_mip_level: 4,
        mip_level_count: Some(1),
        ..Default::default()
    });
    let output = make(1, Usage::RENDER_ATTACHMENT | Usage::COPY_SRC);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 256,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    wgpu::util::TextureBlitter::new(&device, format).copy(
        &device,
        &mut enc,
        &last,
        &output.create_view(&Default::default()),
    );
    enc.copy_texture_to_buffer(
        output.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: Default::default(),
        },
        output.size(),
    );
    queue.submit([enc.finish()]);
    let (tx, rx) = std::sync::mpsc::channel();
    buffer
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |r| tx.send(r).unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    rx.recv().unwrap().unwrap();
    let bytes = buffer.slice(..).get_mapped_range().unwrap();
    assert!(
        bytes[..4].iter().all(|v| v.abs_diff(128) <= 2),
        "{:?}",
        &bytes[..4]
    );
}
