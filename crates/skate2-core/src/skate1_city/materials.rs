//! Bind the converted city's channels to the native renderer.
use crate::presentation::{PresentationArena, PresentationMaterialValue};
use skate2_formats::{
    material::{MaterialChannel, MaterialChannelValue, RenderMaterialData},
    render::{NativeMeshGeometry, NativeVertexAttribute, NativeVertexAttributeValues,
        VERTEX_FORMAT_FLOAT2, VERTEX_FORMAT_FLOAT3, VertexSemantic},
};
use std::{collections::BTreeMap, sync::OnceLock};

static DETAIL_SCALES: OnceLock<BTreeMap<(u64, u64), f32>> = OnceLock::new();

pub(super) fn load_detail_normals(archive: &skate2_formats::mount::MountedBig) {
    let Ok(bytes) = archive.read_path(r"data\skate1\detail_normals.bin") else { return };
    if bytes.len() % 20 != 0 { return; }
    let scales = bytes.chunks_exact(20).filter_map(|row| {
        let primary = u64::from_le_bytes(row[..8].try_into().ok()?);
        let detail = u64::from_le_bytes(row[8..16].try_into().ok()?);
        let scale = f32::from_le_bytes(row[16..20].try_into().ok()?);
        (scale.is_finite() && scale > 0.0).then_some(((primary, detail), scale))
    }).collect::<BTreeMap<_,_>>();
    if std::env::var_os("SKATE2_TRACE_SKATE1_CITY").is_some() {
        eprintln!("Skate 1 San Vanelona: loaded {} native material detail bindings", scales.len());
    }
    let _ = DETAIL_SCALES.set(scales);
}

const DIFFUSE_NAMES: [&str; 6] = [
    "skate1Diffuse",
    "skate1TreeDiffuse",
    "skate1AdditiveDiffuse",
    "skate1SignalDiffuse",
    "skate1SkyDiffuse",
    "skate1ProxyDiffuse",
];

pub(super) fn alias(output: &mut Vec<MaterialChannel>, input: &MaterialChannel, shader_input: &str) {
    let mut channel = input.clone();
    channel.shader_input = shader_input.to_owned();
    output.push(channel);
}

pub(crate) fn adapt(decoded: &mut RenderMaterialData) {
    if super::destinations().is_empty() || !decoded.channels.iter().any(|channel| {
        DIFFUSE_NAMES.contains(&channel.shader_input.as_str()) || channel.shader_input == "skate1Lightmap"
    }) {
        return;
    }

    let mut channels = Vec::with_capacity(decoded.channels.len());
    for material in &mut decoded.materials {
        let first = material.first_channel_index;
        let originals = &decoded.channels[first..first + material.channel_count];
        let find = |name: &str| originals.iter().rev().find(|channel| channel.shader_input == name);
        material.first_channel_index = channels.len();
        channels.extend_from_slice(originals);

        if let Some(diffuse) = originals.iter().rev().find(|channel| {
            DIFFUSE_NAMES.contains(&channel.shader_input.as_str())
        }) {
            if originals.get(1).is_some_and(|channel| {
                matches!(&channel.value, MaterialChannelValue::Raster { stream_name, .. }
                    if stream_name == "incandescent.incandescentzbias")
            }) {
                alias(&mut channels, diffuse, "skate1Decal");
            }
            alias(&mut channels, diffuse, "diffuse");
            let lightmap = find("skate1Lightmap");
            if find("lightmap").is_none() {
                alias(&mut channels, lightmap.unwrap_or(diffuse), "lightmap");
            }
            if let Some(lightmap) = lightmap {
                super::glass::channels(&mut channels, originals, diffuse, lightmap);
            }
            let is_raster = |channel: &&MaterialChannel| {
                matches!(channel.value, MaterialChannelValue::Raster { guid, .. } if guid != 0)
            };
            let decal = find("decal").filter(is_raster);
            let opacity = find("alpha").filter(is_raster);
            if find("chromaticity").is_none() {
                if let (None, None, Some(detail)) = (decal, opacity, find("detail").filter(is_raster))
                    && let (MaterialChannelValue::Raster { guid: primary, .. },
                        MaterialChannelValue::Raster { guid: detail_id, .. }) = (&diffuse.value, &detail.value)
                    && diffuse.shader_input == "skate1Diffuse" && lightmap.is_some()
                    && let Some(&scale) = DETAIL_SCALES.get().and_then(|scales| scales.get(&(*primary,*detail_id)))
                {
                    alias(&mut channels, detail, "chromaticity");
                    channels.push(MaterialChannel { shader_input: "skate1DetailScale".into(),
                        flags: 0, image_channel: 0, value: MaterialChannelValue::ScalarConstant([scale,0.,0.,0.]) });
                    material.channel_count = channels.len() - material.first_channel_index;
                    continue;
                }
                let colour = opacity.or(decal).or(lightmap).unwrap_or(diffuse);
                alias(&mut channels, colour, "chromaticity");
                if let Some(opacity) = opacity {
                    alias(&mut channels, opacity, "skate1OpacityBound");
                }
            }
            if diffuse.shader_input == "skate1SkyDiffuse" {
                for name in ["detail", "specular"] {
                    if find(name).is_none() { alias(&mut channels, diffuse, name); }
                }
            }
        } else if let Some(lightmap) = find("skate1Lightmap") && originals.iter().any(|channel| {
            matches!(&channel.value, MaterialChannelValue::Raster { stream_name, .. } if stream_name == "water.default")
        }) {
            // The converted water keeps its native diffuse slot. Restore the
            // renamed bake for the host water shader as well as the city passes.
            if find("lightmap").is_none() { alias(&mut channels, lightmap, "lightmap"); }
            if find("chromaticity").is_none() { alias(&mut channels, lightmap, "chromaticity"); }
        }
        material.channel_count = channels.len() - material.first_channel_index;
    }
    decoded.channels = channels;
}

/// The ASI joined the converted signal's decal coordinates to TEXCOORD0,
/// which the Skate 2 decal shader reads as two UV pairs.
pub(crate) fn prepare_signal_geometry(geometry: &mut NativeMeshGeometry) {
    let base = geometry.attributes.iter().position(|attribute| attribute.semantic == VertexSemantic::TextureCoordinate(0));
    let decal = geometry.attributes.iter().find(|attribute| attribute.semantic == VertexSemantic::TextureCoordinate(2));
    let (Some(base), Some(decal)) = (base, decal) else { return };
    let (NativeVertexAttributeValues::Float2(base_uv), NativeVertexAttributeValues::Float2(decal_uv)) =
        (&geometry.attributes[base].values, &decal.values) else { return };
    if base_uv.len() == decal_uv.len() {
        let joined = base_uv.iter().zip(decal_uv).map(|(&[u, v], &[s, t])| [u, v, s, t]).collect();
        geometry.attributes[base].values = NativeVertexAttributeValues::Float4(joined);
    }
}

/// The city's converter identifies occluder materials by their effect name.
/// Keep pure occluders on the existing OccTest entity path and remove only
/// the occluder meshes from mixed models, preserving island order.
pub(crate) fn hide_occlusion_geometry(arena: &mut PresentationArena) {
    let hidden = |index: usize| {
        matches!(arena.materials.get(index).and_then(|material| material.channels.get(1))
            .map(|channel| &channel.value),
            Some(PresentationMaterialValue::Raster { stream_name, .. }) if stream_name == "skate1occlusion.default")
    };
    if !(0..arena.materials.len()).any(hidden) {
        return;
    }
    let mut models_hidden = 0;
    let mut meshes_removed = 0;
    for model in &mut arena.models {
        let keeps = |mesh: &crate::presentation::PresentationModelMesh| {
            !mesh.material.is_some_and(hidden)
        };
        if model.meshes.iter().all(keeps) {
            continue;
        }
        if model.meshes.iter().any(keeps) {
            let keep: Vec<_> = model.meshes.iter().map(keeps).collect();
            retain_islands(&mut model.island_bounding_boxes, &keep);
            retain_islands(&mut model.island_areas, &keep);
            retain_islands(&mut model.meshes, &keep);
            meshes_removed += keep.len() - model.meshes.len();
        } else {
            let name = "testCube1_1000".into();
            if let Some(first) = model.bone_names.first_mut() {
                *first = name;
            } else {
                model.bone_names.push(name);
            }
            models_hidden += 1;
        }
    }
    if (models_hidden > 0 || meshes_removed > 0)
        && std::env::var_os("SKATE2_TRACE_SKATE1_CITY").is_some()
    {
        eprintln!("Skate 1 San Vanelona: hid {models_hidden} occlusion models and {meshes_removed} occlusion meshes");
    }
}

fn retain_islands<T>(entries: &mut Vec<T>, keep: &[bool]) {
    if entries.len() == keep.len() {
        let mut flags = keep.iter().copied();
        entries.retain(|_| flags.next().expect("one flag per entry"));
    }
}

pub(crate) fn prepare_vehicle_geometry(geometry: &mut NativeMeshGeometry) {
    if !geometry.attributes.iter().any(|attr| attr.semantic == VertexSemantic::TextureCoordinate(1)) {
        // Skate uses a separate light lookup. An inert selector keeps the
        // authored diffuse UVs on meshes without Skate 2's light atlas.
        geometry.attributes.push(NativeVertexAttribute {
            semantic: VertexSemantic::TextureCoordinate(1), original_format: VERTEX_FORMAT_FLOAT2,
            values: NativeVertexAttributeValues::Float2(vec![[0., 0.]; geometry.positions.len()]),
        });
    }
    let tangent = VertexSemantic::Tangent(0);
    let binormal = VertexSemantic::Other { usage: 7, index: 0 };
    if geometry.attributes.iter().any(|attr| attr.semantic == tangent)
        && geometry.attributes.iter().any(|attr| attr.semantic == binormal) { return; }
    let normal = geometry.attributes.iter().find_map(|attr| match &attr.values {
        NativeVertexAttributeValues::Float3(values) if attr.semantic == VertexSemantic::Normal(0) => Some(values.as_slice()),
        _ => None,
    });
    let (tangents, binormals): (Vec<_>, Vec<_>) = (0..geometry.positions.len()).map(|index| {
        let normal = normal.and_then(|values| values.get(index)).copied().unwrap_or([0., 1., 0.]);
        let axis = if normal[1].abs() > 0.9 { [1., 0., 0.] } else { [0., 1., 0.] };
        let tangent = cross(axis, normal);
        let length = tangent.iter().map(|value| value * value).sum::<f32>().sqrt();
        let tangent = if length > 1e-5 { tangent.map(|value| value / length) } else { [1., 0., 0.] };
        (tangent, cross(normal, tangent))
    }).unzip();
    geometry.attributes.retain(|attribute| attribute.semantic != tangent && attribute.semantic != binormal);
    for (semantic, values) in [(tangent, tangents), (binormal, binormals)] {
        geometry.attributes.push(NativeVertexAttribute {
            semantic, original_format: VERTEX_FORMAT_FLOAT3, values: NativeVertexAttributeValues::Float3(values),
        });
    }
}

pub(super) fn cross([x, y, z]: [f32; 3], [a, b, c]: [f32; 3]) -> [f32; 3] {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}


pub(crate) fn vehicle(channels: &[crate::presentation::PresentationMaterialChannel]) -> bool {
    channels.iter().any(|channel| matches!(channel.value,
        crate::presentation::PresentationMaterialValue::Raster { guid, .. } if guid >> 48 == 0xa514))
}
