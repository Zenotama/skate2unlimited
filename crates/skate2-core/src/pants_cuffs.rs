//! Side-specific rolled hems on the audited baggy Skate 2 and October bottoms.
use crate::character::CharacterScene;
use skate2_formats::render::{
    NativeMeshGeometry, NativeVertexAttributeValues as Values, PRIMITIVE_TYPE_TRIANGLE_LIST,
    VertexSemantic,
};
use std::collections::BTreeMap;

pub(crate) const LABELS: [&str; 4] = ["#Unrolled", "#Ankle", "#Mid-Calf", "#Below Knee"];
const HEIGHTS: [f32; 4] = [0., 0.21, 0.34, 0.50];
pub(crate) fn height(level: u8) -> f32 {
    HEIGHTS[usize::from(level.min(3))]
}
const COVER: f32 = 0.025;

pub(crate) fn supported(model: u64) -> bool {
    matches!(
        model,
        0xa9d4_c98f_5c94_c86b | 0x9193_faeb_2596_688f // Retail and October camo cargos.
        | 0xdda1_23e2_0d7d_7eb8 | 0xb247_aa16_f59e_37e3 // Baggy straight leg.
        | 0xa9be_3285_6faa_a8cb | 0xe375_2bfb_853f_abd0 // Baggy low rise.
        | 0xa73c_86be_25b7_126d | 0xf26a_fa94_bce8_7eb7 | 0xe47d_a438_4aa7_1459 | 0xfbd1_78f2_d716_711a
    )
}

pub(crate) fn levels(scene: &CharacterScene) -> [u8; 2] {
    let Some(custom) = &scene.customizations else {
        return [0; 2];
    };
    let Some(pants) = scene
        .components
        .iter()
        .find(|c| c.name == "Pants")
        .and_then(|c| c.models.first())
    else {
        return [0; 2];
    };
    if supported(pants.asset_id) {
        crate::pants_fit::cuffs(&custom.colours, custom.is_male, pants.asset_id)
    } else {
        [0; 2]
    }
}

pub(crate) fn exposed(scene: &CharacterScene) -> [f32; 2] {
    let rolled = levels(scene);
    let long = scene.components.iter().filter(|c| c.name == "Pants")
        .filter_map(|c| c.models.first()).any(|m| supported(m.asset_id));
    rolled.map(|level| if !long { 0.52 } else if level == 0 { 0.18 }
        else { HEIGHTS[usize::from(level)] + COVER })
}

pub(crate) fn apply(scene: &mut CharacterScene) {
    let shod = scene
        .components
        .iter()
        .any(|p| p.name == "Feet" && !p.models.is_empty());
    // Use the height of the equipped collar, not the sock opening.
    let collar = scene.components.iter().filter(|p| p.name == "Feet")
        .flat_map(|p| &p.models).flat_map(|m| m.lods.first())
        .flat_map(|lod| &lod.arena.meshes).flat_map(|m| &m.geometry.positions)
        .filter(|p| p[2] < 0.025)
        .map(|p| p[1]*2. + 0.8).fold(0.0_f32, f32::max);
    {
        for part in scene.components.iter_mut().filter(|p| p.name == "Sock") {
            for lod in part.models.iter_mut().flat_map(|m| &mut m.lods) {
                for mesh in &mut lod.arena.meshes {
                    knit_feet(&mut mesh.geometry, shod, collar);
                }
            }
        }
    }
    if shod && scene.components.iter().any(|part| part.name == "Sock") {
        for part in scene.components.iter_mut().filter(|part| part.name == "Feet") {
            for lod in part.models.iter_mut().flat_map(|model| &mut model.lods) {
                for mesh in &mut lod.arena.meshes {
                    line_heel(&mut mesh.geometry);
                }
            }
        }
    }
    let cuffs = levels(scene);
    if cuffs == [0; 2] {
        return;
    }
    // The full thigh and sock layers are clipped dynamically in the
    // character and shadow shaders, leaving their complete skin weights.
    let full = crate::underwear::full_legs(scene);
    let mut replacements = Vec::new();
    for (component_index, component) in scene.components.iter().enumerate() {
        let denim = component.name == "Pants";

        if !denim && (full || !matches!(component.name.as_str(), "Leg" | "Sock")) {
            continue;
        }
        for (model_index, model) in component.models.iter().enumerate() {
            if model.asset_id == crate::underwear::MODEL {
                continue;
            }
            for (lod_index, lod) in model.lods.iter().enumerate() {
                for (mesh_index, mesh) in lod.arena.meshes.iter().enumerate() {
                    let Some(geometry) = fit(&mesh.geometry, cuffs, denim) else {
                        return;
                    };
                    replacements.push((
                        (component_index, model_index, lod_index, mesh_index),
                        geometry,
                    ));
                }
            }
        }
    }
    for ((component, model, lod, mesh), geometry) in replacements {
        scene.components[component].models[model].lods[lod]
            .arena
            .meshes[mesh]
            .geometry = geometry;
    }
}

fn fit(source: &NativeMeshGeometry, cuffs: [u8; 2], denim: bool) -> Option<NativeMeshGeometry> {
    if source
        .draws
        .iter()
        .any(|d| d.primitive_type != PRIMITIVE_TYPE_TRIANGLE_LIST || d.index_count % 3 != 0)
        || source
            .attributes
            .iter()
            .any(|a| a.values.len() != source.positions.len())
    {
        return None;
    }
    let mut geometry = source.clone();
    let skin = |semantic| {
        source.attributes.iter().find_map(|a| match &a.values {
            Values::UnsignedByte4(bytes) if a.semantic == semantic => Some(bytes.as_slice()),
            _ => None,
        })
    };
    let skin = Skin {
        bones: skin(VertexSemantic::BlendIndices(0))?,
        weights: skin(VertexSemantic::BlendWeight(0))?,
    };
    geometry.indices.clear();
    for (draw_index, original) in source.draws.iter().enumerate() {
        let start = original.start_index as usize;
        let tris = source
            .indices
            .get(start..start + original.index_count as usize)?;
        let out_start = geometry.indices.len();
        let mut hems = [Vec::new(), Vec::new()];
        for triangle in tris.chunks_exact(3) {
            let a = index(
                triangle[0],
                original.base_vertex_index,
                source.positions.len(),
            )?;
            let b = index(
                triangle[1],
                original.base_vertex_index,
                source.positions.len(),
            )?;
            let c = index(
                triangle[2],
                original.base_vertex_index,
                source.positions.len(),
            )?;
            let corners = [a, b, c];
            // The CAC bind pose has the skater's left leg on positive X.
            let side =
                usize::from(corners.iter().map(|&i| source.positions[i][0]).sum::<f32>() < 0.);
            let level = cuffs[side];
            if level == 0 {
                if denim || source.positions[a][1] < -0.31 {
                    geometry.indices.extend(corners.map(|v| v as u32));
                }
                continue;
            }
            let plane = (HEIGHTS[usize::from(level)] + if denim { 0. } else { COVER } - 0.8) * 0.5;
            clip_triangle(&mut geometry, &skin, corners, plane, denim, &mut hems[side]);
        }
        if denim {
            for (edges, level) in hems.iter().zip(cuffs) {
                if level != 0 {
                    roll_hem(&mut geometry, edges, level);
                }
            }
        }
        geometry.draws[draw_index].start_index = out_start as u32;
        geometry.draws[draw_index].index_count = (geometry.indices.len() - out_start) as u32;
        geometry.draws[draw_index].base_vertex_index = 0;
    }
    if geometry.indices.is_empty() && !geometry.positions.is_empty() {
        // A short cuff can hide the entire shin or sock mesh. Keep a zero-count
        // draw and a placeholder index so its native material binding stays valid.
        geometry.indices.push(0);
    }
    Some(geometry)
}

fn index(index: u32, base: i32, size: usize) -> Option<usize> {
    usize::try_from(i64::from(index) + i64::from(base))
        .ok()
        .filter(|&i| i < size)
}

fn clip_triangle(
    geometry: &mut NativeMeshGeometry,
    skin: &Skin<'_>,
    triangle: [usize; 3],
    plane: f32,
    denim: bool,
    hem: &mut Vec<[u32; 2]>,
) {
    let inside = |y: f32| if denim { y >= plane } else { y <= plane };
    let keep = triangle.map(|i| inside(geometry.positions[i][1]));
    if keep.iter().all(|&v| v) {
        geometry.indices.extend(triangle.map(|i| i as u32));
        return;
    }
    if keep.iter().all(|&v| !v) {
        return;
    }
    let original_count = geometry.positions.len() as u32;
    let mut polygon = [0; 4];
    let mut count = 0;
    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
        let [a, b] = [triangle[i], triangle[j]];
        if keep[i] != keep[j] {
            let from = geometry.positions[a];
            let to = geometry.positions[b];
            let fraction = (plane - from[1]) / (to[1] - from[1]);
            let mut vertex = blend(from, to, fraction);
            vertex[1] = plane;
            let weights = skin.blend(a, b, fraction);
            polygon[count] = append(geometry, a, b, fraction, vertex, 0., Some(weights));
            count += 1;
        }
        if keep[j] {
            polygon[count] = b as u32;
            count += 1;
        }
    }
    for i in 1..count - 1 {
        geometry
            .indices
            .extend([polygon[0], polygon[i], polygon[i + 1]]);
    }
    if denim {
        for i in 0..count {
            let edge = [polygon[i], polygon[(i + 1) % count]];
            if edge.iter().all(|&v| v >= original_count) {
                hem.push(edge);
                break;
            }
        }
    }
}

struct Skin<'a> {
    bones: &'a [[u8; 4]],
    weights: &'a [[u8; 4]],
}

impl Skin<'_> {
    fn blend(&self, a: usize, b: usize, fraction: f32) -> ([u8; 4], [u8; 4]) {
        let mut influences = BTreeMap::new();
        for (vertex, amount) in [(a, 1. - fraction), (b, fraction)] {
            let [w0, w1, w2, _] = self.weights[vertex].map(f32::from);
            let weights = [w0, w1, w2, (255. - w0 - w1 - w2).max(0.)];
            for (bone, weight) in self.bones[vertex].into_iter().zip(weights) {
                *influences.entry(bone).or_insert(0.) += amount * weight;
            }
        }
        let mut strongest: Vec<_> = influences.into_iter().collect();
        strongest.sort_by(|(_, a), (_, b)| b.total_cmp(a));
        strongest.truncate(4);
        let sum: f32 = strongest.iter().map(|(_, weight)| weight).sum();
        let mut indices = [strongest[0].0; 4];
        let mut weights = [0; 4];
        let mut remaining = 255_u8;
        for (lane, &(bone, weight)) in strongest.iter().enumerate() {
            indices[lane] = bone;
            weights[lane] = if lane + 1 == strongest.len() {
                remaining
            } else {
                ((weight / sum * 255.).round() as u8).min(remaining)
            };
            remaining -= weights[lane];
        }
        (indices, weights)
    }
}

fn blend<const N: usize>(a: [f32; N], b: [f32; N], fraction: f32) -> [f32; N] {
    std::array::from_fn(|i| (b[i] - a[i]).mul_add(fraction, a[i]))
}

fn append(
    geometry: &mut NativeMeshGeometry,
    a: usize,
    b: usize,
    fraction: f32,
    position: [f32; 3],
    fabric_shift: f32,
    skin: Option<([u8; 4], [u8; 4])>,
) -> u32 {
    let index = geometry.positions.len() as u32;
    geometry.positions.push(position);
    for attr in &mut geometry.attributes {
        match &mut attr.values {
            Values::Float2(values) => {
                let mut value = blend(values[a], values[b], fraction);
                if attr.semantic == VertexSemantic::TextureCoordinate(0) {
                    value[1] += fabric_shift;
                }
                values.push(value);
            }
            Values::Float3(values) => values.push(blend(values[a], values[b], fraction)),
            Values::Float4(values) => values.push(blend(values[a], values[b], fraction)),
            Values::UnsignedByte4(values) => {
                let value = match (skin, attr.semantic) {
                    (Some((bones, _)), VertexSemantic::BlendIndices(0)) => bones,
                    (Some((_, weights)), VertexSemantic::BlendWeight(0)) => weights,
                    _ => values[if fraction < 0.5 { a } else { b }],
                };
                values.push(value);
            }
            Values::SignedShort2(values) => values.push(
                blend(values[a].map(f32::from), values[b].map(f32::from), fraction)
                    .map(|v| v.round() as i16),
            ),
        }
    }
    index
}

fn roll_hem(geometry: &mut NativeMeshGeometry, edges: &[[u32; 2]], level: u8) {
    if edges.is_empty() {
        return;
    }
    let perimeter = outer_perimeter(geometry, edges);
    let center: [f32; 2] = [0, 2].map(|axis| {
        let extent = perimeter
            .iter()
            .flatten()
            .map(|&i| geometry.positions[i as usize][axis]);
        extent
            .clone()
            .fold(f32::INFINITY, f32::min)
            .midpoint(extent.fold(f32::NEG_INFINITY, f32::max))
    });
    for [a, b] in perimeter {
        // Duplicate the rim for an independent reversed fabric UV island.
        // Lengths here are in half-metres, matching the stored mesh.
        let width = if level == 1 { 0.021 } else { 0.026 };
        let mut previous = [a, b].map(|v| {
            let p = geometry.positions[v as usize];
            append(geometry, v as usize, v as usize, 0., p, 0., None)
        });
        let first = previous[0] as usize;
        // Continue the actual cut inwards and up the shin. A two-sided
        // lip alone leaves a sightline to the background between the
        // trouser wall and the clipped end of the leg. Tuck the final
        // ring under the leg within the 25 mm overlap on every LOD.
        let mut inner = previous;
        for (rise, scale, fabric) in [(0.001, 0.975, 0.002), (0.008, 0.72, 0.014), (0.011, 0.26, 0.025)] {
            let next = [a, b].map(|v| {
                let j = v as usize;
                let [x, y, z] = geometry.positions[j];
                let point = [center[0] + (x - center[0]) * scale, y + rise,
                             center[1] + (z - center[1]) * scale];
                append(geometry, j, j, 0., point, fabric, None)
            });
            let [i, j] = inner;
            let [k, l] = next;
            geometry.indices.extend([i,j,k, k,j,l, j,i,k, k,l,j]);
            inner = next;
        }
        if level == 3 { continue; }
        for (height, thickness, fabric) in [
            (-0.002, 0.003, 0.002),
            (0.000, 0.005, 0.005),
            (width-0.002, 0.006, 0.029),
            (width, 0.005, 0.032),
            (width+0.0006, 0.001, 0.035),
            (width-0.002, -0.003, 0.038),
        ] {
            let next = [a, b].map(|vertex| {
                let index = vertex as usize;
                let [x, y, z] = geometry.positions[index];
                let dx = x - center[0];
                let dz = z - center[1];
                let length = dx.hypot(dz).max(0.0001);
                let position = [
                    x + thickness * dx / length,
                    y + height,
                    z + thickness * dz / length,
                ];
                append(geometry, index, index, 0., position, fabric, None)
            });
            geometry.indices.extend([
                previous[1],
                previous[0],
                next[0],
                previous[1],
                next[0],
                next[1],
            ]);
            // The fold turns back on itself. Expose both faces of its lip.
            geometry.indices.extend([previous[0], previous[1], next[0], next[0], previous[1], next[1]]);
            previous = next;
        }
        for attr in &mut geometry.attributes {
            if attr.semantic == VertexSemantic::TextureCoordinate(0)
                && let Values::Float2(uv) = &mut attr.values {
                for value in &mut uv[first..] { value[0] += 24.; }
            }
        }
    }
}

/// UV seams split the same geometric endpoint into several vertices. Weld the
/// endpoints for contour selection so small pockets are not turned into cuffs.
fn outer_perimeter(geometry: &NativeMeshGeometry, edges: &[[u32; 2]]) -> Vec<[u32; 2]> {
    let key = |v: u32| {
        let [x, _, z] = geometry.positions[v as usize];
        [(x * 16_000.).round() as i32, (z * 16_000.).round() as i32]
    };
    let mut joints = BTreeMap::<_, Vec<_>>::new();
    for (i, edge) in edges.iter().enumerate() {
        for &vertex in edge {
            joints.entry(key(vertex)).or_default().push(i);
        }
    }
    let mut used = vec![false; edges.len()];
    let mut longest = (0., Vec::new());
    for start in 0..edges.len() {
        if used[start] {
            continue;
        }
        let mut stack = vec![start];
        used[start] = true;
        let mut contour = Vec::new();
        let mut length = 0.;
        while let Some(i) = stack.pop() {
            let edge = edges[i];
            contour.push(edge);
            let [[ax, _, az], [bx, _, bz]] = edge.map(|v| geometry.positions[v as usize]);
            length += (ax - bx).hypot(az - bz);
            for vertex in edge {
                for &j in &joints[&key(vertex)] {
                    if !std::mem::replace(&mut used[j], true) {
                        stack.push(j);
                    }
                }
            }
        }
        if length > longest.0 {
            longest = (length, contour);
        }
    }
    longest.1
}

// A tall collar can extend several centimetres beyond the knit foot.
// Reuse the shoe's own heel and sole faces with the opposite winding
// inside the opening. Keep the retail vertex stream and draw order.
fn line_heel(g: &mut NativeMeshGeometry) {
    if g.attributes.iter().any(|a| a.values.len() != g.positions.len())
        || !g.attributes.iter().any(|a| a.semantic == VertexSemantic::TextureCoordinate(0)
            && matches!(&a.values, Values::Float2(_))) { return; }
    let source = g.indices.clone();
    let mut lining = BTreeMap::new();
    let mut indices = Vec::with_capacity(source.len());
    let mut draws = g.draws.clone();
    for draw in &mut draws {
        let start = draw.start_index as usize;
        let Some(slice) = source.get(start..start + draw.index_count as usize) else { return };
        let out = indices.len();
        indices.extend_from_slice(slice);
        if draw.primitive_type == PRIMITIVE_TYPE_TRIANGLE_LIST {
            for face in slice.chunks_exact(3) {
                let corners = [face[0],face[2],face[1]].map(|v|
                    index(v, draw.base_vertex_index, g.positions.len()));
                let [Some(a),Some(b),Some(c)] = corners else { continue };
                if [a,b,c].iter().all(|&k| g.positions[k][2] >= 0.036) { continue; }
                for v in [a,b,c] {
                    let inner = *lining.entry(v).or_insert_with(|| {
                        let p = g.positions[v];
                        let id = append(g,v,v,0.,p,0.,None);
                        for attr in &mut g.attributes {
                            if attr.semantic == VertexSemantic::TextureCoordinate(0)
                                && let Values::Float2(uv) = &mut attr.values {
                                // Interior material, visible only after release.
                                uv[id as usize] = [-16., 0.5];
                            }
                        }
                        id
                    });
                    indices.push(inner.wrapping_sub_signed(draw.base_vertex_index));
                }
            }
        }
        draw.start_index = out as u32;
        draw.index_count = (indices.len() - out) as u32;
    }
    if indices.len() > source.len() {
        g.indices = indices;
        g.draws = draws;
    }
}

// Extend the stock sock's lower opening using its own material and
// ankle weights. Each longitudinal station describes a transverse oval
// (forward, sole, instep, half-width) in metres relative to the ankle.
fn knit_feet(g: &mut NativeMeshGeometry, shod: bool, collar: f32) {
    if g.draws.is_empty()
        || g.attributes
            .iter()
            .any(|a| a.values.len() != g.positions.len())
    {
        return;
    }
    let count = g.positions.len();
    let mut extra = Vec::new();
    for side in [-1_f32, 1.] {
        let Some(low) = g
            .positions
            .iter()
            .take(count)
            .filter(|p| p[0] * side > 0.)
            .map(|p| p[1])
            .reduce(f32::min)
        else {
            continue;
        };
        let edge: Vec<_> = (0..count)
            .filter(|&i| g.positions[i][0] * side > 0. && g.positions[i][1] < low + 0.027)
            .collect();
        let center = |k: usize| {
            let axis = edge.iter().map(|&i| g.positions[i][k]);
            axis.clone()
                .fold(f32::MIN, f32::max)
                .midpoint(axis.fold(f32::MAX, f32::min))
        };
        let (x, z) = (center(0), center(2));
        let top = (2. * low + 0.835).clamp(0.106, 0.175);
        if std::env::var_os("SKATE2_TRACE_SOCKS").is_some() {
            eprintln!("sock opening {x} {low} {z}");
        }
        let profile: [(f32, f32, f32, f32); 11] = [
            (-0.065, 0.048, 0.062, 0.007),
            (-0.058, 0.021, 0.092, 0.031),
            (-0.037, 0.006, top - 0.005, 0.041),
            (0., 0.005, top, 0.043),
            (0.035, 0.011, top - 0.009, 0.044),
            (0.068, 0.014, 0.089, 0.045),
            (0.104, 0.007, 0.070, 0.052),
            (0.142, 0.005, 0.058, 0.054),
            (0.174, 0.008, 0.050, 0.048),
            (0.194, 0.015, 0.044, 0.032),
            (0.205, 0.026, 0.032, 0.003),
        ];
        let base = g.positions.len() as u32;
        // Parameterize heel to toe by length and unwrap around the
        // circumference with duplicate seam vertices under the sole.
        let sections = 25u32;
        let patch=g.attributes.iter().find_map(|attr|{
            if attr.semantic!=VertexSemantic::TextureCoordinate(0){return None;}
            let Values::Float2(uv)=&attr.values else{return None};
            let bounds=|k:usize|{
                let it=edge.iter().map(|&i|uv[i][k]);
                [it.clone().fold(f32::MAX,f32::min),it.fold(f32::MIN,f32::max)]
            };
            Some([bounds(0),bounds(1)])
        });
        for (j, (forward, sole, arch, width)) in profile.into_iter().enumerate() {
            for i in 0..sections {
                let u=i as f32/(sections-1) as f32;
                let (sn, cs) = (std::f32::consts::TAU*(u-0.25)).sin_cos();
                let dx = cs * width;
                // The native vertex stream stores half-scale coordinates about y=0.8.
                let pos = [
                    x + 0.5 * (dx - side * forward.max(0.) * 0.058),
                    0.5 * (sole + (arch - sole) * (sn * 0.5 + 0.5) - 0.8),
                    z + 0.5 * forward,
                ];
                let a = *edge
                    .iter()
                    .min_by(|&&a, &&b| {
                        let d = |k: usize| {
                            (g.positions[k][0] - pos[0]).powi(2)
                                + (g.positions[k][2] - pos[2]).powi(2)
                        };
                        d(a).total_cmp(&d(b))
                    })
                    .unwrap();
                let k = append(g, a, a, 0., pos, -0.004, None);
                let angle=if j==0 || j+1==profile.len(){0.} else {
                    let before=profile[j-1];
                    let after=profile[j+1];
                    let rise=|p:(f32,f32,f32,f32)|p.3*cs*cs+sn*(p.1+(p.2-p.1)*(sn*0.5+0.5));
                    (rise(before)-rise(after))/(after.0-before.0)
                };
                let dz = if j == 0 {
                    -1.
                } else if j + 1 == profile.len() {
                    1.
                } else {
                    angle
                };
                for attr in &mut g.attributes {
                    if attr.semantic==VertexSemantic::TextureCoordinate(0)
                        && let Values::Float2(v)=&mut attr.values
                        && let Some([[u0,u1],[v0,v1]])=patch {
                        let t=(forward+0.065)/0.27;
                        // Mark only the generated extension behind an equipped shoe.
                        let marker = if shod { 8. } else { 0. };
                        v[k as usize]=[marker+u0+(u1-u0)*(0.02+0.96*u),v0+(v1-v0)*(0.08+0.84*t)];
                    }
                    if attr.semantic == VertexSemantic::Normal(0)
                        && let Values::Float3(v) = &mut attr.values
                    {
                        v[k as usize] = [cs, sn, dz].map(|v|v/(1.+dz*dz).sqrt());
                    }
                }
                if i+1==sections {continue;}
                let next = k+1;
                if j > 0 {
                    extra.extend([k - sections, next - sections, k, k, next - sections, next]);
                }
                if j == 0 || j + 1 == profile.len() {
                    let first = base + j as u32 * sections;
                    if j == 0 {
                        extra.extend([first, next, k]);
                    } else {
                        extra.extend([first, k, next]);
                    }
                }
            }
        }
        // Retail shoes can be hollow when viewed through the ankle.
        // Store a recessed lining in the extension stream. Like the shoe,
        // it only renders in the released pose. Both sides use the same
        // local axes and the fixed heel-to-toe profile of the knit foot.
        if shod {
            let base = g.positions.len() as u32;
            let segments = 20;
            // Close the heel behind the ankle opening too. A shallow cup
            // alone still showed the pavement through the back of a high top.
            let high = ((collar - 0.10) / 0.05).clamp(0., 1.);
            let lip = (collar - 0.018).clamp(0.071, 0.14);
            let profile = [
                (0., 0., 0.022, 0.032),
                (0.045, 0.090, 0.026, 0.032),
                (0.044, 0.082, 0.064, 0.021),
                (0.043, 0.060, lip - 0.008, -0.002 - 0.010*high),
                (0.039, 0.054, lip, -0.005 - 0.010*high),
                (0.032, 0.042, lip - 0.015, -0.005 - 0.010*high),
                (0., 0., 0.048, -0.005),
            ];
            for (ring, (width, depth, height, offset)) in profile.into_iter().enumerate() {
                for i in 0..segments {
                    let (s,c) = (std::f32::consts::TAU*i as f32/segments as f32).sin_cos();
                    let at = [x + width*c*0.5, (height-0.8)*0.5, z + (offset+depth*s)*0.5];
                    let k = append(g, edge[0], edge[0], 0., at, 0., None);
                    for attr in &mut g.attributes {
                        if attr.semantic == VertexSemantic::TextureCoordinate(0)
                            && let Values::Float2(uv) = &mut attr.values {
                            uv[k as usize] = [16. + 0.25*c, 0.5+0.25*s];
                        }
                    }
                    if ring > 0 {
                        let next = if i+1==segments { k+1-segments } else { k+1 };
                        // Both faces are visible as the shoe rolls over.
                        let a = k - segments;
                        let b = next - segments;
                        extra.extend([a, next, k, next, a, b, a, k, next, next, b, a]);
                    }
                }
            }
            debug_assert_eq!(g.positions.len() as u32, base+profile.len() as u32*segments);
        }
    }
    let d = &mut g.draws[0];
    let end = (d.start_index + d.index_count) as usize;
    if end <= g.indices.len() {
        d.index_count += extra.len() as u32;
        g.indices.splice(
            end..end,
            extra
                .iter()
                .map(|&i| i.wrapping_sub_signed(d.base_vertex_index)),
        );
        for d in g.draws.iter_mut().skip(1) {
            d.start_index += extra.len() as u32;
        }
    }
}
