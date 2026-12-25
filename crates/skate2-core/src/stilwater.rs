//! Optional local conversion. No foreign game data is embedded in the client.
use crate::appearance_finish::Finish;
use skate2_formats::recipe::customizations::Colour;
use std::sync::{
    OnceLock,
    atomic::{AtomicU8, Ordering},
};

pub struct Mesh {
    pub label: String,
    pub vertices: Vec<[f32; 6]>, // position and length delta in head space
    pub indices: Vec<u32>,
}

pub struct Pack {
    pub hair: Vec<Mesh>,
    pub beard: Vec<Mesh>,
    pub hat: Vec<Mesh>,
    // Entry L/R, exit L/R, then eight social clips. Each frame holds
    // spine, left and right upper arm, forearm, thigh and shin directions.
    pub clips: Vec<Vec<[[f32; 3]; 9]>>,
}

pub const SOCIAL: [&str; 8] = [
    "Compliment A",
    "Taunt A",
    "Compliment B",
    "Taunt B",
    "Compliment C",
    "Taunt C",
    "Compliment D",
    "Taunt D",
];
pub(crate) const SLOTS: [Finish; 4] = [
    Finish::RowUp,
    Finish::RowDown,
    Finish::RowLeft,
    Finish::RowRight,
];

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (bytes, tail) = self.0.split_at_checked(N)?;
        self.0 = tail;
        bytes.try_into().ok()
    }
    fn count(&mut self, max: usize) -> Option<usize> {
        let n = u32::from_le_bytes(self.take()?) as usize;
        (n > 0 && n <= max).then_some(n)
    }
    fn floats<const N: usize>(&mut self) -> Option<[f32; N]> {
        let mut v = [0.; N];
        for f in &mut v {
            *f = f32::from_le_bytes(self.take()?);
            if !f.is_finite() || f.abs() > 2. {
                return None;
            }
        }
        Some(v)
    }
    fn meshes(&mut self) -> Option<Vec<Mesh>> {
        (0..self.count(254)?)
            .map(|_| {
                let label = std::str::from_utf8(&self.take::<48>()?)
                    .ok()?
                    .trim_end_matches('\0')
                    .to_owned();
                let n = self.count(65000)?;
                let m = self.count(390000)?;
                if m % 3 != 0 || label.is_empty() {
                    return None;
                }
                let vertices = (0..n).map(|_| self.floats()).collect::<Option<_>>()?;
                let indices = (0..m)
                    .map(|_| {
                        let i = u32::from_le_bytes(self.take()?);
                        (i < n as u32).then_some(i)
                    })
                    .collect::<Option<_>>()?;
                Some(Mesh {
                    label,
                    vertices,
                    indices,
                })
            })
            .collect()
    }
}

fn decode(bytes: &[u8]) -> Option<Pack> {
    let mut r = Reader(bytes.strip_prefix(b"STIL0002")?);
    let hair = r.meshes()?;
    let beard = r.meshes()?;
    let hat = r.meshes()?;
    if hair.len() != hat.len() {
        return None;
    }
    let mut clips = Vec::new();
    for _ in 0..12 {
        let mut frames = Vec::new();
        for _ in 0..r.count(1200)? {
            let mut frame = [[0.; 3]; 9];
            for dir in &mut frame {
                *dir = r.floats()?;
            }
            frames.push(frame);
        }
        clips.push(frames);
    }
    r.0.is_empty().then_some(Pack {
        hair,
        beard,
        hat,
        clips,
    })
}

pub fn pack() -> Option<&'static Pack> {
    static DATA: OnceLock<Option<Pack>> = OnceLock::new();
    DATA.get_or_init(|| {
        let path = std::env::var_os("SKATE2_STILWATER")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                Some(
                    std::env::current_exe()
                        .ok()?
                        .parent()?
                        .join("custom/Stilwater.bin"),
                )
            })?;
        if std::fs::metadata(&path).ok()?.len() > 32 * 1024 * 1024 {
            return None;
        }
        let parsed = decode(&std::fs::read(path).ok()?);
        if let Some(p) = &parsed {
            eprintln!(
                "Stilwater loaded {} hairstyles, {} beards and {} motions",
                p.hair.len(),
                p.beard.len(),
                p.clips.len()
            );
        }
        parsed
    })
    .as_ref()
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Style {
    pub hair: u8,
    pub beard: u8,
    pub hat: bool,
    pub length: u8,
    pub tint: [f32; 3],
    pub social: Option<[usize; 4]>,
}

pub(crate) fn style(colours: &[Colour], male: bool) -> Style {
    let get = |f: Finish| f.read(colours, male).1;
    Style {
        hair: get(Finish::RowHair),
        beard: get(Finish::RowBeard),
        hat: get(Finish::RowHat) != 0,
        length: get(Finish::RowLength),
        tint: colours
            .iter()
            .find(|c| c.key == 1)
            .map_or([0.10, 0.06, 0.04], |c| {
                c.base_rgb_bits.map(|x| f32::from_bits(x).clamp(0., 1.))
            }),
        social: (get(Finish::RowSocial) != 0).then(|| {
            std::array::from_fn(|i| {
                let id = get(SLOTS[i]);
                if id == 0 {
                    i
                } else {
                    usize::from(id - 1).min(7)
                }
            })
        }),
    }
}

// The render overlay uses the same focus-filtered local pad as PlayerUI.
static PAD: AtomicU8 = AtomicU8::new(0);
pub(crate) fn sample(buttons: u16) {
    PAD.store(
        if buttons & 0x3f0 == 0 {
            buttons as u8 & 15
        } else {
            0
        },
        Ordering::Relaxed,
    );
}
pub fn direction() -> u8 {
    PAD.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decode_local_conversion() {
        if std::env::var_os("SKATE2_STILWATER").is_none() {
            return;
        }
        let data = pack().expect("invalid conversion");
        assert_eq!(data.hair.len(), data.hat.len());
        assert_eq!(data.clips.len(), 12);
        for clip in &data.clips {
            assert!(clip.len() > 1);
            for v in clip.iter().flatten() {
                assert!((v.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 0.001);
            }
            assert!(clip.windows(2).any(|p| p[0] != p[1]));
        }
    }

    #[test]
    fn bounds() {
        assert!(decode(b"STIL0002").is_none());
        assert!(Reader(&u32::MAX.to_le_bytes()).count(500).is_none());
        assert!(Reader(&f32::NAN.to_le_bytes()).floats::<1>().is_none());
    }
}
