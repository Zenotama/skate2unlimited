//! Map CE's six inputs to the existing character samplers without changing the
//! pipeline layout. Preserve the full albedo and the largest auxiliary resolution.
use super::{Arc, Image, LinearTextureLevel, Reader, blocks, replace_texture};
use crate::texture::NativeTexture;

pub(super) struct Surface {
    pub image: Option<Image>,
    pub roles: u8,
    planes: Option<[Image; 2]>,
}

impl Surface {
    pub fn maps(&self, base: &NativeTexture, key: u64) -> Option<Arc<[NativeTexture; 2]>> {
        let planes = self.planes.as_ref()?;
        Some(Arc::new(std::array::from_fn(|i| {
            let mut tex = base.clone();
            tex.guid = (key & 0xffff_ffff_ffff) | ((0xce70 + i as u64) << 48);
            replace_texture(&mut tex, planes[i].clone());
            tex
        })))
    }
}

fn decode(r: &mut Reader<'_>) -> Option<Image> {
    let bc3 = r.u8().ok()? == 3;
    let width = u32::from(r.u16().ok()?);
    let height = u32::from(r.u16().ok()?);
    let bytes_per_block = if bc3 { 16 } else { 8 };
    let row_pitch = width / 4 * bytes_per_block;
    let level = LinearTextureLevel {
        level: 0,
        face: 0,
        width,
        height,
        width_in_blocks: width / 4,
        height_in_blocks: height / 4,
        bytes_per_block,
        row_pitch,
        data: r.raw((row_pitch * (height / 4)) as usize).ok()?.to_vec(),
    };
    let pixels = blocks::expand(&level, bc3)
        .ok()?
        .chunks_exact(4)
        .map(|p| [p[2], p[1], p[0], p[3]])
        .collect();
    Some(Image {
        width: width as usize,
        height: height as usize,
        pixels,
        gif: None,
    })
}

pub(super) fn read(r: &mut Reader<'_>, flags: u16, budget: &mut usize) -> Option<Surface> {
    let mut inputs: [Option<Image>; 6] = Default::default();
    let mut roles = 0;
    for _ in 0..r.u8().ok()? {
        let role = usize::from(r.u8().ok()?);
        inputs[role] = Some(decode(r)?);
        roles |= 1 << role;
    }
    let image = inputs[0].take();
    let mut cost = image.as_ref().map_or(0, |i| i.pixels.len());
    let planes = if roles & !1 == 0 {
        None
    } else {
        let width = inputs.iter().flatten().map(|i| i.width).max()?;
        let height = inputs.iter().flatten().map(|i| i.height).max()?;
        cost += width * height * 2;
        if cost > *budget {
            return None;
        }
        let plane = || Image {
            width,
            height,
            pixels: Vec::with_capacity(width * height),
            gif: None,
        };
        let (mut normal, mut light) = (plane(), plane());
        for y in 0..height {
            for x in 0..width {
                let sample = |role: usize, default: [u8; 4]| {
                    inputs[role].as_ref().map_or(default, |i| {
                        i.pixels[(y * i.height / height) * i.width + x * i.width / width]
                    })
                };
                let [_, mut g, r, _] = sample(1, [255, 128, 128, 255]);
                if flags & 32 != 0 {
                    g = 255 - g;
                }
                // BGRA in memory: AG = tangent normal, R = roughness, B = metal.
                normal
                    .pixels
                    .push([sample(3, [0; 4])[2], g, sample(2, [166; 4])[2], r]);
                let [b, g, r, _] = sample(5, [0; 4]);
                light.pixels.push([b, g, r, sample(4, [255; 4])[2]]);
            }
        }
        Some([normal, light])
    };
    *budget = budget.checked_sub(cost)?;
    Some(Surface {
        image,
        roles,
        planes,
    })
}
