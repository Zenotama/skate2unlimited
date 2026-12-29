//! Local and bundled Blender actions ride the existing presentation pose stream.
//! No path, clip data, or gesture selector is interpreted from another peer.
use glam::Quat;
use skate2_formats::andale::AndaleSqt;
use std::{io::Read, path::PathBuf, sync::OnceLock};

const LIMIT: usize = 1024 * 1024;
const DIRECTIONS: [&str; 4] = ["up", "down", "left", "right"];

pub(crate) const NAMES: [&str; skate2_formats::skater_profile::PcGestureSettings::UNLIMITED_COUNT] = [
    "#Cry About It",
    "#Choke Artist",
    "#Double Bird",
    "#Slow Clap",
    "#Count It",
    "#Film This",
    "#That Was Filthy",
    "#Bankroll",
    "#Disconnected",
    "#Lag Spike",
    "#Pants Check",
    "#Rage Quit",
    "#Thumbs Up",
    "#Salute",
    "#Chest Bump",
    "#Take a Bow",
    "#Middle Finger",
    "#Ha Ha!",
    "#Neck Slice",
    "#You Crazy?",
    "#SR1 Taunt A",
    "#SR1 Taunt B",
    "#SR1 Taunt C",
    "#SR1 Dance D",
];

// Optional files have fixed IDs. Removing one must never reorder another
// player's saved bindings, or take over a legacy direction override.
const IMPORTS: [&str; 4] = [
    "gml1_bs_sd_taunt_a",
    "gml1_bs_sd_taunt_b",
    "gml1_bs_sd_taunt_c",
    "pml1_bs_sd_dance_d",
];
const BUILT_IN: usize = NAMES.len() - IMPORTS.len();

fn imported() -> &'static [Option<Clip>; IMPORTS.len()] {
    static IMPORTED: OnceLock<[Option<Clip>; IMPORTS.len()]> = OnceLock::new();
    IMPORTED.get_or_init(|| {
        let root = gesture_root();
        IMPORTS.map(|stem| {
            let mut clip=Clip::read(root.as_ref()?,stem)?;
            // The original importer baked 120 tocks/s. Stretch just these
            // four legacy files on load so all consumers keep their 60 Hz clock.
            let n=clip.bones.len();
            let mut samples=Vec::with_capacity((2*clip.frames-1)*n);
            for pair in clip.samples.chunks_exact(n).collect::<Vec<_>>().windows(2) {
                samples.extend_from_slice(pair[0]);
                samples.extend(pair[0].iter().zip(pair[1]).map(|(&a,&b)|a.slerp(b,0.5)));
            }
            samples.extend_from_slice(&clip.samples[clip.samples.len()-n..]);
            clip.samples=samples;
            clip.frames=clip.frames*2-1;
            Some(clip)
        })
    })
}

pub(crate) fn available(id: usize) -> bool {
    id < BUILT_IN || imported().get(id - BUILT_IN).is_some_and(Option::is_some)
}

pub(crate) fn has_stilwater_set() -> bool {
    imported().iter().all(Option::is_some)
}

// Same fallback as the first row shown in Edit Skater on a machine
// without the optional pack. Never rewrite the selected ID on disk.
fn resolve(id: usize) -> usize {
    if available(id) { id } else { 0 }
}

fn action(id: usize) -> &'static Clip {
    let id = resolve(id);
    if id < BUILT_IN {
        &pack()[id]
    } else {
        imported()[id - BUILT_IN].as_ref().expect("checked by available")
    }
}

fn pack() -> &'static [Clip; BUILT_IN] {
    static PACK: OnceLock<[Clip; BUILT_IN]> = OnceLock::new();
    PACK.get_or_init(|| {
        let files: [&[u8]; BUILT_IN] = [
            include_bytes!("pack/cry_about_it.s2g"),
            include_bytes!("pack/choke_artist.s2g"),
            include_bytes!("pack/double_bird.s2g"),
            include_bytes!("pack/slow_clap.s2g"),
            include_bytes!("pack/count_it.s2g"),
            include_bytes!("pack/film_this.s2g"),
            include_bytes!("pack/that_was_filthy.s2g"),
            include_bytes!("pack/bankroll.s2g"),
            include_bytes!("pack/disconnected.s2g"),
            include_bytes!("pack/lag_spike.s2g"),
            include_bytes!("pack/pants_check.s2g"),
            include_bytes!("pack/rage_quit.s2g"),
            include_bytes!("pack/thumbs_up.s2g"),
            include_bytes!("pack/salute.s2g"),
            include_bytes!("pack/chest_bump.s2g"),
            include_bytes!("pack/take_a_bow.s2g"),
            include_bytes!("pack/middle_finger.s2g"),
            include_bytes!("pack/ha_ha.s2g"),
            include_bytes!("pack/neck_slice.s2g"),
            include_bytes!("pack/you_crazy.s2g"),
        ];
        files.map(|bytes| Clip::parse(bytes).expect("validated bundled gesture"))
    })
}

/// The editor and gameplay sample the same clip and native bone indices.
/// Hold the base idle briefly between loops so the start is easy to read.
pub(crate) fn preview(
    id: u8,
    seconds: &mut f32,
    dt: f32,
    pose: &mut [AndaleSqt],
    bind: &[AndaleSqt],
    parents: &[i32],
) {
    let clip = action(usize::from(id));
    // Presentation runs on the display clock. Keep exact simulation samples
    // on tick boundaries and interpolate only the gap between those samples.
    let at = *seconds * 60.;
    let at = if (at - at.round()).abs() < 0.001 { at.round() } else { at };
    let frame = at as usize;
    if frame < clip.frames {
        let applied = clip.pose_at(frame, at.fract(), pose, bind, parents);
        if frame % 30 == 0 && std::env::var_os("SKATE2_TRACE_GESTURES").is_some() {
            eprintln!("Gesture preview {} frame={frame} applied={applied}", NAMES[resolve(usize::from(id))]);
        }
    }
    *seconds = (*seconds + dt).rem_euclid((clip.frames + 30) as f32 / 60.);
}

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
        self.pose_at(frame, 0., pose, bind, parents)
    }

    fn pose_at(
        &self,
        frame: usize,
        fraction: f32,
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
        let ramp = (frame as f32 + fraction + 1.).min((self.frames - frame) as f32 - fraction);
        let t = (ramp / 7.).min(1.);
        let weight = t * t * (3. - 2. * t);
        let start = frame * self.bones.len();
        for (index, &i) in self.bones.iter().enumerate() {
            let mut delta = self.samples[start + index];
            if fraction > 0. && frame + 1 < self.frames {
                let next = self.samples[start + self.bones.len() + index];
                delta = delta.slerp(next, fraction);
            }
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

fn gesture_root() -> Option<PathBuf> {
    std::env::var_os("SKATE2_GESTURE_DIR")
        .map(PathBuf::from)
        .or_else(|| Some(std::env::current_exe().ok()?.parent()?.join("custom/gestures")))
}

fn library() -> &'static [Option<Clip>; 4] {
    static LIBRARY: OnceLock<[Option<Clip>; 4]> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        let root = gesture_root();
        DIRECTIONS.map(|name| Clip::read(root.as_ref()?, name))
    })
}

#[derive(Default)]
pub(crate) struct Player {
    selected: OnceLock<Option<[u8; 4]>>,
    pub(crate) carrying: bool,
    held: u16,
    active: Option<(usize, u32, usize)>,
}

// The presentation deck is an independent root. Preserve the wrist-to-grip
// displacement of the live carry pose while the clip moves both arm chains.
const BOARD: usize = 25;

fn position(pose: &[AndaleSqt], parents: &[i32], mut bone: usize) -> Option<glam::Vec3> {
    let mut point = glam::Vec3::ZERO;
    loop {
        let joint = pose.get(bone)?;
        let rotation = Quat::from_array(joint.rotation);
        if !(0.9..=1.1).contains(&rotation.length_squared()) {
            return None;
        }
        point = rotation * point + glam::Vec3::from_slice(&joint.translation);
        let parent = *parents.get(bone)?;
        if parent < 0 {
            return point.is_finite().then_some(point);
        }
        let next = parent as usize;
        if next >= bone {
            return None;
        }
        bone = next;
    }
}

fn grip(pose: &[AndaleSqt], parents: &[i32]) -> Option<(usize, glam::Vec3)> {
    let deck = position(pose, parents, BOARD)?;
    [12, 16].into_iter().filter_map(|i| Some((i, position(pose, parents, i)?)))
        .min_by(|a, b| deck.distance_squared(a.1).total_cmp(&deck.distance_squared(b.1)))
}

impl Player {
    fn slots(&self) -> Option<[u8; 4]> {
        *self.selected.get_or_init(|| {
            use crate::edit_skater_profile::EditSkaterProfileStore as Store;
            let store = Store::open(Store::default_path().ok()?).ok()?;
            let prefs = store.load_gesture_settings().ok()?;
            (prefs.selected == skate2_formats::skater_profile::GestureSet::Unlimited)
                .then_some(prefs.unlimited)
        })
    }

    fn clip(&self, slot: usize) -> Option<&'static Clip> {
        match self.slots() {
            Some(ids) => Some(action(usize::from(ids[slot]))),
            None => library()[slot].as_ref(),
        }
    }

    pub(crate) fn mask(&self) -> u16 {
        if self.slots().is_some() {
            return 15;
        }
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
            self.active = self.clip(i)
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
        let Some(clip) = self.clip(i) else {
            return false;
        };
        let hand = self.carrying.then(|| grip(pose, parents)).flatten();
        let ok = clip.pose(frame, pose, bind, parents);
        if ok && let Some((index, before)) = hand
            && let Some(after) = position(pose, parents, index)
        {
            for (lane, delta) in pose[BOARD].translation.iter_mut().zip((after - before).to_array()) {
                *lane += delta;
            }
        }
        if frame % 15 == 0 && std::env::var_os("SKATE2_TRACE_GESTURES").is_some() {
            eprintln!(
                "Custom gesture {} frame={frame} applied={ok} tracks={} first={:?}",
                self.slots().map_or(DIRECTIONS[i], |ids| NAMES[resolve(usize::from(ids[i]))]),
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
    #[test]
    fn held_board_tracks_the_original_grip_only_while_carrying() {
        let mut player = Player::default();
        player.selected.set(Some([0; 4])).unwrap();
        let mut bind = [AndaleSqt {
            rotation: Quat::IDENTITY.to_array(),
            translation: [0.; 4],
            scale: [1.; 4],
        }; 66];
        let mut parents = [0; 66];
        parents[0] = -1;
        parents[BOARD] = -1;
        parents[12] = 11;
        parents[11] = 10;
        bind[12].translation[0] = 0.3;
        bind[BOARD].translation = [0.3, -0.06, 0., 1.];
        let mut riding = bind;
        player.active = Some((0, 0, 36));
        assert!(player.apply(&mut riding, &bind, &parents));
        assert_eq!(riding[BOARD], bind[BOARD]);
        let mut held = bind;
        player.carrying = true;
        assert!(player.apply(&mut held, &bind, &parents));
        let wrist = position(&held, &parents, 12).unwrap();
        let deck = position(&held, &parents, BOARD).unwrap();
        assert!(wrist.distance(deck + glam::Vec3::Y * 0.06) < 1e-5);
        assert_ne!(held[BOARD], bind[BOARD]);
        assert_eq!(held[BOARD].rotation, bind[BOARD].rotation);
        assert_eq!(held[BOARD].translation[3], 1.);
        parents[12] = 12;
        assert!(position(&held, &parents, 12).is_none());
    }

    #[test]
    fn bundled_pack_is_playable_and_releases_each_direction() {
        for (id, clip) in pack().iter().enumerate() {
            assert!((90..=300).contains(&clip.frames));
            assert_eq!(clip.bones.len(), 45);
            let mut player = Player::default();
            player.selected.set(Some([id as u8; 4])).unwrap();
            let button = 1 << (id % 4);
            assert_eq!(player.mask(), 15);
            player.input(button, 15, 300);
            assert!(player.active());
            player.input(button, 15, 300 + clip.frames as u32);
            assert!(!player.active());
            player.input(0, 15, 610);
            player.input(button | 0x100, 15, 611);
            assert!(!player.active());
        }
    }

    #[test]
    fn optional_gestures_preserve_ids_and_fall_back_like_the_editor() {
        assert_eq!(BUILT_IN, 20);
        for id in BUILT_IN..NAMES.len() {
            let clip = imported()[id - BUILT_IN].as_ref();
            assert_eq!(available(id), clip.is_some());
            assert!(std::ptr::eq(action(id), clip.unwrap_or(&pack()[0])));
        }
        assert!(!available(NAMES.len()));
        assert_eq!(resolve(usize::MAX), 0);
    }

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
    fn preview_interpolates_between_samples_without_wrapping_the_last_one() {
        let mut clip = Clip::parse(&fixture()).unwrap();
        clip.samples[9] = Quat::IDENTITY;
        let bind = [AndaleSqt {
            rotation: Quat::IDENTITY.to_array(),
            translation: [0.; 4],
            scale: [1.; 4],
        }; 66];
        let mut pose = bind;
        assert!(clip.pose_at(9, 0.5, &mut pose, &bind, &[0; 66]));
        let midway = Quat::from_array(pose[10].rotation);
        assert!(midway.dot(Quat::from_rotation_x(0.4)) > 0.99999);
        assert!(clip.pose_at(19, 0.75, &mut pose, &bind, &[0; 66]));
        assert!(!clip.pose_at(20, 0., &mut pose, &bind, &[0; 66]));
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
