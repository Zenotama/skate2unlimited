//! Outdoor local reflection probe. Share the resident map's geometry
//! and diffuse bindings. No scene, mesh or texture cache survives a swap here.
use super::{
    ClipVolume, Containment, GpuMap, INSTANCE_ATTRIBUTES, INSTANCE_STRIDE, MESH_ATTRIBUTES,
};

use super::super::{GpuObject, character, dynamic_object as dynamic, lamp_shadows, light_grid};
const BINS: usize = 256 * 16 + light_grid::GRID_BYTES;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

pub(crate) struct Probe {
    pub(crate) view: wgpu::TextureView,
    faces: [wgpu::TextureView; 6],
    depth: wgpu::TextureView,
    camera: wgpu::Buffer,
    restart_views: wgpu::Buffer,
    binding: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
    vehicles: wgpu::RenderPipeline,
    pedestrians: [wgpu::RenderPipeline; 2],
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
    pub(crate) fn new(
        device: &wgpu::Device,
        diffuse: &wgpu::BindGroupLayout,
        rows: &wgpu::BindGroupLayout,
        dynamic_layout: &wgpu::BindGroupLayout,
        street: &wgpu::TextureView,
    ) -> Self {
        let size = skate2_core::ui::graphics::active().probe_size().max(1);
        let target = |format, layers| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("City reflection target"),
                size: wgpu::Extent3d {
                    width: size,
                    height: size,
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
            size: 96 + BINS as u64 + 16,
            mapped_at_creation: false,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("City reflection view"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    count: None,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                },
                lamp_shadows::layout(1),
            ],
        });
        let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: camera.as_entire_binding(),
                },
                lamp_shadows::binding(1, street),
            ],
        });
        let common = crate::gpu_renderer::colour::configure(concat!(
            include_str!("colour.wgsl"),
            include_str!("city_probe.wgsl"),
            "\n",
            include_str!("local_lights.wgsl")
        ));
        let pipeline_for =
            |name: &str,
             source: String,
             layouts: &[Option<&wgpu::BindGroupLayout>],
             buffers: &[Option<wgpu::VertexBufferLayout>]| {
                let program = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some(name),
                    source: wgpu::ShaderSource::Wgsl(source.into()),
                });
                let groups = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some(name),
                    bind_group_layouts: layouts,
                    immediate_size: 0,
                });
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(name),
                    layout: Some(&groups),
                    cache: None,
                    multiview_mask: None,
                    vertex: wgpu::VertexState {
                        module: &program,
                        entry_point: Some("vs"),
                        compilation_options: Default::default(),
                        buffers,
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
                })
            };
        let opaque = r"
            @group(1) @binding(1) var repeat_sampler:sampler;
            @fragment fn fs(input:Vertex)->@location(0) vec4<f32>{
                let base=textureSampleBias(diffuse,repeat_sampler,input.uv,.45);
                return shade(input,select(base.rgb,srgb_light(base.rgb),LINEAR_MATERIALS));
            }";
        let world = r"
            @vertex fn vs(@location(0) xyz:vec3<f32>,@location(1) uv:vec2<f32>,@location(2) x:vec4<f32>,@location(3) y:vec4<f32>,@location(4) z:vec4<f32>,@location(5) p:vec4<f32>)->Vertex{
                let world=mat4x4<f32>(x,y,z,p)*vec4<f32>(xyz,1.);
                return project(world.xyz-globals.view_position.xyz,uv);
            }";
        let pipeline = pipeline_for(
            "City reflection",
            format!("{common}{opaque}{world}"),
            &[Some(&layout), Some(diffuse)],
            &[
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
        );
        let car = r"
            @group(1) @binding(5) var wrap_sampler:sampler;
            @vertex fn vs(@location(0) p:vec3<f32>,@location(1) uv:vec2<f32>,@location(5) bone:f32)->Vertex {
                return project(entity_point(p,bone),uv);
            }
            @fragment fn fs(input:Vertex)->@location(0) vec4<f32>{
                let c=textureSampleBias(diffuse,wrap_sampler,input.uv,.45);
                return shade(input,vehicle_paint(albedo_texel(c).rgb));
            }";
        let vehicles = pipeline_for(
            "Traffic reflection",
            format!(
                "{common}{}{}{car}",
                dynamic::object_source(2),
                include_str!("vehicle_material.wgsl")
            ),
            &[
                Some(&layout),
                Some(&dynamic::probe_material_layout(device)),
                Some(dynamic_layout),
            ],
            &[Some(wgpu::VertexBufferLayout {
                array_stride: dynamic::VERTEX_STRIDE,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &dynamic::VERTEX_ATTRIBUTES,
            })],
        );
        let skin = r"
            @group(2) @binding(0) var<uniform> palette:Palette;
            @vertex fn vs(@location(0) p:vec3<f32>,@location(1) uv:vec2<f32>,@location(2) weights:vec4<u32>,@location(3) indices:vec4<u32>)->Vertex{
                return project(skin_world(p,weights,indices).xyz,uv);
            }";
        let attributes = wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x2,2=>Uint8x4,3=>Uint8x4];
        let pedestrians = [28, 52].map(|stride| {
            pipeline_for(
                "Pedestrian reflection",
                format!("{common}{}{opaque}{skin}", character::SKINNING),
                &[Some(&layout), Some(diffuse), Some(rows)],
                &[Some(wgpu::VertexBufferLayout {
                    array_stride: stride,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attributes,
                })],
            )
        });
        Self {
            view,
            faces,
            depth,
            camera,
            restart_views: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("City reflection restart views"),
                size: 6 * 96,
                mapped_at_creation: false,
                usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
            }),
            binding,
            pipeline,
            vehicles,
            pedestrians,
            next: 0,
            origin: None,
        }
    }

    pub(crate) fn upload_lamps(&self, queue: &wgpu::Queue, globals: &[u8]) {
        queue.write_buffer(&self.camera, 96, &globals[480..480 + BINS]);
        queue.write_buffer(&self.camera, 96 + BINS as u64, &globals[256..272]);
    }

    pub(crate) fn reset(&mut self) {
        self.origin = None;
    }

    pub(crate) fn capture(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        queue: &wgpu::Queue,
        map: &GpuMap,
        hour: Option<f32>,
        objects: &[GpuObject],
        traffic: &[dynamic::DynamicObjectDraw],
    ) {
        let eye = map.camera();
        let reset = self
            .origin
            .is_none_or(|old| (0..3).any(|i| (old[i] - eye[i]).abs() > 8.));
        self.origin = Some(eye);
        if reset {
            self.next = 0;
        }
        // A teleport or a time jump invalidates all six directions together.
        // Populate them before the main draw instead of leaving five faces
        // transparent. Ordinary streaming still costs one face per frame.
        let first = self.next;
        let count = if reset { 6 } else { 1 };
        self.next = (first + count) % 6;
        let sun = if let Some(h) = hour {
            let (s, c) = ((h - 12.) * std::f32::consts::TAU / 24.).sin_cos();
            [-s, 0.9 * c, -0.43589 * c, h + 1.]
        } else {
            let [x, y, z, _] = map.contact_direction();
            [x, y, z, 0.]
        };
        for face in first..first + count {
            let clip = face_clip(face, eye);
            let volume = ClipVolume::new(&clip);
            let data: Vec<_> = clip
                .into_iter()
                .chain(eye)
                .chain([1.]).chain(sun)
                .flat_map(f32::to_ne_bytes)
                .collect();
            if reset {
                // Queue writes all precede the submission. Encode the camera
                // changes between passes so each face uses its own projection.
                let offset = face as u64 * 96;
                queue.write_buffer(&self.restart_views, offset, &data);
                encoder.copy_buffer_to_buffer(&self.restart_views, offset, &self.camera, 0, 96);
            } else {
                queue.write_buffer(&self.camera, 0, &data);
            }
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("City cube face"),
                multiview_mask: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.faces[face],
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
            let mut cars = 0;
            let mut people = 0;
            pass.set_pipeline(&self.vehicles);
            for draw in traffic {
                if draw.vehicle.is_some()
                    && !draw.ghosted
                    && draw.opacity > 0.45
                    && super::widened_box_in_view(&clip, draw.world_bounds())
                {
                    dynamic::draw_in_probe(&mut pass, draw);
                    cars += 1;
                }
            }
            for obj in objects.iter().filter(|o| !o.hidden) {
                let (Some(c), Some(texture)) = (&obj.character, &obj.texture_binding) else {
                    continue;
                };
                let index = match c.family {
                    character::CharacterShaderFamily::LivingWorld => 0,
                    character::CharacterShaderFamily::LivingWorldStamp => 1,
                    _ => continue,
                };
                if !c
                    .shadow_bounds
                    .is_some_and(|(_, bounds)| super::widened_box_in_view(&clip, bounds))
                {
                    continue;
                }
                pass.set_pipeline(&self.pedestrians[index]);
                pass.set_bind_group(1, texture.as_ref(), &[]);
                pass.set_bind_group(2, &c.binding, &[]);
                pass.set_vertex_buffer(0, obj.mesh.vertices.slice(..));
                pass.set_index_buffer(obj.mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
                for (range, base) in obj.mesh.draws.iter() {
                    pass.draw_indexed(range.clone(), *base, 0..1);
                }
                people += 1;
            }
            if std::env::var_os("SKATE2_TRACE_CITY_PROBE").is_some() {
                eprintln!(
                    "city probe face={face} draws={draws} reset={reset} vehicles={cars} pedestrians={people}"
                );
            }
        }
    }
}
