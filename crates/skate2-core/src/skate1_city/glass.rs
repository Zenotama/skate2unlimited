//! Native Financial District glass through the stock cube-capable pass.
use super::materials;
use skate2_formats::{
    material::{MaterialChannel, MaterialChannelValue},
    render::{
        NativeMeshGeometry, NativeVertexAttribute, NativeVertexAttributeValues,
        VERTEX_FORMAT_FLOAT3, VERTEX_FORMAT_FLOAT16_4, VertexSemantic,
    },
};

pub(crate) const MARKER: &str = "skate1FinancialGlass";

pub(super) fn channels(
    output: &mut Vec<MaterialChannel>,
    originals: &[MaterialChannel],
    diffuse: &MaterialChannel,
    lightmap: &MaterialChannel,
) {
    let raster =
        |name| {
            originals.iter().rev().find(|channel| channel.shader_input == name
        && matches!(channel.value, MaterialChannelValue::Raster { guid, .. } if guid != 0))
        };
    let named = |channel: &MaterialChannel, candidate: &str| matches!(&channel.value, MaterialChannelValue::Raster { stream_name, .. } if stream_name.contains(candidate));
    if diffuse.shader_input != "skate1Diffuse"
        || !(named(diffuse, "glass") || named(diffuse, "window"))
        || !raster("environment").is_some_and(|cube| named(cube, "financial_cubemap"))
        || raster("specular").is_none()
        || raster("decal2").is_some()
        || raster("alpha").is_some()
    {
        return;
    }
    let normal = raster("normal");
    let decal = raster("decal");
    for name in ["detail", "macrooverlay"] {
        if raster(name).is_none() {
            // The city branch does not sample the stock detail/macro textures.
            materials::alias(output, diffuse, name);
        }
    }
    materials::alias(output, lightmap, MARKER);
    for (name, value) in [
        ("macroOverlayUVScale", 1.),
        ("detailNormalUVScale", 1.),
        ("macroOverlayOpacity", 0.),
    ] {
        output.push(MaterialChannel {
            shader_input: name.into(),
            flags: 0,
            image_channel: 0,
            value: MaterialChannelValue::ScalarConstant([value, 0., 0., 0.]),
        });
    }
    if normal.is_none() {
        materials::alias(output, diffuse, "normal");
        materials::alias(output, lightmap, "skate1GlassSimple");
    }
    if decal.is_some() {
        materials::alias(output, lightmap, "skate1GlassDecal");
    }
}

pub(crate) fn prepare_geometry(geometry: &mut NativeMeshGeometry, decal: bool) -> Option<bool> {
    use NativeVertexAttributeValues::{Float2, Float3, Float4};
    let count = geometry.positions.len();
    let read = |semantic| {
        geometry
            .attributes
            .iter()
            .position(|attribute| attribute.semantic == semantic)
    };
    let lm_slot = read(VertexSemantic::TextureCoordinate(1))?;
    let normals = read(VertexSemantic::Normal(0))
        .and_then(|index| match &geometry.attributes[index].values {
            Float3(data) => Some(data),
            _ => None,
        })
        .filter(|data| data.len() == count);
    let tangents = read(VertexSemantic::Tangent(0))
        .and_then(|index| match &geometry.attributes[index].values {
            Float3(data) => Some(data),
            _ => None,
        })
        .filter(|data| data.len() == count);
    let binormals = read(VertexSemantic::Other { usage: 7, index: 0 })
        .and_then(|index| match &geometry.attributes[index].values {
            Float3(data) => Some(data),
            _ => None,
        })
        .filter(|data| data.len() == count);
    let basis = tangents.zip(binormals);
    if normals.is_none() && basis.is_none() {
        return None;
    }
    let mut decal_ready = false;
    let uv_upgrade = if decal && let Some(slot) = read(VertexSemantic::TextureCoordinate(0)) {
        match &geometry.attributes[slot].values {
            Float4(_) => {
                decal_ready = true;
                None
            }
            Float2(primary) => read(VertexSemantic::TextureCoordinate(2))
                .and_then(|index| match &geometry.attributes[index].values {
                    Float2(data) => Some(data),
                    _ => None,
                })
                .filter(|data| data.len() == primary.len())
                .map(|secondary| {
                    decal_ready = true;
                    (
                        slot,
                        Float4(
                            primary
                                .iter()
                                .zip(secondary)
                                .map(|(uv, decal)| [uv[0], uv[1], decal[0], decal[1]])
                                .collect(),
                        ),
                    )
                }),
            _ => None,
        }
    } else {
        None
    };
    let lightmap_uv = match &geometry.attributes[lm_slot].values {
        Float2(uv) if uv.len() == count => uv,
        _ => return None,
    };
    let mut frame = Vec::with_capacity(count);
    let mut packed = Vec::with_capacity(count);
    for (index, &uv) in lightmap_uv.iter().enumerate() {
        // Skate's vertex program reconstructs the face orientation from the
        // two authored tangent-space axes on meshes without NORMAL0.
        let normal = if let Some(normals) = normals {
            normals[index]
        } else {
            let (tangent, binormal) = basis?;
            materials::cross(tangent[index], binormal[index])
        };
        let length = normal
            .into_iter()
            .map(|part| part * part)
            .sum::<f32>()
            .sqrt();
        let normal = normal.map(|part| part / length.max(f32::EPSILON));
        let axis = if normal[1].abs() > 0.9 {
            [1., 0., 0.]
        } else {
            [0., 1., 0.]
        };
        let tangent = tangents.map_or_else(|| materials::cross(axis, normal), |data| data[index]);
        let cross = materials::cross(normal, tangent);
        let sign = binormals.and_then(|data| data.get(index)).map_or(1.0, |b| {
            if cross.into_iter().zip(b).map(|(a, b)| a * b).sum::<f32>() < 0.0 {
                -1.0
            } else {
                1.0
            }
        });
        packed.push([
            uv[0].abs().max(0.000016) * sign,
            uv[1].abs().max(0.000016) * if normal[2] < 0.0 { -1.0 } else { 1.0 },
            normal[0],
            normal[1],
        ]);
        frame.push(tangent);
    }
    let tangent_slot = read(VertexSemantic::Tangent(0));
    if let Some((index, values)) = uv_upgrade {
        geometry.attributes[index].values = values;
        geometry.attributes[index].original_format = VERTEX_FORMAT_FLOAT16_4;
    }
    geometry.attributes[lm_slot].original_format = VERTEX_FORMAT_FLOAT16_4;
    geometry.attributes[lm_slot].values = Float4(packed);
    let attribute = NativeVertexAttribute {
        semantic: VertexSemantic::Tangent(0),
        original_format: VERTEX_FORMAT_FLOAT3,
        values: Float3(frame),
    };
    if let Some(index) = tangent_slot {
        geometry.attributes[index] = attribute;
    } else {
        geometry.attributes.push(attribute);
    }
    Some(decal_ready)
}
