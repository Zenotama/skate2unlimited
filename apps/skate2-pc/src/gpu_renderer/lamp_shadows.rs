//! Independent downward depth projections for nearby street lamps.
//! The static and skinned paths use different origins but share the same tile.
use super::{
    CameraRelativeClip,
    light_grid::{TILES, lamp_clip},
};

pub(super) const COLUMNS: u32 = 4;

pub(super) struct Atlas {
    pub target: wgpu::TextureView,
    pub depth: wgpu::TextureView,
    pub cameras: [[Camera; 2]; TILES],
}
pub(super) struct Camera {
    buffer: wgpu::Buffer,
    pub binding: wgpu::BindGroup,
}

pub(super) fn layout(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Depth,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}
pub(super) fn binding(binding: u32, depth: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: wgpu::BindingResource::TextureView(depth),
    }
}

pub(super) fn views(device: &wgpu::Device) -> [wgpu::TextureView; 2] {
    let size = skate2_core::ui::graphics::active().street();
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Streetlight shadow atlas"),
        size: wgpu::Extent3d {
            width: size * COLUMNS,
            height: size * (super::light_grid::tile_budget() as u32 / COLUMNS),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24PlusStencil8,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    [wgpu::TextureAspect::All, wgpu::TextureAspect::DepthOnly].map(|aspect| {
        texture.create_view(&wgpu::TextureViewDescriptor {
            aspect,
            ..Default::default()
        })
    })
}

impl Atlas {
    pub fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> Self {
        let [target, depth] = views(device);
        let cameras = std::array::from_fn(|_| {
            std::array::from_fn(|_| {
                let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Streetlight clip matrix"),
                    size: 64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Streetlight camera"),
                    layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buffer.as_entire_binding(),
                    }],
                });
                Camera { buffer, binding }
            })
        });
        Self {
            target,
            depth,
            cameras,
        }
    }

    pub fn update(&self, queue: &wgpu::Queue, tile: usize, p: [f32; 3], eye: [f32; 3]) {
        let world = lamp_clip(p);
        let relative = CameraRelativeClip::new(&world, eye).clip_from_camera;
        for (camera, matrix) in self.cameras[tile].iter().zip([world, relative]) {
            let mut bytes = [0; 64];
            for (dst, v) in bytes.chunks_exact_mut(4).zip(matrix) {
                dst.copy_from_slice(&v.to_ne_bytes());
            }
            queue.write_buffer(&camera.buffer, 0, &bytes);
        }
    }
}
