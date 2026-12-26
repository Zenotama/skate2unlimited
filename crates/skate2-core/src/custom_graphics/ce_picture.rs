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

fn frame_count(duration: u32) -> usize {
    let count = duration.div_ceil(84).clamp(2, MAX_FRAMES as u32) as usize;
    let full = count / CELLS * CELLS;
    if full > 0 && duration <= full as u32 * 111 {
        full
    } else {
        count
    }
}

/// The colour half of BC3 uses four colours regardless of endpoint order.
/// BC1 needs the larger endpoint first to preserve that interpolation.
fn opaque_blocks(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 2);
    for block in data.chunks_exact(16) {
        let a = u16::from_le_bytes([block[8], block[9]]);
        let b = u16::from_le_bytes([block[10], block[11]]);
        out.extend_from_slice(&a.max(b).to_le_bytes());
        out.extend_from_slice(&a.min(b).to_le_bytes());
        let mask = if a < b { 0x55 } else { 0 };
        out.extend(
            block[12..]
                .iter()
                .map(|x| if a == b { 0 } else { *x ^ mask }),
        );
    }
    out
}

pub(super) fn texture(image: &Image) -> Option<Vec<u8>> {
    let mut out = Writer::new();
    let opaque = image.pixels.iter().all(|c| c[3] == 255);
    out.u8(0);
    out.u8(if opaque { 1 } else { 3 });
    out.u16(image.width.try_into().ok()?);
    out.u16(image.height.try_into().ok()?);
    let data = blocks::blocks(image);
    if opaque {
        out.raw(&opaque_blocks(&data));
    } else {
        out.raw(&data);
    }
    Some(out.into_vec())
}

pub(super) fn still(image: &Image) -> Option<(u64, String, Vec<u8>)> {
    let payload = texture(image)?;
    let name = format!("ul-{:x}.png", Sha256::digest(&payload));
    let key = picture_key(&name);
    let mut out = Writer::new();
    out.raw(b"S3CI");
    out.u16(1);
    out.u16(0);
    for field in ["custom-pictures", &name, "", "CustomPicture", "still"] {
        out.u8(field.len().try_into().ok()?);
        out.raw(field.as_bytes());
    }
    out.u64(key);
    out.u64(0);
    out.u64(0);
    out.f32(0.);
    out.u8(1);
    out.raw(&payload);
    out.u8(0);
    ce_items::check_item(out.as_slice()).ok()?;
    Some((key, name, out.into_vec()))
}

/// Encode one local GIF for the CE item channel, returning key, name and S3CI.
pub fn picture(
    bytes: &[u8],
) -> std::result::Result<(u64, String, Vec<u8>), Box<dyn std::error::Error>> {
    projected(bytes, None)
}

pub(super) fn projected(
    bytes: &[u8],
    chart: Option<super::ce_ink::Chart>,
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
    let scale = if chart.is_some() {
        (SIDE as f32 / h as f32)
            .min(2. * SIDE as f32 / w as f32)
            .min(1.)
    } else {
        (SIDE - 4) as f32 / w.max(h) as f32
    };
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
    // Avoid a sparse last 1 MiB page if the full loop still plays at >=9 fps.
    let count = frame_count(duration);
    let ms = ((duration + count as u32 / 2) / count as u32).clamp(20, 1000);
    let pages = count.div_ceil(CELLS);
    let mut digest = Sha256::new().chain_update(bytes);
    if let Some(chart) = chart {
        digest.update(format!("uv1:{chart:?}"));
    }
    let name = format!("ul-{count}-{:x}.gif", digest.finalize());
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
            if let Some(chart) = chart {
                let tile = chart.moving(frame, SIDE).ok_or("invalid CE tattoo chart")?;
                let start = (j % CELLS / ACROSS) * SIDE * PAGE + (j % ACROSS) * SIDE;
                for (row, slice) in tile.pixels.chunks_exact(SIDE).enumerate() {
                    let at = start + row * PAGE;
                    sheet.pixels[at..at + SIDE].copy_from_slice(slice);
                }
                continue;
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_pages_preserve_short_and_long_loops() {
        assert_eq!(frame_count(900), 11);
        assert_eq!(frame_count(6760), 64);
        assert_eq!(frame_count(8000), 96);
        for ms in 40..=384000 {
            let count = frame_count(ms);
            assert!((2..=MAX_FRAMES).contains(&count));
            assert!(ms <= count as u32 * 1000);
        }
    }

    #[test]
    fn opaque_block_swaps_order_and_preserves_four_colour_indices() {
        let mut block = [0; 16];
        block[10] = 1;
        block[12] = 0b11_10_01_00;
        assert_eq!(
            opaque_blocks(&block),
            [1, 0, 0, 0, 0b10_11_00_01, 85, 85, 85]
        );
        block[8] = 1;
        assert_eq!(opaque_blocks(&block), [1, 0, 1, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn still_identity_includes_dimensions_alpha_and_content() {
        let mut image = Image {
            gif: None,
            width: 8,
            height: 4,
            pixels: vec![[11, 90, 23, 255]; 32],
        };
        let first = still(&image).unwrap();
        assert_eq!(first, still(&image).unwrap());
        image.width = 4;
        image.height = 8;
        assert_ne!(first.0, still(&image).unwrap().0);
        image.pixels[0][3] = 0;
        let second = still(&image).unwrap();
        assert_eq!(second.2.len(), first.2.len() + 16);
        assert_ne!(first.0, second.0);
        assert_eq!(second.0, picture_key(&second.1));
    }
}
