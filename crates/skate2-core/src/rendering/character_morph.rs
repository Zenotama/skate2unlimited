//! CACPresEntity CreateBlendJob827e89d0 / Morph_VMX827d4720.
//! Morph private RX2 resource copies before the shared vertex decoder consumes
//! them. Source SHORT4N/HEND3N packing is retained; host rsqrt seed is explicit.
use std::{collections::BTreeMap, sync::Arc};
use skate2_formats::{
    mount::MountSet,
    pegasus::ObjectId,
    recipe::CharacterCustomizations,
    render::{
        self, MeshHelper, OptimizedRenderMeshData, RenderBlendShapeData, VertexBuffer,
        VertexDescriptor,
    },
    rw4::{Arena, DictionaryEntry},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub(crate) struct CharacterMorph {
    pub(crate) waist_size: f32,
    keywords: [String; 21],
    weights: Vec<f32>,
    skate3_female: bool,
    slim_fit: Option<Driver>,
}

// PC crossover only. Skate 2 has no independent Thin control. Its slot 1
// changes the face, so never read it as a Skate 3 body weight. Mirror only
// the travel below the female Size default, in authored units, to avoid
// pulling the hem through the unmodified Skate 2 hips at full Thin.
#[derive(Clone, Copy)]
enum Driver {
    Direct(usize),
    Slim { size: usize, low: f32, neutral: f32 },
}

impl Driver {
    fn slot(self) -> usize {
        match self {
            Self::Direct(slot) | Self::Slim { size: slot, .. } => slot,
        }
    }

    fn weight(self, value: f32) -> f32 {
        match self {
            Self::Direct(_) => value,
            Self::Slim { low, neutral, .. } => neutral - value.clamp(low, neutral),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imported_slim_fit_uses_size_and_stops_at_neutral() {
        let driver = Driver::Slim { size: 0, low: 0., neutral: 0.15 };
        assert_eq!(driver.weight(-1.), 0.15);
        assert_eq!(driver.weight(0.075), 0.075);
        assert_eq!(driver.weight(0.15), 0.);
        assert_eq!(driver.weight(0.5), 0.);
        let mesh = MorphPositions {
            base: vec![[0.; 3]],
            targets: vec![(driver, vec![[1., 0., 0.]])],
        };
        let thin = [0, 0];
        let face = [0, 0.3_f32.to_bits()];
        let normal = [0.15_f32.to_bits(), 0];
        assert!(!mesh.changed(&thin, &face));
        assert!(mesh.changed(&thin, &normal));
        assert_eq!(mesh.positions(&thin).unwrap(), mesh.positions(&face).unwrap());
        assert!(mesh.positions(&thin).unwrap()[0][0] > 0.149);
        assert_eq!(mesh.positions(&normal).unwrap()[0][0], 0.);
    }
}

/// Bind-pose positions and authored deltas retained only for the editor's visible LOD.
#[derive(Clone)]
pub(crate) struct MorphPositions {
    base: Vec<[f32; 3]>,
    targets: Vec<(Driver, Vec<[f32; 3]>)>,
}

#[path="ear_detail.rs"]
pub(crate) mod ear_detail;
pub(crate) type MorphMeshes = BTreeMap<u32, Arc<MorphPositions>>;

impl MorphPositions {
    pub(crate) fn changed(&self, before: &[u32], after: &[u32]) -> bool {
        self.targets.iter().any(|(driver, _)| before[driver.slot()] != after[driver.slot()])
    }

    pub(crate) fn positions(&self, weights: &[u32]) -> Result<Vec<[f32; 3]>> {
        let mut positions = self.base.clone();
        for (driver, deltas) in &self.targets {
            let weight = driver.weight(f32::from_bits(weights[driver.slot()]));
            if f64::from(weight) <= 0.001 {
                continue;
            }
            for (position, delta) in positions.iter_mut().zip(deltas) {
                for axis in 0..3 {
                    position[axis] = delta[axis].mul_add(weight, position[axis]);
                }
            }
        }
        for position in &mut positions {
            for axis in position {
                // This matches the normal bake's SHORT4N re-encode and decoder.
                *axis = (f32::from(pack_position(*axis)?) / 32767.).max(-1.);
            }
        }
        Ok(positions)
    }
}

impl CharacterMorph {
    pub(crate) fn load(
        mounts: &MountSet,
        custom: Option<&CharacterCustomizations>,
        skate3_female: bool,
    ) -> Result<Self> {
        let mut result = Self {
            waist_size: 0.,
            slim_fit: None,
            keywords: std::array::from_fn(|_| String::new()),
            skate3_female,
            weights: custom.map_or_else(Vec::new, |c| {
                c.morph_bits.iter().copied().map(f32::from_bits).collect()
            }),
        };
        if result.weights.is_empty() {
            return Ok(result);
        }
        if result.weights.len() != 21 {
            return Err("CAS morph requires original21 zones".into());
        }
        const CLASS: u64 = 0x7f47_ca62_f410_0f41;
        let vault = if skate3_female {
            crate::female_model::morph_vault()?
        } else {
            crate::attribute_runtime::AttributeRuntimeVault::try_load_mounted(
                mounts, "data/db/skater.vlt", &[CLASS],
            ).map_err(|error| error.to_string())?
        };
        // The retail Size row points at a morph zone. Read it from the same
        // vault as Edit Skater, including the male default and end stops.
        let male = custom.is_some_and(|c| c.is_male);
        let size_zone = if !skate3_female {
            let key = crate::ui::edit_skater::EditSkaterOption::BodyShapeSize.morph_key().unwrap();
            let row = vault.instance(CLASS, key);
            row.try_cached_layout_field(8, 4)?
                .and_then(|data| data.bytes().try_into().ok()).map(u32::from_be_bytes)
        } else { None };
        let mut exact = false;
        for key in vault.collections_sorted(CLASS)? {
            let instance = vault.instance(CLASS, key);
            let Some(data) = instance.try_cached_layout_field(4, 4)? else {
                continue;
            };
            let zone = u32::from_be_bytes(data.bytes().try_into()?) as usize;
            if let Some(size_index) = size_zone.filter(|&i| i < 21)
                && (zone == size_index as usize || (zone > 20 && !exact)) {
                exact = zone < 21;
                let mut range = [0., 1., 0.];
                let offsets = if male { [12,16,20] } else { [24,28,32] };
                for (offset, value) in offsets.into_iter().zip(&mut range) {
                    if let Some(field) = instance.try_cached_layout_field(offset,4)? {
                        *value = f32::from_be_bytes(field.bytes().try_into()?);
                    }
                }
                let [low,high,neutral] = range;
                let size = result.weights[size_index as usize];
                if !male && exact && low.is_finite() && neutral.is_finite() && low < neutral && neutral <= high {
                    result.slim_fit = Some(Driver::Slim { size: size_index as usize, low, neutral });
                } else if male && size.is_finite() && low <= neutral && neutral <= high && high > low {
                    // Preserve the slim end and normalize the positive travel
                    // separately, since the neutral Size is below midpoint.
                    let extent = if size > neutral { 2. * (high - neutral) } else { high - low };
                    result.waist_size = (size.clamp(low,high)-neutral)/extent.max(f32::EPSILON);
                    if std::env::var_os("SKATE2_TRACE_CHAINS").is_some() {
                        eprintln!("Body Size {size_index}: {size} in {range:?}, fit {}", result.waist_size);
                    }
                }
            }
            if zone < 21 {
                if let Some(text) = instance.try_cached_layout_text(0)? {
                    result.keywords[zone] = std::str::from_utf8(text.bytes())?
                        .trim_end_matches('\0')
                        .to_owned();
                }
            }
        }
        Ok(result)
    }
    pub(crate) fn apply(
        &self, arena: &Arena, resources: &mut [Vec<u8>; 5], retain: bool,
    ) -> Result<MorphMeshes> {
        if self.weights.is_empty() {
            return Ok(BTreeMap::new());
        }
        let mut retained = BTreeMap::new();
        let mut visited = std::collections::BTreeSet::new();
        for entry in arena
            .dictionary
            .iter()
            .filter(|e| e.type_id == render::R_OPTI_MESH_DATA_TYPE_ID)
        {
            let raw = arena
                .object_bytes(resources, entry)
                .ok_or("CAS optimized mesh bytes")?;
            let mesh = OptimizedRenderMeshData::parse(raw)?;
            if mesh.blend_shapes.is_empty() {
                continue;
            }
            if !self.skate3_female && mesh.blend_shapes.len() > 21 {
                return Err("CAS blend targets exceed21".into());
            }
            let mut ordered = Vec::new();
            for target in &mesh.blend_shapes {
                let bytes = raw
                    .get(target.name_offset as usize..)
                    .ok_or("CAS target name offset")?;
                let end = bytes
                    .iter()
                    .position(|b| *b == 0)
                    .ok_or("CAS target name terminator")?;
                let mut name = std::str::from_utf8(&bytes[..end])?;
                if name.starts_with("global_fat") {
                    name = "fat";
                }
                let Some(zone) = self.keywords.iter().position(|prefix| !prefix.is_empty() && name.starts_with(prefix)) else {
                    if crate::skate3::linked().is_some() {
                        // Sort after every native target. This synthetic priority
                        // must never shift the contiguous retail multipliers.
                        if self.slim_fit.is_some() && name.starts_with("thin_") {
                            ordered.push((self.keywords.len(), target.blend_shape));
                            continue;
                        }
                        crate::skate3::note_unmatched_morph(name);
                        continue;
                    }
                    return Err(format!("unknown original CAS morph target {name}").into());
                };
                ordered.push((zone, target.blend_shape));
            }
            ordered.sort_by_key(|(zone, _)| *zone);
            if ordered.windows(2).any(|p| p[0].0 == p[1].0) {
                return Err("duplicate CAS target priority".into());
            }
            let source = stream(
                arena,
                resources,
                mesh.vertex_descriptor.ok_or("CAS vertex descriptor")?,
                mesh.mesh_helper.ok_or("CAS mesh helper")?,
            )?;
            if !visited.insert(source.data.0) {
                continue;
            }
            let destination =
                object_entry(arena, source.data, render::GPU_BUFFER_RESOURCE_TYPE_ID)?;
            let mut output = arena
                .object_bytes(resources, destination)
                .ok_or("CAS source stream")?
                .to_vec();
            if source.stride == 0 || source.size % source.stride != 0 {
                return Err("CAS morph stream remainder".into());
            }
            if source.size > output.len() {
                return Err("CAS source stream outside resource".into());
            }
            let count = source.size / source.stride;
            let mut targets = Vec::new();
            for (index, (zone, id)) in ordered.iter().enumerate() {
                // Skate 2's original sorted buffers consume contiguous multipliers.
                // Skate 3 parts each expose a subset of the 19 named settings; use the
                // selected model's authored index even when earlier targets are absent.
                let driver = if *zone == self.keywords.len() {
                    self.slim_fit.ok_or("missing imported slim fit")?
                } else {
                    Driver::Direct(if self.skate3_female { *zone } else { index })
                };
                let blend = RenderBlendShapeData::parse(object(
                    arena,
                    resources,
                    *id,
                    render::R_BLEND_SHAPE_DATA_TYPE_ID,
                )?)?;
                let target = stream(arena, resources, blend.vertex_descriptor, blend.mesh_helper)?;
                let bytes = object(
                    arena,
                    resources,
                    target.data,
                    render::GPU_BUFFER_RESOURCE_TYPE_ID,
                )?;
                if target.stride == 0 || target.size % target.stride != 0 {
                    return Err("CAS target stream remainder".into());
                }
                if target.size > bytes.len() {
                    return Err("CAS target stream outside resource".into());
                }
                if target.size / target.stride < count {
                    return Err("CAS target shorter than source".into());
                }
                let weight = driver.weight(self.weights[driver.slot()]);
                targets.push((driver, weight, target, bytes));
            }
            if retain && !targets.is_empty() {
                let base = output.chunks_exact(source.stride).take(count).map(read_position)
                    .collect::<Result<Vec<_>>>()?;
                let deltas = targets.iter().map(|(driver, _, target, bytes)| {
                    let positions = bytes.chunks_exact(target.stride).take(count).map(read_position)
                        .collect::<Result<Vec<_>>>()?;
                    Ok((*driver, positions))
                }).collect::<Result<Vec<_>>>()?;
                retained.insert(source.data.0, Arc::new(MorphPositions { base, targets: deltas }));
            }
            for vertex in 0..count {
                let offset = vertex * source.stride;
                let mut position = read_position(&output[offset..])?;
                let mut normal = read_normal(&output[offset + source.normal..])?;
                for &(_, weight, ref target, bytes) in &targets {
                    if f64::from(weight) <= 0.001 {
                        continue;
                    }
                    let start = vertex * target.stride;
                    let delta = read_position(&bytes[start..])?;
                    let n = read_normal(&bytes[start + target.normal..])?;
                    for lane in 0..3 {
                        position[lane] = delta[lane].mul_add(weight, position[lane]);
                        normal[lane] = n[lane].mul_add(weight, normal[lane]);
                    }
                }
                for lane in 0..3 {
                    output[offset + lane * 2..offset + lane * 2 + 2]
                        .copy_from_slice(&pack_position(position[lane])?.to_be_bytes());
                }
                use crate::reckoning_numeric::{HostReckoningNumeric, ReckoningNumeric};
                let mut numeric = HostReckoningNumeric;
                let v = [normal[0], normal[1], normal[2], 0.];
                let square = numeric.dot3(v, v)?;
                if square <= 0. {
                    return Err("CAS morph zero normal".into());
                }
                let inverse = crate::simulation_drive_jacobian::refine_drive_reciprocal_sqrt(
                    square,
                    numeric.reciprocal_sqrt_estimate(square)?,
                );
                let n = normal.map(|v| v * inverse);
                let x = (n[0] * 1023.) as i32 as u32 & 0x7ff;
                let y = (n[1] * 1023.) as i32 as u32 & 0x7ff;
                let z = (n[2] * 511.) as i32 as u32;
                output[offset + source.normal..offset + source.normal + 4]
                    .copy_from_slice(&(((z << 11) | y) << 11 | x).to_be_bytes());
            }
            resources[destination.resource_index][destination.object_range.clone()]
                .copy_from_slice(&output);
        }
        let mut meshes = BTreeMap::new();
        if !retained.is_empty() {
            // Several render meshes can draw ranges of the same baked stream.
            for (index, entry) in arena.dictionary.iter().enumerate()
                .filter(|(_, entry)| entry.type_id == render::R_OPTI_MESH_DATA_TYPE_ID)
            {
                let data = arena.object_bytes(resources, entry).ok_or("CAS optimized mesh bytes")?;
                let mesh = OptimizedRenderMeshData::parse(data)?;
                let Some(helper) = mesh.mesh_helper else { continue };
                let helper = MeshHelper::parse(object(arena, resources, helper, render::MESH_HELPER_TYPE_ID)?)?;
                let Some(&buffer) = helper.vertex_buffers.first() else { continue };
                let source = VertexBuffer::parse(object(arena, resources, buffer, render::VERTEX_BUFFER_TYPE_ID)?)?;
                if let Some(positions) = retained.get(&source.data.0) {
                    meshes.insert(u32::try_from(index)?, Arc::clone(positions));
                }
            }
        }
        Ok(meshes)
    }
}

fn pack_position(position: f32) -> Result<i16> {
    let value = (position * 32767.).floor();
    if !value.is_finite()
        || f64::from(value) < f64::from(i32::MIN)
        || f64::from(value) > f64::from(i32::MAX)
    {
        return Err("CAS morph position fctiwz exceptional result".into());
    }
    Ok(value as i32 as i16)
}

struct Stream {
    data: ObjectId,
    stride: usize,
    normal: usize,
    size: usize,
}
fn stream(
    arena: &Arena,
    resources: &[Vec<u8>; 5],
    descriptor: ObjectId,
    helper: ObjectId,
) -> Result<Stream> {
    let descriptor = VertexDescriptor::parse(object(
        arena,
        resources,
        descriptor,
        render::VERTEX_DESCRIPTOR_TYPE_ID,
    )?)?;
    let helper = MeshHelper::parse(object(
        arena,
        resources,
        helper,
        render::MESH_HELPER_TYPE_ID,
    )?)?;
    let position = descriptor.position_element().ok_or("CAS morph position")?;
    let normal = descriptor
        .elements
        .iter()
        .find(|e| e.usage == 3 && e.usage_index == 0)
        .ok_or("CAS morph normal")?;
    if position.stream != 0
        || normal.stream != 0
        || position.offset != 0
        || position.format != render::VERTEX_FORMAT_SHORT4N
        || normal.format != render::VERTEX_FORMAT_HEND3N
    {
        return Err("CAS Morph_VMX requires source SHORT4N and HEND3N stream0".into());
    }
    let stride = *descriptor.stream_strides()?.get(&0).ok_or("CAS stride")? as usize;
    let buffer = VertexBuffer::parse(object(
        arena,
        resources,
        *helper.vertex_buffers.first().ok_or("CAS stream0")?,
        render::VERTEX_BUFFER_TYPE_ID,
    )?)?;
    Ok(Stream {
        data: buffer.data,
        stride,
        normal: normal.offset as usize,
        size: buffer.buffer_size as usize,
    })
}
fn object_entry(arena: &Arena, id: ObjectId, kind: u32) -> Result<&DictionaryEntry> {
    let entry = arena.local_entry(id).ok_or("CAS resource object absent")?;
    if entry.type_id != kind {
        return Err("CAS resource type mismatch".into());
    }
    Ok(entry)
}
fn object<'a>(
    arena: &Arena,
    resources: &'a [Vec<u8>; 5],
    id: ObjectId,
    kind: u32,
) -> Result<&'a [u8]> {
    arena
        .object_bytes(resources, object_entry(arena, id, kind)?)
        .ok_or_else(|| "CAS resource range".into())
}
fn read_position(bytes: &[u8]) -> Result<[f32; 3]> {
    if bytes.len() < 8 {
        return Err("CAS short position".into());
    }
    Ok(std::array::from_fn(|i| {
        f32::from(i16::from_be_bytes([bytes[i * 2], bytes[i * 2 + 1]])) * (1. / 32767.)
    }))
}
fn read_normal(bytes: &[u8]) -> Result<[f32; 3]> {
    let bits = u32::from_be_bytes(bytes.get(..4).ok_or("CAS short normal")?.try_into()?);
    Ok([
        ((bits << 21) as i32 >> 21) as f32 * (1. / 1023.),
        ((bits << 10) as i32 >> 21) as f32 * (1. / 1023.),
        (bits as i32 >> 22) as f32 * (1. / 511.),
    ])
}
