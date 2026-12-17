use super::{Image, LEGACY_EDGE, blocks};
use skate2_formats::material::LinearTextureLevel;

pub(super) const WIDTH: usize = 1024;
pub(super) const HEIGHT: usize = 512;
pub(super) const NATIVE_WIDTH: usize = 256;
pub(super) const NATIVE_HEIGHT: usize = 128;

pub(super) fn rectangular(image: &Image) -> bool {
    image.width == image.height * 2
}

pub(super) fn decode(dds: &[u8]) -> Option<Image> {
    let header = dds.get(..128)?;
    let word = |offset: usize| u32::from_le_bytes(header[offset..offset + 4].try_into().unwrap());
    if &header[..4] != b"DDS " || word(4) != 124 || word(76) != 32 {
        return None;
    }
    let (width, height) = (word(16) as usize, word(12) as usize);
    let payload = &dds[128..];
    match (width, height) {
        (NATIVE_WIDTH, NATIVE_HEIGHT) if word(80) & 4 != 0 && &header[84..88] == b"DXT5" => {
            decode_blocks(width, height, payload.get(..NATIVE_WIDTH * NATIVE_HEIGHT)?.to_vec())
        }
        (LEGACY_EDGE, LEGACY_EDGE)
            if word(88) == 32
                && [word(92), word(96), word(100), word(104)]
                    == [0x00ff_0000, 0x0000_ff00, 0x0000_00ff, 0xff00_0000]
                && payload.len() == LEGACY_EDGE * LEGACY_EDGE * 4 =>
        {
            Some(Image {
                gif: None,
                width,
                height,
                pixels: payload
                    .chunks_exact(4)
                    .map(|p| p.try_into().unwrap())
                    .collect(),
            })
        }
        _ => None,
    }
}

pub(super) fn encode_native(image: &Image) -> Vec<u8> {
    let native = downsample(image, NATIVE_WIDTH, NATIVE_HEIGHT);
    let levels = super::mip_levels(native, [2, 1]);
    let mut dds = vec![0; 128];
    dds[..4].copy_from_slice(b"DDS ");
    for (offset, value) in [
        (4, 124_u32),
        (8, 0x000a_1007),
        (12, NATIVE_HEIGHT as u32),
        (16, NATIVE_WIDTH as u32),
        (20, (NATIVE_WIDTH * NATIVE_HEIGHT) as u32),
        (28, levels.len() as u32),
        (76, 32),
        (80, 4),
        (108, 0x0040_1008),
    ] {
        dds[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    dds[84..88].copy_from_slice(b"DXT5");
    for mip in levels {
        let image = Image {
            gif: None,
            width: mip.width as usize,
            height: mip.height as usize,
            pixels: mip
                .data
                .chunks_exact(4)
                .map(|pixel| pixel.try_into().unwrap())
                .collect(),
        };
        dds.extend(blocks::blocks(&image));
    }
    dds
}

/// Keep the existing 128-square recipe payload, with the 2:1 artwork letterboxed.
pub(super) fn square_thumbnail(image: &Image) -> Image {
    let fitted = downsample(image, LEGACY_EDGE, LEGACY_EDGE / 2);
    let mut pixels = vec![[0; 4]; LEGACY_EDGE * LEGACY_EDGE];
    let offset = LEGACY_EDGE * (LEGACY_EDGE / 4);
    pixels[offset..offset + fitted.pixels.len()].copy_from_slice(&fitted.pixels);
    Image { gif: None, width: LEGACY_EDGE, height: LEGACY_EDGE, pixels }
}

fn downsample(image: &Image, width: usize, height: usize) -> Image {
    let [sx, sy] = [image.width / width, image.height / height];
    let count = (sx * sy) as u32;
    let mut pixels = vec![[0; 4]; width * height];
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let [x, y] = [(i % width) * sx, (i / width) * sy];
        let mut alpha = 0;
        let mut colour = [0_u32; 3];
        for row in y..y + sy {
            let start = row * image.width + x;
            for source in &image.pixels[start..start + sx] {
                let a = u32::from(source[3]);
                alpha += a;
                for channel in 0..3 {
                    colour[channel] += u32::from(source[channel]) * a;
                }
            }
        }
        if alpha != 0 {
            let [b, g, r] = colour.map(|v| ((v + alpha / 2) / alpha) as u8);
            *pixel = [b, g, r, ((alpha + count / 2) / count) as u8];
        }
    }
    Image { gif: None, width, height, pixels }
}


pub(super) fn decode_blocks(width: usize, height: usize, data: Vec<u8>) -> Option<Image> {
    let block_width = u32::try_from(width.div_ceil(4)).ok()?;
    let block_height = u32::try_from(height.div_ceil(4)).ok()?;
    let rgba = blocks::expand(&LinearTextureLevel {
        level: 0, face: 0, width: u32::try_from(width).ok()?, height: u32::try_from(height).ok()?,
        width_in_blocks: block_width, height_in_blocks: block_height,
        bytes_per_block: 16, row_pitch: block_width * 16, data,
    }, true).ok()?;
    let pixels = rgba.chunks_exact(4).map(|c| [c[2], c[1], c[0], c[3]]).collect();
    Some(Image { gif: None, width, height, pixels })
}
