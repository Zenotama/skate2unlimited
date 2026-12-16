//! Dynamic-only local reflection probe. Share the resident map's geometry
//! and diffuse bindings. No scene, mesh or texture cache survives a swap here.
use super::{
    ClipVolume, Containment, GpuMap, INSTANCE_ATTRIBUTES, INSTANCE_STRIDE, MESH_ATTRIBUTES,
};

const SIZE: u32 = 256;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

pub(crate) struct Probe {
    pub(crate) view: wgpu::TextureView,
    faces: [wgpu::TextureView; 6],
    depth: wgpu::TextureView,
    camera: wgpu::Buffer,
    binding: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
    next: usize,
    origin: Option<[f32; 3]>,
}

// WebGPU cube order. NDC y points up and the first texel row is at the top.
fn face_clip(i: usize, eye: [f32; 3]) -> [f32; 16] {
    let (x, y, z) = match i {
        0 => ([0., 0., -1.], [0., 1., 0.], [1., 0., 0.]),
        1 => ([0., 0., 1.], [0., 1., 0.], [-1., 0., 0.]),
        2 => ([1., 0., 0.], [0., 0., -1.], [0., 1., 0.]),
        3 => ([1., 0., 0.], [0., 0., 1.], [0., -1., 0.]),
        4 => ([1., 0., 0.], [0., 1., 0.], [0., 0., 1.]),
        _ => ([-1., 0., 0.], [0., 1., 0.], [0., 0., -1.]),
    };
    let offset = |a: [f32; 3]| -(eye[0] * a[0] + eye[1] * a[1] + eye[2] * a[2]);
    let k = 145. / (145. - 0.24);
    [
        x[0],
        y[0],
        k * z[0],
        z[0],
        x[1],
        y[1],
        k * z[1],
        z[1],
        x[2],
        y[2],
        k * z[2],
        z[2],
        offset(x),
        offset(y),
        k * (offset(z) - 0.24),
        offset(z),
    ]
}

impl Probe {
    pub(crate) fn new(device: &wgpu::Device, diffuse: &wgpu::BindGroupLayout) -> Self {
        let target = |format, layers| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("City reflection target"),
                size: wgpu::Extent3d {
                    width: SIZE,
                    height: SIZE,
                    depth_or_array_layers: layers,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        };
        let cube = target(FORMAT, 6);
        let view = cube.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::Cube),
            ..Default::default()
        });
        let faces = std::array::from_fn(|i| {
            cube.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_array_layer: i as u32,
                array_layer_count: Some(1),
                ..Default::default()
            })
        });
        let depth = target(DEPTH, 1).create_view(&Default::default());
        let camera = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("City reflection camera"),
            size: 96,
            mapped_at_creation: false,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("City reflection view"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                count: None,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            }],
        });
        let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera.as_entire_binding(),
            }],
        });
        let program = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Opaque city reflection"),
            source: wgpu::ShaderSource::Wgsl(include_str!("city_probe.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout), Some(diffuse)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Opaque city reflection"),
            layout: Some(&pipeline_layout),
            cache: None,
            multiview_mask: None,
            vertex: wgpu::VertexState {
                module: &program,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 20,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &MESH_ATTRIBUTES,
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: INSTANCE_STRIDE,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &INSTANCE_ATTRIBUTES[..4],
                    }),
                ],
            },
            fragment: Some(wgpu::FragmentState {
                module: &program,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(FORMAT.into())],
            }),
            primitive: Default::default(),
            multisample: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
        });
        Self {
            view,
            faces,
            depth,
            camera,
            binding,
            pipeline,
            next: 0,
            origin: None,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.origin = None;
    }

    pub(crate) fn capture(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        queue: &wgpu::Queue,
        map: &GpuMap,
        hour: f32,
    ) {
        let eye = map.camera();
        let reset = self
            .origin
            .is_none_or(|old| (0..3).any(|i| (old[i] - eye[i]).abs() > 8.));
        self.origin = Some(eye);
        if reset {
            self.next = 0;
        }
        let face = self.next;
        self.next = (face + 1) % 6;
        let clip = face_clip(face, eye);
        let volume = ClipVolume::new(&clip);
        let (s, c) = ((hour - 12.) * std::f32::consts::TAU / 24.).sin_cos();
        let data: Vec<_> = clip
            .into_iter()
            .chain(eye)
            .chain([1., -s, 0.9 * c, -0.43589 * c, 0.])
            .flat_map(f32::to_ne_bytes)
            .collect();
        queue.write_buffer(&self.camera, 0, &data);
        for i in 0..6 {
            if !reset && i != face {
                continue;
            }
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("City cube face"),
                multiview_mask: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.faces[i],
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    stencil_ops: None,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: wgpu::StoreOp::Discard,
                    }),
                }),
            });
            if i != face {
                continue;
            }
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.binding, &[]);
            pass.set_vertex_buffer(1, map.instances.slice(..));
            let mut draws = 0;
            for (index, obj) in map.objects.iter().enumerate() {
                let Some(diffuse) = &obj.probe else { continue };
                if obj
                    .bounds
                    .as_ref()
                    .is_some_and(|b| matches!(volume.classify(b), Containment::Outside))
                {
                    continue;
                }
                let instance = index as u32;
                pass.set_bind_group(1, diffuse.as_ref(), &[]);
                pass.set_vertex_buffer(0, obj.mesh.vertices.slice(..));
                pass.set_index_buffer(obj.mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
                for (island, (range, base)) in obj.mesh.draws.iter().enumerate() {
                    if obj
                        .island_bounds
                        .get(island)
                        .and_then(Option::as_ref)
                        .is_some_and(|b| matches!(volume.classify(b), Containment::Outside))
                    {
                        continue;
                    }
                    pass.draw_indexed(range.clone(), *base, instance..instance + 1);
                    draws += 1;
                }
            }
            if std::env::var_os("SKATE2_TRACE_CITY_PROBE").is_some() {
                eprintln!("city probe face={face} draws={draws} reset={reset}");
            }
        }
    }
}
