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
    pub wear: Vec<Vec<Mesh>>,
    // Entry L/R, exit L/R, then eight social clips. Each frame holds
    // spine, left and right upper arm, forearm, thigh and shin directions.
    pub clips: Vec<Vec<[[f32; 3]; 9]>>,
    // Optional SR2 social tracks. Left then right, five digits each,
    // wrist-to-knuckle, proximal and distal direction for each digit.
    pub hands: Vec<Vec<[[f32; 3]; 30]>>,
}

// pml1.xtbl -> customizable_action.xtbl -> static_us.le_strings.
pub const SOCIAL: [&str; 8] = [
    "Thumbs Up",
    "Middle Finger",
    "Ha Ha!",
    "Neck Slice",
    "Salute",
    "Chest Bump",
    "Take a Bow",
    "You Crazy?",
];
pub(crate) const WEAR: [Finish; 20] = [
    Finish::RowWear0,
    Finish::RowWear1,
    Finish::RowWear2,
    Finish::RowWear3,
    Finish::RowWear4,
    Finish::RowWear5,
    Finish::RowWear6,
    Finish::RowWear7,
    Finish::RowWear8,
    Finish::RowWear9,
    Finish::RowWear10,
    Finish::RowWear11,
    Finish::RowWear12,
    Finish::RowWear13,
    Finish::RowWear14,
    Finish::RowWear15,
    Finish::RowWear16,
    Finish::RowWear17,
    Finish::RowWear18,
    Finish::RowWear19,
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
    let mut wear = Vec::new();
    if !r.0.is_empty() {
        let count = match &r.take::<4>()? {
            b"FIT1" => 19,
            b"FIT2" => 20,
            _ => return None,
        };
        for _ in 0..count {
            wear.push(r.meshes()?);
        }
    }
    let mut hands = Vec::new();
    if !r.0.is_empty() {
        if &r.take::<4>()? != b"HAND" {
            return None;
        }
        for clip in &clips[4..] {
            let mut poses = Vec::with_capacity(clip.len());
            for _ in clip {
                let mut pose = [[0.; 3]; 30];
                for dir in &mut pose {
                    *dir = r.floats()?;
                }
                poses.push(pose);
            }
            hands.push(poses);
        }
    }
    r.0.is_empty().then_some(Pack {
        hands,
        wear,
        hair,
        beard,
        hat,
        clips,
    })
}

// The local FIT2 pack stores mixed piercing lists and one-based save IDs.
// Keep the original order on disk and filter only the editor's view.
pub fn wear_label(site: usize, source: u8, item: &Mesh) -> Option<&str> {
    match (site, source) {
        (0 | 1, 1) | (19, 2) => Some(&item.label),
        (2..=18, 1) => item.label.strip_prefix("SR1 "),
        (2..=18, 2) => item.label.strip_prefix("SR2 "),
        _ => None,
    }
}

impl Pack {
    pub fn has_hair(&self, source: u8, id: u8) -> bool {
        let prefix = match source {
            1 => "SR1 ",
            2 => "SR2 ",
            _ => return false,
        };
        self.hair.get(usize::from(id).wrapping_sub(1)).is_some_and(|m| m.label.starts_with(prefix))
    }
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
    pub wear: [u8; 20],
    pub materials: [[u8; 4]; 20],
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
        wear: WEAR.map(get),
        materials: WEAR.map(|key| key.material(colours, male)),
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

// Channel count and metal catalog follow customization_items.xtbl.
// Belt order matches the converter's BELTS table.
pub const COLORS: [(&str, [u8; 3]); 24] = [
    ("Black", [22, 21, 24]),
    ("Charcoal", [56, 56, 61]),
    ("Slate", [95, 101, 115]),
    ("Silver", [175, 179, 187]),
    ("Ivory", [232, 221, 193]),
    ("White", [248, 247, 242]),
    ("Bistre", [58, 38, 28]),
    ("Brown", [112, 65, 41]),
    ("Copper", [172, 95, 54]),
    ("Tan", [200, 161, 110]),
    ("Gold", [226, 174, 65]),
    ("Yellow", [251, 219, 45]),
    ("Orange", [237, 107, 27]),
    ("Red", [184, 29, 38]),
    ("Maroon", [99, 24, 41]),
    ("Rose", [224, 83, 132]),
    ("Plum", [98, 38, 130]),
    ("Purple", [142, 65, 189]),
    ("Navy", [25, 40, 76]),
    ("Blue", [31, 99, 194]),
    ("Sky", [117, 195, 226]),
    ("Teal", [32, 140, 129]),
    ("Green", [44, 117, 59]),
    ("Olive", [104, 107, 54]),
];
pub const METALS: [(&str, [u8; 3]); 5] = [
    ("Steel", [131, 146, 155]),
    ("Bronze", [173, 109, 65]),
    ("Silver", [212, 219, 231]),
    ("Gold", [235, 178, 54]),
    ("Platinum", [235, 238, 244]),
];
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Material {
    pub colors: [u8; 3],
    pub count: usize,
    pub metals: &'static [u8],
    pub finish: usize,
}
impl Material {
    pub fn metal(self) -> u8 {
        self.metals.get(self.finish).copied().unwrap_or(2)
    }
    pub fn rgb(self, i: usize) -> [u8; 3] {
        COLORS[self.colors[i] as usize].1
    }
}
pub fn material(site: usize, item: &Mesh, indices: [u8; 4]) -> Material {
    const SR2: &[u8] = &[0, 1, 2, 3];
    const SR1: &[u8] = &[0, 2, 3, 4];
    let (base, metals): (&[u8], &[u8]) = match site {
        0 => (&[16, 4, 4], &[]),
        1 => match item.label.as_str() {
            "Ivory" => (&[4, 5, 6], &[]),
            "Ruby" => (&[14, 4, 10], &[]),
            _ => (&[16, 4, 16], &[]),
        },
        19 => match item.label.as_str() {
            "Square" => (&[6, 6], SR2),
            "Oval" => (&[0, 0], SR2),
            "Round" => (&[7, 6], SR2),
            "Rectangle VI" => (&[3], SR2),
            "Riveted" => (&[0, 3], &[]),
            "Round II" => (&[7, 3], SR2),
            "Large Square" => (&[8], SR2),
            "Maero" => (&[1, 10, 0], &[]),
            "Oval II" => (&[7, 6, 3], &[]),
            "Oval III" => (&[0, 2], SR2),
            "Rectangle II" => (&[14, 10, 0], &[]),
            "Rectangle III" => (&[8, 10, 0], &[]),
            _ => (&[0], SR2),
        },
        _ if item.label.starts_with("SR1") => (&[], SR1),
        _ if item.label.contains("Diamond") => (&[], &[]),
        _ => (&[], SR2),
    };
    let mut result = Material {
        count: base.len(),
        metals,
        finish: usize::from(indices[3]).min(metals.len().saturating_sub(1)),
        ..Default::default()
    };
    for (i, &value) in base.iter().enumerate() {
        result.colors[i] = indices[i]
            .checked_sub(1)
            .filter(|v| (*v as usize) < COLORS.len())
            .unwrap_or(value);
    }
    result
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
    fn separate_garment_materials_survive_save() {
        use skate2_formats::recipe::customizations::CharacterCustomizations;
        let mut custom = CharacterCustomizations::default();
        for (key, item) in [
            (Finish::RowWear1, 3),
            (Finish::RowWear13, 2),
            (Finish::RowWear19, 14),
        ] {
            key.write(&mut custom, [0.; 3], item);
            key.write_material(&mut custom, [item, 14, 7, 2]);
        }
        let copy = CharacterCustomizations::parse_prefix(&custom.encode().unwrap())
            .unwrap()
            .0;
        let loaded = style(&copy.colours, copy.is_male);
        for (site, item) in [(1, 3), (13, 2), (19, 14)] {
            assert_eq!(loaded.wear[site], item);
            assert_eq!(loaded.materials[site], [item, 14, 7, 2]);
        }
    }

    #[test]
    fn bounds() {
        assert!(decode(b"STIL0002").is_none());
        assert!(Reader(&u32::MAX.to_le_bytes()).count(500).is_none());
        assert!(Reader(&f32::NAN.to_le_bytes()).floats::<1>().is_none());
    }
}
