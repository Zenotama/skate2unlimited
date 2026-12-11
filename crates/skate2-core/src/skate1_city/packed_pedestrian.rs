//! Skate 1's packed scale, quaternion and translation streams for living world.

use super::Result;
use skate2_formats::andale::{AndaleDatabase, AndaleHierarchy, AndaleSqt, PackedFastString};


const RECORD_HEADER: usize = 48;
pub(crate) const IDENTITY: AndaleSqt = AndaleSqt {
    scale: [1.0, 1.0, 1.0, 1.0],
    rotation: [0.0, 0.0, 0.0, 1.0],
    translation: [0.0; 4],
};

pub(crate) struct Bank<'a> {
    pub(crate) hierarchy: AndaleHierarchy,
    records: &'a [u8],
}

struct Part<'a> {
    offset: usize,
    bones: usize,
    stride: usize,
    masks: [u32; 6],
    full_rotation: bool,
    compact_translation: bool,
    trajectory: bool,
    samples: &'a [u8],
}

fn word(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_be_bytes(
        bytes
            .get(offset..offset + 4)
            .ok_or("Packed pedestrian word out of range")?
            .try_into()?,
    ))
}

fn float(bytes: &[u8], offset: &mut usize) -> Result<f32> {
    let value = f32::from_bits(word(bytes, *offset)?);
    *offset += 4;
    Ok(value)
}

impl<'a> Bank<'a> {
    pub(crate) fn parse(bytes: &'a [u8]) -> Result<Self> {
        let end = word(bytes, 0)? as usize;
        let hierarchy_end = RECORD_HEADER + word(bytes, RECORD_HEADER)? as usize;
        let mut hierarchy = bytes
            .get(..hierarchy_end)
            .ok_or("Pedestrian hierarchy range")?
            .to_vec();
        hierarchy[..4].copy_from_slice(&u32::try_from(hierarchy_end)?.to_be_bytes());
        let hierarchy = AndaleDatabase::parse(&hierarchy)?.hierarchy;
        let records = bytes
            .get(hierarchy_end..end)
            .ok_or("Pedestrian records range")?;
        Ok(Self { hierarchy, records })
    }
}

impl<'a> Part<'a> {
    fn parse(bytes: &'a [u8], hierarchy: &AndaleHierarchy, frames: usize) -> Result<Self> {
        let bits = word(bytes, 24)?;
        let bones = ((bits >> 1) & 63) as usize + 1;
        let name_index = ((bits >> 25) & 31) as u16;
        let offset = if bones == hierarchy.parents.len() {
            0
        } else {
            let slot = hierarchy
                .parts
                .get(usize::from(name_index))
                .ok_or_else(|| {
                    format!(
                        "Pedestrian part index {name_index} ({bones} bones) absent from hierarchy"
                    )
                })?;
            if bones != slot.bone_count as usize
                || slot.bone_offset as usize + bones > hierarchy.parents.len()
            {
                return Err(format!(
                    "Pedestrian part {} has {bones} bones for a {}-bone slot",
                    slot.name, slot.bone_count
                )
                .into());
            }
            slot.bone_offset as usize
        };
        let stride = ((bits >> 7) & 0x3ffff) as usize;
        let data_offset = word(bytes, 28)? as usize;
        let data = bytes
            .get(
                data_offset
                    ..data_offset
                        .checked_add(stride.checked_mul(frames).ok_or("Pedestrian frame size")?)
                        .ok_or("Pedestrian sample range")?,
            )
            .ok_or("Pedestrian samples out of range")?;
        if data_offset < 32 + usize::from(bits & 1 != 0) * 4 * bones {
            return Err("Pedestrian samples overlap the packed part header".into());
        }
        let mut masks = [0; 6];
        for (channel, mask) in masks.iter_mut().enumerate() {
            *mask = word(bytes, channel * 4)?;
        }
        let part = Self {
            offset,
            bones,
            stride,
            masks,
            full_rotation: bits >> 31 != 0,
            compact_translation: bits & 0x4000_0000 != 0,
            trajectory: offset == 0,
            samples: data,
        };
        let expected: usize = (0..bones)
            .map(|i| {
                usize::from(part.has(0, i)) * 12
                    + usize::from(part.has(1, i)) * if part.full_rotation { 16 } else { 4 }
                    + usize::from(part.has(2, i))
                        * if part.compact_translation && !(part.trajectory && i == 0) {
                            6
                        } else {
                            12
                        }
            })
            .sum();
        if expected != stride {
            return Err(
                format!("Pedestrian packed part stride {stride} instead of {expected}").into(),
            );
        }
        Ok(part)
    }

    fn has(&self, channel: usize, bone: usize) -> bool {
        self.masks[channel * 2 + bone / 32] & (1 << (bone % 32)) != 0
    }

    fn sample(&self, index: usize, output: &mut [AndaleSqt]) -> Result<()> {
        let at = index * self.stride;
        let bytes = self
            .samples
            .get(at..at + self.stride)
            .ok_or("Pedestrian frame index")?;
        let mut at = 0;
        for (bone, value) in output[self.offset..self.offset + self.bones]
            .iter_mut()
            .enumerate()
        {
            if self.has(0, bone) {
                for part in &mut value.scale[..3] {
                    *part = float(bytes, &mut at)?;
                }
            }
            if self.has(1, bone) {
                if self.full_rotation {
                    for part in &mut value.rotation {
                        *part = float(bytes, &mut at)?;
                    }
                } else {
                    value.rotation = unpack_rotation(word(bytes, at)?);
                    at += 4;
                }
            }
            if self.has(2, bone) {
                for part in &mut value.translation[..3] {
                    *part = if self.compact_translation && !(self.trajectory && bone == 0) {
                        let value = i16::from_be_bytes(bytes[at..at + 2].try_into()?);
                        at += 2;
                        f32::from(value) * (1.0 / 8191.0)
                    } else {
                        float(bytes, &mut at)?
                    };
                }
            }
        }
        Ok(())
    }
}

// Skate's QuatDecompress consumes an 11-bit yaw, 10-bit pitch and 11-bit vector length.
fn unpack_rotation(word: u32) -> [f32; 4] {
    let yaw =
        ((word >> 21) & 2047) as f32 * (std::f32::consts::TAU / 2047.0) - std::f32::consts::PI;
    let pitch = ((word >> 11) & 1023) as f32 * (std::f32::consts::PI / 1023.0)
        - std::f32::consts::FRAC_PI_2;
    let length = (word & 2047) as f32 * (1.0 / 2047.0);
    [
        yaw.cos() * length * pitch.cos(),
        yaw.sin() * length * pitch.cos(),
        pitch.sin() * length,
        (1.0 - length * length).sqrt(),
    ]
}

pub(crate) struct Motion<'a> {
    pub(crate) name: String,
    pub(crate) fps: f32,
    pub(crate) frames: usize,
    pose: bool,
    parts: Vec<Part<'a>>,
    pub(crate) poses: Vec<BlendPoseTrack>,
}

#[derive(Clone)]
pub(crate) struct BlendPoseTrack {
    pub(crate) name: String,
    pub(crate) keys: Vec<(f32, usize)>,
}

impl BlendPoseTrack {
    fn read(payload: &[u8], offset: usize) -> Result<Self> {
        let mut packed = PackedFastString { words: [0; 6] };
        for (index, value) in packed.words.iter_mut().enumerate() {
            *value = word(payload, offset + index * 4)?;
        }
        let name = packed.decode()?;
        let count = word(payload, offset + 48)? as usize;
        let records = payload
            .get(offset + 52..)
            .ok_or("Pedestrian blend pose keys")?;
        let keys = records
            .chunks_exact(4)
            .take(count)
            .map(|row| {
                let time = i16::from_be_bytes([row[0], row[1]]) as f32 / 8191.0;
                let reference = u16::from_be_bytes([row[2], row[3]]) as usize;
                (time, reference)
            })
            .collect::<Vec<_>>();
        if keys.len() != count || keys.windows(2).any(|pair| pair[0].0 > pair[1].0) {
            return Err("Invalid Skate 1 pedestrian blend pose track".into());
        }
        Ok(Self { name, keys })
    }
}

impl<'a> Motion<'a> {
    fn parse(record: &'a [u8], hierarchy: &AndaleHierarchy) -> Result<Self> {
        if word(record, 8)? != 1 {
            return Err("Pedestrian animation codec is not the Skate 1 packed stream".into());
        }
        let payload = record
            .get(RECORD_HEADER..)
            .ok_or("Pedestrian animation record payload")?;
        let mut packed = PackedFastString { words: [0; 6] };
        for (index, value) in packed.words.iter_mut().enumerate() {
            *value = word(record, 16 + 4 * index)?;
        }
        let name = packed.decode()?;
        let kind = word(record, 4)?;
        let (fps, frames, count, table) = match kind {
            2 => {
                let fps = f32::from_bits(word(payload, 32)?);
                let frames = f32::from_bits(word(payload, 36)?);
                if !(1.0..=240.0).contains(&fps)
                    || !(1.0..65536.0).contains(&frames)
                    || frames.fract() != 0.0
                {
                    return Err(format!("Invalid rate or frame count in {name}").into());
                }
                (
                    fps,
                    frames as usize,
                    ((word(payload, 52)? >> 8) & 31) as usize,
                    56,
                )
            }
            3 => (1.0, 1, word(payload, 0)? as usize, 4),
            _ => return Err("Record is not a pedestrian clip or pose".into()),
        };
        let parts = (0..count)
            .map(|index| {
                let at = (word(payload, table + index * 4)? & 0x00ff_ffff) as usize;
                Part::parse(
                    payload.get(at..).ok_or("Pedestrian part offset")?,
                    hierarchy,
                    frames,
                )
            })
            .collect::<Result<Vec<_>>>()
            .map_err(|error| format!("{name}: {error}"))?;
        let poses = if kind == 2 {
            let count = (word(payload, 52)? >> 13) & 31;
            let table = word(payload, 48)? as usize;
            (0..count as usize)
                .map(|index| {
                    let offset = word(payload, table + index * 4)? as usize;
                    BlendPoseTrack::read(payload, offset)
                })
                .collect::<Result<Vec<_>>>()
                .map_err(|error| format!("{name}: {error}"))?
        } else {
            Vec::new()
        };
        Ok(Self {
            name,
            fps,
            frames,
            pose: kind == 3,
            parts,
            poses,
        })
    }

    pub(crate) fn sample(&self, frame: usize, out: &mut [AndaleSqt]) -> Result<()> {
        out.fill(IDENTITY);
        self.read_parts(frame, out)
    }

    pub(crate) fn read_parts(&self, frame: usize, out: &mut [AndaleSqt]) -> Result<()> {
        for part in &self.parts {
            out[part.offset..part.offset + part.bones].fill(IDENTITY);
            part.sample(frame, out)?;
        }
        Ok(())
    }
}

impl<'a> Bank<'a> {
    pub(crate) fn motions(&self) -> Result<Vec<Motion<'a>>> {
        let mut source = self.records;
        let mut motions = Vec::new();
        while source.len() >= 16 {
            let size = word(source, 0)? as usize;
            if size == 0 {
                break;
            }
            let record = source
                .get(..size)
                .ok_or("Pedestrian animation record extent")?;
            source = &source[size..];
            if matches!(word(record, 4)?, 2 | 3) {
                motions.push(Motion::parse(record, &self.hierarchy)?);
            }
        }
        Ok(motions)
    }
}
