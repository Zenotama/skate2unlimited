//! October and retail face expressions for the typed Edit Skater presentation.
use super::Result;
use skate2_formats::{andale::{AndaleDatabase, AndaleSqt}, mount::MountSet};

const EXPRESSIONS: [usize; 4] = [10, 7, 21, 26];
const HOLD_SECONDS: f32 = 0.85;
const BLEND_SECONDS: f32 = 0.25;
type PoseSet = [Vec<AndaleSqt>; EXPRESSIONS.len()];

pub(crate) struct Preview {
    bones: Vec<usize>,
    hierarchy_size: usize,
    poses: [PoseSet; 2],
}
impl Preview {
    pub(crate) fn load(mounts: &MountSet, male: bool, cas: &AndaleDatabase) -> Result<Self> {
        let pack = super::pack().ok_or("missing Animations.big")?;
        let stock_path = if male { "data/anim/faces/CAC_male.abin" } else { "data/anim/faces/CAC_female.abin" };
        let stock = AndaleDatabase::parse(&mounts.read_path(stock_path)?)?;
        let beta = AndaleDatabase::parse(&pack.read_path("data/anim/faces/player.abin")?)?;
        prepare_poses(cas, &stock, &beta)
    }

    pub(crate) fn apply(&self, bind: &[AndaleSqt], pose: &mut [AndaleSqt], beta: bool, elapsed: f32) {
        if bind.len() != self.hierarchy_size || pose.len() != self.hierarchy_size {
            return;
        }
        let duration = HOLD_SECONDS + BLEND_SECONDS;
        let position = elapsed / duration;
        let current = position as usize % EXPRESSIONS.len();
        let next = (current + 1) % EXPRESSIONS.len();
        let blend = ((position.fract() * duration - HOLD_SECONDS) / BLEND_SECONDS).clamp(0.0, 1.0);
        let poses = &self.poses[usize::from(beta)];
        for (index, &bone) in self.bones.iter().enumerate() {
            expression_on_bind(&mut pose[bone], &bind[bone], &poses[current][index], &poses[next][index], blend);
        }
    }
}

fn prepare_poses(
    cas: &AndaleDatabase,
    stock: &AndaleDatabase,
    beta: &AndaleDatabase,
) -> Result<Preview> {
    let bones = stock
        .hierarchy
        .bone_names
        .iter()
        .map(|name| {
            cas.hierarchy
                .bone_names
                .iter()
                .position(|candidate| candidate.eq_ignore_ascii_case(name))
                .ok_or_else(|| format!("missing CAS facial bone {name}"))
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if stock.hierarchy.bone_names != beta.hierarchy.bone_names
        || stock.hierarchy.parents != beta.hierarchy.parents
    {
        return Err("Standard and Beta face hierarchies differ".into());
    }
    let read = |bank: &AndaleDatabase| -> Result<PoseSet> {
        let clip = bank.clips.first().ok_or("empty facial palette")?;
        let mut poses = std::array::from_fn(|_| Vec::new());
        for (pose, frame) in poses.iter_mut().zip(EXPRESSIONS) {
            *pose = clip.sample_raw_frame_sqt(&bank.hierarchy, frame)?;
        }
        Ok(poses)
    };
    Ok(Preview {
        bones,
        hierarchy_size: cas.hierarchy.bone_names.len(),
        poses: [read(stock)?, read(beta)?],
    })
}

fn cross([ax, ay, az, _]: [f32; 4], [bx, by, bz, _]: [f32; 4]) -> [f32; 4] {
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx, 0.0]
}

fn dot(a: [f32; 4], b: [f32; 4]) -> f32 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}

fn expression_on_bind(
    bone: &mut AndaleSqt,
    bind: &AndaleSqt,
    a: &AndaleSqt,
    b: &AndaleSqt,
    blend: f32,
) {
    let sign = if dot(a.rotation, b.rotation) < 0.0 {
        -1.0
    } else {
        1.0
    };
    let mixed =
        std::array::from_fn(|i| (sign * b.rotation[i] - a.rotation[i]) * blend + a.rotation[i]);
    let inverse_length = dot(mixed, mixed).sqrt().recip();
    let rotation = mixed.map(|value| value * inverse_length);
    let translation =
        std::array::from_fn(|i| (b.translation[i] - a.translation[i]) * blend + a.translation[i]);

    // The gameplay decoder composes the facial rotation with the authored
    // bind and rotates the expression's translation into the bone's space.
    let base = bind.rotation;
    let crossed = cross(base, rotation);
    for i in 0..3 {
        bone.rotation[i] = base[i] * rotation[3] + rotation[i] * base[3] + crossed[i];
    }
    bone.rotation[3] = base[3] * rotation[3] - (0..3).map(|i| base[i] * rotation[i]).sum::<f32>();
    let crossed = cross(base, translation);
    let rotated = cross(
        base,
        std::array::from_fn(|i| base[3] * translation[i] + crossed[i]),
    );
    for i in 0..3 {
        bone.translation[i] = bind.translation[i] + translation[i] + 2.0 * rotated[i];
    }
}

