//! Procedural, tileable 3D noise for the optional outdoor clock. Generated once
//! per renderer. World and character passes share one MiB of filtered RG data.
const WIDTH: u32 = 128;
const HEIGHT: u32 = 32;

fn lattice(x: u32, y: u32, z: u32) -> f32 {
    let mut key = x.wrapping_mul(0x85eb_ca6b) ^ y.wrapping_mul(0x9e37_79b9) ^ z.wrapping_mul(0xc2b2_ae35);
    key ^= key >> 16;
    key = key.wrapping_mul(0x7feb_352d);
    key ^= key >> 15;
    key = key.wrapping_mul(0x846c_a68b);
    f32::from((key >> 16) as u16) / 65535.
}

fn cell(i: u32, size: u32, cells: u32) -> (u32, u32, f32) {
    let p = i * cells;
    let a = (p / size) % cells;
    let f = (p % size) as f32 / size as f32;
    (a, (a + 1) % cells, f * f * (3. - 2. * f))
}

fn noise(x: u32, y: u32, z: u32, count: u32, layers: u32) -> f32 {
    let (x0, x1, u) = cell(x, WIDTH, count);
    let (y0, y1, v) = cell(y, HEIGHT, layers);
    let (z0, z1, w) = cell(z, WIDTH, count);
    let mix = |a: f32, b: f32, t: f32| a + t * (b - a);
    let row = |j, k| mix(lattice(x0, j, k), lattice(x1, j, k), u);
    let plane = |k| mix(row(y0, k), row(y1, k), v);
    mix(plane(z0), plane(z1), w)
}

fn voxels() -> Vec<u8> {
    let mut bytes = Vec::with_capacity((WIDTH * HEIGHT * WIDTH * 2) as usize);
    for z in 0..WIDTH {
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let low = noise(x, y, z, 7, 2);
                let mid = noise(x + 37, y, z + 13, 16, 4);
                let high = noise(x, y, z, 32, 8);
                let fine = noise(x, y + 7, z, 63, 16);
                let mass = 0.58 * low + 0.27 * mid + 0.15 * high;
                let detail = 0.62 * high + 0.38 * fine;
                bytes.extend([mass, detail].map(|n| (255. * n).round() as u8));
            }
        }
    }
    bytes
}

pub(super) struct Volume {
    view: wgpu::TextureView,
    sampler: wgpu::Sampler,
}

impl Volume {
    #[cfg(test)]
    pub(super) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self::for_weather(device, queue, true)
    }

    pub(super) fn for_weather(device: &wgpu::Device, queue: &wgpu::Queue, enabled: bool) -> Self {
        // Preserve the shared bind layout without generating noise for clear skies.
        let (width,height,data) = if enabled { (WIDTH, HEIGHT, voxels()) } else { (1,1,vec![0,0]) };
        use wgpu::util::DeviceExt;
        let texture = device.create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: Some("Outdoor cloud volume"),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: width },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D3,
                format: wgpu::TextureFormat::Rg8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &data,
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self { view: texture.create_view(&wgpu::TextureViewDescriptor::default()), sampler }
    }

    pub(super) fn layout(binding: u32) -> wgpu::BindGroupLayoutEntry {
        wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D3,
                multisampled: false,
            },
            count: None,
        }
    }

    pub(super) fn texture(&self, binding: u32) -> wgpu::BindGroupEntry<'_> {
        wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(&self.view) }
    }

    pub(super) fn sampler(&self, binding: u32) -> wgpu::BindGroupEntry<'_> {
        wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::Sampler(&self.sampler) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_tiles_on_all_axes() {
        for (n, layers) in [(7, 2), (16, 4), (32, 8), (63, 16)] {
            let sample = |x, y, z| noise(x, y, z, n, layers);
            let p = sample(11, 9, 25).to_bits();
            assert_eq!(p, sample(WIDTH + 11, 9, 25).to_bits());
            assert_eq!(p, sample(11, HEIGHT + 9, 25).to_bits());
            assert_eq!(p, sample(11, 9, WIDTH + 25).to_bits());
        }
    }
}
