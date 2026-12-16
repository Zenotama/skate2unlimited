//! Two layers for each of four garment zones fit in the stock torso stamp's 255-byte save field.
use super::{MATERIALS, placement, skate3_logo};
use skate2_formats::{big::djb2, recipe::customizations::TextureStamp};
const LAYERED: &str = "cg-shirts/2/";
const DIGITS: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz-_";

const PREFIX: &str = "cg-shirts/1/";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Logo {
    Skate2(u64),
    Skate3(u32),
    Local(usize),
}

impl Logo {
    pub fn skate3(name: &str) -> Self {
        Self::Skate3(djb2(name.as_bytes()))
    }

    pub fn from_stamp(stamp: &TextureStamp) -> Self {
        Self::from_artwork(&stamp.path, stamp.stamp_material_id)
    }

    pub(crate) fn from_artwork(path: &str, material: u64) -> Self {
        if let Some(index) = placement::local_slot(path) {
            Self::Local(index)
        } else if let Some(name) = skate3_logo(path) {
            Self::skate3(name)
        } else {
            Self::Skate2(material)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Graphic {
    pub logo: Logo,
    pub placement: placement::Placement,
}

pub type Graphics = [Option<Graphic>; 8];

pub fn packed(stamp: &TextureStamp) -> bool {
    stamp.key == 1 && (stamp.path.starts_with(PREFIX) || stamp.path.starts_with(LAYERED))
}

pub fn read(stamp: Option<&TextureStamp>) -> Graphics {
    let mut slots = [None; 8];
    let Some(stamp) = stamp else { return slots };
    if let Some(data) = stamp.path.strip_prefix(LAYERED) {
        for (index, text) in data.split(';').take(slots.len()).enumerate() {
            slots[index] = decode_layer(text, index as u8);
        }
    } else if let Some(data) = stamp.path.strip_prefix(PREFIX) {
        for (index, text) in data.split(';').take(4).enumerate() {
            let Some((id, position)) = text.split_once(',') else {
                continue;
            };
            let Some((kind, id)) = id.split_at_checked(1) else {
                continue;
            };
            let Ok(id) = u64::from_str_radix(id, 16) else {
                continue;
            };
            let logo = match kind {
                "s" => Logo::Skate2(id),
                "t" if id <= u32::MAX as u64 => Logo::Skate3(id as u32),
                "l" if id < MATERIALS.len() as u64 => Logo::Local(id as usize),
                _ => continue,
            };
            if let Some(placement) =
                placement::Placement::parse_values(index as u8, position, false)
            {
                slots[index] = Some(Graphic { logo, placement });
            }
        }
    } else {
        let placement = placement::Placement::read(&stamp.path).unwrap_or_default();
        slots[usize::from(placement.location)] = Some(Graphic {
            logo: Logo::from_stamp(stamp),
            placement,
        });
    }
    slots
}

// Use 127 bits per populated location, plus one source tag. At maximum
// occupancy this is 203 ASCII bytes, below the stock stamp path limit.
pub fn encode(slots: &Graphics) -> String {
    let mut out = String::from(LAYERED);
    for (index, slot) in slots.iter().enumerate() {
        if index > 0 {
            out.push(';');
        }
        let Some(graphic) = slot else { continue };
        let (tag, id) = match graphic.logo {
            Logo::Skate2(id) => ('s', id),
            Logo::Skate3(id) => ('t', u64::from(id)),
            Logo::Local(id) => ('l', id as u64),
        };
        out.push(tag);
        let p = graphic.placement;
        let mut bits = u128::from(id);
        for (n, value) in [
            (10, p.x + 500),
            (10, p.y + 500),
            (10, p.scale),
            (9, p.rotation),
            (8, p.width),
            (8, p.height),
            (7, p.opacity),
            (1, i16::from(p.mirror)),
        ] {
            bits = (bits << n) | value as u128;
        }
        for _ in 0..22 {
            out.push(DIGITS[(bits & 63) as usize] as char);
            bits >>= 6;
        }
    }
    out
}

fn decode_layer(text: &str, location: u8) -> Option<Graphic> {
    let (kind, data) = text.split_at_checked(1)?;
    if data.len() != 22 {
        return None;
    }
    let mut bits = 0u128;
    for ch in data.bytes().rev() {
        let digit = DIGITS.iter().position(|&d| d == ch)?;
        bits = bits.checked_mul(64)?.checked_add(digit as u128)?;
    }
    let mut take = |n: u32| {
        let value = (bits & ((1u128 << n) - 1)) as i16;
        bits >>= n;
        value
    };
    let mirror = take(1) != 0;
    let opacity = take(7);
    let height = take(8);
    let width = take(8);
    let rotation = take(9);
    let scale = take(10);
    let y = take(10) - 500;
    let x = take(10) - 500;
    let id = u64::try_from(bits).ok()?;
    let logo = match kind {
        "s" => Logo::Skate2(id),
        "t" => Logo::Skate3(u32::try_from(id).ok()?),
        "l" if id < MATERIALS.len() as u64 => Logo::Local(id as usize),
        _ => return None,
    };
    if x > 500
        || y > 500
        || !(10..=placement::MAX_DECK_SCALE).contains(&scale)
        || rotation >= 360
        || !(20..=250).contains(&width)
        || !(20..=250).contains(&height)
        || opacity > 100
    {
        return None;
    }
    Some(Graphic {
        logo,
        placement: placement::Placement {
            location,
            x,
            y,
            scale,
            rotation,
            width,
            height,
            opacity,
            mirror,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stamp(path: String) -> TextureStamp {
        TextureStamp {
            path, model_id: 0, material_id: 0, stamp_material_id: 0,
            user_generated: true, key: 1,
        }
    }

    #[test]
    fn layers_round_trip_in_one_retail_field() {
        let slots: Graphics = std::array::from_fn(|index| Some(Graphic {
            logo: match index % 3 {
                0 => Logo::Skate2(u64::MAX),
                1 => Logo::Local(index),
                _ => Logo::Skate3(u32::MAX),
            },
            placement: placement::Placement {
                location: index as u8, x: -500, y: 500,
                scale: placement::MAX_DECK_SCALE, rotation: 359,
                width: 20, height: 250, opacity: 100, mirror: index % 2 == 0,
            },
        }));
        let record = stamp(encode(&slots));
        assert!(record.path.len() <= 255 && packed(&record));
        assert_eq!(read(Some(&record)), slots);
    }

    #[test]
    fn legacy_and_damaged_layers_do_not_shift_the_other_zones() {
        let old = stamp("cg-shirts/1/;l3,10,20,110,45;;".into());
        let mut slots = read(Some(&old));
        assert_eq!(slots[1].unwrap().logo, Logo::Local(3));
        assert_eq!(slots[1].unwrap().placement.width, 100);
        slots[5] = Some(Graphic {
            logo: Logo::Local(6),
            placement: placement::Placement { location: 5, ..Default::default() },
        });
        let mut damaged = stamp(encode(&slots));
        damaged.path.insert_str(LAYERED.len(), "bad");
        assert_eq!(read(Some(&damaged)), slots);
    }
}
