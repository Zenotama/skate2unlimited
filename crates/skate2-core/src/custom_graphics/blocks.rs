//! BC3 slot encoding and decoding.
use super::{Image, Result};
use skate2_formats::material::LinearTextureLevel;

pub(super) fn blocks(image: &Image) -> Vec<u8> {
    let mut output = Vec::with_capacity(image.width.div_ceil(4) * image.height.div_ceil(4) * 16);
    for y in (0..image.height).step_by(4) {
        for x in (0..image.width).step_by(4) {
            let pixels: [[u8; 4]; 16] = std::array::from_fn(|i| {
                let row = (y + i / 4).min(image.height - 1);
                let col = (x + i % 4).min(image.width - 1);
                image.pixels[row * image.width + col]
            });
            encode_block(&pixels, &mut output);
        }
    }
    output
}

fn encode_block(pixels: &[[u8; 4]; 16], output: &mut Vec<u8>) {
    let max_a = pixels.iter().map(|p| p[3]).max().unwrap();
    let min_a = pixels.iter().map(|p| p[3]).min().unwrap();
    let alpha = |index: u8| match index {
        0 => max_a,
        1 => min_a,
        _ => {
            ((u16::from(max_a) * u16::from(8 - index) + u16::from(min_a) * u16::from(index - 1))
                / 7) as u8
        }
    };
    let mut a_indices = 0u64;
    for (i, p) in pixels.iter().enumerate() {
        let a = (0..8)
            .min_by_key(|&index| p[3].abs_diff(alpha(index)))
            .unwrap();
        a_indices |= u64::from(a) << (i * 3);
    }
    output.extend_from_slice(&[max_a, min_a]);
    output.extend_from_slice(&a_indices.to_le_bytes()[..6]);

    let luminance = |p: &&[u8; 4]| u16::from(p[0]) * 3 + u16::from(p[1]) * 6 + u16::from(p[2]) * 2;
    let visible = pixels.iter().filter(|p| p[3] > 0);
    let first = rgb565(visible.clone().max_by_key(luminance).unwrap_or(&pixels[0]));
    let last = rgb565(visible.min_by_key(luminance).unwrap_or(&pixels[0]));
    let a = expand565(first);
    let b = expand565(last);
    let colours = [
        a,
        b,
        std::array::from_fn(|i| ((2 * u16::from(a[i]) + u16::from(b[i])) / 3) as u8),
        std::array::from_fn(|i| ((u16::from(a[i]) + 2 * u16::from(b[i])) / 3) as u8),
    ];
    let mut c_indices = 0u32;
    for (i, pixel) in pixels.iter().enumerate() {
        let nearest = (0..4)
            .min_by_key(|&index| {
                (0..3)
                    .map(|c| u32::from(pixel[c].abs_diff(colours[index][c])).pow(2))
                    .sum::<u32>()
            })
            .unwrap();
        c_indices |= (nearest as u32) << (i * 2);
    }
    output.extend_from_slice(&first.to_le_bytes());
    output.extend_from_slice(&last.to_le_bytes());
    output.extend_from_slice(&c_indices.to_le_bytes());
}

fn rgb565(p: &[u8; 4]) -> u16 {
    (u16::from(p[2] >> 3) << 11) | (u16::from(p[1] >> 2) << 5) | u16::from(p[0] >> 3)
}

fn expand565(bits: u16) -> [u8; 3] {
    let b = (bits & 31) as u8;
    let g = ((bits >> 5) & 63) as u8;
    let r = (bits >> 11) as u8;
    [
        (b << 3) | (b >> 2),
        (g << 2) | (g >> 4),
        (r << 3) | (r >> 2),
    ]
}

pub(super) fn expand(level: &LinearTextureLevel, bc3: bool) -> Result<Vec<u8>> {
    let size = usize::try_from(level.width)?.checked_mul(usize::try_from(level.height)?)
        .and_then(|n| n.checked_mul(4)).ok_or("BC expansion size overflow")?;
    let mut rgba = vec![0; size];
    let stride = if bc3 { 16 } else { 8 };
    for by in 0..level.height_in_blocks {
        for bx in 0..level.width_in_blocks {
            let offset = usize::try_from(by * level.row_pitch + bx * stride)?;
            let block = level.data.get(offset..offset + stride as usize).ok_or("BC block truncated")?;
            let colours = if bc3 { &block[8..] } else { block };
            let c0 = u16::from_le_bytes([colours[0], colours[1]]);
            let c1 = u16::from_le_bytes([colours[2], colours[3]]);
            let rgb = |c: u16| -> [u8; 4] {
                let (r,g,b) = ((c >> 11) as u8, ((c >> 5) & 63) as u8, (c & 31) as u8);
                [(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2), 255]
            };
            let mut palette = [rgb(c0), rgb(c1), [0,0,0,255], [0;4]];
            if bc3 || c0 > c1 {
                for lane in 0..3 {
                    let (a,b) = (u16::from(palette[0][lane]), u16::from(palette[1][lane]));
                    palette[2][lane] = ((2*a+b)/3) as u8;
                    palette[3][lane] = ((a+2*b)/3) as u8;
                }
                palette[3][3] = 255;
            } else {
                for lane in 0..3 {
                    palette[2][lane] = ((u16::from(palette[0][lane])+u16::from(palette[1][lane]))/2) as u8;
                }
            }
            let indices = u32::from_le_bytes(colours[4..8].try_into()?);
            let mut alpha = [255u8;8];
            let mut alpha_indices = 0u64;
            if bc3 {
                alpha[0] = block[0]; alpha[1] = block[1];
                let steps = if alpha[0] > alpha[1] { 7 } else { 5 };
                for i in 1..steps {
                    alpha[i+1] = (((steps-i) * usize::from(alpha[0]) + i * usize::from(alpha[1])) / steps) as u8;
                }
                if steps == 5 { alpha[6] = 0; alpha[7] = 255; }
                for (i,&byte) in block[2..8].iter().enumerate() { alpha_indices |= u64::from(byte) << (8*i); }
            }
            for y in 0..4 {
                for x in 0..4 {
                    let (px,py) = (bx*4+x, by*4+y);
                    if px >= level.width || py >= level.height { continue; }
                    let i = y*4+x;
                    let mut colour = palette[((indices >> (2*i)) & 3) as usize];
                    if bc3 { colour[3] = alpha[((alpha_indices >> (3*i)) & 7) as usize]; }
                    let dst = (py as usize * level.width as usize + px as usize)*4;
                    rgba[dst..dst+4].copy_from_slice(&colour);
                }
            }
        }
    }
    Ok(rgba)
}

