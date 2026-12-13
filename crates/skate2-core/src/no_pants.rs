//! Optional male bottoms with a locally authored mesh fitted to the stock Retro Shorts seams.
use std::path::Path;

use skate2_formats::{
    cac_parts::CacPartDb,
    mount::{MountSet, MountedBig},
    render::{
        AxisAlignedBox, DrawIndexedParameters, NativeMeshGeometry, NativeVertexAttribute,
        NativeVertexAttributeValues as Values, PRIMITIVE_TYPE_TRIANGLE_LIST, VERTEX_FORMAT_FLOAT2,
        VERTEX_FORMAT_FLOAT3, VERTEX_FORMAT_UBYTE4, VertexSemantic,
    },
};

use crate::character::{CharacterLodAsset, CharacterScene};

pub(crate) const MODEL: u64 = 0xf380_396e_64d9_5b22;
const ARCHIVE: &str = "No Pants.big";
const RETRO_SHORTS: u64 = 0x8ad9_f5b7_b499_2261;
const GREY: u64 = 0x0000_5b18_03e3_87e5;
const SLOT: u8 = 15;
const ENTRY: [&str; 2] = [r"data\pc\no_pants\lod0.npm", r"data\pc\no_pants\lod2.npm"];
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Default)]
pub(crate) struct Motion {
    position: Option<[f32; 3]>,
    delta: [f32; 3],
    velocity: [f32; 3],
    pose: [f32; 4],
}

impl Motion {
    pub(crate) fn step(&mut self, multiplier: f32, transform: [f32; 16]) {
        let target = if multiplier >= 3.0 { 1.0 } else { 0.0 };
        // Rise and settle over multiple fixed physics ticks, including when a skater
        // loses the multiplier partway through the rise.
        let step = (target - self.pose[0]).clamp(-0.045, 0.06);
        self.pose[0] += step;
        let current = [transform[12], transform[13], transform[14]];
        let previous = self.position.replace(current).unwrap_or(current);
        let movement: [f32; 3] = std::array::from_fn(|i| current[i] - previous[i]);
        if movement.iter().any(|d| !d.is_finite() || d.abs() > 2.0) {
            self.delta = [0.0; 3];
            self.velocity = [0.0; 3];
            self.pose[1..].fill(0.0);
            return;
        }
        let acceleration: [f32; 3] = std::array::from_fn(|i| movement[i] - self.delta[i]);
        self.delta = movement;
        let relaxed = 1.0 - self.pose[0];
        for (axis, basis) in [0, 4, 8].into_iter().enumerate() {
            let drive: f32 = (0..3).map(|i| transform[basis + i] * acceleration[i]).sum();
            let amplitude = (0.18 * -drive).clamp(-0.003, 0.003) * (0.12 + 0.88 * relaxed);
            let position = &mut self.pose[axis + 1];
            let restoring_force = (0.20 - 0.145 * relaxed) * *position;
            self.velocity[axis] =
                (0.53 + 0.29 * relaxed) * self.velocity[axis] + amplitude - restoring_force;
            *position = (*position + self.velocity[axis]).clamp(-0.009, 0.009);
            if position.abs() < 1e-6 && self.velocity[axis].abs() < 1e-6 {
                *position = 0.0;
                self.velocity[axis] = 0.0;
            }
        }
    }

    pub(crate) fn pose(&self) -> [f32; 4] {
        self.pose
    }

    pub(crate) fn restore(&mut self, pose: [f32; 4]) {
        *self = Self {
            pose,
            ..Self::default()
        };
    }
}

#[must_use]
pub fn tangent_frame([x, y, z]: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    // The fallback follows horizontal UVs across the back and sides.
    if x * x + y * y + z * z <= 1e-8 {
        return ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    }
    let hint = if y.abs() < 0.99 {
        [z, 0.0, -x]
    } else {
        [1.0, 0.0, 0.0]
    };
    authored_tangent_frame([x, y, z], hint)
}

#[must_use]
pub fn authored_tangent_frame(normal: [f32; 3], hint: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let dot = normal.iter().zip(hint).map(|(&n, t)| n * t).sum::<f32>();
    let tangent: [f32; 3] = std::array::from_fn(|i| hint[i] - normal[i] * dot);
    let length_sq = tangent.iter().map(|v| v * v).sum::<f32>();
    if length_sq <= 1e-8 {
        return tangent_frame(normal);
    }
    let tangent = tangent.map(|v| v / length_sq.sqrt());
    let [x, y, z] = normal;
    let [a, b, c] = tangent;
    let binormal = [y * c - z * b, z * a - x * c, x * b - y * a];
    (tangent, binormal)
}

/// Mount only after both levels of detail validate.
pub fn mount(mounts: &MountSet, custom: &Path) -> Result<()> {
    let path = custom.join(ARCHIVE);
    if path.try_exists()? {
        let archive = MountedBig::open(path, false)?;
        for entry in ENTRY {
            Mesh::parse(&archive.read_path(entry)?)?;
        }
        mounts.push_dlc(archive);
    }
    Ok(())
}

pub(crate) fn add_catalog_item(mounts: &MountSet, db: &mut CacPartDb) -> Result<()> {
    if !installed(mounts) || db.find(SLOT, MODEL, GREY).is_some() {
        return Ok(());
    }
    let mut part = db
        .find(SLOT, RETRO_SHORTS, GREY)
        .ok_or("Retro Shorts part missing")?
        .clone();
    let mut model = db
        .master
        .components
        .iter()
        .find(|component| component.name == "Pants")
        .and_then(|component| {
            component
                .models
                .iter()
                .find(|model| model.asset_id == RETRO_SHORTS)
        })
        .ok_or("Retro Shorts model missing")?
        .clone();
    model.asset_id = MODEL;
    part.model_id = MODEL;
    part.cost = 0;
    part.default = 0;
    part.colourizable = 0;
    part.logoable = 0;
    for index in [7, 37, 41] {
        part.attributes[index] = u16::MAX;
    }
    db.insert_local_part(part, model)?;
    Ok(())
}

pub(crate) fn installed(mounts: &MountSet) -> bool {
    mounts.contains_path(ENTRY[0])
}

struct Mesh {
    positions: Vec<[f32; 3]>,
    raised: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    raised_normals: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    flex: Vec<f32>,
    bones: Vec<[u16; 4]>,
    weights: Vec<[u8; 4]>,
    indices: Vec<u32>,
    tangent_data: Option<Vec<([f32; 3], [f32; 3])>>,
}

impl Mesh {
    fn parse(bytes: &[u8]) -> Result<Self> {
        let header = bytes.get(..12).ok_or("truncated lower-body header")?;
        let row_size = match &header[..4] {
            b"NPM1" => 72,
            b"NPM2" => 96,
            _ => return Err("unrecognized lower-body mesh".into()),
        };
        let word =
            |offset| u32::from_le_bytes(header[offset..offset + 4].try_into().unwrap()) as usize;
        let (vertices, triangles) = (word(4), word(8));
        if !(3..=4096).contains(&vertices)
            || !(1..=8192).contains(&triangles)
            || bytes.len() != 12 + row_size * vertices + 6 * triangles
        {
            return Err("invalid lower-body mesh size".into());
        }
        let (rows, index_data) = bytes[12..].split_at(row_size * vertices);
        let mut mesh = Self {
            positions: Vec::with_capacity(vertices),
            raised: Vec::with_capacity(vertices),
            normals: Vec::with_capacity(vertices),
            raised_normals: Vec::with_capacity(vertices),
            uv: Vec::with_capacity(vertices),
            flex: Vec::with_capacity(vertices),
            bones: Vec::with_capacity(vertices),
            weights: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(3 * triangles),
            tangent_data: (row_size == 96).then(|| Vec::with_capacity(vertices)),
        };
        for row in rows.chunks_exact(row_size) {
            let floats: [f32; 15] = std::array::from_fn(|i| {
                f32::from_le_bytes(row[i * 4..i * 4 + 4].try_into().unwrap())
            });
            let weights: [u8; 4] = row[68..72].try_into().unwrap();
            if floats.iter().any(|n| !n.is_finite())
                || !(0.0..=1.0).contains(&floats[14])
                || weights.iter().map(|&weight| u16::from(weight)).sum::<u16>() != 255
                || [6, 9].iter().any(|&start| floats[start..start + 3].iter().map(|v| v * v).sum::<f32>() < 0.5)
            {
                return Err("invalid lower-body vertex".into());
            }
            mesh.positions.push(floats[..3].try_into().unwrap());
            mesh.raised.push(floats[3..6].try_into().unwrap());
            mesh.normals.push(floats[6..9].try_into().unwrap());
            mesh.raised_normals.push(floats[9..12].try_into().unwrap());
            mesh.uv.push(floats[12..14].try_into().unwrap());
            mesh.flex.push(floats[14]);
            mesh.bones.push(std::array::from_fn(|i| {
                u16::from_le_bytes(row[60 + i * 2..62 + i * 2].try_into().unwrap())
            }));
            mesh.weights.push(weights);
            if let Some(data) = &mut mesh.tangent_data {
                let frame: [f32; 6] = std::array::from_fn(|i| {
                    let start = 72 + 4 * i;
                    f32::from_le_bytes(row[start..start + 4].try_into().unwrap())
                });
                if frame.iter().any(|value| !value.is_finite()) {
                    return Err("invalid lower-body tangent".into());
                }
                data.push((
                    frame[..3].try_into().unwrap(),
                    frame[3..].try_into().unwrap(),
                ));
            }
        }
        for pair in index_data.chunks_exact(2) {
            let index = u16::from_le_bytes(pair.try_into().unwrap());
            if usize::from(index) >= vertices {
                return Err("invalid lower-body triangle index".into());
            }
            mesh.indices.push(u32::from(index));
        }
        Ok(mesh)
    }

    fn fill_lod(self, leg: &CharacterLodAsset, pants: &mut CharacterLodAsset) -> Result<()> {
        let mut arena = leg.arena.clone();
        let model_index = arena
            .instances
            .iter()
            .find(|instance| instance.guid == leg.asset_id)
            .and_then(|instance| instance.render_model)
            .ok_or("lower-body skin rig is missing")?;
        let mut instance = pants
            .arena
            .instances
            .iter()
            .find(|instance| instance.guid == pants.asset_id)
            .ok_or("lower-body pants instance is missing")?
            .clone();
        instance.render_model = Some(model_index);
        let model = &mut arena.models[model_index];
        let mesh_index = model
            .meshes
            .first()
            .ok_or("lower-body skin mesh is missing")?
            .mesh_index;
        let mesh = &mut arena.meshes[mesh_index];
        let mut palette = self
            .bones
            .iter()
            .zip(&self.weights)
            .flat_map(|(bones, weights)| bones.iter().copied().zip(weights.iter().copied()))
            .filter_map(|(bone, weight)| (weight != 0).then_some(bone))
            .collect::<Vec<_>>();
        palette.sort_unstable();
        palette.dedup();
        if palette
            .iter()
            .any(|&bone| usize::from(bone) >= model.bone_names.len())
        {
            return Err("lower-body joint is outside the original rig".into());
        }
        model.total_bone_count = u16::try_from(palette.len())?;
        let indices = self
            .bones
            .iter()
            .map(|bones| {
                bones.map(|bone| {
                    palette
                        .binary_search(&bone)
                        .map_or(0, |index| u8::try_from(index).expect("bounded palette"))
                })
            })
            .collect();
        let frames: Vec<_> = self
            .normals
            .iter()
            .copied()
            .enumerate()
            .map(|(i, normal)| {
                self.tangent_data.as_ref().map_or_else(
                    || tangent_frame(normal),
                    |data| authored_tangent_frame(normal, data[i].0),
                )
            })
            .collect();
        let attribute = |semantic, values| {
            let original_format = match &values {
                Values::UnsignedByte4(_) => VERTEX_FORMAT_UBYTE4,
                Values::Float2(_) => VERTEX_FORMAT_FLOAT2,
                Values::Float3(_) => VERTEX_FORMAT_FLOAT3,
                _ => 0,
            };
            NativeVertexAttribute {
                semantic,
                original_format,
                values,
            }
        };
        let uv = self.uv;
        // The fitted pelvis uses a new diffuse UV layout. It has no authored decal
        // layout; treating the diffuse UV as a decal UV projects unrelated ink
        // onto the new surface. The neighboring stock meshes retain their decals.
        let decal_uv = if self.tangent_data.is_some() {
            vec![[0.0; 2]; uv.len()]
        } else {
            uv.clone()
        };
        let raise_delta: Vec<[f32; 3]> = self
            .positions
            .iter()
            .zip(&self.raised)
            .map(|(rest, raised)| std::array::from_fn(|i| raised[i] - rest[i]))
            .collect();
        let normals_delta: Vec<[f32; 3]> = self
            .normals
            .iter()
            .zip(self.raised_normals)
            .map(|(rest, raised)| std::array::from_fn(|i| raised[i] - rest[i]))
            .collect();
        let bounds = bounds(self.positions.iter().chain(self.raised.iter()));
        mesh.bounding_box = bounds;
        mesh.skin_palette = palette;
        mesh.geometry = NativeMeshGeometry {
            positions: self.positions,
            attributes: vec![
                attribute(
                    VertexSemantic::BlendIndices(0),
                    Values::UnsignedByte4(indices),
                ),
                attribute(
                    VertexSemantic::BlendWeight(0),
                    Values::UnsignedByte4(self.weights),
                ),
                attribute(
                    VertexSemantic::TextureCoordinate(0),
                    Values::Float2(uv),
                ),
                attribute(
                    VertexSemantic::TextureCoordinate(1),
                    Values::Float2(decal_uv),
                ),
                attribute(VertexSemantic::Normal(0), Values::Float3(self.normals)),
                attribute(
                    VertexSemantic::Tangent(0),
                    Values::Float3(frames.iter().map(|frame| frame.0).collect()),
                ),
                attribute(
                    VertexSemantic::Other { usage: 7, index: 0 },
                    Values::Float3(frames.iter().map(|frame| frame.1).collect()),
                ),
                attribute(
                    VertexSemantic::Sample(8),
                    Values::Float4(
                        raise_delta
                            .into_iter()
                            .zip(self.flex)
                            .map(|([x, y, z], flex)| [x, y, z, flex])
                            .collect(),
                    ),
                ),
                attribute(VertexSemantic::Sample(9), Values::Float3(normals_delta)),
            ],
            draws: vec![DrawIndexedParameters {
                primitive_type: PRIMITIVE_TYPE_TRIANGLE_LIST,
                base_vertex_index: 0,
                start_index: 0,
                index_count: self.indices.len() as u32,
            }],
            indices: self.indices,
            position_format: mesh.geometry.position_format,
        };
        if let Some(data) = self.tangent_data {
            mesh.geometry.attributes.push(attribute(
                VertexSemantic::Sample(10),
                Values::Float3(
                    data.into_iter()
                        .map(|(rest, raised)| {
                            [
                                raised[0] - rest[0],
                                raised[1] - rest[1],
                                raised[2] - rest[2],
                            ]
                        })
                        .collect(),
                ),
            ));
        }
        model.bounding_box = bounds;
        model.meshes.truncate(1);
        model.island_bounding_boxes = vec![bounds];
        model.island_areas.clear();
        // This model shares the leg's fitted bind pose and rebound skin material.
        arena.instances = vec![instance];
        pants.arena = arena;
        pants.ropa_bindings.clear();
        pants.ropa_effects = Some(Vec::new());
        Ok(())
    }
}

fn bounds<'a>(positions: impl Iterator<Item = &'a [f32; 3]> + Clone) -> AxisAlignedBox {
    let extent = |fold: fn(f32, f32) -> f32, initial| {
        let [x, y, z]: [f32; 3] =
            std::array::from_fn(|i| positions.clone().map(|v| v[i]).fold(initial, fold));
        [x, y, z, 1.0]
    };
    AxisAlignedBox {
        minimum: extent(f32::min, f32::INFINITY),
        maximum: extent(f32::max, f32::NEG_INFINITY),
    }
}

pub(crate) fn apply(mounts: &MountSet, scene: &mut CharacterScene) -> Result<()> {
    if !installed(mounts)
        || !scene
            .components
            .iter()
            .flat_map(|c| &c.models)
            .any(|m| m.asset_id == MODEL)
    {
        return Ok(());
    }
    let legs = scene
        .components
        .iter()
        .find(|component| component.name == "Leg")
        .and_then(|component| component.models.first())
        .ok_or("No Pants needs its fitted male legs")?
        .lods
        .clone();
    for pants in scene
        .components
        .iter_mut()
        .flat_map(|c| &mut c.models)
        .filter(|m| m.asset_id == MODEL)
    {
        for lod in &mut pants.lods {
            let index = usize::from(lod.level != 0);
            let leg = legs
                .iter()
                .find(|leg| leg.level == lod.level)
                .ok_or("No Pants needs the matching leg LOD")?;
            Mesh::parse(&mounts.read_path(ENTRY[index])?)?.fill_lod(leg, lod)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Motion;

    fn at(x: f32) -> [f32; 16] {
        [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, 0.0, 0.0, 1.0,
        ]
    }

    #[test]
    fn multiplier_gradually_raises_and_relaxes_the_mesh() {
        let mut motion = Motion::default();
        motion.step(2.0, at(0.0));
        assert_eq!(motion.pose()[0], 0.0);
        motion.step(3.0, at(0.0));
        assert!(motion.pose()[0] > 0.0 && motion.pose()[0] < 1.0);
        for _ in 0..20 {
            motion.step(3.0, at(0.0));
        }
        assert_eq!(motion.pose()[0], 1.0);
        motion.step(2.0, at(0.0));
        assert!(motion.pose()[0] > 0.0 && motion.pose()[0] < 1.0);
        for _ in 0..24 {
            motion.step(1.0, at(0.0));
        }
        assert_eq!(motion.pose(), [0.0; 4]);
    }

    #[test]
    fn same_impulse_has_less_sway_at_three_times() {
        let mut relaxed = Motion::default();
        let mut raised = Motion::default();
        for _ in 0..20 {
            relaxed.step(1.0, at(0.0));
            raised.step(3.0, at(0.0));
        }
        relaxed.step(1.0, at(0.08));
        raised.step(3.0, at(0.08));
        assert!(raised.pose()[1].abs() < relaxed.pose()[1].abs());
        raised.step(3.0, at(50.0));
        assert_eq!(raised.pose(), [1.0, 0.0, 0.0, 0.0]);
    }
}
