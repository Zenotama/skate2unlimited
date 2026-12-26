//! Lossless S1 RGB/coverage conversion to the stock reader's tiled BGRA8 format.
//! BC1's transparent/three-colour blocks cannot be copied into a BC3 colour block.
use super::*;
use skate2_formats::{material as m, rw4::Arena};
fn put(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_be_bytes())
}
fn decoded(bytes: &[u8]) -> Result<(m::LinearTextureLevel, u32)> {
    let r = Arena::split_file_resources(bytes)?;
    let a = Arena::parse(&r)?;
    let e = a
        .dictionary
        .iter()
        .find(|e| e.type_id == m::TEXTURE_TYPE_ID)
        .ok_or("S1 texture")?;
    let t = m::Texture::parse(a.object_bytes(&r, e).ok_or("S1 texture bounds")?)?;
    let payload = a
        .object_bytes(&r, a.local_entry(t.data).ok_or("S1 pixels")?)
        .ok_or("S1 pixel bounds")?;
    Ok((t.decode_top_level(payload)?, t.pixel_format))
}
// Same 32x32 bank interleaving as the official decoder, used in the inverse direction.
fn tiled(x: u32, y: u32, width: u32) -> usize {
    let aw = width.div_ceil(32) * 32;
    let base = ((x >> 5) + (y >> 5) * (aw >> 5)) << 9;
    let intra = ((x & 7) + ((y & 6) << 2)) << 2;
    let t = base + ((intra & !15) << 1) + (intra & 15) + ((y & 8) << 5) + ((y & 1) << 4);
    (((t & !511) << 3)
        + ((t & 448) << 2)
        + (t & 63)
        + ((y & 16) << 7)
        + (((((y & 8) >> 2) + (x >> 3)) & 3) << 6)) as usize
}
pub fn convert(bytes: &[u8], kind: &str, mask: Option<&[u8]>) -> Result<Vec<u8>> {
    let (l, format) = decoded(bytes)?;
    let spec = mask.map(decoded).transpose()?;
    let pixel = |x: usize, y: usize| -> Result<[u8; 4]> {
        let mut p = image::pixel(&l, format, x, y).ok_or("S1 source pixel")?;
        if kind == "flat_normal" {
            p = [255, 128, 255, 128];
        } else if kind == "normal" {
            p = [255, p[1], 255, p[0]];
        } else if kind == "alpha" {
            p = [p[3], p[3], p[3], 255];
        } else {
            let value = if let Some((s, f)) = &spec {
                let v = image::pixel(
                    s,
                    *f,
                    x * s.width as usize / l.width as usize,
                    y * s.height as usize / l.height as usize,
                )
                .ok_or("S1 specular")?;
                ((u16::from(v[0]) + u16::from(v[1]) + u16::from(v[2])) / 3) as u8
            } else {
                0
            };
            // S1's separate specular maps belong to different shader constants. Fabric
            // and metal must not inherit the strong generic S2 cloth highlight.
            p[3] = if kind == "diffuse_matte" {
                value / 8
            } else if kind == "diffuse_metal" {
                value / 3
            } else {
                value
            };
        }
        Ok(p)
    };
    let size =
        (((l.width.div_ceil(32) * 32 * l.height.div_ceil(32) * 32 * 4) + 4095) & !4095) as usize;
    let mut pixels = vec![0u8; size];
    for y in 0..l.height {
        for x in 0..l.width {
            let p = pixel(x as usize, y as usize)?;
            let at = tiled(x, y, l.width);
            pixels[at..at + 4].copy_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    let mut r = Arena::split_file_resources(bytes)?;
    let a = Arena::parse(&r)?;
    let e = a
        .dictionary
        .iter()
        .find(|e| e.type_id == m::TEXTURE_TYPE_ID)
        .ok_or("S1 texture metadata")?;
    let t = m::Texture::parse(a.object_bytes(&r, e).ok_or("S1 metadata bounds")?)?;
    let pi = t.data.entry_index() as usize;
    if a.dictionary[pi].resource_index != 2 {
        return Err("S1 texture pixels must be in GPU resource".into());
    }
    for word in pixels.chunks_exact_mut(4) {
        word.reverse();
    }
    r[2] = pixels;
    let de = a.dictionary_offset as usize + pi * 24;
    put(&mut r[0], de, 0);
    let size = r[2].len() as u32;
    put(&mut r[0], de + 8, size);
    let f = m::PIXEL_FORMAT_A8R8G8B8;
    let mut w = t.fetch_words;
    w[0] = (w[0] & !(0x800003ff | 0x7fc00000))
        | 0x80000000
        | ((l.width.div_ceil(32)) << 22)
        | (((f >> 9) & 3) << 2)
        | (((f >> 11) & 3) << 4)
        | (((f >> 13) & 3) << 6)
        | (((f >> 15) & 3) << 8);
    // Format 0x86 is tiled BGRA8 with an 8-in-32 endian swap.
    w[1] = (w[1] & !0x4ff) | (f & 0xff);
    w[3] = (w[3] & !0x80001fff)
        | ((f >> 17) & 1)
        | (((f >> 18) & 7) << 1)
        | (((f >> 21) & 7) << 4)
        | (((f >> 24) & 63) << 7);
    w[4] &= !0x3c0;
    w[5] &= !0xfffff800;
    for (i, v) in w.iter().enumerate() {
        put(&mut r[0], e.object_range.start + 28 + i * 4, *v)
    }
    let mut off = 0;
    for i in 0..5 {
        let n = r[i].len() as u32;
        put(&mut r[0], 68 + i * 8, n);
        put(&mut r[0], 108 + i * 8, n);
        put(&mut r[0], 148 + i * 4, off);
        off += n;
    }
    let out: Vec<u8> = r.into_iter().flatten().collect();
    decoded(&out)?;
    Ok(out)
}
