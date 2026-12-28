//! Dress belts follow the selected pants' waist with the same skinning and material path.
use crate::{character::CharacterScene, pants_fit::Fit};
use skate2_formats::{
    recipe::{CharacterCustomizations, customizations::Colour},
    render::{
        NativeMeshGeometry, NativeVertexAttributeValues as Values, PRIMITIVE_TYPE_TRIANGLE_LIST,
        VertexSemantic as Attr,
    },
};
use std::f32::consts::TAU;

const KEY: i32 = -3474;
pub(crate) const STRAPS: [&str; 8] = ["#None", "#Black Leather", "#Brown Leather", "#Tan Canvas", "#Oxblood", "#Olive Webbing", "#Checkerboard", "#Racing Stripe"];
pub(crate) const CUTS: [&str; 5] = [
    "#Classic", "#Slim", "#Utility Web", "#Double Prong", "#Pyramid Studs",
];

#[derive(Clone, Copy, Default)]
pub(crate) struct Belt {
    pub(crate) strap: u8,
    pub(crate) buckle: u8,
    pub(crate) cut: u8,
}

impl Belt {
    pub(crate) fn read(colours: &[Colour], male: bool) -> Self {
        let key = KEY - i32::from(!male);
        let Some(value) = colours.iter().find(|c| is_marker(c) && c.key == key) else {
            return Self::default();
        };
        Self {
            strap: value.base_rgb_bits[0].min(STRAPS.len() as u32-1) as u8,
            buckle: 0, // Retired plates also use the silver frame on older outfits.
            cut: value.base_rgb_bits[2].min(CUTS.len() as u32 - 1) as u8,
        }
    }

    pub(crate) fn write(self, custom: &mut CharacterCustomizations) {
        let key = KEY - i32::from(!custom.is_male);
        custom.colours.retain(|c| !is_marker(c) || c.key != key);
        if self.strap != 0 || self.buckle != 0 {
            custom.colours.push(Colour {
                key,
                model_id: 0,
                material_id: 0,
                base_rgb_bits: [u32::from(self.strap), u32::from(self.buckle), u32::from(self.cut)],
                highlight_rgb_bits: [0; 3],
            });
            custom.colour_capacity = custom.colour_capacity.max(custom.colours.len() as u32);
        }
    }
}

pub(crate) fn is_marker(c: &Colour) -> bool {
    (KEY - 1..=KEY).contains(&c.key) && c.model_id == 0 && c.material_id == 0
}

pub(crate) fn accepts(model: u64) -> bool {
    !matches!(
        model,
        crate::underwear::MODEL
        | 0x8161_7f5e_a6ca_6393 | 0xbfea_2770_0434_7a5a | 0xe730_dd09_3127_7e55 // Beach shorts, yoga pants, sweats.
        | 0x8ad9_f5b7_b499_2261 | 0xa78a_0d27_c9b8_37d7 | 0xaa7c_e07f_1254_8bb0
        | 0xfdb2_7beb_eac0_fcde | 0xdabf_8ae9_87ed_3751 | 0xcb01_47d1_a90c_70d8
        | 0xa0e5_0e9c_cc8b_a75b | 0xddc3_4edd_2879_190d
    ) // Elastic retro and short shorts.
}

pub(crate) fn apply(scene: &mut CharacterScene) {
    let Some(custom) = &scene.customizations else {
        return;
    };
    if !custom.is_male { return; }
    let belt = Belt::read(&custom.colours, true);
    for model in scene
        .components
        .iter_mut()
        .filter(|part| part.name == "Pants")
        .flat_map(|part| &mut part.models)
    {
        let fit = Fit::of(model.asset_id);
        if !accepts(model.asset_id) || fit.is_none() {
            continue;
        }
        for lod in &mut model.lods {
            // CAC pants put their outer garment on the first mesh; the other
            // meshes, when present, have their own materials and may be layered.
            let Some(geometry) = lod.arena.meshes.first_mut().map(|mesh| &mut mesh.geometry) else {
                continue;
            };
            add(geometry, fit, belt);
        }
    }
}

const RING_SAMPLES: usize = 72;
// line_waist appends four vertices at each sample including the closed seam.
// This lining exists even when the player selected no belt.
pub(crate) const LINING_VERTICES: usize = 4 * (RING_SAMPLES + 1);
const LOOP_ANGLES: [f32; 6] = [0.55, 1.56, 2.60, 3.68, 4.72, 5.73];
const LOOP_HALF_WIDTH: f32 = 0.046;
// The distant cargo mesh shares its denim rim (V=0.0938) with the
// last lining triangles. Keep that boundary available to the sampler.
const DENIM_EDGE: f32 = 0.090;
type Vec2 = [f32; 2];

fn add(mesh: &mut NativeMeshGeometry, fit: Option<Fit>, belt: Belt) {
    // Geometry in metres. Strap edges and keeper arches follow the same
    // five garment sections, including the thicker hardware designs.
    let (half, depth): (f32, f32) = match belt.cut {
        1 => (0.008, 0.0024),
        2 => (0.016, 0.0044),
        3 => (0.019, 0.0052),
        4 => (0.017, 0.004),
        _ => (0.0105, 0.0031),
    };
    let loops_profile = [
        (-half-0.006, 0.0009), (-half, depth+0.0026),
        (0., depth+0.0026), (half, depth+0.0026), (half+0.006, 0.0009),
    ];
    let Some(uv) = mesh
        .attributes
        .iter()
        .find(|a| a.semantic == Attr::TextureCoordinate(0))
    else {
        return;
    };
    let read_uv: Vec<Vec2> = match &uv.values {
        Values::Float2(values) => values.clone(),
        Values::Float4(values) => values.iter().map(|p| [p[0], p[1]]).collect(),
        _ => return,
    };
    let Some(draw) = mesh.draws.iter().position(|draw| {
        draw.primitive_type == PRIMITIVE_TYPE_TRIANGLE_LIST && draw.index_count > 0
    }) else {
        return;
    };
    let original_count = mesh.positions.len();
    if mesh
        .attributes
        .iter()
        .any(|a| a.values.len() != original_count)
    {
        return;
    }
    let waist = fit.map_or_else(
        || {
            mesh.positions
                .iter()
                .map(|p| p[1].mul_add(2., 0.8))
                .fold(f32::NEG_INFINITY, f32::max)
        },
        Fit::waist,
    );
    // The outer waist slopes down at the fly, below the highest seam vertex.
    // Find the highest horizontal band that is complete around the garment.
    let Some(profile) = (0..6).find_map(|step| {
        let y = waist - 0.028 - (half-0.0105).max(0.) * 0.5 - step as f32 * 0.006;
        WaistProfile::new(
            mesh,
            &read_uv,
            y,
            fit.is_some(),
            loops_profile,
        )
    }) else {
        return;
    };
    let WaistProfile {
        band,
        front,
        loops,
    } = profile;
    // Sample the actual denim rim around the body. The horizontal
    // sections supply UVs and joints only. A low fly or dropped back
    // must move the hardware with it, even on the widest strap.
    let rim = rim_heights(mesh, &read_uv, waist);
    let belt_y = |angle: f32| {
        let u = angle.rem_euclid(TAU) * RING_SAMPLES as f32 / TAU;
        let i = u as usize % RING_SAMPLES;
        let a = rim[i];
        let b = rim[(i + 1) % RING_SAMPLES];
        a + (b-a)*u.fract() - (half+0.005).max(0.021)
    };
    let at = |p: Point, height: f32, angle: f32, offset: f32| {
        [
            p.xz[0] + offset * angle.sin(),
            height,
            p.xz[1] + offset * angle.cos(),
        ]
    };
    let mut indices = Vec::with_capacity(RING_SAMPLES * 18);
    if belt.strap != 0 {
        for (i, &(low, high, angle)) in band.iter().enumerate() {
            let t = i as f32 / RING_SAMPLES as f32;
            let y = belt_y(angle);
            let bottom = y - half;
            let top = y + half;
            for (p, height, lift, v) in [
                (low, bottom, 0.0012, 0.0),
                (low, bottom + 0.0009, depth, 0.04),
                (high, top - 0.0009, depth, 0.96),
                (high, top, 0.0012, 1.),
            ] {
                vertex(mesh, p, at(p, height, angle, lift), [8. + t, 8. + v]);
            }
            if i > 0 {
                let start = original_count as u32 + (i as u32 - 1) * 4;
                for j in 0..3 {
                    quad(
                        &mut indices,
                        [start + j, start + j + 4, start + j + 5, start + j + 1],
                    );
                }
            }
        }
        // Stitch six matching-fabric loops over the strap at front, sides, and back.
        // Sample the pants' own diffuse coordinates so the loops follow recolors.
        for (angle, rows) in LOOP_ANGLES.into_iter().zip(loops) {
            let mut previous: Option<[u32; 2]> = None;
            for (row, ((height, lift), [left, right])) in loops_profile.into_iter().zip(rows).enumerate() {
                let edge = [
                    (left, angle - LOOP_HALF_WIDTH),
                    (right, angle + LOOP_HALF_WIDTH),
                ]
                .map(|(p, angle)| {
                    // Preserve the pants UVs. Mark the stitched ends and
                    // raised bridge separately for the final radial fit.
                    let tag = if row == 0 || row == 4 { 4. } else { 6. };
                    vertex(mesh, p, at(p, belt_y(angle) + height, angle, lift), [p.uv[0]+tag,p.uv[1]])
                });
                if let Some([a, b]) = previous {
                    quad(&mut indices, [a, b, edge[1], edge[0]]);
                }
                previous = Some(edge);
            }
        }
        // Raised square pyramids on the middle line, clear of the loops.
        if belt.cut == 4 {
            for &(lo, hi, angle) in &band[4..RING_SAMPLES - 3] {
                if LOOP_ANGLES.iter().any(|a| (angle - a).abs() < 0.092) { continue; }
                let mid = lo.mix(hi, 0.5);
                let mut point = |d: f32, h: f32, r: f32| {
                    let mut xyz = at(mid, belt_y(angle)+h, angle, r);
                    xyz[0] += d * angle.cos();
                    xyz[2] -= d * angle.sin();
                    vertex(mesh, mid, xyz, [8.5+d, 10.5+h])
                };
                let corners = [point(-0.005,-0.005,depth),point(0.005,-0.005,depth),
                    point(0.005,0.005,depth),point(-0.005,0.005,depth)];
                let apex = point(0.,0.,depth+0.005);
                for i in 0..4 { indices.extend([corners[i],corners[(i+1)%4],apex]); }
            }
        }
        buckle_mesh(mesh, &mut indices, front, belt_y(0.), belt, half);
    }
    line_waist(mesh, &mut indices, &band, &rim);
    // The original mesh may have multiple draws with nonzero vertex bases.
    // Use a separate draw so new indices stay absolute.
    let start_index = mesh.indices.len() as u32;
    let index_count = indices.len() as u32;
    mesh.indices.extend(indices);
    let original = mesh.draws[draw];
    mesh.draws
        .push(skate2_formats::render::DrawIndexedParameters {
            start_index,
            index_count,
            base_vertex_index: 0,
            ..original
        });
}

// Like the rolled cuffs, turn the cloth inward with double-sided strips.
// All four rows share one position and anchor on the sampled rim. They
// only unfold during a drop, so the ordinary outfit gains no visible
// faces. U bands 32/36/40/44 mark rows, preserving the denim coordinates.
fn line_waist(
    mesh: &mut NativeMeshGeometry,
    indices: &mut Vec<u32>,
    band: &[(Point, Point, f32)],
    rim: &[f32; RING_SAMPLES],
) {
    let mut previous: Option<[u32; 4]> = None;
    for (i, &(_, p, _)) in band[..RING_SAMPLES].iter().chain(&band[..1]).enumerate() {
        let position = [p.xz[0], rim[i % RING_SAMPLES] - 0.003, p.xz[1]];
        let row = std::array::from_fn(|j| {
            let uv = [32. + 4. * j as f32 + p.uv[0], p.uv[1]];
            vertex(mesh, p, position, uv)
        });
        if let Some(last) = previous {
            for j in 0..3 {
                let face = [last[j], row[j], row[j + 1], last[j + 1]];
                quad(indices, face);
                quad(indices, [face[0], face[3], face[2], face[1]]);
            }
        }
        previous = Some(row);
    }
}

// Intersect edges with radial planes and take the highest visible
// intersection, excluding the original sewn-in lining and the fly interior.
fn rim_heights(mesh: &NativeMeshGeometry, uv: &[Vec2], waist: f32) -> [f32; RING_SAMPLES] {
    let mut rim = [waist - 0.035; RING_SAMPLES];
    for draw in &mesh.draws {
        if draw.primitive_type != PRIMITIVE_TYPE_TRIANGLE_LIST {continue;}
        let start = draw.start_index as usize;
        for face in mesh.indices[start .. start + draw.index_count as usize].chunks_exact(3) {
            let ids = [face[0],face[1],face[2]].map(|i| (i64::from(i)+i64::from(draw.base_vertex_index)) as usize);
            if ids.iter().any(|&i| i>=uv.len() || uv[i][1]<DENIM_EDGE) {continue;}
            let points = ids.map(|i| {
                let [x,y,z] = mesh.positions[i];
                [2.*x, 2.*y+0.8, 2.*z-0.01]
            });
            if points.iter().all(|p| p[1] < waist-0.035) { continue; }
            for (i, height) in rim.iter_mut().enumerate() {
                let (sin,cos) = (TAU*i as f32/RING_SAMPLES as f32).sin_cos();
                for j in 0..3 {
                    let (a,b)=(points[j],points[(j+1)%3]);
                    let da=a[0]*cos-a[2]*sin;
                    let db=b[0]*cos-b[2]*sin;
                    if (da>0.) == (db>0.) {continue;}
                    let t=da/(da-db);
                    let at=|k:usize| a[k]+(b[k]-a[k])*t;
                    if at(0)*sin+at(2)*cos>0.075 { *height=height.max(at(1)); }
                }
            }
        }
    }
    let filtered = std::array::from_fn(|i| {
        let prev=rim[(i+RING_SAMPLES-1)%RING_SAMPLES];
        let next=rim[(i+1)%RING_SAMPLES];
        (prev+2.*rim[i]+next)*0.25
    });
    filtered
}

struct WaistProfile {
    loops: Vec<[[Point; 2]; 5]>,
    band: Vec<(Point, Point, f32)>,
    front: Point,
}

impl WaistProfile {
    fn new(
        mesh: &NativeMeshGeometry,
        uv: &[Vec2],
        y: f32,
        boxers: bool,
        loops_profile: [(f32, f32); 5],
    ) -> Option<Self> {
        let sections = loops_profile.map(|(offset, _)| section(mesh, uv, y + offset, boxers));
        let mut middle = sections[2].iter().flatten().map(|p| p.xz);
        let point = middle.next()?;
        let [min, max] = middle.fold([point, point], |[low, high], p| {
            [
                std::array::from_fn(|i| low[i].min(p[i])),
                std::array::from_fn(|i| high[i].max(p[i])),
            ]
        });
        let center = std::array::from_fn(|axis| min[axis].midpoint(max[axis]));
        let sample = |row: usize, angle| ray(&sections[row], center, angle);
        let mut band = Vec::with_capacity(RING_SAMPLES + 1);
        for i in 0..=RING_SAMPLES {
            let angle = TAU * i as f32 / RING_SAMPLES as f32;
            band.push((sample(1, angle)?, sample(3, angle)?, angle));
        }
        let front = sample(2, 0.)?;
        let loops = LOOP_ANGLES
            .into_iter()
            .map(|angle| {
                let mut rows = [[front; 2]; 5];
                for (i, row) in rows.iter_mut().enumerate() {
                    *row = [
                        sample(i, angle - LOOP_HALF_WIDTH)?,
                        sample(i, angle + LOOP_HALF_WIDTH)?,
                    ];
                }
                Some(rows)
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            band,
            front,
            loops,
        })
    }
}

#[derive(Clone, Copy)]
struct Point {
    xz: Vec2,
    uv: Vec2,
    anchor: usize,
}

impl Point {
    fn mix(self, other: Self, t: f32) -> Self {
        let lerp = |a: Vec2, b: Vec2| std::array::from_fn(|i| (b[i] - a[i]).mul_add(t, a[i]));
        Self {
            xz: lerp(self.xz, other.xz),
            uv: lerp(self.uv, other.uv),
            anchor: if t < 0.5 { self.anchor } else { other.anchor },
        }
    }
}

fn section(
    mesh: &NativeMeshGeometry,
    uv: &[Vec2],
    y: f32,
    separate_boxers: bool,
) -> Vec<[Point; 2]> {
    let mut lines = Vec::new();
    let plane = (y - 0.8) * 0.5;
    for draw in &mesh.draws {
        if draw.primitive_type != PRIMITIVE_TYPE_TRIANGLE_LIST {
            continue;
        }
        let Some(indices) = mesh
            .indices
            .get(draw.start_index as usize..(draw.start_index + draw.index_count) as usize)
        else {
            continue;
        };
        for face in indices.chunks_exact(3) {
            let corners = [face[0], face[1], face[2]]
                .map(|i| (i64::from(i) + i64::from(draw.base_vertex_index)) as usize);
            if corners.iter().any(|&i| {
                i >= mesh.positions.len() || (separate_boxers && y > 0.9 && uv[i][1] < DENIM_EDGE)
            }) {
                continue;
            }
            let points = corners.map(|i| {
                let [x, y, z] = mesh.positions[i];
                (
                    Point {
                        xz: [x * 2., z * 2.],
                        uv: uv[i],
                        anchor: i,
                    },
                    y,
                )
            });
            let mut ends = [points[0].0; 2];
            let mut count = 0;
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let [(a, ay), (b, by)] = [points[a], points[b]];
                if (ay >= plane) != (by >= plane) {
                    ends[count] = a.mix(b, (plane - ay) / (by - ay));
                    count += 1;
                }
            }
            if count == 2 {
                lines.push(ends);
            }
        }
    }
    lines
}

fn ray(lines: &[[Point; 2]], center: Vec2, angle: f32) -> Option<Point> {
    let (sin, cos) = angle.sin_cos();
    let cross = |p: Vec2| p[0] * cos - p[1] * sin;
    let sub = |p: Vec2, q: Vec2| [p[0] - q[0], p[1] - q[1]];
    let mut closest = None;
    let mut max_distance = 0.;
    for &[a, b] in lines {
        let pa = sub(a.xz, center);
        let pb = sub(b.xz, center);
        let (da, db) = (cross(pa), cross(pb));
        if (da > 0.) == (db > 0.) {
            continue;
        }
        let point = a.mix(b, da / (da - db));
        let d = sub(point.xz, center);
        let dist = d[0] * sin + d[1] * cos;
        if dist > max_distance {
            closest = Some(point);
            max_distance = dist;
        }
    }
    closest
}

fn vertex(mesh: &mut NativeMeshGeometry, point: Point, [x, y, z]: [f32; 3], uv: Vec2) -> u32 {
    let index = mesh.positions.len() as u32;
    mesh.positions.push([x * 0.5, (y - 0.8) * 0.5, z * 0.5]);
    for attr in &mut mesh.attributes {
        let i = point.anchor;
        match &mut attr.values {
            Values::Float2(values) => values.push(if attr.semantic == Attr::TextureCoordinate(0) {
                uv
            } else {
                values[i]
            }),
            Values::Float3(values) => values.push(values[i]),
            Values::Float4(values) => {
                let [_, _, u, v] = values[i];
                values.push(if attr.semantic == Attr::TextureCoordinate(0) {
                    [uv[0], uv[1], u, v]
                } else {
                    values[i]
                });
            }
            Values::UnsignedByte4(values) => values.push(values[i]),
            Values::SignedShort2(values) => values.push(values[i]),
        }
    }
    index
}

fn quad(indices: &mut Vec<u32>, [a, b, c, d]: [u32; 4]) {
    indices.extend([a, b, c, a, c, d]);
}

fn buckle_mesh(
    mesh: &mut NativeMeshGeometry,
    indices: &mut Vec<u32>,
    front: Point,
    y: f32,
    belt: Belt,
    half: f32,
) {
    let [x,z]=front.xz;
    let depth = 0.010;
    let h = half + 0.0035;
    // Extrude the four rails, bevel their exposed edges, and mount the
    // tongues on the crossbar. Separate UV bands shade the rim and sides.
    let mut bar = |l:f32,b:f32,r:f32,t:f32,front_z:f32| {
        let mut prior=None;
        for (inset,d,shade) in [(0.,0.003,10.1),(0.,front_z-0.0008,10.3),(0.00065,front_z,10.75)] {
            let ring=[[l+inset,b+inset],[r-inset,b+inset],[r-inset,t-inset],[l+inset,t-inset]]
                .map(|[u,v]|vertex(mesh,front,[x+u,y+v,z+d],[8.5+u*12.,shade+v*3.]));
            if let Some(old)=prior {
                let old:[u32;4]=old;
                for i in 0..4 {let j=(i+1)%4;quad(indices,[old[i],old[j],ring[j],ring[i]]);}
            } else {quad(indices,[ring[3],ring[2],ring[1],ring[0]]);}
            prior=Some(ring);
        }
        quad(indices,prior.unwrap());
    };
    bar(-0.023,-h,0.023,-h+0.0032,depth);
    bar(-0.023,h-0.0032,0.023,h,depth);
    for l in [-0.023,-0.007,0.0195] {bar(l,-h+0.0032,l+0.0035,h-0.0032,depth);}
    if belt.cut==3 {
        for v in [-0.005,0.005] {bar(-0.006,v-0.0012,0.021,v+0.0012,depth+0.001);}
    }else{bar(-0.006,-0.0015,0.021,0.0015,depth+0.001);}
}
