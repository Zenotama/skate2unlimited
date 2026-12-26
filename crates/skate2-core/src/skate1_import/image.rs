//! Small decoded color fingerprints, to distinguish art changes from recompression.
use skate2_formats::material as m;
fn rgb(c: u16) -> [u8; 3] {
    [
        (u32::from(c >> 11) * 255 / 31) as u8,
        (u32::from((c >> 5) & 63) * 255 / 63) as u8,
        (u32::from(c & 31) * 255 / 31) as u8,
    ]
}
pub fn pixel(l: &m::LinearTextureLevel, format: u32, x: usize, y: usize) -> Option<[u8; 4]> {
    let pitch = l.row_pitch as usize;
    if format == m::PIXEL_FORMAT_L8 {
        let luminance = *l.data.get(y * pitch + x)?;
        return Some([luminance, luminance, luminance, 255]);
    }
    if format == m::PIXEL_FORMAT_A8R8G8B8 {
        let c = l.data.get(y * pitch + x * 4..y * pitch + x * 4 + 4)?;
        return Some([c[2], c[1], c[0], c[3]]);
    }
    if format == m::PIXEL_FORMAT_R5G6B5 {
        let p = y * pitch + x * 2;
        let c = rgb(u16::from_le_bytes(l.data.get(p..p + 2)?.try_into().ok()?));
        return Some([c[0], c[1], c[2], 255]);
    }
    if !matches!(
        format,
        m::PIXEL_FORMAT_DXT1 | m::PIXEL_FORMAT_DXT5 | m::PIXEL_FORMAT_LIN_DXT5
    ) {
        return None;
    }
    let bc3 = format != m::PIXEL_FORMAT_DXT1;
    let size = if bc3 { 16 } else { 8 };
    let p = (y / 4) * pitch + (x / 4) * size;
    let block = l.data.get(p..p + size)?;
    let b = &block[if bc3 { 8 } else { 0 }..];
    let c0 = u16::from_le_bytes(b[..2].try_into().ok()?);
    let c1 = u16::from_le_bytes(b[2..4].try_into().ok()?);
    let a = rgb(c0);
    let z = rgb(c1);
    let mut colors = [[0u8; 4]; 4];
    colors[0] = [a[0], a[1], a[2], 255];
    colors[1] = [z[0], z[1], z[2], 255];
    for n in 0..3 {
        if bc3 || c0 > c1 {
            colors[2][n] = ((2 * u16::from(a[n]) + u16::from(z[n])) / 3) as u8;
            colors[3][n] = ((u16::from(a[n]) + 2 * u16::from(z[n])) / 3) as u8;
        } else {
            colors[2][n] = ((u16::from(a[n]) + u16::from(z[n])) / 2) as u8;
        }
    }
    colors[2][3] = 255;
    colors[3][3] = if bc3 || c0 > c1 { 255 } else { 0 };
    let i = (y % 4) * 4 + x % 4;
    let bits = u32::from_le_bytes(b[4..8].try_into().ok()?);
    let mut color = colors[((bits >> (2 * i)) & 3) as usize];
    if bc3 {
        let mut alpha = [255u8; 8];
        alpha[0] = block[0];
        alpha[1] = block[1];
        if alpha[0] > alpha[1] {
            for n in 1..7 {
                alpha[n + 1] = (((7 - n) as u16 * u16::from(alpha[0])
                    + n as u16 * u16::from(alpha[1]))
                    / 7) as u8;
            }
        } else {
            for n in 1..5 {
                alpha[n + 1] = (((5 - n) as u16 * u16::from(alpha[0])
                    + n as u16 * u16::from(alpha[1]))
                    / 5) as u8;
            }
            alpha[6] = 0;
            alpha[7] = 255;
        }
        let abits = (0..6).fold(0u64, |v, n| v | (u64::from(block[n + 2]) << (8 * n)));
        color[3] = alpha[((abits >> (3 * i)) & 7) as usize];
    }
    Some(color)
}
