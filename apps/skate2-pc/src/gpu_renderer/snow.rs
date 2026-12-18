//! Snow composition over the native scene, with a bounded world-space track atlas.
use super::{CameraRelativeClip, GpuMap, RenderResult, rain::FrozenWater, weather::Frame};
use crate::weather_snow::{COVER_SIZE, COVER_STEP, Field, TILE_COUNT, TILE_SIZE};
use std::sync::{Arc, Mutex};

const FLAKES: u32 = 17 * 17 * 14;

pub(super) struct Snow {
    field: Mutex<Field>,
    uniform: wgpu::Buffer,
    cover: wgpu::Buffer,
    tile_keys: wgpu::Buffer,
    frozen_cells: wgpu::Buffer,
    uploaded_ice: Mutex<Option<FrozenWater>>,
    tracks: wgpu::Texture,
    bindings: wgpu::BindGroup,
    surface: wgpu::RenderPipeline,
    flakes: wgpu::RenderPipeline,
}

impl Snow {
    pub(super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        scene: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        stencil: &wgpu::TextureView,
        multisampled: bool,
    ) -> Self {
        let buffer = |label, size, kind| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: kind | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let uniform = buffer("snow frame", 176, wgpu::BufferUsages::UNIFORM);
        let cover = buffer(
            "snow surface heights and roof cover",
            u64::from(COVER_SIZE * COVER_SIZE) * 8,
            wgpu::BufferUsages::STORAGE,
        );
        let tile_keys = buffer(
            "snow track atlas keys",
            u64::from(TILE_COUNT) * 8,
            wgpu::BufferUsages::STORAGE,
        );
        let frozen_cells = buffer(
            "frozen rain basin levels",
            (crate::weather_hydrology::SIZE.pow(2) * 8) as u64,
            wgpu::BufferUsages::STORAGE,
        );
        let tracks = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("snow track height and compaction"),
            size: wgpu::Extent3d {
                width: TILE_SIZE,
                height: TILE_SIZE,
                depth_or_array_layers: TILE_COUNT,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rg32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let atlas = tracks.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let fragment = wgpu::ShaderStages::FRAGMENT;
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let float = wgpu::TextureSampleType::Float { filterable: false };
        let d2 = wgpu::TextureViewDimension::D2;
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty,
            count: None,
        };
        let texture = |sample_type, view_dimension, multisampled| wgpu::BindingType::Texture {
            sample_type,
            view_dimension,
            multisampled,
        };
        let buffer_ty = |ty| wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let storage = buffer_ty(wgpu::BufferBindingType::Storage { read_only: true });
        let bindings_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("snow scene and world data"),
            entries: &[
                entry(0, both, buffer_ty(wgpu::BufferBindingType::Uniform)),
                entry(
                    1,
                    fragment,
                    texture(wgpu::TextureSampleType::Depth, d2, multisampled),
                ),
                entry(2, fragment, texture(float, d2, false)),
                entry(
                    3,
                    fragment,
                    texture(wgpu::TextureSampleType::Uint, d2, multisampled),
                ),
                entry(4, both, storage),
                entry(
                    5,
                    fragment,
                    texture(float, wgpu::TextureViewDimension::D2Array, false),
                ),
                entry(6, fragment, storage),
                entry(7, fragment, storage),
            ],
        });
        let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("snow scene and world data"),
            layout: &bindings_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(depth),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(scene),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(stencil),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: cover.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(&atlas),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: tile_keys.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: frozen_cells.as_entire_binding(),
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("snow weather"),
            bind_group_layouts: &[Some(&bindings_layout)],
            immediate_size: 0,
        });
        let code = concat!(include_str!("scene_tone.wgsl"), include_str!("snow.wgsl"))
            .replace(
                "DEPTH_TYPE",
                if multisampled {
                    "texture_depth_multisampled_2d"
                } else {
                    "texture_depth_2d"
                },
            )
            .replace(
                "STENCIL_TYPE",
                if multisampled {
                    "texture_multisampled_2d<u32>"
                } else {
                    "texture_2d<u32>"
                },
            )
            .replace(
                "SNOW_SAMPLES",
                if multisampled {
                    "textureNumSamples(scene_depth)"
                } else {
                    "1u"
                },
            );
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("snow coverage and flurries"),
            source: wgpu::ShaderSource::Wgsl(code.into()),
        });
        let pipeline = |vertex, fragment, blend| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fragment),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vertex),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            field: Mutex::new(Field::new()),
            uniform,
            cover,
            tile_keys,
            frozen_cells,
            uploaded_ice: Mutex::new(None),
            tracks,
            bindings,
            surface: pipeline("surface_vs", "surface_fs", None),
            flakes: pipeline(
                "flake_vs",
                "flake_fs",
                Some(wgpu::BlendState::ALPHA_BLENDING),
            ),
        }
    }

    pub(super) fn record(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        map: &GpuMap,
        frame: Frame,
        output: &wgpu::TextureView,
        water: Option<FrozenWater>,
    ) -> RenderResult<()> {
        let mut state = self.field.lock().map_err(|_| "snow field lock")?;
        let world = map
            .rain_surface
            .get()
            .and_then(|surface| surface.as_ref())
            .map(|surface| &surface.world);
        state.update(&map.rain_location, world, frame.camera);
        let clock = state.clock();
        let mut coverage = [0.0; 4];
        if let Some(field) = state.cover() {
            coverage = [field.origin[0], field.origin[1], COVER_STEP, 1.0];
            if state.cover_dirty {
                let bytes: Vec<u8> = field
                    .cells
                    .iter()
                    .flatten()
                    .flat_map(|v| v.to_ne_bytes())
                    .collect();
                queue.write_buffer(&self.cover, 0, &bytes);
            }
        }
        state.cover_dirty = false;
        if state.tile_keys_dirty {
            let bytes: Vec<u8> = state
                .tiles
                .iter()
                .flat_map(|tile| tile.key.unwrap_or([i32::MIN; 2]))
                .flat_map(i32::to_ne_bytes)
                .collect();
            queue.write_buffer(&self.tile_keys, 0, &bytes);
            state.tile_keys_dirty = false;
        }
        for (layer, tile) in state.tiles.iter_mut().enumerate() {
            let Some([[x, z], [last_x, last_z]]) = tile.dirty.take() else {
                continue;
            };
            let width = last_x + 1 - x;
            let height = last_z + 1 - z;
            let mut bytes = Vec::with_capacity((width * height * 8) as usize);
            for row in z..=last_z {
                let start = (row * TILE_SIZE + x) as usize;
                bytes.extend(
                    tile.samples[start..start + width as usize]
                        .iter()
                        .flatten()
                        .flat_map(|v| v.to_ne_bytes()),
                );
            }
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.tracks,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x,
                        y: z,
                        z: layer as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 8),
                    rows_per_image: Some(height),
                },
                wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
            );
        }
        let clip = CameraRelativeClip::new(&frame.clip, frame.camera).clip_from_camera;
        let ice = self.upload_ice(queue, water)?;
        let values: Vec<u8> = clip
            .into_iter()
            .chain(frame.camera)
            .chain([1.0])
            .chain(frame.axes.into_iter().flatten())
            .chain(coverage)
            .chain(ice)
            .chain([clock, crate::weather::snow_cover(), if crate::weather::hour().is_some(){1.0}else{0.0}, 0.0])
            .flat_map(f32::to_ne_bytes)
            .collect();
        queue.write_buffer(&self.uniform, 0, &values);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("local snow and falling flakes"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.set_pipeline(&self.surface);
        pass.draw(0..3, 0..1);
        pass.set_pipeline(&self.flakes);
        pass.draw(0..6, 0..FLAKES);
        Ok(())
    }

    fn upload_ice(
        &self,
        queue: &wgpu::Queue,
        water: Option<FrozenWater>,
    ) -> RenderResult<[f32; 4]> {
        let Some((field, mode)) = water else {
            return Ok([0.0; 4]);
        };
        let mut uploaded = self
            .uploaded_ice
            .lock()
            .map_err(|_| "snow ice field lock")?;
        if uploaded
            .as_ref()
            .is_none_or(|(old, old_mode)| !Arc::ptr_eq(old, &field) || *old_mode != mode)
        {
            let bytes: Vec<u8> = field
                .cells
                .iter()
                .flat_map(|cell| {
                    let level = if cell.valid > 0.5 {
                        cell.levels[mode]
                    } else {
                        -1.0e6
                    };
                    [level, cell.ground]
                })
                .flat_map(f32::to_ne_bytes)
                .collect();
            queue.write_buffer(&self.frozen_cells, 0, &bytes);
            *uploaded = Some((Arc::clone(&field), mode));
        }
        Ok([
            field.origin[0],
            field.origin[1],
            field.step,
            field.size as f32,
        ])
    }
}
