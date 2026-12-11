use super::{Image, LEGACY_EDGE, blocks};
use skate2_formats::material::LinearTextureLevel;

pub(super) const WIDTH: usize = 256;
pub(super) const HEIGHT: usize = 128;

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
        (WIDTH, HEIGHT) if word(80) & 4 != 0 && &header[84..88] == b"DXT5" => {
            decode_blocks(width, height, payload.get(..WIDTH * HEIGHT)?.to_vec())
        }
        (LEGACY_EDGE, LEGACY_EDGE)
            if word(88) == 32
                && [word(92), word(96), word(100), word(104)]
                    == [0x00ff_0000, 0x0000_ff00, 0x0000_00ff, 0xff00_0000]
                && payload.len() == LEGACY_EDGE * LEGACY_EDGE * 4 =>
        {
            Some(Image {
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

pub(super) fn encode(image: &Image) -> Vec<u8> {
    debug_assert_eq!((image.width, image.height), (WIDTH, HEIGHT));
    let levels = super::mip_levels(image.clone(), [2, 1]);
    let mut dds = vec![0; 128];
    dds[..4].copy_from_slice(b"DDS ");
    for (offset, value) in [
        (4, 124_u32),
        (8, 0x000a_1007),
        (12, HEIGHT as u32),
        (16, WIDTH as u32),
        (20, (WIDTH * HEIGHT) as u32),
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
    let mut pixels = vec![[0; 4]; LEGACY_EDGE * LEGACY_EDGE];
    let top = LEGACY_EDGE / 4;
    for y in 0..LEGACY_EDGE / 2 {
        for x in 0..LEGACY_EDGE {
            let at = (y * image.width + x) * 2;
            let block =
                [at, at + 1, at + image.width, at + image.width + 1].map(|i| image.pixels[i]);
            let alpha = block.iter().map(|p| u32::from(p[3])).sum::<u32>();
            if alpha != 0 {
                pixels[(y + top) * LEGACY_EDGE + x] = std::array::from_fn(|i| {
                    if i == 3 {
                        return ((alpha + 2) / 4) as u8;
                    }
                    let weighted = block
                        .iter()
                        .map(|p| u32::from(p[i]) * u32::from(p[3]))
                        .sum::<u32>();
                    ((weighted + alpha / 2) / alpha) as u8
                });
            }
        }
    }
    Image {
        width: LEGACY_EDGE,
        height: LEGACY_EDGE,
        pixels,
    }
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
    Some(Image { width, height, pixels })
}
