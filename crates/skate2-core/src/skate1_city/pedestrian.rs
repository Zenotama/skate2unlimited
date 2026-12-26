//! Publish Skate 1 locomotion through the stock per-entity palette.
use super::Result;
use skate2_formats::andale::{AndaleDatabase, AndaleSqt};
use std::{
    collections::BTreeMap,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

#[allow(dead_code)]
#[path = "packed_pedestrian.rs"]
pub(crate) mod packed;

type Matrix = [f32; 16];
type Position = [f32; 3];
const IDENTITY: Matrix = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];
const LIMIT: usize = 64;
const FIELDS: [&str; 15] = [
    "npc_wndr_stnd_idle2_0_cyc",
    "fem_wndr_stnd_idle2_0_cyc",
    "npc_wndr_walk_n_0_cyc",
    "fem_wndr_walk_n_0_cyc",
    "jock_wndr_walk_n_0_cyc",
    "gran_wndr_walk_n_0_cyc",
    "sg_patrol_walk_n_0_cyc",
    "npc_wndr_walk_brisk_n_0_cyc",
    "fem_wndr_walk_brisk_n_0_cyc",
    "npc_wndr_stnd_idle3_0_cyc",
    "npc_wndr_stnd_idle4_0_cyc",
    "npc_wndr_stnd_idle5_0_cyc",
    "fem_wndr_stnd_idle3_0_cyc",
    "fem_wndr_stnd_idle4_0_cyc",
    "fem_wndr_stnd_idle5_0_cyc",
];

struct Clip {
    fps: f32,
    distance: f32,
    frames: Vec<Vec<AndaleSqt>>,
    poses: Vec<packed::BlendPoseTrack>,
}

impl Clip {
    fn load(
        motion: &packed::Motion<'_>,
        bind_pose: &[AndaleSqt],
        layers: &[PoseLayer],
    ) -> Result<Self> {
        let mut frames = vec![bind_pose.to_vec(); motion.frames];
        for (index, frame) in frames.iter_mut().enumerate() {
            motion.read_parts(index, frame)?;
        }
        for layer in layers {
            if motion
                .poses
                .iter()
                .find(|track| track.name == layer.part)
                .is_some_and(|track| {
                    track
                        .keys
                        .iter()
                        .any(|&(_, frame)| frame >= layer.frames.len())
                })
            {
                return Err(
                    format!("Invalid {} pose reference in {}", layer.part, motion.name).into(),
                );
            }
        }
        let first = frames.first().ok_or("Native pedestrian clip is empty")?[0].translation;
        let last = frames.last().unwrap()[0].translation;
        let distance = (last[0] - first[0]).hypot(last[2] - first[2]);
        Ok(Self {
            fps: motion.fps,
            distance,
            frames,
            poses: motion.poses.clone(),
        })
    }

    fn at(&self, cycles: f32, output: &mut [AndaleSqt], layers: &[PoseLayer]) {
        // The last authored frame closes the loop.
        let position = cycles.fract() * (self.frames.len() - 1) as f32;
        let left = position as usize;
        let right = (left + 1).min(self.frames.len() - 1);
        for (bone, out) in output.iter_mut().enumerate() {
            *out = interpolate(
                self.frames[left][bone],
                self.frames[right][bone],
                position.fract(),
            );
        }
        for layer in layers {
            let keys = self
                .poses
                .iter()
                .find(|track| track.name == layer.part)
                .map_or(&[][..], |track| track.keys.as_slice());
            layer.apply(keys, cycles.fract(), output);
        }
    }
}

struct PoseLayer {
    part: &'static str,
    slots: Vec<usize>,
    frames: Vec<Vec<AndaleSqt>>,
}

impl PoseLayer {
    fn apply(&self, keys: &[(f32, usize)], phase: f32, output: &mut [AndaleSqt]) {
        let next = keys.partition_point(|&(time, _)| time < phase);
        let (a, b, blend) = match (next, keys.get(next)) {
            (_, None) => (0, 0, 0.0),
            (0, Some(&(_, frame))) => (frame, frame, 0.0),
            (index, Some(&(time, frame))) => {
                let (start, prior) = keys[index - 1];
                (
                    prior,
                    frame,
                    (phase - start) / (time - start).max(f32::EPSILON),
                )
            }
        };
        let (a, b) = (&self.frames[a], &self.frames[b]);
        for ((&slot, &a), &b) in self.slots.iter().zip(a).zip(b) {
            output[slot] = interpolate(a, b, blend);
        }
    }
}

// Skate 1 pedestrian clips contain joint-local offsets from the rig.
// Keep both halves of the skinning transform, computed once per model.
struct Rig {
    rest: Vec<Matrix>,
    inverse: Vec<Matrix>,
}

impl Rig {
    fn new(inverse: Vec<Matrix>, order: &[(usize, usize)]) -> Result<Self> {
        let mut rest = vec![IDENTITY; inverse.len()];
        for &(bone, parent) in order {
            let bind = invert_affine(&inverse[bone])?;
            rest[bone] = if parent == LIMIT { bind } else { multiply(&inverse[parent], &bind) };
        }
        Ok(Self { rest, inverse })
    }
}

struct Playback {
    clips: BTreeMap<String, Clip>,
    parent_order: Vec<(usize, usize)>,
    model_binds: BTreeMap<String, Rig>,
    host_bones: Vec<Option<usize>>,
    layers: Vec<PoseLayer>,
    mouth: Clip,
    mouth_slots: [(usize, usize); 2],
}

static PLAYBACK: OnceLock<Playback> = OnceLock::new();
static SPEAKERS: Mutex<[(u32, Option<Instant>); 2]> = Mutex::new([(0, None); 2]);

pub fn speaking_pedestrian(id: u32, volume: i32) {
    if id == 0 {
        return;
    }
    let Ok(mut speakers) = SPEAKERS.try_lock() else {
        return;
    };
    let index = speakers
        .iter()
        .position(|&(speaker, _)| speaker == id)
        .unwrap_or_else(|| usize::from(speakers[1].1 < speakers[0].1));
    speakers[index] = (id, (volume > 0).then(Instant::now));
}

fn audible_speaker(id: u32) -> bool {
    let Ok(speakers) = SPEAKERS.try_lock() else {
        return false;
    };
    speakers.iter().any(|&(speaker, time)| {
        speaker == id && time.is_some_and(|time| time.elapsed() < Duration::from_millis(180))
    })
}

fn load(archive: &skate2_formats::mount::MountedBig) -> Result<Playback> {
    let packed = archive.read_path(r"data\skate1\animation\pedestriansDB.abin")?;
    let native = packed::Bank::parse(&packed)?;
    let stock = archive.read_path(r"data\skate1\animation\PedestrianSkeletonPres.abin")?;
    let host = AndaleDatabase::parse(&stock)?.hierarchy;
    let motions = native.motions()?;
    let bones = native.hierarchy.bone_names.len();
    if bones > LIMIT || host.bone_names.len() > LIMIT {
        return Err("Pedestrian skeleton exceeds the palette limit".into());
    }
    let parent_order = order_parents(&native.hierarchy.parents)?;
    let bind = motions
        .iter()
        .find(|motion| motion.name == "pedestrian_rig_tpose")
        .ok_or("Skate 1 pedestrian bind pose absent")?;
    let mut local = vec![packed::IDENTITY; bones];
    bind.sample(0, &mut local)?;
    let mut layers = Vec::new();
    let mut mouth = None;
    for (name, parts) in [
        ("pedestriansDBlefthand", &["lefthand", "righthand"][..]),
        ("pedestriansDBface", &["face"][..]),
    ] {
        let bytes = archive.read_path(&format!(r"data\skate1\animation\{name}.abin"))?;
        let bank = packed::Bank::parse(&bytes)?;
        let motions = bank.motions()?;
        let source = motions
            .iter()
            .find(|motion| motion.name == "npc_facial_hands_poses")
            .ok_or_else(|| format!("Missing native pedestrian pose table in {name}"))?;
        let mut frames =
            vec![vec![packed::IDENTITY; bank.hierarchy.bone_names.len()]; source.frames];
        for (index, frame) in frames.iter_mut().enumerate() {
            source.sample(index, frame)?;
        }
        if name == "pedestriansDBface" {
            let speaking = motions
                .iter()
                .find(|motion| motion.name == "npc_face_mouth_n_0_cyc")
                .ok_or("Missing Skate 1 pedestrian speaking clip")?;
            let slots = ["mouth", "jaw"].map(|name| {
                let source = bank
                    .hierarchy
                    .bone_names
                    .iter()
                    .position(|slot| slot == name)?;
                let target = native
                    .hierarchy
                    .bone_names
                    .iter()
                    .position(|slot| slot == name)?;
                Some((source, target))
            });
            let [Some(a), Some(b)] = slots else {
                return Err("Skate 1 speaking bones absent".into());
            };
            let clip = Clip::load(speaking, &frames[0], &[])?;
            mouth = Some((clip, [a, b]));
        }
        for &part in parts {
            let slots = bank
                .hierarchy
                .bone_names
                .iter()
                .map(|name| {
                    let name = if part == "righthand" {
                        name.replacen("left", "right", 1)
                    } else {
                        name.clone()
                    };
                    native
                        .hierarchy
                        .bone_names
                        .iter()
                        .position(|slot| *slot == name)
                        .ok_or("Native pedestrian layer slot missing".into())
                })
                .collect::<Result<Vec<_>>>()?;
            layers.push(PoseLayer {
                part,
                slots,
                frames: frames.clone(),
            });
        }
    }
    let host_bones = host
        .bone_names
        .iter()
        .map(|name| {
            let native_name = match name.as_str() {
                "eyebrow" => "outereyebrow",
                other => other,
            };
            native
                .hierarchy
                .bone_names
                .iter()
                .position(|bone| bone == native_name)
        })
        .collect();
    let clips = FIELDS
        .iter()
        .map(|&name| {
            let motion = motions
                .iter()
                .find(|motion| motion.name == name)
                .ok_or_else(|| format!("Missing pedestrian clip {name}"))?;
            Ok((name.to_owned(), Clip::load(motion, &local, &layers)?))
        })
        .collect::<Result<_>>()?;
    let bind_file = r"data\skate1\animation\pedestrian_binds.json";
    let models: BTreeMap<String, BTreeMap<String, Matrix>> =
        serde_json::from_slice(&archive.read_path(bind_file)?)?;
    // Some recipes only include upper-body matrices in their first mesh.
    // Other recipes on this same skeleton supply the missing lower limbs.
    let mut shared = BTreeMap::new();
    for model in models.values() {
        for (name, &matrix) in model {
            if matrix != IDENTITY && matrix.iter().all(|v| v.is_finite()) {
                shared.entry(name).or_insert(matrix);
            }
        }
    }
    let mut model_binds = BTreeMap::new();
    for (name, model) in &models {
        let inverse = native.hierarchy.bone_names.iter().map(|bone| {
            model.get(bone).filter(|m| **m != IDENTITY && m.iter().all(|v| v.is_finite()))
                .or_else(|| shared.get(bone)).copied()
                .or_else(|| matches!(bone.as_str(), "trajectory" | "prop_root").then_some(IDENTITY))
                .ok_or_else(|| format!("Missing pedestrian joint {bone} in {name}"))
        }).collect::<std::result::Result<Vec<_>, _>>()?;
        model_binds.insert(name.to_lowercase(), Rig::new(inverse, &parent_order)?);
    }
    let (mouth, mouth_slots) = mouth.ok_or("Skate 1 speaking clip unavailable")?;
    Ok(Playback {
        clips,
        parent_order,
        model_binds,
        host_bones,
        layers,
        mouth,
        mouth_slots,
    })
}

pub(super) fn mount(archive: &skate2_formats::mount::MountedBig) {
    let body = r"data\skate1\animation\pedestriansDB.abin";
    if archive.archive().find_name(body).is_none() {
        return;
    }
    match load(archive) {
        Ok(data) => {
            if std::env::var_os("SKATE2_TRACE_SKATE1_CITY").is_some() {
                eprintln!(
                    "Skate 1 San Vanelona: loaded {} native pedestrian clips with authored hand and face pose tracks, {} model binds and {} host slots",
                    data.clips.len(),
                    data.model_binds.len(),
                    data.host_bones.len()
                );
            }
            let _ = PLAYBACK.set(data);
        }
        Err(error) => eprintln!("Skate 1 San Vanelona pedestrian controller: {error}"),
    }
}

pub(super) fn leave_city() {
    if let Ok(mut speakers) = SPEAKERS.lock() {
        *speakers = [(0, None); 2];
    }
}

fn order_parents(parents: &[i32]) -> Result<Vec<(usize, usize)>> {
    let mut nodes = Vec::with_capacity(parents.len());
    let mut visited = vec![false; parents.len()];
    while nodes.len() < parents.len() {
        let before = nodes.len();
        for (bone, &parent) in parents.iter().enumerate() {
            if visited[bone] {
                continue;
            }
            let parent = match usize::try_from(parent) {
                Ok(index) if index < parents.len() && visited[index] => index,
                Ok(_) => continue,
                Err(_) => LIMIT,
            };
            visited[bone] = true;
            nodes.push((bone, parent));
        }
        if nodes.len() == before {
            return Err("Cyclic or invalid Skate 1 pedestrian hierarchy".into());
        }
    }
    Ok(nodes)
}

fn interpolate(a: AndaleSqt, b: AndaleSqt, t: f32) -> AndaleSqt {
    let lerp = |x: f32, y: f32| (y - x).mul_add(t, x);
    let dot = a
        .rotation
        .iter()
        .zip(b.rotation)
        .map(|(x, y)| x * y)
        .sum::<f32>();
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    let rotation = std::array::from_fn::<_, 4, _>(|i| lerp(a.rotation[i], b.rotation[i] * sign));
    let magnitude = rotation.iter().map(|x| x * x).sum::<f32>().sqrt();
    AndaleSqt {
        scale: std::array::from_fn(|i| lerp(a.scale[i], b.scale[i])),
        rotation: rotation.map(|value| value / magnitude.max(f32::EPSILON)),
        translation: std::array::from_fn(|i| lerp(a.translation[i], b.translation[i])),
    }
}

fn local_matrix(pose: AndaleSqt) -> Matrix {
    let [x, y, z, w] = pose.rotation;
    let [sx, sy, sz, _] = pose.scale;
    let [tx, ty, tz, _] = pose.translation;
    [
        (1.0 - 2.0 * (y * y + z * z)) * sx,
        2.0 * (x * y + w * z) * sx,
        2.0 * (x * z - w * y) * sx,
        0.0,
        2.0 * (x * y - w * z) * sy,
        (1.0 - 2.0 * (x * x + z * z)) * sy,
        2.0 * (y * z + w * x) * sy,
        0.0,
        2.0 * (x * z + w * y) * sz,
        2.0 * (y * z - w * x) * sz,
        (1.0 - 2.0 * (x * x + y * y)) * sz,
        0.0,
        tx,
        ty,
        tz,
        1.0,
    ]
}

fn multiply(left: &Matrix, right: &Matrix) -> Matrix {
    std::array::from_fn(|i| {
        let row = i % 4;
        let column = i / 4 * 4;
        (0..4).map(|j| left[j * 4 + row] * right[column + j]).sum()
    })
}

fn invert_affine(matrix: &Matrix) -> Result<Matrix> {
    // Affine adjugate, so a non-unit bind scale remains valid.
    let cross = |a: Position, b: Position| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let axis = |base| std::array::from_fn(|i| matrix[base + i]);
    let [x, y, z] = [axis(0), axis(4), axis(8)];
    let rows = [cross(y, z), cross(z, x), cross(x, y)];
    let det = x.into_iter().zip(rows[0]).map(|(a, b)| a * b).sum::<f32>();
    if !det.is_finite() || det.abs() < 0.00001 {
        return Err("Invalid Skate 1 pedestrian inverse bind".into());
    }
    let mut inverse = IDENTITY;
    for row in 0..3 {
        for column in 0..3 {
            inverse[column * 4 + row] = rows[row][column] / det;
        }
        inverse[12 + row] = -(0..3)
            .map(|axis| inverse[axis * 4 + row] * matrix[12 + axis])
            .sum::<f32>();
    }
    Ok(inverse)
}

fn world_pose(rig: &Rig, local: &[AndaleSqt], order: &[(usize, usize)], global: &mut [Matrix; LIMIT]) {
    for &(bone, parent) in order {
        // The stock living-world transform carries this actor's actual path
        // displacement and yaw. The authored trajectory bone is excluded.
        global[bone] = if bone == 0 {
            IDENTITY
        } else {
            let pose = multiply(&rig.rest[bone], &local_matrix(local[bone]));
            if parent == LIMIT {
                pose
            } else {
                multiply(&global[parent], &pose)
            }
        };
    }
}

pub(crate) struct Actor {
    last: Position,
    idle: f32,
    idle_variant: usize,
    next_idle_variant: usize,
    previous_idle_variant: usize,
    walk: f32,
    speed: f32,
    speech_phase: f32,
    speech_weight: f32,
}

pub(super) fn available() -> bool {
    PLAYBACK.get().is_some()
}

pub(crate) fn pose(actor: &mut Option<Actor>, schema: &str, world: &Matrix, id: u32) -> Option<Vec<Matrix>> {
    if !super::active() { return None; }
    let playback = PLAYBACK.get()?;
    let name = schema.to_ascii_lowercase();
    if !name.starts_with("s1_")
        || ["cuz", "deran", "photographer"]
            .iter()
            .any(|tag| name.contains(tag))
    {
        return None;
    }
    let female = name.contains("female") || name.contains("woman") || name.contains("granny");
    let idle_choices = if female {
        [FIELDS[1], FIELDS[12], FIELDS[13], FIELDS[14]]
    } else {
        [FIELDS[0], FIELDS[9], FIELDS[10], FIELDS[11]]
    };
    let walk = if name.contains("granny") {
        FIELDS[5]
    } else if name.contains("jock") {
        FIELDS[4]
    } else if name.contains("security") {
        FIELDS[6]
    } else if female {
        FIELDS[3]
    } else {
        FIELDS[2]
    };
    let position = [world[12], world[13], world[14]];
    if position.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let initial = || Actor {
        last: position,
        idle: (id & 255) as f32 / 256.,
        idle_variant: 0,
        next_idle_variant: 1 + id as usize % 3,
        previous_idle_variant: 0,
        walk: 0.0,
        speed: 0.0,
        speech_phase: 0.0,
        speech_weight: 0.0,
    };
    let state = actor.get_or_insert_with(initial);
    let mut step = (position[0] - state.last[0]).hypot(position[2] - state.last[2]);
    if step > 1.0 {
        *state = initial();
        step = 0.0;
    }
    state.last = position;
    state.speed += (step.min(0.15) * 60.0 - state.speed) * 0.15;
    let walk = if state.speed > 2.15
        && matches!(walk, "npc_wndr_walk_n_0_cyc" | "fem_wndr_walk_n_0_cyc")
    {
        if female { FIELDS[8] } else { FIELDS[7] }
    } else {
        walk
    };
    let walk = &playback.clips[walk];
    let idle = &playback.clips[idle_choices[state.idle_variant]];
    state.idle += idle.fps / ((idle.frames.len() - 1) as f32 * 60.0);
    if state.idle >= 1.0 {
        state.idle = state.idle.fract();
        state.previous_idle_variant = state.idle_variant;
        if state.idle_variant == 0 {
            state.idle_variant = state.next_idle_variant;
            state.next_idle_variant = 1 + state.next_idle_variant % 3;
        } else {
            state.idle_variant = 0;
        }
    }
    state.walk = (state.walk + step.min(0.15) / walk.distance.max(0.5)).fract();
    let (idle_phase, walk_phase, blend) = (
        state.idle,
        state.walk,
        ((state.speed - 0.12) / 0.8).clamp(0.0, 1.0),
    );
    let rig = playback.model_binds.get(&name)?;
    let bones = rig.rest.len();
    let mut local = [packed::IDENTITY; LIMIT];
    let mut moving = [packed::IDENTITY; LIMIT];
    let idle = &playback.clips[idle_choices[state.idle_variant]];
    idle.at(idle_phase, &mut local[..bones], &playback.layers);
    let idle_weight = (idle_phase * (idle.frames.len() - 1) as f32 / idle.fps / 0.20).min(1.0);
    if idle_weight < 1.0 && state.previous_idle_variant != state.idle_variant {
        let previous = &playback.clips[idle_choices[state.previous_idle_variant]];
        previous.at(1.0 - f32::EPSILON, &mut moving[..bones], &playback.layers);
        for (current, prior) in local.iter_mut().zip(moving).take(bones) {
            *current = interpolate(prior, *current, idle_weight);
        }
    }
    walk.at(walk_phase, &mut moving[..bones], &playback.layers);
    for (a, b) in local.iter_mut().zip(moving).take(bones) {
        *a = interpolate(*a, b, blend);
    }
    let speaking = audible_speaker(id);
    state.speech_weight =
        (state.speech_weight + if speaking { 0.20 } else { -0.20 }).clamp(0.0, 1.0);
    if state.speech_weight > 0.0 {
        let clip = &playback.mouth;
        state.speech_phase =
            (state.speech_phase + clip.fps / ((clip.frames.len() - 1) as f32 * 60.0)).fract();
        clip.at(state.speech_phase, &mut moving[..clip.frames[0].len()], &[]);
        for (source, target) in playback.mouth_slots {
            local[target] = interpolate(local[target], moving[source], state.speech_weight);
        }
        static TRACED: OnceLock<()> = OnceLock::new();
        TRACED.get_or_init(|| {
            if std::env::var_os("SKATE2_TRACE_SKATE1_CITY").is_some() {
                eprintln!(
                    "Skate 1 San Vanelona: native mouth clip following audible pedestrian {id}"
                );
            }
        });
    }
    let mut global = [IDENTITY; LIMIT];
    world_pose(rig, &local[..bones], &playback.parent_order, &mut global);
    Some(playback.host_bones.iter().map(|bone| {
        bone.map_or(IDENTITY, |index| multiply(&global[index], &rig.inverse[index]))
    }).collect())
}

#[cfg(test)]
mod rig_tests {
    use super::*;

    #[test]
    fn rest_offsets_cancel_and_children_follow_parent_pivots() {
        let mut hip = IDENTITY;
        hip[13] = -1.;
        let mut head = hip;
        head[13] = -1.6;
        let order = order_parents(&[-1, 0, 1]).unwrap();
        let rig = Rig::new(vec![IDENTITY, hip, head], &order).unwrap();
        let mut global = [IDENTITY; LIMIT];
        let mut local = [packed::IDENTITY; 3];
        world_pose(&rig, &local, &order, &mut global);
        assert_eq!(multiply(&global[2], &head), IDENTITY);
        local[1].rotation = [0., 0., 1., 0.];
        world_pose(&rig, &local, &order, &mut global);
        assert!((global[2][13] - 0.4).abs() < 1e-5);
    }

    #[test]
    #[ignore = "requires SKATE1_CITY_PACK"]
    fn linked_pedestrian_clips_retain_skeleton_height() -> Result<()> {
        let path = std::env::var("SKATE1_CITY_PACK")?;
        let archive = skate2_formats::mount::MountedBig::open(std::path::Path::new(&path), false)?;
        let bank = load(&archive)?;
        assert!(!bank.model_binds.is_empty());
        for (model, rig) in &bank.model_binds {
            for (clip, motion) in &bank.clips {
                for frame in &motion.frames {
                    let mut global = [IDENTITY; LIMIT];
                    world_pose(rig, frame, &bank.parent_order, &mut global);
                    // Skate 1 head and both ankles, including split-mesh recipes.
                    assert!((1.2..1.95).contains(&global[8][13]), "{model} {clip}");
                    for ankle in [19, 23] {
                        assert!((-0.1..0.6).contains(&global[ankle][13]), "{model} {clip}");
                    }
                }
            }
        }
        Ok(())
    }
}
