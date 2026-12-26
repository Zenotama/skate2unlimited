//! Convert tRMeshData to the optimized mesh stream consumed by the stock PC renderer.
//! Vertex/index payloads, UVs, bone names and bind poses remain authored data.
use super::*;
use skate2_formats::{pegasus::ObjectId, render::*, rw4::Arena};
fn u(b: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_be_bytes(
        b.get(at..at + 4).ok_or("Skate 1 mesh word")?.try_into()?,
    ))
}
fn put(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_be_bytes())
}
fn object<'a>(a: &Arena, r: &'a [Vec<u8>; 5], id: ObjectId) -> Result<&'a [u8]> {
    a.object_bytes(r, a.local_entry(id).ok_or("Skate 1 local link")?)
        .ok_or("Skate 1 object bounds".into())
}

/// Target families for Skate 1 geometry. The school export identifies
/// the environment family; the original material identifies cutouts and blends.
fn city_material_family(source: &str) -> &str {
    let source = source.strip_prefix("model_").unwrap_or(source);
    source
        .strip_prefix('p')
        .and_then(|rest| rest.split_at_checked(2))
        .filter(|(palette, _)| palette.bytes().all(|byte| byte.is_ascii_digit()))
        .map_or(source, |(_, family)| family)
}

fn rgb_world_material(source: &str) -> &'static str {
    // The retail .fxml uses "stencil" for the stencil write. Its blend and
    // alpha-test states still come from the individual effect.
    match city_material_family(source) {
        "sky" => "sky.default",
        "occlusion" => "skate1occlusion.default",
        "diffusezclip" => "proxyworld.default",
        "watermap" => "water.default",
        "trafficlight_1" => "trafficlight.one",
        "trafficlight_2" => "trafficlight.two",
        "decalmap" | "decalincandescentmap" | "decalparallaxmap" => {
            "incandescent.incandescentzbias"
        }
        "tree" | "stenciltree" | "transparentlightmap" => "environmentsimple.alphatest",
        "incandescent" => "incandescent.default",
        source
            if source.contains("transmap")
                || source.contains("transparent")
                || source.contains("glare")
                || source == "sun" =>
        {
            "incandescent.transparent"
        }
        _ => "environmentsimple.default",
    }
}

pub fn convert(bytes: &[u8], target: &skate1_rig::Target, component: &str) -> Result<Vec<u8>> {
    let hair = component == "Hair";
    let pedestrian = component == "Pedestrian";
    let city = component == "WorldLightmap";
    let world = component == "World" || city;
    let mut r = Arena::split_file_resources(bytes)?;
    let a = Arena::parse(&r)?;
    let mut updates = Vec::new();
    if city {
        use super::skate1_navigation::{self, AI_PATH, NAV_MESH, NAV_MESH_2};
        let has_nav = a.dictionary.iter().any(|entry| entry.type_id == NAV_MESH);
        for (index, entry) in a.dictionary.iter().enumerate() {
            let kind = entry.type_id;
            let object = || a.object_bytes(&r, entry).ok_or("Skate 1 navigation bounds");
            match kind {
                0x00eb000f => {
                    let mut layer = object()?.to_vec();
                    // Leave the original layer number intact and use a separate palette namespace.
                    put(&mut layer, 12, u32::from_be_bytes(*b"S1LY"));
                    updates.push((index, layer, kind));
                }
                AI_PATH => {
                    updates.push((index, skate1_navigation::ambient_paths(object()?)?, kind))
                }
                NAV_MESH => {
                    updates.push((index, skate1_navigation::nav_mesh(object()?)?, NAV_MESH_2))
                }
                skate2_formats::pegasus::TABLE_OF_CONTENTS_TYPE_ID if has_nav => {
                    let mut toc = object()?.to_vec();
                    let rows = u(&toc, 4)? as usize;
                    let types = u(&toc, 16)? as usize;
                    for i in 0..u(&toc, 0)? as usize {
                        let at = rows + i * 24 + 16;
                        if u(&toc, at)? == NAV_MESH {
                            put(&mut toc, at, NAV_MESH_2);
                        }
                    }
                    for i in 0..u(&toc, 12)? as usize {
                        let at = types + i * 8;
                        if u(&toc, at)? == NAV_MESH {
                            put(&mut toc, at, NAV_MESH_2);
                        }
                    }
                    updates.push((index, toc, kind));
                }
                _ => {}
            }
        }
    }
    for (i, e) in a
        .dictionary
        .iter()
        .enumerate()
        .filter(|(_, e)| e.type_id == skate2_formats::material::R_MATERIAL_DATA_TYPE_ID)
    {
        let b = a.object_bytes(&r, e).ok_or("Skate 1 material")?;
        let n = u(b, 4)? as usize;
        let co = u(b, 12)? as usize;
        let so = u(b, 16)? as usize;
        let mut out = b[..co].to_vec();
        for j in 0..n {
            let old = b
                .get(co + j * 24..co + (j + 1) * 24)
                .ok_or("Skate 1 channel bounds")?;
            let mut c = vec![0u8; 32];
            put(&mut c, 0, u(old, 0)? + (n * 8) as u32);
            c[4..8].copy_from_slice(&old[20..24]);
            if u16::from_be_bytes(old[20..22].try_into()?) & 2 != 0 {
                c[16..32].copy_from_slice(&old[4..20])
            } else {
                c[16..24].copy_from_slice(&old[8..16]);
                let stream = u(old, 4)?;
                put(
                    &mut c,
                    24,
                    if stream == 0 {
                        0
                    } else {
                        stream + (n * 8) as u32
                    },
                );
                c[28..32].copy_from_slice(&old[16..20]);
            }
            out.extend(c);
        }
        out.extend(b.get(co + n * 24..).ok_or("Skate 1 strings")?);
        put(&mut out, 16, (so + n * 8) as u32);
        let material_count = u(b, 0)? as usize;
        let material_at = u(b, 8)? as usize;
        for j in 0..material_count {
            let at = material_at + j * 12 + 8;
            let old = u(b, at)? as usize;
            if old < co || (old - co) % 24 != 0 {
                return Err("S1 material channel pointer".into());
            }
            put(&mut out, at, (co + (old - co) / 24 * 32) as u32);
        }
        let parsed = skate2_formats::material::RenderMaterialData::parse(&out)?;
        for (j, c) in parsed
            .channels
            .iter()
            .enumerate()
            .filter(|(_, c)| c.shader_input == "AttribulatorMaterialName")
        {
            let skate2_formats::material::MaterialChannelValue::Raster { stream_name, .. } =
                &c.value
            else {
                return Err("Skate 1 material class must be a string".into());
            };
            let name = if city {
                rgb_world_material(stream_name)
            } else if world {
                // Legacy model_* names have no AttribSys class/variant separator. The
                // renderer otherwise silently substitutes S3's normal-mapped default,
                // whose vertex and lightmap layout is incompatible with these assets.
                // These native families accept the authored S1 UV streams directly.
                if stream_name == "model_sky" {
                    "sky.default"
                } else if stream_name == "model_diffusezclip" || stream_name.contains("occlusion") {
                    "proxyworld.default"
                } else if stream_name.contains("tree")
                    || stream_name.contains("stencil")
                    || stream_name.contains("decal")
                {
                    "tree.default"
                } else if stream_name.contains("water") {
                    "water.default"
                } else {
                    "incandescent.default"
                }
            } else if component == "Vehicle" {
                if stream_name.contains("glass") {
                    "character.livingworld_vehicles_glass"
                } else {
                    "character.livingworld_vehicles"
                }
            } else if pedestrian && !stream_name.contains("hair") {
                let normal = parsed
                    .materials
                    .iter()
                    .filter(|m| {
                        (m.first_channel_index..m.first_channel_index + m.channel_count)
                            .contains(&j)
                    })
                    .any(|m| {
                        parsed.channels
                            [m.first_channel_index..m.first_channel_index + m.channel_count]
                            .iter()
                            .any(|channel| channel.shader_input == "normal")
                    });
                if normal {
                    "character.livingworld_pedestrians_stamp"
                } else {
                    "character.livingworld_pedestrians"
                }
            } else if stream_name.contains("hair") {
                "character.default_hair"
            } else if stream_name.contains("skin") && !stream_name.contains("skinned") {
                "character.default_skin"
            } else if stream_name.contains("ropa") {
                "character.default_cloth"
            } else {
                "character.default_cloth"
            };
            let at = out.len() as u32;
            out.extend(name.as_bytes());
            out.push(0);
            put(&mut out, co + j * 32 + 24, at);
        }
        let mut city_diffuse = HashMap::new();
        if city {
            for material in &parsed.materials {
                let start = material.first_channel_index;
                let channels = &parsed.channels[start..start + material.channel_count];
                let shader = channels.iter().find_map(|channel| match &channel.value {
                    skate2_formats::material::MaterialChannelValue::Raster {
                        stream_name, ..
                    } if channel.shader_input == "AttribulatorMaterialName" => {
                        Some(stream_name.as_str())
                    }
                    _ => None,
                });
                let label = match shader.map(city_material_family) {
                    Some("sky") => "skate1SkyDiffuse",
                    Some("diffusezclip") => "skate1ProxyDiffuse",
                    Some("tree" | "stenciltree") => "skate1TreeDiffuse",
                    Some("transparentincandescent" | "sun") => "skate1AdditiveDiffuse",
                    Some("watermap") => continue,
                    Some("trafficlight_1" | "trafficlight_2") => "skate1SignalDiffuse",
                    _ => "skate1Diffuse",
                };
                if let Some(index) = channels
                    .iter()
                    .position(|channel| channel.shader_input == "diffuse")
                {
                    city_diffuse.insert(start + index, label);
                }
            }
        }
        for (j, c) in parsed.channels.iter().enumerate() {
            let label = match c.shader_input.as_str() {
                "lightmap" if city => "skate1Lightmap",
                "diffuse" if city_diffuse.contains_key(&j) => city_diffuse[&j],
                "transparency" | "transparent" => "alpha",
                _ => continue,
            };
            let at = out.len() as u32;
            out.extend(label.as_bytes());
            out.push(0);
            put(&mut out, co + j * 32, at);
        }
        updates.push((i, out, e.type_id));
    }
    if world || component == "Vehicle" {
        for (i, e) in a
            .dictionary
            .iter()
            .enumerate()
            .filter(|(_, e)| e.type_id == 0x00080006)
        {
            let old = a.object_bytes(&r, e).ok_or("S1 collision allocation")?;
            let converted = skate1_collision::convert(old, e.object_range.start as u32)?;
            skate1_collision::validate(&converted)?;
            updates.push((i, converted, e.type_id));
        }
        for (i, e) in a
            .dictionary
            .iter()
            .enumerate()
            .filter(|(_, e)| e.type_id == skate2_formats::pegasus::C_MODEL_DATA_TYPE_ID)
        {
            let b = a.object_bytes(&r, e).ok_or("S1 collision model")?;
            let n = u(b, 4)?;
            if n == u32::MAX {
                continue;
            }
            let start = u(b, 8)? as usize;
            let mut out = b[..start].to_vec();
            for j in 0..n as usize {
                out.extend_from_slice(
                    b.get(start + j * 4..start + (j + 1) * 4)
                        .ok_or("S1 collision mesh table")?,
                );
                out.extend_from_slice(&[0; 4]);
            }
            out.extend_from_slice(&b[start + n as usize * 4..]);
            skate2_formats::pegasus::CollisionModelData::parse(&out)?;
            updates.push((i, out, e.type_id));
        }
    }
    // A single inverse-bind palette is shared by the whole dressed character.
    // Imported unused arm/face bones must never replace S2's matrices. Keep the
    // authored rest geometry and weights, but express every known bone in S2's rig.
    for (index, e) in a
        .dictionary
        .iter()
        .enumerate()
        .filter(|(_, e)| e.type_id == R_MODEL_DATA_TYPE_ID)
    {
        let b = a.object_bytes(&r, e).ok_or("S1 bind model")?;
        let m = RenderModelData::parse(b)?;
        let mut out = b.to_vec();
        if let Some(start) = m.inverse_bind_pose_offset {
            for (i, name) in m.bone_names.iter().enumerate() {
                let lower = name.to_ascii_lowercase();
                let bone = if pedestrian {
                    skate1_rig::pedestrian_bone(&lower, target)
                } else {
                    &lower
                };
                if let Some(matrix) = target.poses.get(bone) {
                    for (j, v) in matrix.iter().enumerate() {
                        put(&mut out, start as usize + i * 64 + j * 4, v.to_bits());
                    }
                    if bone != lower {
                        let pointer = m
                            .bone_name_table_offset
                            .ok_or("Pedestrian bone names absent")?
                            as usize
                            + i * 4;
                        let at = u(b, pointer)? as usize;
                        out[at..at + name.len()].fill(0);
                        out[at..at + bone.len()].copy_from_slice(bone.as_bytes());
                    }
                }
            }
        }
        if pedestrian
            && m.bone_names
                .iter()
                .any(|name| name.eq_ignore_ascii_case("hips"))
            && m.bone_names
                .iter()
                .any(|name| name.eq_ignore_ascii_case("lefthand"))
            && m.bone_names
                .iter()
                .any(|name| name.eq_ignore_ascii_case("righthand"))
        {
            complete_shared_pedestrian_bind(&mut out, target)?;
        }
        if out.len() == e.object_range.len() {
            r[e.resource_index][e.object_range.clone()].copy_from_slice(&out);
        } else {
            updates.push((index, out, e.type_id));
        }
    }
    // S1 RModels predate the per-draw bounds required by the PC world shadow
    // renderer. Conversion emits one draw per mesh, so preserve each mesh's
    // authored bound as its island rather than dropping world shadows.
    if world {
        for (i, e) in a
            .dictionary
            .iter()
            .enumerate()
            .filter(|(_, e)| e.type_id == R_MODEL_DATA_TYPE_ID)
        {
            let b = a.object_bytes(&r, e).ok_or("S1 world render model")?;
            let m = RenderModelData::parse(b)?;
            let mut out = b.to_vec();
            let start = out.len();
            for mesh in &m.meshes {
                let bound = object(&a, &r, mesh.mesh)?
                    .get(..32)
                    .ok_or("S1 world mesh bound")?;
                out.extend_from_slice(bound);
            }
            out[54..56].copy_from_slice(&u16::try_from(m.meshes.len())?.to_be_bytes());
            put(&mut out, 56, start as u32);
            put(&mut out, 60, 0);
            let parsed = RenderModelData::parse(&out)?;
            if parsed.island_bounding_boxes.len() != m.meshes.len() {
                return Err("S1 world island count".into());
            }
            updates.push((i, out, e.type_id));
        }
    }
    if hair {
        for (i, e) in a
            .dictionary
            .iter()
            .enumerate()
            .filter(|(_, e)| e.type_id == VERTEX_DESCRIPTOR_TYPE_ID)
        {
            let b = a.object_bytes(&r, e).ok_or("S1 hair declaration")?;
            let d = VertexDescriptor::parse(b)?;
            if !d
                .elements
                .iter()
                .any(|e| e.usage == VERTEX_USAGE_TEXTURE_COORDINATE && e.usage_index == 1)
            {
                if let Some(j) = d
                    .elements
                    .iter()
                    .position(|e| e.usage == VERTEX_USAGE_TEXTURE_COORDINATE && e.usage_index == 0)
                {
                    let end = 16 + d.elements.len() * 16;
                    let mut out = b[..end].to_vec();
                    let mut alias = b[16 + j * 16..32 + j * 16].to_vec();
                    alias[10] = 1;
                    out.extend(alias);
                    out.extend(&b[end..]);
                    out[8..10].copy_from_slice(&((d.elements.len() + 1) as u16).to_be_bytes());
                    updates.push((i, out, e.type_id));
                }
            }
        }
    }
    for e in a
        .dictionary
        .iter()
        .filter(|e| e.type_id == skate2_formats::pegasus::INSTANCE_DATA_TYPE_ID)
    {
        let mut out = a.object_bytes(&r, e).ok_or("Skate 1 instance")?.to_vec();
        let count = u(&out, 4)? as usize;
        let start = u(&out, 12)? as usize;
        for i in 0..count {
            let at = start + i * 160;
            let old = out
                .get(at..at + 160)
                .ok_or("Skate 1 instance extent")?
                .to_vec();
            out[at + 96..at + 128].copy_from_slice(&old[104..136]);
            out[at + 128..at + 136].copy_from_slice(&old[96..104]);
            out[at + 136..at + 140].copy_from_slice(&old[152..156]);
            out[at + 140..at + 156].copy_from_slice(&old[136..152]);
        }
        skate2_formats::pegasus::InstanceData::parse(&out)?;
        r[e.resource_index][e.object_range.clone()].copy_from_slice(&out);
    }
    let mut materials = HashMap::new();
    for e in a
        .dictionary
        .iter()
        .filter(|e| e.type_id == R_MODEL_DATA_TYPE_ID)
    {
        let m = RenderModelData::parse(a.object_bytes(&r, e).ok_or("Skate 1 model")?)?;
        for mesh in m.meshes {
            if let Some(mat) = mesh.material {
                materials.insert(mesh.mesh.entry_index(), mat.0);
            }
        }
    }
    let mut fitted = HashSet::new();
    for (i, e) in a
        .dictionary
        .iter()
        .enumerate()
        .filter(|(_, e)| e.type_id == R_MESH_DATA_TYPE_ID)
    {
        let b = a.object_bytes(&r, e).ok_or("Skate 1 mesh")?;
        let old = RenderMeshData::parse(b)?;
        let remap = if old.bone_matrix_count == 0 {
            Vec::new()
        } else {
            let ib = IndexBuffer::parse(object(&a, &r, old.remap_table)?)?;
            let indices = ib.decode_indices(object(&a, &r, ib.data)?)?;
            indices
                .into_iter()
                .take(old.bone_matrix_count as usize)
                .map(u16::try_from)
                .collect::<std::result::Result<Vec<_>, _>>()?
        };
        if remap.len() != old.bone_matrix_count as usize {
            return Err("Skate 1 bone palette extent".into());
        }
        let mut out = vec![0u8; 112 + remap.len() * 2];
        out[..32].copy_from_slice(&b[..32]);
        put(&mut out, 32, old.vertex_count);
        put(&mut out, 36, *materials.get(&(i as u32)).unwrap_or(&0));
        put(&mut out, 40, old.vertex_descriptor.0);
        put(&mut out, 44, old.mesh_helper.0);
        put(&mut out, 48, old.index_buffer.map_or(0, |v| v.0));
        put(&mut out, 52, old.vertex_buffer.map_or(0, |v| v.0));
        put(&mut out, 56, 1);
        put(&mut out, 68, 96);
        out[96..112].copy_from_slice(
            b.get(old.draw_parameters_offset as usize..old.draw_parameters_offset as usize + 16)
                .ok_or("Skate 1 draw range")?,
        );
        put(&mut out, 72, remap.len() as u32);
        if !remap.is_empty() {
            put(&mut out, 76, 112)
        }
        for (j, v) in remap.iter().enumerate() {
            out[112 + j * 2..114 + j * 2].copy_from_slice(&v.to_be_bytes())
        }
        // Morph data in the old vertex format is preserved in the source archive,
        // but not advertised as S2's unrelated named body-morph zones.
        let mesh = OptimizedRenderMeshData::parse(&out)?;
        let g = mesh.decode_geometry(&a, &r)?;
        if g.positions.is_empty() || g.indices.is_empty() {
            return Err("Skate 1 converted mesh has no geometry".into());
        }
        if matches!(component, "Hair" | "Hat" | "Glasses" | "OuterTorso") {
            let d = VertexDescriptor::parse(object(&a, &r, old.vertex_descriptor)?)?;
            let p = d.position_element().ok_or("S1 headwear position")?;
            let vb = VertexBuffer::parse(object(
                &a,
                &r,
                old.vertex_buffer.ok_or("S1 headwear buffer")?,
            )?)?;
            if p.stream != 0 || p.format != VERTEX_FORMAT_SHORT4N {
                return Err("Unexpected S1 headwear position encoding".into());
            }
            if fitted.insert(vb.data.entry_index()) {
                let e = a.local_entry(vb.data).ok_or("S1 headwear payload")?;
                let stride = d.stream_strides()?[&0] as usize;
                for v in 0..g.positions.len() {
                    let mut xyz = g.positions[v];
                    if component == "OuterTorso" {
                        if let Some(NativeVertexAttributeValues::Float3(normals)) = g
                            .attributes
                            .iter()
                            .find(|a| a.semantic == VertexSemantic::Normal(0))
                            .map(|a| &a.values)
                        {
                            xyz = target.fit_top(xyz, normals[v]);
                        }
                    } else if component == "Glasses" {
                        xyz[0] *= 1.04;
                        xyz[1] += 0.002;
                        // Keep the lenses in front of the eyes; extend the temples towards the ears.
                        if xyz[2] < 0.03 {
                            xyz[2] = 0.03 + (xyz[2] - 0.03) * 1.30;
                        }
                    } else {
                        // S2's default male cranial surface is wider and taller than S1's.
                        xyz[0] *= 1.075;
                        xyz[1] = 0.42 + (xyz[1] - 0.42) * 1.10 + 0.001;
                        xyz[2] = xyz[2] * 1.05 - 0.002;
                        if component == "Hat" {
                            // Empirical headwear fit, separate from hair. Lift the brim and lower
                            // the rear band around the crown rather than translating the whole cap.
                            // Eight degrees corrects the forward pitch visible on S2's seated head.
                            let (s, c) = (-8.0f32.to_radians()).sin_cos();
                            let y = xyz[1] - 0.49;
                            let z = xyz[2] + 0.002;
                            xyz[1] = 0.49 + c * y - s * z;
                            xyz[2] = -0.002 + s * y + c * z;
                        }
                    }
                    let at = e.object_range.start + v * stride + p.offset as usize;
                    for (j, value) in xyz.iter().enumerate() {
                        let q = (value.clamp(-1., 1.) * 32767.).round() as i16;
                        r[e.resource_index][at + j * 2..at + j * 2 + 2]
                            .copy_from_slice(&q.to_be_bytes());
                    }
                    if component == "Hat" {
                        // Rotate the complete tangent frame with the fitted surface.
                        let (s, c) = (-8.0f32.to_radians()).sin_cos();
                        for elem in d.elements.iter().filter(|e| {
                            e.stream == 0
                                && e.format == VERTEX_FORMAT_HEND3N
                                && matches!(e.usage, 3 | 6 | 7)
                        }) {
                            let at = e.object_range.start + v * stride + elem.offset as usize;
                            let packed = u(&r[e.resource_index], at)?;
                            let sign = |v: u32, bits: u32| {
                                let n = (v & ((1 << bits) - 1)) as i32;
                                ((n << (32 - bits)) >> (32 - bits)) as f32
                            };
                            let n = [
                                sign(packed, 11) / 1023.,
                                sign(packed >> 11, 11) / 1023.,
                                sign(packed >> 22, 10) / 511.,
                            ];
                            let n = [n[0], c * n[1] - s * n[2], s * n[1] + c * n[2]];
                            let q = |v: f32, k: f32, mask: u32| {
                                ((v.clamp(-1., 1.) * k).round() as i32 as u32) & mask
                            };
                            put(
                                &mut r[e.resource_index],
                                at,
                                q(n[0], 1023., 2047)
                                    | (q(n[1], 1023., 2047) << 11)
                                    | (q(n[2], 511., 1023) << 22),
                            );
                        }
                    }
                }
            }
        }
        updates.push((i, out, R_OPTI_MESH_DATA_TYPE_ID));
    }
    replace_objects(&mut r, &a, updates)?;
    let check = Arena::parse(&r)?;
    for e in check
        .dictionary
        .iter()
        .filter(|e| e.type_id == R_OPTI_MESH_DATA_TYPE_ID)
    {
        let mesh =
            OptimizedRenderMeshData::parse(check.object_bytes(&r, e).ok_or("S1 final mesh")?)?;
        let g = mesh.decode_geometry(&check, &r)?;
        if hair {
            assert!(
                g.attributes
                    .iter()
                    .any(|a| a.semantic == VertexSemantic::TextureCoordinate(1)),
                "S1 hair coverage UV is required"
            );
        }
    }
    Ok(r.into_iter().flatten().collect())
}

pub(crate) fn replace_objects(
    resources: &mut [Vec<u8>; 5],
    arena: &Arena,
    updates: Vec<(usize, Vec<u8>, u32)>,
) -> Result<()> {
    for (index, object, kind) in updates {
        let header = &mut resources[0];
        header.resize(header.len().next_multiple_of(16), 0);
        let start = u32::try_from(header.len())?;
        header.extend(&object);
        let entry = arena.dictionary_offset as usize + index * 24;
        put(header, entry, start);
        put(header, entry + 8, u32::try_from(object.len())?);
        put(header, entry + 20, kind);
    }
    let mut offset = 0;
    for index in 0..5 {
        let size = u32::try_from(resources[index].len())?;
        put(&mut resources[0], 68 + index * 8, size);
        put(&mut resources[0], 108 + index * 8, size);
        put(&mut resources[0], 148 + index * 4, offset);
        offset += size;
    }
    Ok(())
}

/// Skate 2 registers a single regular-pedestrian bind array from the first
/// roster member to become resident. Supply stock-only bones such as the two
/// thumbs even when this model has no vertices weighted to them.
fn complete_shared_pedestrian_bind(out: &mut Vec<u8>, target: &skate1_rig::Target) -> Result<()> {
    let model = RenderModelData::parse(out)?;
    let present: HashSet<_> = model
        .bone_names
        .iter()
        .map(|name| name.to_ascii_lowercase())
        .collect();
    let mut missing: Vec<_> = target
        .poses
        .iter()
        .filter(|(name, _)| !present.contains(*name))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    missing.sort_by_key(|(name, _)| *name);

    let names = model
        .bone_name_table_offset
        .ok_or("Skate 1 pedestrian has no bone name table")? as usize;
    let binds = model
        .inverse_bind_pose_offset
        .ok_or("Skate 1 pedestrian has no bind table")? as usize;
    let count = model.bone_names.len();
    let mut names = out[names..names + count * 4].to_vec();
    let mut binds = out[binds..binds + count * 64].to_vec();
    for (name, matrix) in &missing {
        names.extend(u32::try_from(out.len())?.to_be_bytes());
        out.extend(name.as_bytes());
        out.push(0);
        binds.extend(matrix.iter().flat_map(|value| value.to_be_bytes()));
    }
    out.resize(out.len().next_multiple_of(16), 0);
    let bind_pointer = u32::try_from(out.len())?;
    out.extend(binds);
    let names_pointer = u32::try_from(out.len())?;
    out.extend(names);
    put(out, 32, bind_pointer);
    put(out, 40, names_pointer);
    out[52..54].copy_from_slice(&u16::try_from(count + missing.len())?.to_be_bytes());
    RenderModelData::parse(out)?;
    Ok(())
}
