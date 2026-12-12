//! All four garment decals fit in the stock torso stamp's 255-byte save field.
use super::{MATERIALS, placement, skate3_logo};
use skate2_formats::{big::djb2, recipe::customizations::TextureStamp};
use std::fmt::Write as _;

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

pub type Graphics = [Option<Graphic>; 4];

pub fn packed(stamp: &TextureStamp) -> bool {
    stamp.key == 1 && stamp.path.starts_with(PREFIX)
}

pub fn read(stamp: Option<&TextureStamp>) -> Graphics {
    let mut slots = [None; 4];
    let Some(stamp) = stamp else { return slots };
    if let Some(data) = stamp.path.strip_prefix(PREFIX) {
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

pub fn encode(slots: &Graphics) -> String {
    let mut out = String::from(PREFIX);
    for (index, slot) in slots.iter().enumerate() {
        if index > 0 {
            out.push(';');
        }
        if let Some(graphic) = slot {
            match graphic.logo {
                Logo::Skate2(id) => write!(out, "s{id:x}"),
                Logo::Skate3(id) => write!(out, "t{id:x}"),
                Logo::Local(id) => write!(out, "l{id:x}"),
            }
            .unwrap();
            let p = graphic.placement;
            write!(out, ",{},{},{},{}", p.x, p.y, p.scale, p.rotation).unwrap();
        }
    }
    debug_assert!(out.len() <= 255);
    out
}

