//! Optional tattoo previews in the existing v1 character envelope. Only worn
//! designs may contribute pixels. Never interpret a stamp as a file name.
use super::{COUNT, loaded_slots, sharing};
use base64::prelude::{BASE64_STANDARD, Engine as _};
use image::{
    AnimationDecoder, Delay, Frame, ImageDecoder,
    codecs::gif::{GifDecoder, GifEncoder},
    imageops,
};
use skate2_formats::recipe::customizations::{CharacterCustomizations, TextureStamp};
use std::{io::Cursor, sync::Arc};

const PREFIX: &str = "ULTAT1:";
const REMOTE: &str = "ULREMOTE";
const EDGE: u32 = 48;
const FRAMES: usize = 12;
const MAX_BYTES: usize = 16 * 1024;
// Reserve room for the portable rig, extended selection and CE manifest.
const MAX_TOTAL: usize = 18 * 1024;

pub(crate) fn is_preview(stamp: &TextureStamp) -> bool {
    stamp.user_generated
        && stamp.key < COUNT as u8
        && stamp.model_id == 0
        && (stamp.path == REMOTE || stamp.path.starts_with(PREFIX))
}

pub(crate) fn remote(custom: &CharacterCustomizations) -> bool {
    custom
        .stamps
        .iter()
        .any(|s| s.user_generated && s.path == REMOTE)
}

fn append(custom: &mut CharacterCustomizations, key: u8, path: String) {
    custom.stamps.push(TextureStamp {
        key,
        path,
        model_id: 0,
        material_id: 0,
        stamp_material_id: 0,
        user_generated: true,
    });
    custom.stamp_capacity = custom.stamp_capacity.max(custom.stamps.len() as u32);
}

/// Local-only provenance marker. A missing remote poster must not pick up the
/// receiver's unrelated art from the same slot, even with legacy senders.
pub(crate) fn mark_remote(custom: &mut CharacterCustomizations) {
    if !remote(custom) {
        append(custom, 0, REMOTE.to_owned());
    }
}

fn decoder(bytes: &[u8], edge: u32) -> Option<GifDecoder<Cursor<&[u8]>>> {
    let mut decoder = GifDecoder::new(Cursor::new(bytes)).ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(edge);
    limits.max_image_height = Some(edge);
    limits.max_alloc = Some(u64::from(edge) * u64::from(edge) * 16);
    decoder.set_limits(limits).ok()?;
    Some(decoder)
}

fn preview_bytes(source: &[u8], budget: usize) -> Option<Vec<u8>> {
    if source.len() > super::GIF_LIMIT {
        return None;
    }
    let decoder = decoder(source, 4096)?;
    let (w, h) = decoder.dimensions();
    let area = u64::from(w) * u64::from(h);
    // Limit the work at lobby entry. Reservoir by successive halving keeps
    // samples across the loop and folds skipped frames into the prior delay.
    let mut samples: Vec<(image::RgbaImage, u32)> = Vec::new();
    let mut stride = 1;
    for (i, frame) in decoder.into_frames().enumerate() {
        if i >= 2000 || area * (i as u64 + 1) > 40_000_000 {
            return None;
        }
        let frame = frame.ok()?;
        let (num, den) = frame.delay().numer_denom_ms();
        let ms = num / den.max(1);
        let delay = if ms < 20 { 100 } else { ms.min(60_000) };
        if samples.len() == FRAMES && i % stride == 0 {
            for j in (1..samples.len()).step_by(2).rev() {
                let (_, time) = samples.remove(j);
                samples[j - 1].1 += time;
            }
            stride *= 2;
        }
        if i % stride == 0 {
            let scale = EDGE as f32 / w.max(h) as f32;
            let small = imageops::resize(
                frame.buffer(),
                ((w as f32 * scale).round() as u32).max(1),
                ((h as f32 * scale).round() as u32).max(1),
                imageops::FilterType::Triangle,
            );
            samples.push((small, delay));
        } else {
            samples.last_mut()?.1 += delay;
        }
    }
    while samples.len() >= 2 {
        let mut output = Vec::new();
        {
            let mut encoder = GifEncoder::new_with_speed(&mut output, 20);
            for (image, delay) in &samples {
                let timing = Delay::from_numer_denom_ms((*delay).min(600_000), 1);
                encoder
                    .encode_frame(Frame::from_parts(image.clone(), 0, 0, timing))
                    .ok()?;
            }
        }
        if output.len() <= budget {
            return Some(output);
        }
        for j in (1..samples.len()).step_by(2).rev() {
            let (_, time) = samples.remove(j);
            samples[j - 1].1 += time;
        }
    }
    None
}

const EMPTY: &str = "ULCLIENT:FX1:empty";

pub(crate) fn identify(custom: &mut CharacterCustomizations, empty: bool) {
    let mut tag = String::from(if empty { EMPTY } else { "ULCLIENT:FX1" });
    if let Some([r,g,b]) = crate::ui::skate_reel::name_colour() {
        tag.push_str(&format!(":RGB={r:02X}{g:02X}{b:02X}"));
    }
    // A legacy replay reader recognizes a bare tutorial stamp only after
    // trimming trailing X2 markers. Reserve the doubled suffix solely for
    // that empty, untinted identity. Other stamps advertise WI1 by name.
    let bare = tag == EMPTY;
    tag.push_str(if !crate::world_interactions::AVAILABLE {
        ":X2"
    } else if bare {
        ":X2:X2"
    } else {
        ":X2:WI1"
    });
    append(custom, 0, tag);
}

pub(crate) fn peer_extended(data: &[u8]) -> bool {
    effect_tag(data).starts_with(b":X2")
}

pub(crate) fn peer_interactions(data: &[u8]) -> bool {
    let suffix = effect_tag(data);
    suffix.starts_with(b":X2:WI1")
        || (suffix.starts_with(b":X2:X2")
            && data.windows(EMPTY.len() + 6).any(|w| w == b"ULCLIENT:FX1:empty:X2:X2"))
}

fn effect_tag(data: &[u8]) -> &[u8] {
    const TAG: &[u8] = b"ULCLIENT:FX1";
    let Some(start) = data.windows(TAG.len()).position(|s| s == TAG) else { return &[] };
    let tail = &data[start + TAG.len()..];
    let tail = tail.strip_prefix(b":empty").unwrap_or(tail);
    let tail = tail.strip_prefix(b":RGB=").map_or(tail, |rgb| rgb.get(6..).unwrap_or_default());
    tail
}

pub(crate) fn peer_rgb(data: &[u8]) -> Option<[u8;3]> {
    const TAG: &[u8] = b"ULCLIENT:FX1";
    let start = data.windows(TAG.len()).position(|s| s == TAG)? + TAG.len();
    let tail = &data[start..];
    let hex = tail.strip_prefix(b":empty").unwrap_or(tail).strip_prefix(b":RGB=")?;
    crate::ui::skate_reel::parse_rgb(hex.get(..6)?)
}

#[test]
fn name_tint_is_optional_and_bounded() {
    assert!(peer_extended(b"ULCLIENT:FX1:empty:RGB=123aFE:X2"));
    assert!(peer_extended(b"ULCLIENT:FX1:X2"));
    assert!(!peer_interactions(b"ULCLIENT:FX1:X2"));
    assert!(!peer_interactions(b"ULCLIENT:FX1:empty:X2"));
    assert!(!peer_interactions(b"ULCLIENT:FX1:X2:X2"));
    assert!(peer_interactions(b"ULCLIENT:FX1:empty:X2:X2"));
    assert!(peer_interactions(b"ULCLIENT:FX1:empty:RGB=123aFE:X2:WI1"));
    assert!(!peer_interactions(b"ULCLIENT:FX1:RGB=123aFE:WI1"));
    assert!(!peer_extended(b"ULCLIENT:FX1:RGB=123aFE"));
    assert_eq!(peer_rgb(b"ULCLIENT:FX1:empty:RGB=123aFE"), Some([18,58,254]));
    assert_eq!(peer_rgb(b"ULCLIENT:FX1:RGB=000000"), Some([0;3]));
    assert_eq!(peer_rgb(b"ULCLIENT:FX1"), None);
    assert_eq!(peer_rgb(b"ULCLIENT:FX1:RGB=FFFF"), None);
    assert_eq!(peer_rgb(b"ULCLIENT:FX1:RGB=1234zz"), None);
}

pub(crate) fn identity_only(custom: &CharacterCustomizations) -> bool {
    let [stamp] = custom.stamps.as_slice() else { return false };
    let path = stamp.path.strip_suffix(":X2:WI1").unwrap_or(&stamp.path);
    stamp.user_generated && stamp.model_id == 0
        && matches!(path.trim_end_matches(":X2").split(":RGB=").next(), Some(EMPTY | "ULCLIENT:empty"))
        && custom.colours.is_empty()
        && custom.morph_bits.is_empty()
        && custom.embedded.is_empty()
}

#[test]
fn tutorial_identity_round_trips_without_adding_a_customization() {
    let mut custom = CharacterCustomizations::default();
    identify(&mut custom, true);
    let bytes = custom.encode().unwrap();
    assert!(peer_extended(&bytes));
    assert_eq!(peer_interactions(&bytes), crate::world_interactions::AVAILABLE);
    let (mut decoded, _) = CharacterCustomizations::parse_prefix(&bytes).unwrap();
    let legacy = decoded.stamps[0].path.trim_end_matches(":X2");
    assert_eq!(legacy.split(":RGB=").next(), Some(EMPTY));
    assert!(identity_only(&decoded));
    decoded.morph_bits.push(0);
    assert!(!identity_only(&decoded));
    let mut edited = CharacterCustomizations::default();
    identify(&mut edited, false);
    assert!(!identity_only(&edited));
}

pub(crate) fn attach(custom: &mut CharacterCustomizations) {
    if remote(custom) {
        return;
    }

    let slots = loaded_slots();
    let steps = super::print_steps(custom);
    let print = |i: usize| {
        steps
            .iter()
            .any(|&v| v != 0 && (v as usize - 1) % COUNT == i)
    };
    for (i, image) in slots.iter().enumerate() {
        if print(i)
            && let Some(image) = image
            && sharing::get(custom, i).is_none()
        {
            sharing::put(custom, i, image);
        }
    }
    let mut available = MAX_TOTAL;
    let active = |i| {
        print(i)
            || custom
                .stamps
                .iter()
                .any(|s| crate::unlimited_tattoos::local_slot(s) == Some(i))
    };
    let mut remaining = slots
        .iter()
        .enumerate()
        .filter(|(i, image)| active(*i) && image.as_ref().is_some_and(|p| p.gif.is_some()))
        .count();
    for (i, slot) in slots.iter().enumerate() {
        let Some(image) = slot else { continue };
        let Some(source) = image.gif.as_deref() else {
            continue;
        };
        if !print(i)
            && !custom
                .stamps
                .iter()
                .any(|s| crate::unlimited_tattoos::local_slot(s) == Some(i))
            || sharing::get(custom, i).is_none()
            || !sharing::matches_local(custom, i, image)
        {
            continue;
        }
        let budget = (available / remaining.max(1)).min(MAX_BYTES);
        remaining = remaining.saturating_sub(1);
        if let Some(bytes) = preview_bytes(source, budget) {
            available -= bytes.len();
            if std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
                eprintln!(
                    "online: tattoo slot {} motion preview {} bytes",
                    i + 1,
                    bytes.len()
                );
            }
            append(
                custom,
                i as u8,
                format!("{PREFIX}{}", BASE64_STANDARD.encode(bytes)),
            );
        }
    }
}

pub(super) fn preview(custom: &CharacterCustomizations, slot: usize) -> Option<Arc<[u8]>> {
    let stamp = custom
        .stamps
        .iter()
        .find(|s| is_preview(s) && usize::from(s.key) == slot && s.path.starts_with(PREFIX))?;
    let data = stamp.path.strip_prefix(PREFIX)?;
    if data.len() > MAX_BYTES.div_ceil(3) * 4 {
        return None;
    }
    let bytes = BASE64_STANDARD.decode(data).ok()?;
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let mut count = 0;
    for frame in decoder(&bytes, EDGE)?.into_frames() {
        frame.ok()?;
        count += 1;
        if count > FRAMES {
            return None;
        }
    }
    if count >= 2 && std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
        eprintln!("online: tattoo slot {} plays {count} frames", slot + 1);
    }
    (count >= 2).then(|| bytes.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn animation(count: u32, size: u32) -> Vec<u8> {
        let mut data = Vec::new();
        {
            let mut enc = GifEncoder::new(&mut data);
            for i in 0..count {
                let color = image::Rgba([i as u8, 16, 32, 255]);
                let im = image::RgbaImage::from_pixel(size, size, color);
                enc.encode_frame(Frame::from_parts(
                    im,
                    0,
                    0,
                    Delay::from_numer_denom_ms(50, 1),
                ))
                .unwrap();
            }
        }
        data
    }

    #[test]
    fn preview_keeps_loop_duration_but_caps_pixels_and_frames() {
        let bytes = preview_bytes(&animation(25, 64), MAX_BYTES).unwrap();
        let mut custom = CharacterCustomizations::default();
        append(
            &mut custom,
            2,
            format!("{PREFIX}{}", BASE64_STANDARD.encode(bytes)),
        );
        mark_remote(&mut custom);
        assert!(remote(&custom));
        assert!(preview(&custom, 3).is_none());
        let encoded = preview(&custom, 2).unwrap();
        let frames = decoder(&encoded, EDGE)
            .unwrap()
            .into_frames()
            .collect_frames()
            .unwrap();
        assert!((2..=FRAMES).contains(&frames.len()));
        assert_eq!(
            frames
                .iter()
                .map(|f| f.delay().numer_denom_ms().0 / f.delay().numer_denom_ms().1)
                .sum::<u32>(),
            1250
        );
        assert!(preview_bytes(&animation(2, 16), 1).is_none());
    }

    #[test]
    fn malformed_and_excessive_motion_leave_the_poster() {
        for bytes in [
            vec![1; 10],
            animation(2, EDGE + 1),
            animation(13, 8),
            vec![0; MAX_BYTES + 1],
        ] {
            let mut custom = CharacterCustomizations::default();
            append(
                &mut custom,
                0,
                format!("{PREFIX}{}", BASE64_STANDARD.encode(bytes)),
            );
            assert!(preview(&custom, 0).is_none());
        }
    }
}
