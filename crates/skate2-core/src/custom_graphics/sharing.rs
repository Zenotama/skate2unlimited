//! Carry image bytes in inert recipe stamp metadata through the stock
//! appearance and replay encoders. These records do not bind a material.
use super::{COUNT, Image, LEGACY_EDGE as EDGE, canvas};
use skate2_formats::recipe::customizations::{CharacterCustomizations, TextureStamp};
use super::{blocks::blocks, canvas::decode_blocks};

const FIRST_KEY: u8 = 0xe0;
const TAG: u64 = u64::from_le_bytes(*b"CGFXDDS1");
const BLOCKS: usize = EDGE * EDGE;
const TUPLE: usize = 24;
const PARTS: usize = BLOCKS.div_ceil(TUPLE);
const RECTANGULAR: &str = "canvas-2x1";

pub(super) fn canvas_marker(stamp: &TextureStamp) -> bool {
    (FIRST_KEY..FIRST_KEY + COUNT as u8).contains(&stamp.key) && stamp.model_id == TAG && stamp.path == RECTANGULAR
}

fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

pub fn put(custom: &mut CharacterCustomizations, index: usize, image: &Image) {
    let key = FIRST_KEY + index as u8;
    custom.stamps.retain(|stamp| stamp.key != key);
    let rectangular = canvas::rectangular(image);
    let thumb = rectangular.then(|| canvas::square_thumbnail(image));
    let bytes = blocks(thumb.as_ref().unwrap_or(image));
    let stamp = |model_id, material_id, stamp_material_id| TextureStamp {
        path: String::new(),
        model_id,
        material_id,
        stamp_material_id,
        user_generated: false,
        key,
    };
    let mut header = stamp(TAG, BLOCKS as u64, hash(&bytes));
    if rectangular {
        header.path = RECTANGULAR.into();
    }
    custom.stamps.push(header);
    for chunk in bytes.chunks(TUPLE) {
        let mut data = [0; TUPLE];
        data[..chunk.len()].copy_from_slice(chunk);
        let lane =
            |index: usize| u64::from_le_bytes(data[index * 8..index * 8 + 8].try_into().unwrap());
        custom.stamps.push(stamp(lane(0), lane(1), lane(2)));
    }
    custom.stamp_capacity = custom.stamp_capacity.max(custom.stamps.len() as u32);
}

// Never substitute an unrelated local slot for another skater's shared logo.
pub(super) fn matches_local(custom: &CharacterCustomizations, index: usize, image: &Image) -> bool {
    let Some(header) = custom.stamps.iter().find(|s| s.key == FIRST_KEY + index as u8)
        else { return true };
    let thumbnail = canvas::rectangular(image).then(|| canvas::square_thumbnail(image));
    header.model_id == TAG && header.stamp_material_id == hash(&blocks(thumbnail.as_ref().unwrap_or(image)))
}

pub fn get(custom: &CharacterCustomizations, index: usize) -> Option<Image> {
    if index >= COUNT {
        return None;
    }
    let key = FIRST_KEY + index as u8;
    let mut stamps = custom.stamps.iter().filter(|stamp| stamp.key == key);
    let header = stamps.next()?;
    if header.model_id != TAG || header.material_id != BLOCKS as u64 {
        return None;
    }
    let mut data = Vec::with_capacity(PARTS * TUPLE);
    for _ in 0..PARTS {
        let stamp = stamps.next()?;
        data.extend_from_slice(&stamp.model_id.to_le_bytes());
        data.extend_from_slice(&stamp.material_id.to_le_bytes());
        data.extend_from_slice(&stamp.stamp_material_id.to_le_bytes());
    }
    data.truncate(BLOCKS);
    if stamps.next().is_some() || hash(&data) != header.stamp_material_id {
        return None;
    }
    let mut image = decode_blocks(EDGE, EDGE, data)?;
    if header.path == RECTANGULAR {
        image.height = EDGE / 2;
        image.pixels = image.pixels[EDGE * (EDGE / 4)..EDGE * (EDGE * 3 / 4)].to_vec();
    }
    Some(image)
}


// Large outfits can crowd all animations out of the 128 KiB v1 envelope.
// Compress only the existing thumbnail blocks, never gallery originals.
const PACKED: &str = "ULART1:";

pub(crate) fn pack_online(custom: &mut CharacterCustomizations) {
    use base64::prelude::{BASE64_STANDARD, Engine as _};
    if custom.stamps.len() < 3 * PARTS {
        return;
    }
    for i in 0..COUNT {
        let key = FIRST_KEY + i as u8;
        if get(custom, i).is_none() {
            continue;
        }
        let mut stamps = custom.stamps.iter().filter(|s| s.key == key);
        let mut header = stamps.next().unwrap().clone();
        let mut raw = vec![u8::from(header.path == RECTANGULAR)];
        for s in stamps {
            for field in [s.model_id, s.material_id, s.stamp_material_id] {
                raw.extend(field.to_le_bytes());
            }
        }
        raw.truncate(BLOCKS + 1);
        let data = miniz_oxide::deflate::compress_to_vec_zlib(&raw, 4);
        if data.len() >= BLOCKS {
            continue;
        }
        header.path = format!("{PACKED}{}", BASE64_STANDARD.encode(data));
        custom.stamps.retain(|s| s.key != key);
        custom.stamps.push(header);
    }
}

pub(crate) fn unpack_online(custom: &mut CharacterCustomizations) {
    use base64::prelude::{BASE64_STANDARD, Engine as _};
    for i in 0..COUNT {
        let key = FIRST_KEY + i as u8;
        let Some(header) = custom.stamps.iter_mut().find(|s| s.key == key) else {
            continue;
        };
        let Some(data) = header.path.strip_prefix(PACKED) else {
            continue;
        };
        if header.model_id != TAG
            || header.material_id != BLOCKS as u64
            || data.len() > BLOCKS.div_ceil(3) * 4
        {
            continue;
        }
        let Ok(bytes) = BASE64_STANDARD.decode(data) else {
            continue;
        };
        let Ok(raw) = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&bytes, BLOCKS + 1)
        else {
            continue;
        };
        if raw.len() != BLOCKS + 1 || hash(&raw[1..]) != header.stamp_material_id {
            continue;
        }
        header.path = if raw[0] == 1 {
            RECTANGULAR.into()
        } else {
            String::new()
        };
        let template = TextureStamp {
            path: String::new(),
            user_generated: false,
            ..header.clone()
        };
        for chunk in raw[1..].chunks(TUPLE) {
            let mut data = [0; TUPLE];
            data[..chunk.len()].copy_from_slice(chunk);
            let lane = |n: usize| u64::from_le_bytes(data[n..n + 8].try_into().unwrap());
            custom.stamps.push(TextureStamp {
                model_id: lane(0),
                material_id: lane(8),
                stamp_material_id: lane(16),
                ..template.clone()
            });
        }
    }
    custom.stamp_capacity = custom.stamp_capacity.max(custom.stamps.len() as u32);
}

#[test]
fn compressed_posters_retain_the_same_pixels_and_reject_truncated_data() {
    let mut custom = CharacterCustomizations::default();
    for i in 0..3 {
        put(
            &mut custom,
            i,
            &Image {
                width: EDGE,
                height: EDGE,
                pixels: vec![[30, 80, i as u8 * 40, 255]; BLOCKS],
                gif: None,
            },
        );
    }
    let reference = get(&custom, 1).unwrap();
    pack_online(&mut custom);
    assert_eq!(custom.stamps.len(), 3);
    custom.stamps[0].path.truncate(PACKED.len() + 2);
    unpack_online(&mut custom);
    assert!(get(&custom, 0).is_none());
    assert_eq!(get(&custom, 1).unwrap().pixels, reference.pixels);
}
