//! Inspect and adapt S1 skinning to the target game's shared bind palette.
use super::*;
use skate2_formats::{render::*, rw4::Arena};
#[derive(Default)]
pub struct Target {
    pub poses: HashMap<String, [f32; 16]>,
    skin: Vec<[[f32; 3]; 3]>,
}

/// Regular pedestrians share the first resident pedestrian's inverse-bind
/// array. Use the stock pedestrian's bind matrices in every imported LOD.
pub(crate) fn pedestrian_target(root: &Path) -> Result<Target> {
    let archive = MountedBig::open(root.join("data/content/livingworld.big"), true)?;
    let mut target = Target::default();
    for name in ["male_business_1", "female_teenager_1", "male_skater_1"] {
        let path = format!(r"data\content\recipe\livingworld\{name}.recipe");
        let recipe = CharacterRecipe::parse(&archive.read_path(&path)?)?;
        for request in recipe.asset_requests("livingworld") {
            if request.kind != skate2_formats::recipe::CharacterAssetKind::Geometry {
                continue;
            }
            let resources = Arena::split_file_resources(&archive.read_path(&request.entry_path)?)?;
            let arena = Arena::parse(&resources)?;
            for entry in arena
                .dictionary
                .iter()
                .filter(|entry| entry.type_id == R_MODEL_DATA_TYPE_ID)
            {
                let model = RenderModelData::parse(
                    arena
                        .object_bytes(&resources, entry)
                        .ok_or("Stock pedestrian bind model bounds")?,
                )?;
                for (name, matrix) in model.bone_names.iter().zip(model.inverse_bind_pose) {
                    target
                        .poses
                        .entry(name.to_ascii_lowercase())
                        .or_insert(matrix);
                }
            }
        }
    }
    Ok(target)
}

pub(crate) fn pedestrian_bone<'a>(name: &'a str, target: &Target) -> &'a str {
    if target.poses.contains_key(name) {
        return name;
    }
    match name {
        // Skate 1's two brow bones both follow Skate 2's single brow channel.
        "innereyebrow" | "outereyebrow" => "eyebrow",
        // These are present in the playback hierarchy but unbound on the
        // stock crowd meshes. Use the animated parent with a valid bind row.
        _ => name.split_once("twist").map_or(name, |(parent, _)| parent),
    }
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|j| a[j] - b[j])
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
impl Target {
    pub fn fit_top(&self, p: [f32; 3], n: [f32; 3]) -> [f32; 3] {
        const REACH: f32 = 0.012;
        const MARGIN: f32 = 0.001;
        if !(0.20..0.46).contains(&p[1]) {
            return p;
        }
        let length = dot(n, n).sqrt();
        if length < 0.1 {
            return p;
        }
        let n = n.map(|v| v / length);
        let mut out = None::<f32>;
        let mut inside = None::<f32>;
        for tri in &self.skin {
            if (0..3).any(|j| {
                p[j] < tri.iter().map(|v| v[j]).fold(f32::INFINITY, f32::min) - REACH
                    || p[j] > tri.iter().map(|v| v[j]).fold(f32::NEG_INFINITY, f32::max) + REACH
            }) {
                continue;
            }
            let e1 = sub(tri[1], tri[0]);
            let e2 = sub(tri[2], tri[0]);
            let h = cross(n, e2);
            let det = dot(e1, h);
            if det.abs() < 1e-10 {
                continue;
            }
            let t = sub(p, tri[0]);
            let u = dot(t, h) / det;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = cross(t, e1);
            let v = dot(n, q) / det;
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            let d = dot(e2, q) / det;
            if d > 0.0 && d < REACH {
                out = Some(out.map_or(d, |old| old.min(d)));
            } else if (-MARGIN..=0.0).contains(&d) {
                inside = Some(inside.map_or(-d, |old| old.min(-d)));
            }
        }
        let shift = out
            .map(|d| d + MARGIN)
            .or_else(|| inside.map(|d| MARGIN - d))
            .unwrap_or(0.0);
        std::array::from_fn(|j| p[j] + n[j] * shift)
    }
}
pub fn target(root: &Path) -> Result<Target> {
    let mounts = mounted(root, true)?;
    let db = CacPartDb::parse(&mounts.read_path(skate2_formats::cac_parts::DATABASE_PATH)?)?;
    let mut poses: HashMap<String, BTreeMap<[u32; 16], usize>> = HashMap::new();
    let mut seen = HashSet::new();
    let mut skin = Vec::new();
    for c in &db.master.components {
        for m in &c.models {
            if !db.parts.iter().any(|p| {
                p.model_id == m.asset_id && db.string(p.attributes[13]).ok() == Some("male")
            }) {
                continue;
            }
            for l in &m.lods {
                let path = format!(
                    "data/content/createacharacter/model/{}/{}/0x{:016x}.rx2",
                    db.master.schema_name, c.name, l.arena_asset_id
                );
                if !seen.insert(path.clone()) {
                    continue;
                }
                let bytes = mounts.read_path(&path)?;
                let r = Arena::split_file_resources(&bytes)?;
                let a = Arena::parse(&r)?;
                let skin_source = l.level == 0
                    && db.parts.iter().any(|p| {
                        p.model_id == m.asset_id
                            && db.string(p.attributes[13]).ok() == Some("male")
                            && matches!(
                                db.string(p.attributes[27]).ok(),
                                Some("head_mesh" | "male_arms_shoulderdown")
                            )
                    });
                if skin_source {
                    for e in a
                        .dictionary
                        .iter()
                        .filter(|e| e.type_id == R_OPTI_MESH_DATA_TYPE_ID)
                    {
                        let mesh = OptimizedRenderMeshData::parse(a.object_bytes(&r, e).unwrap())?;
                        let g = mesh.decode_geometry(&a, &r)?;
                        for d in &g.draws {
                            for t in g.indices
                                [d.start_index as usize..(d.start_index + d.index_count) as usize]
                                .chunks_exact(3)
                            {
                                let mut tri = [[0.; 3]; 3];
                                for j in 0..3 {
                                    tri[j] = g.positions[(i64::from(t[j])
                                        + i64::from(d.base_vertex_index))
                                        as usize];
                                }
                                skin.push(tri);
                            }
                        }
                    }
                }
                for e in a
                    .dictionary
                    .iter()
                    .filter(|e| e.type_id == R_MODEL_DATA_TYPE_ID)
                {
                    let model =
                        RenderModelData::parse(a.object_bytes(&r, e).ok_or("target model")?)?;
                    for (n, b) in model.bone_names.iter().zip(model.inverse_bind_pose) {
                        *poses
                            .entry(n.to_ascii_lowercase())
                            .or_default()
                            .entry(b.map(f32::to_bits))
                            .or_default() += 1;
                    }
                }
            }
        }
    }
    Ok(Target {
        poses: poses
            .into_iter()
            .map(|(n, p)| {
                (
                    n,
                    p.into_iter()
                        .max_by_key(|(_, count)| *count)
                        .unwrap()
                        .0
                        .map(f32::from_bits),
                )
            })
            .collect(),
        skin,
    })
}
