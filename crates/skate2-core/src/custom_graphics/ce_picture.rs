//! CE moving-picture pages for stamp_png. Use generated names only.
use super::{Image, blocks};
use image::{AnimationDecoder, ImageDecoder, codecs::gif::GifDecoder, imageops};
use skate2_net::{ce_items, codec::Writer};
use std::io::Cursor;
const PAGE: usize = 1024;
const SIDE: usize = 128;
const ACROSS: usize = PAGE / SIDE;
const CELLS: usize = ACROSS * ACROSS;
const MAX_FRAMES: usize = CELLS * 6;
use sha2::{Digest, Sha256};
const REVISION: &str = "1";

fn picture_key(name: &str) -> u64 {
    let text = format!("local-png:{name}\t{REVISION}");
    let hash = text.bytes().fold(0xcbf29ce484222325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    0xce63_0000_0000_0000 | (hash & 0x0000_ffff_ffff_ffff)
}

/// Encode one local GIF for the CE item channel, returning key, name and S3CI.
pub fn picture(
    bytes: &[u8],
) -> std::result::Result<(u64, String, Vec<u8>), Box<dyn std::error::Error>> {
    if bytes.len() > super::GIF_LIMIT {
        return Err("oversize animation".into());
    }
    let mut decoder = GifDecoder::new(Cursor::new(bytes))?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(128 * 1024 * 1024);
    decoder.set_limits(limits)?;
    let (w, h) = decoder.dimensions();
    let scale = (SIDE - 4) as f32 / w.max(h) as f32;
    let mut frames = Vec::new();
    let mut duration = 0;
    for (i, frame) in decoder.into_frames().enumerate() {
        if i >= 1000 || (i + 1) as u64 * u64::from(w) * u64::from(h) > 40_000_000 {
            return Err("GIF decode budget exceeded".into());
        }
        let frame = frame?;
        let (n, d) = frame.delay().numer_denom_ms();
        let delay = n / d.max(1);
        duration += if delay < 20 { 100 } else { delay.min(60_000) };
        let small = imageops::resize(
            frame.buffer(),
            ((w as f32 * scale).round() as u32).max(1),
            ((h as f32 * scale).round() as u32).max(1),
            imageops::FilterType::Triangle,
        );
        frames.push((duration, small));
    }
    if frames.len() < 2 || duration > MAX_FRAMES as u32 * 1000 {
        return Err("need an animated GIF within CE duration limits".into());
    }
    let count = duration.div_ceil(84).clamp(2, MAX_FRAMES as u32) as usize;
    let ms = ((duration + count as u32 / 2) / count as u32).clamp(20, 1000);
    let pages = count.div_ceil(CELLS);
    let name = format!("ul-{:x}.gif", Sha256::digest(bytes));
    let mut out = Writer::new();
    out.raw(b"S3CI");
    out.u16(1);
    out.u16(0);
    for field in [
        "custom-pictures",
        name.as_str(),
        "",
        "CustomPicture",
        "moving",
    ] {
        out.u8(u8::try_from(field.len())?);
        out.raw(field.as_bytes());
    }
    out.u64(picture_key(&name));
    out.u64(count as u64);
    out.u64(u64::from(ms) | (SIDE as u64) << 16 | (pages as u64) << 32);
    out.f32(0.);
    out.u8(pages as u8);
    for page in 0..pages {
        let mut sheet = Image {
            width: PAGE,
            height: PAGE,
            gif: None,
            pixels: vec![[0; 4]; PAGE * PAGE],
        };
        for j in page * CELLS..count.min((page + 1) * CELLS) {
            let t = j as u32 * duration / count as u32;
            let frame = &frames[frames.partition_point(|(end, _)| *end <= t)].1;
            let left = (j % ACROSS) * SIDE + (SIDE - frame.width() as usize) / 2;
            let top = (j % CELLS / ACROSS) * SIDE + (SIDE - frame.height() as usize) / 2;
            for (x, y, pixel) in frame.enumerate_pixels() {
                let [r, g, b, a] = pixel.0;
                sheet.pixels[(top + y as usize) * PAGE + left + x as usize] = [b, g, r, a];
            }
        }
        out.u8(page as u8);
        out.u8(3);
        out.u16(PAGE as u16);
        out.u16(PAGE as u16);
        out.raw(&blocks::blocks(&sheet));
    }
    out.u8(0);
    ce_items::check_item(out.as_slice())?;
    Ok((picture_key(&name), name, out.into_vec()))
}
