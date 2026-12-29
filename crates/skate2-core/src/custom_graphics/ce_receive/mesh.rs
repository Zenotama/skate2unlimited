//! CE mesh payloads are in metre-space, with independent vertex streams.
//! Keep the local model's rig and render material. Never import a skeleton.
use super::{CharacterScene, Reader};
use crate::character::CharacterLodAsset;
use skate2_formats::render::{
    DrawIndexedParameters, NativeMeshGeometry, NativeVertexAttributeValues as Values,
    PRIMITIVE_TYPE_TRIANGLE_LIST, VertexSemantic as Sem,
};

type V = [f32; 3];
pub(super) struct Mesh {
    pub points: Vec<V>,
    normals: Vec<V>,
    uv: Vec<[f32; 2]>,
    pub names: Vec<String>,
    joints: Vec<[u8; 4]>,
    weights: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

fn vectors<const N: usize>(r: &mut Reader<'_>, n: usize) -> Option<Vec<[f32; N]>> {
    (0..n)
        .map(|_| {
            let mut v = [0.; N];
            for x in &mut v {
                *x = r.f32().ok()?;
            }
            Some(v)
        })
        .collect()
}

pub(super) fn read_layers(r: &mut Reader<'_>, count: u8) -> Option<[Option<Mesh>;2]> {
    let mut layers=[None,None];
    // check_item has validated counts, finite coordinates, indices and byte lengths.
    for _ in 0..count {
        let role = r.u8().ok()?;
        let bones = r.u8().ok()?;
        let mut names = Vec::new();
        for _ in 0..bones {
            let n = r.u8().ok()?;
            names.push(std::str::from_utf8(r.raw(n.into()).ok()?).ok()?.to_owned());
        }
        let n = r.u32().ok()? as usize;
        let m = r.u32().ok()? as usize;
        let points = vectors(r, n)?;
        let normals = vectors(r, n)?;
        let uv = vectors(r, n)?;
        let skin = if bones == 0 { 0 } else { n };
        let joints = r
            .raw(skin * 4)
            .ok()?
            .chunks_exact(4)
            .map(|v| [v[0], v[1], v[2], v[3]])
            .collect();
        let weights = vectors(r, skin)?;
        let indices = (0..m).map(|_| r.u32().ok()).collect::<Option<_>>()?;
        layers[usize::from(role)]=Some(Mesh{points,normals,uv,names,joints,weights,indices});
    }
    Some(layers)
}

impl Mesh {
    pub(super) fn motion(&self, rope:bool, strength:f32)->Option<[f32;3]> {
        if !rope && strength<=0. {return None;}
        let (lo,hi)=self.points.iter().fold((f32::MAX,f32::MIN),|(lo,hi),p|(lo.min(p[1]),hi.max(p[1])));
        if hi-lo < 0.015 {return None;}
        Some([hi, (hi-lo).recip(), if rope {-strength.max(0.23)} else {strength}])
    }
}

fn rebuild(model:&mut crate::character::CharacterModelAsset,m:&Mesh)->bool {
    let (ts,bs)=basis(m);
    let mut lods=model.lods.clone();
    if lods.is_empty() || !lods.iter_mut().all(|l|replace(l,m,&ts,&bs).is_some()){return false;}
    model.lods=lods;
    true
}

/// The CE skin layer supplies replacement topology, not an extra piece of
/// fabric. Keep local skin, tattoos and tone by changing geometry only.
pub(super) fn skin(
    mounts: &skate2_formats::mount::MountSet,
    recipe: &skate2_formats::recipe::CharacterRecipe,
    scene: &mut CharacterScene,
    slot: &str,
    mesh: &Mesh,
) -> bool {
    use skate2_formats::{cac_parts::{CacPartDb, DATABASE_PATH}, skater_profile::CacPartId};
    let (name, index) = match slot {
        "OuterTorso" | "InnerTorso" | "WristItem" | "Accessory" => ("Arm", 0),
        "Pants" | "Sock" | "Feet" => ("Leg", 1),
        _ => return false,
    };
    if let Some(body) = scene.components.iter_mut().find(|p| p.name == name)
        .and_then(|p| p.models.first_mut())
        && rebuild(body, mesh)
    {
        return true;
    }

    // The body atlas is shared across limbs. A fully covered limb may be
    // absent from a CE look. Pair its sibling's already resolved skin shader
    // with the rig from the garment over the missing limb. In particular,
    // never skin exposed calves to an arm's nearest vertex.
    let sibling = if index == 1 { "Arm" } else { "Leg" };
    let sources = if index == 1 {
        ["Pants", "Feet", "Sock"]
    } else {
        ["InnerTorso", "OuterTorso", "WristItem"]
    };
    if let Some(skin) = scene.components.iter().find(|part| part.name == sibling)
        .and_then(|part| part.models.first()).and_then(|model| model.lods.first())
    {
        let material = skin.arena.instances.iter().find_map(|i| i.render_model)
            .and_then(|id| skin.arena.models.get(id))
            .and_then(|model| model.meshes.first())
            .and_then(|link| skin.arena.meshes.get(link.mesh_index))
            .and_then(|m| skin.arena.materials.get(m.material?));
        if let Some(material) = material {
            for source in sources {
                let Some(mut model) = scene.components.iter().find(|part| part.name == source)
                    .and_then(|part| part.models.first()).cloned() else { continue; };
                if !rebuild(&mut model, mesh) { continue; }
                model.asset_id = 0xce73_0000_0000_0000 | u64::from(index);
                for lod in &mut model.lods {
                    lod.material_instances.clone_from(&skin.material_instances);
                    let id = lod.arena.materials.len();
                    lod.arena.materials.push(material.clone());
                    for target in &mut lod.arena.meshes { target.material = Some(id); }
                    for link in lod.arena.models.iter_mut().flat_map(|m| &mut m.meshes) {
                        link.material = Some(id);
                    }
                }
                if let Some(old) = scene.components.iter_mut().find(|p| p.name == name) {
                    old.models = vec![model];
                } else {
                    scene.components.push(crate::character::CharacterComponentAsset {
                        name: name.into(), models: vec![model],
                    });
                }
                return true;
            }
        }
    }

    // Full length trousers and sleeves may omit the body component entirely.
    // Resolve a native exposed limb only when a cut actually needs it. Never
    // publish the bare donor if the replacement cannot be built.
    let donor = || {
        let db = CacPartDb::parse(&mounts.read_path(DATABASE_PATH).ok()?).ok()?;
        let mut source = recipe.clone();
        if index == 1 && crate::underwear::supply_legs(&db, &mut source).is_some() {
            source.components.retain(|p| p.name == name);
        } else {
            let custom = recipe.customizations.as_ref()?;
            let part = crate::edit_skater_record::default_part(&db, index, custom.is_male)?;
            let master = db.master.components.iter().find(|p| p.name == name)?;
            let id = CacPartId { model: part.model_id, material: part.material_id };
            let model = crate::edit_skater_character::compose_model(&db, master, id, custom).ok()?;
            source.components = vec![skate2_formats::recipe::CharacterComponent {
                name: name.into(), models: vec![model],
            }];
        }
        crate::mounted_character_scene::own_character_scene_category(
            mounts, &source, "createacharacter",
        ).ok()
    };
    let Some(mut native) = donor() else { return false; };
    let Some(mut limb) = native.components.pop() else { return false; };
    if !limb.models.first_mut().is_some_and(|m| rebuild(m, mesh)) { return false; }
    for texture in native.textures {
        if scene.bound_texture_index(texture.source_asset_id).is_none() {
            scene.textures.push(texture);
        }
    }
    if let Some(old) = scene.components.iter_mut().find(|p| p.name == name) {
        *old = limb;
    } else {
        scene.components.push(limb);
    }
    true
}

// A placed prop can name a skeleton donor instead of a retail garment.
// Clone only a local renderer and give the new draw a private diffuse ID.
pub(super) fn attach(scene:&mut CharacterScene,slot:&str,key:u64,mesh:&Mesh)->Option<u64> {
    let sources=match slot {
        "Hat"|"Glasses"|"Piercings"=>["Hat","Hair","InnerTorso","Pants"],
        "WristItem"|"Accessory"|"Equipment"|"Jewellery"|"Belt"|"Misc"=>
            ["OuterTorso","InnerTorso","Pants","Feet"],
        _=>return None,
    };
    let mut model=sources.iter().find_map(|name|scene.components.iter()
        .find(|c|c.name==*name)?.models.first())?.clone();
    if !rebuild(&mut model,mesh){return None;}
    let id=(key&0xffff_ffff_ffff)|0xce72_0000_0000_0000;
    if scene.textures.iter().any(|t|t.source_asset_id==id){return None;}
    let mut source=None;
    for param in model.lods.iter_mut().flat_map(|l|&mut l.material_instances)
        .flat_map(|i|&mut i.materials).flat_map(|m|&mut m.shader_parameters)
        .filter(|p|p.channel_name=="diffuse"){
        source.get_or_insert(param.asset_id);
        param.asset_id=id;
    }
    let mut tex=scene.textures[scene.bound_texture_index(source?)?].clone();
    tex.source_asset_id=id;
    tex.loaded_asset_id=id;
    tex.texture.guid=id;
    tex.ce_maps=None;
    tex.ce_motion=None;
    scene.textures.push(tex);
    model.asset_id=key;
    if let Some(c)=scene.components.iter_mut().find(|c|c.name==slot) {
        c.models.push(model);
    } else {
        scene.components.push(crate::character::CharacterComponentAsset{name:slot.into(),models:vec![model]});
    }
    Some(id)
}

fn sub(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(v: V, fallback: V) -> V {
    let len = dot(v, v).sqrt();
    if len > 1e-7 {
        v.map(|x| x / len)
    } else {
        fallback
    }
}
fn basis(m: &Mesh) -> (Vec<V>, Vec<V>) {
    let mut ts = vec![[0.; 3]; m.points.len()];
    for tri in m.indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| tri[i] as usize);
        let u = sub(m.points[b], m.points[a]);
        let v = sub(m.points[c], m.points[a]);
        let [p, q] = [b, c].map(|j| [m.uv[j][0] - m.uv[a][0], m.uv[j][1] - m.uv[a][1]]);
        let det = p[0] * q[1] - q[0] * p[1];
        if det.abs() < 1e-8 {
            continue;
        }
        for i in [a, b, c] {
            for k in 0..3 {
                ts[i][k] += (u[k] * q[1] - v[k] * p[1]) / det;
            }
        }
    }
    let mut bs = Vec::with_capacity(ts.len());
    for (t, &normal) in ts.iter_mut().zip(&m.normals) {
        let n = unit(normal, [0., 1., 0.]);
        let ref_axis = if n[1].abs() < 0.9 {
            [0., 1., 0.]
        } else {
            [1., 0., 0.]
        };
        *t = unit(
            sub(*t, n.map(|x| x * dot(n, *t))),
            unit(cross(ref_axis, n), [1., 0., 0.]),
        );
        bs.push(cross(n, *t));
    }
    (ts, bs)
}

// Balanced nearest-vertex search on the trusted garment, instead of a
// quadratic scan of every imported point against every donor vertex.
type Point = (V, usize);
fn split(points: &mut [Point], axis: usize) {
    if points.len() < 2 {
        return;
    }
    let (l, _, r) =
        points.select_nth_unstable_by(points.len() / 2, |a, b| a.0[axis].total_cmp(&b.0[axis]));
    split(l, (axis + 1) % 3);
    split(r, (axis + 1) % 3);
}
fn nearest(points: &[Point], axis: usize, p: V, best: &mut (f32, usize), budget: &mut u16) {
    if points.is_empty() || *budget == 0 {
        return;
    }
    *budget -= 1;
    let (l, rest) = points.split_at(points.len() / 2);
    let (v, i) = rest[0];
    let diff = sub(p, v);
    let dist = dot(diff, diff);
    if dist < best.0 {
        *best = (dist, i);
    }
    let r = &rest[1..];
    let (near, far) = if diff[axis] < 0. { (l, r) } else { (r, l) };
    nearest(near, (axis + 1) % 3, p, best, budget);
    if diff[axis] * diff[axis] < best.0 {
        nearest(far, (axis + 1) % 3, p, best, budget);
    }
}

fn quantize(weights: [f32; 4]) -> Option<[u8; 4]> {
    let sum = weights.iter().sum::<f32>();
    if sum <= 1e-7 {
        return None;
    }
    let mut q = [0; 4];
    let mut remaining = 255u8;
    for i in 0..3 {
        q[i] = ((weights[i] * 255. / sum).round() as u8).min(remaining);
        remaining -= q[i];
    }
    q[3] = remaining;
    Some(q)
}

fn replace(lod: &mut CharacterLodAsset, m: &Mesh, ts: &[V], bs: &[V]) -> Option<()> {
    let arena = &mut lod.arena;
    let index = arena.instances.iter().find_map(|i| i.render_model)?;
    let model = arena.models.get_mut(index)?;
    let link = *model.meshes.first()?;
    let target = arena.meshes.get_mut(link.mesh_index)?;
    let g = &target.geometry;
    let bytes = |sem| {
        g.attributes.iter().find_map(|a| match &a.values {
            Values::UnsignedByte4(v) if a.semantic == sem => Some(v),
            _ => None,
        })
    };
    let src_j = bytes(Sem::BlendIndices(0))?;
    let src_w = bytes(Sem::BlendWeight(0))?;
    if g.positions.is_empty() || target.skin_palette.is_empty() {
        return None;
    }
    let mut palette = target.skin_palette.clone();
    let map: Vec<_> = m
        .names
        .iter()
        .map(|name| {
            let bone = model
                .bone_names
                .iter()
                .position(|s| s.eq_ignore_ascii_case(name))? as u16;
            if let Some(i) = palette.iter().position(|&id| id == bone) {
                return u8::try_from(i).ok();
            }
            let i = u8::try_from(palette.len()).ok()?;
            palette.push(bone);
            Some(i)
        })
        .collect();
    let mut donor: Vec<_> = g.positions.iter().copied().zip(0..).collect();
    split(&mut donor, 0);
    let mut joints = Vec::new();
    let mut weights = Vec::new();
    let points: Vec<V> = m
        .points
        .iter()
        .map(|&[x, y, z]| [x * 0.5, (y - 0.8) * 0.5, z * 0.5])
        .collect();
    for (i, &p) in points.iter().enumerate() {
        let mut ids = [0; 4];
        if let Some(w) = m.weights.get(i).copied().and_then(quantize)
            && (0..4).all(|k| {
                if w[k] == 0 {
                    return true;
                }
                if let Some(id) = map[usize::from(m.joints[i][k])] {
                    ids[k] = id;
                    true
                } else {
                    false
                }
            })
        {
            joints.push(ids);
            weights.push(w);
        } else {
            let mut best = (f32::INFINITY, 0);
            nearest(&donor, 0, p, &mut best, &mut 128);
            joints.push(*src_j.get(best.1)?);
            weights.push(*src_w.get(best.1)?);
        }
    }
    let mut attrs = g.attributes.clone();
    for a in &mut attrs {
        a.values = match a.semantic {
            Sem::TextureCoordinate(0) => Values::Float2(m.uv.clone()),
            Sem::Tangent(0) => Values::Float3(ts.to_vec()),
            Sem::Other { usage: 7, index: 0 } => Values::Float3(bs.to_vec()),
            Sem::Normal(0) => Values::Float3(m.normals.clone()),
            Sem::BlendWeight(0) => Values::UnsignedByte4(weights.clone()),
            Sem::BlendIndices(0) => Values::UnsignedByte4(joints.clone()),
            _ => match &a.values {
                Values::Float2(_) => Values::Float2(m.uv.clone()),
                Values::Float3(_) => Values::Float3(points.clone()),
                Values::Float4(_) => Values::Float4(vec![[0.; 4]; points.len()]),
                Values::UnsignedByte4(_) => Values::UnsignedByte4(vec![[0; 4]; points.len()]),
                Values::SignedShort2(_) => Values::SignedShort2(vec![[0; 2]; points.len()]),
            },
        };
    }
    target.geometry = NativeMeshGeometry {
        positions: points,
        attributes: attrs,
        position_format: g.position_format,
        indices: m.indices.clone(),
        draws: vec![DrawIndexedParameters {
            primitive_type: PRIMITIVE_TYPE_TRIANGLE_LIST,
            base_vertex_index: 0,
            start_index: 0,
            index_count: m.indices.len() as u32,
        }],
    };
    target.skin_palette = palette;
    model.meshes.truncate(1);
    // Retail cloth simulation addresses the original vertex indices only.
    lod.ropa_bindings.clear();
    lod.ropa_effects = Some(Vec::new());
    Some(())
}

pub(super) fn install(scene: &mut CharacterScene, slot: &str, base: u64, m: &Mesh) -> bool {
    let Some(model) = scene
        .components
        .iter_mut()
        .find(|c| c.name == slot)
        .and_then(|c| c.models.iter_mut().find(|model| model.asset_id == base))
    else {
        return false;
    };
    rebuild(model,m)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn body_and_clothing_are_distinct_even_if_skin_arrives_first() {
        let mut data = Vec::new();
        for role in [1u8, 0] {
            data.extend([role, 0]);
            data.extend(3u32.to_le_bytes());
            data.extend(3u32.to_le_bytes());
            for value in [0.,0.,0., 1.,0.,0., 0.,1.+f32::from(role),0.] {
                data.extend(value.to_le_bytes());
            }
            data.extend([0; 3 * (3 + 2) * 4]);
            for index in 0..3u32 { data.extend(index.to_le_bytes()); }
        }
        let [Some(primary), Some(skin)] = read_layers(&mut Reader::new(&data), 2).unwrap()
            else { panic!("missing layer") };
        assert_eq!(primary.motion(false, 0.5), Some([1., 1., 0.5]));
        assert_eq!(skin.points[2][1], 2.);
        assert_eq!(primary.motion(false, 0.), None);
        assert!(primary.motion(true, 0.).unwrap()[2] < 0.);
        data.pop();
        assert!(read_layers(&mut Reader::new(&data), 2).is_none());
    }

    #[test]
    fn named_weights_have_an_exact_byte_sum() {
        assert_eq!(quantize([0.; 4]), None);
        assert_eq!(quantize([1., 0., 0., 0.]), Some([255, 0, 0, 0]));
        let bytes = quantize([0.2, 0.3, 0.4, 0.1]).unwrap();
        assert_eq!(bytes.map(u16::from).into_iter().sum::<u16>(), 255);
    }
    #[test]
    fn donor_search_keeps_left_and_right_separate() {
        let mut v = vec![([0.4, 0., 0.], 1), ([-0.4, 0., 0.], 2), ([0., 1., 0.], 3)];
        split(&mut v, 0);
        for (x, id) in [(0.32, 1), (-0.38, 2)] {
            let mut best = (f32::INFINITY, 0);
            nearest(&v, 0, [x, 0., 0.], &mut best, &mut 128);
            assert_eq!(best.1, id);
        }
    }
}
