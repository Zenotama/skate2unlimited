//! Local Blender actions ride the existing presentation pose stream.
//! No path, clip data, or gesture selector is interpreted from another peer.
use glam::Quat;
use skate2_formats::andale::AndaleSqt;
use std::{io::Read, path::PathBuf, sync::OnceLock};

const LIMIT: usize = 1024 * 1024;
const DIRECTIONS: [&str; 4] = ["up", "down", "left", "right"];

struct Clip {
    bones: Vec<usize>,
    frames: usize,
    samples: Vec<Quat>,
}

impl Clip {
    fn parse(bytes: &[u8]) -> Option<Self> {
        let (head, data) = bytes.split_at_checked(8)?;
        if &head[..4] != b"S2G1" || head[5] != 60 {
            return None;
        }
        let n = usize::from(head[4]);
        let frames = usize::from(u16::from_le_bytes([head[6], head[7]]));
        if !(1..=49).contains(&n) || !(2..=1200).contains(&frames) {
            return None;
        }
        let (ids, data) = data.split_at_checked(n)?;
        if data.len() != frames * n * 16 {
            return None;
        }
        let mut bones = Vec::with_capacity(n);
        for &id in ids {
            // Upper body and digits only. Never drive root, legs or board.
            let bone = usize::from(id);
            if !matches!(bone, 2..=16 | 32..=65) || bones.contains(&bone) {
                return None;
            }
            bones.push(bone);
        }
        let mut samples = Vec::with_capacity(n * frames);
        for sample in data.as_chunks::<16>().0 {
            let rotation = Quat::from_array(
                sample
                    .as_chunks::<4>()
                    .0
                    .first_chunk::<4>()?
                    .map(f32::from_le_bytes),
            );
            if !(0.98..=1.02).contains(&rotation.length_squared()) {
                return None;
            }
            samples.push(rotation.normalize());
        }
        Some(Self {
            bones,
            frames,
            samples,
        })
    }

    fn read(root: &std::path::Path, direction: &str) -> Option<Self> {
        let path = root.join(format!("{direction}.s2g"));
        let file = std::fs::File::open(&path).ok()?;
        let mut bytes = Vec::new();
        file.take((LIMIT + 1) as u64).read_to_end(&mut bytes).ok()?;
        let clip = Self::parse(&bytes);
        if clip.is_none() {
            eprintln!("Ignored invalid gesture {}", path.display());
        }
        clip
    }

    fn pose(
        &self,
        frame: usize,
        pose: &mut [AndaleSqt],
        bind: &[AndaleSqt],
        parents: &[i32],
    ) -> bool {
        if frame >= self.frames || pose.len().min(bind.len()).min(parents.len()) < 66 {
            return false;
        }
        let mut world = [Quat::IDENTITY; 66];
        for i in 1..66 {
            if !matches!(i, 1..=16 | 32..=65) {
                continue;
            }
            let parent = usize::try_from(parents[i]).unwrap_or_default();
            if parent >= i {
                return false;
            }
            let q = Quat::from_array(bind[i].rotation);
            if !(0.95..=1.05).contains(&q.length_squared()) {
                return false;
            }
            world[i] = (world[parent] * q.normalize()).normalize();
        }
        // The file contains per-joint changes in model-space rest axes.
        // Conjugate each to its parent, preserving the local bone length.
        let ramp = (frame + 1).min(self.frames - frame) as f32;
        let t = (ramp / 7.).min(1.);
        let weight = t * t * (3. - 2. * t);
        let start = frame * self.bones.len();
        for (&i, &delta) in self.bones.iter().zip(&self.samples[start..]) {
            let parent = usize::try_from(parents[i]).unwrap_or_default();
            let target = (world[parent].conjugate() * delta * world[i]).normalize();
            let old = Quat::from_array(pose[i].rotation);
            if (0.9..=1.1).contains(&old.length_squared()) {
                pose[i].rotation = old.normalize().slerp(target, weight).normalize().to_array();
            }
        }
        true
    }
}

fn library() -> &'static [Option<Clip>; 4] {
    static LIBRARY: OnceLock<[Option<Clip>; 4]> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        let root = std::env::var_os("SKATE2_GESTURE_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::current_exe()
                    .ok()?
                    .parent()
                    .map(|p| p.join("custom/gestures"))
            });
        DIRECTIONS.map(|name| Clip::read(root.as_ref()?, name))
    })
}

#[derive(Default)]
pub(crate) struct Player {
    held: u16,
    active: Option<(usize, u32, usize)>,
}

impl Player {
    pub(crate) fn mask(&self) -> u16 {
        library()
            .iter()
            .enumerate()
            .fold(0, |mask, (i, clip)| mask | (u16::from(clip.is_some()) << i))
    }

    pub(crate) fn input(&mut self, buttons: u16, mask: u16, tick: u32) {
        let pressed = buttons & mask & !self.held;
        self.held = buttons & 15;
        if mask == 0 {
            self.active = None;
            return;
        }
        if pressed != 0 && buttons & !15 == 0 && buttons.is_power_of_two() {
            self.active = Some((pressed.trailing_zeros() as usize, tick, 0));
        }
        if let Some((i, start, _)) = self.active {
            let frame = tick.wrapping_sub(start) as usize;
            self.active = library()[i]
                .as_ref()
                .filter(|c| frame < c.frames)
                .map(|_| (i, start, frame));
        }
    }

    pub(crate) fn active(&self) -> bool {
        self.active.is_some()
    }

    pub(crate) fn apply(
        &self,
        pose: &mut [AndaleSqt],
        bind: &[AndaleSqt],
        parents: &[i32],
    ) -> bool {
        let Some((i, _, frame)) = self.active else {
            return false;
        };
        let Some(clip) = library()[i].as_ref() else {
            return false;
        };
        let ok = clip.pose(frame, pose, bind, parents);
        if frame % 15 == 0 && std::env::var_os("SKATE2_TRACE_GESTURES").is_some() {
            eprintln!(
                "Custom gesture {} frame={frame} applied={ok} tracks={} first={:?}",
                DIRECTIONS[i],
                clip.bones.len(),
                pose.get(clip.bones[0]).map(|p| p.rotation)
            );
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Vec<u8> {
        let mut bytes = b"S2G1".to_vec();
        bytes.extend([1, 60, 20, 0, 10]);
        for _ in 0..20 {
            for f in Quat::from_rotation_x(0.8).to_array() {
                bytes.extend(f.to_le_bytes());
            }
        }
        bytes
    }
    #[test]
    fn rejects_corrupt_or_non_gesture_tracks() {
        let mut b = fixture();
        assert!(Clip::parse(&b[..b.len() - 1]).is_none());
        for i in [0, 1, 17, 25, 66, 255] {
            b[8] = i;
            assert!(Clip::parse(&b).is_none());
        }
        b[8] = 10;
        b[9..13].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(Clip::parse(&b).is_none());
    }
    #[test]
    fn rest_axis_conversion_keeps_lengths_and_board() {
        let clip = Clip::parse(&fixture()).unwrap();
        let mut bind = [AndaleSqt {
            rotation: Quat::IDENTITY.to_array(),
            translation: [1.; 4],
            scale: [1.; 4],
        }; 66];
        bind[9].rotation = Quat::from_rotation_z(0.7).to_array();
        let mut parents = [0; 66];
        parents[10] = 9;
        let mut pose = bind;
        assert!(clip.pose(9, &mut pose, &bind, &parents));
        let world = Quat::from_array(pose[9].rotation) * Quat::from_array(pose[10].rotation);
        let target = Quat::from_rotation_x(0.8) * Quat::from_rotation_z(0.7);
        assert!(world.dot(target).abs() > 0.99999);
        for (i, bone) in pose.iter().enumerate() {
            assert_eq!(bone.translation, bind[i].translation);
            if i != 10 {
                assert_eq!(bone.rotation, bind[i].rotation);
            }
        }
    }
}
