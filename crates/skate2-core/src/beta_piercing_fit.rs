//! Fit copies of the beta piercing meshes to new face sites in bind space.
use super::ExpandedPlacement;
#[path="lip_binding.rs"]
mod lip_binding;
use lip_binding::LipBinding;
use crate::{
    character::CharacterComponentAsset,
    presentation::{PresentationArena, PresentationMesh},
};
use skate2_formats::render::{
    AxisAlignedBox, NativeMeshGeometry, NativeVertexAttributeValues, VertexSemantic,
};

type Point = [f32; 3];
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// The character shader unpacks SHORT4N as position * 2 + (0, 0.8, 0).
fn metres([x, y, z]: Point) -> Point {
    [x * 2.0, y * 2.0 + 0.8, z * 2.0]
}

fn packed([x, y, z]: Point) -> Point {
    [x * 0.5, (y - 0.8) * 0.5, z * 0.5]
}

pub(crate) fn fit_expanded(
    components: &mut [CharacterComponentAsset],
    morphs: &crate::character_morph::MorphMeshes,
    male: bool,
) -> Result<()> {
    let Some(index) = components.iter().position(|component| {
        component.name == "Piercings"
            && component.models.iter().any(|model| ExpandedPlacement::from_model(model.asset_id).is_some())
    }) else {
        return Ok(());
    };
    let face: Vec<_> = components.iter()
        .filter(|component| component.name == "Rostral")
        .flat_map(|component| &component.models)
        .filter_map(|model| model.lods.iter().min_by_key(|lod| lod.level))
        .flat_map(|lod| &lod.arena.meshes)
        .collect();

    let neutral = face.iter().map(|mesh| {
        use std::borrow::Cow;
        if let Some(source) = morphs.get(&mesh.dictionary_index) {
            Ok(Cow::Owned(source.positions(&[0; 21])?))
        } else {
            Ok(Cow::Borrowed(mesh.geometry.positions.as_slice()))
        }
    }).collect::<Result<Vec<_>>>()?;
    let anchors = PiercingAnchors::new(face.iter().zip(&neutral).map(|(mesh, positions)| {
        (&mesh.geometry, positions.as_ref())
    }), male);
    let positions: Vec<_> = face.iter().map(|mesh| mesh.geometry.positions.as_slice()).collect();
    let centers = anchors.centers(&positions);
    let bindings = anchors.sites.each_ref().map(|site| {
        let point = site.skin.as_ref()?;
        let mesh = *face.get(point.mesh)?;
        let arena = components.iter().filter(|component| component.name == "Rostral")
            .flat_map(|component| &component.models).flat_map(|model| &model.lods)
            .map(|lod| &lod.arena).find(|arena| arena.meshes.iter().any(|m| std::ptr::eq(m, mesh)))?;
        LipBinding::sample(point, mesh, arena)
    });

    let triangles: Vec<_> = face.iter().enumerate()
        .flat_map(|(i, mesh)| face_triangles(i, &mesh.geometry, positions[i]))
        .collect();
    for model in &mut components[index].models {
        let Some(placement) = ExpandedPlacement::from_model(model.asset_id) else {
            continue;
        };
        let center = centers[placement.anchor_index(false)];
        let opposite = (placement == ExpandedPlacement::Bridge).then(|| centers[placement.anchor_index(true)]);
        let mut transform = Transform::at(placement, center);
        // Match the donor's outward axis to the tangent of the lip. The
        // upper pair's half turn already reverses its horizontal axis.
        use ExpandedPlacement as P;
        if matches!(placement, P::LipBottomLeft | P::LipBottomRight | P::LipTopLeft | P::LipTopRight | P::SammyEyebrow) {
            let sample = |dx| front_hit(&triangles, center[0] + dx, center[1]).map(|hit| hit.0);
            if let (Some(a), Some(b)) = (sample(-0.003), sample(0.003)) {
                let angle = ((a-b)/0.006).atan().clamp(-0.65, 0.65);
                transform.yaw = match placement {
                    P::LipTopLeft | P::LipBottomRight => -angle,
                    P::SammyEyebrow => angle * 0.4,
                    _ => angle,
                };
            }
        }
        for lod in &mut model.lods {
            fit_arena(&mut lod.arena, transform, opposite, placement, lod.level);
            if matches!(placement, P::LipBottomLeft | P::LipBottomRight | P::LipTopLeft |
                P::LipTopRight | P::Philtrum | P::LipBottomMiddle)
                && let Some(binding) = &bindings[placement.anchor_index(false)] {
                binding.apply(&mut lod.arena);
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct FaceTriangle {
    mesh: usize,
    vertices: [usize; 3],
    points: [Point; 3],
}

#[derive(Clone, Copy)]
struct SkinPoint {
    mesh: usize,
    vertices: [usize; 3],
    weights: Point,
}

struct Anchor {
    skin: Option<SkinPoint>,
    offset: Point,
    fallback: Point,
}

impl Anchor {
    fn position(&self, meshes: &[&[Point]]) -> Point {
        let point = self.skin.and_then(|skin| {
            let positions = meshes.get(skin.mesh)?;
            let [a, b, c] = skin.vertices;
            let vertices = [*positions.get(a)?, *positions.get(b)?, *positions.get(c)?];
            Some(metres(std::array::from_fn(|axis| {
                vertices.iter().zip(skin.weights).map(|(vertex, weight)| vertex[axis] * weight).sum()
            })))
        }).unwrap_or(self.fallback);
        std::array::from_fn(|axis| point[axis] + self.offset[axis])
    }
}

/// Keep each piercing on the same triangle of the neutral head. Sampling that
/// triangle on the current head follows all three morph axes in Edit Skater
/// and after the appearance is loaded again in gameplay.
pub(crate) struct PiercingAnchors {
    sites: [Anchor; ExpandedPlacement::ANCHOR_COUNT],
    septum_clearance: [Anchor; 2],
}

impl PiercingAnchors {
    pub(crate) fn new<'a>(
        meshes: impl Iterator<Item = (&'a NativeMeshGeometry, &'a [Point])>,
        male: bool,
    ) -> Self {
        let face: Vec<_> = meshes.enumerate()
            .flat_map(|(mesh, (geometry, positions))| face_triangles(mesh, geometry, positions))
            .collect();
        let lip_line = (0..=10)
            .map(|step| 1.573 + f32::from(step as u8) * 0.0015)
            .filter_map(|y| front_hit(&face, 0.0, y).map(|(z, _)| (y, z)))
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map_or(1.579, |(y, _)| y);
        let anchor = |x, y, z, offset: Point| Anchor {
            skin: front_hit(&face, x, y).map(|(_, point)| point),
            offset,
            fallback: [x, y, z],
        };
        let ear = |side: f32, y, z| Anchor {
            skin: surface_hit(&face, [z, y], [2, 1, 0], side).map(|(_, point)| point),
            offset: [side * 0.0008, 0.0, 0.0],
            fallback: [side * 0.074, y, z],
        };
        // The bottom rim is just over 5 mm below the old stud anchor.
        // Move up and back onto the fleshy part and centre the sleeve
        // through the ear, leaving clearance for both flanges.
        let sleeve = |side: f32| Anchor {
            offset: [-side * 0.0019, 0., -0.0008],
            ..ear(side, if male { 1.6102 } else { 1.613 }, -0.0058)
        };
        // Order matches ExpandedPlacement::anchor_index.
        let sites = [
            anchor(0.009, 1.649, 0.092, [0.0, 0.0, 0.0008]),
            anchor(0.0, 1.606, 0.113, [0.0, -0.0026, -0.0055]),
            anchor(0.017, lip_line - 0.0065, 0.093, [0.0, 0.0, 0.0010]),
            anchor(-0.017, lip_line - 0.0065, 0.093, [0.0, 0.0, 0.0010]),
            anchor(0.017, lip_line + 0.0065, 0.093, [0.0, 0.0, 0.0010]),
            anchor(-0.017, lip_line + 0.0065, 0.093, [0.0, 0.0, 0.0010]),
            anchor(0.04902, 1.65047, 0.08715, [0.0, 0.0, 0.0010]),
            anchor(-0.009, 1.649, 0.092, [0.0, 0.0, 0.0008]),
            ear(1.0, 1.651, -0.009), ear(-1.0, 1.651, -0.009),
            ear(1.0, 1.625, 0.012), ear(-1.0, 1.625, 0.012),
            ear(1.0, 1.617, -0.011), ear(-1.0, 1.617, -0.011),
            sleeve(1.), sleeve(-1.),
            ear(1., 1.633, -0.007), ear(-1., 1.633, -0.007),
            anchor(0.024, 1.666, 0.091, [0., 0., 0.0007]),
            anchor(-0.024, 1.666, 0.091, [0., 0., 0.0007]),
            anchor(0.011, 1.624, 0.100, [0., 0., 0.0006]),
            anchor(-0.011, 1.624, 0.100, [0., 0., 0.0006]),
            anchor(0., lip_line + 0.012, 0.100, [0., 0., 0.0008]),
            anchor(0., lip_line - 0.0065, 0.093, [0., 0., 0.001]),
        ];
        // Track the skin just behind the open ends. Some heads have a shallow
        // space above the lip even when the nose anchor itself has room.
        let septum_clearance = [-0.003, 0.003].map(|x| anchor(x, 1.596, 0.100, [0.0; 3]));
        Self { sites, septum_clearance }
    }

    pub(crate) fn centers(&self, meshes: &[&[Point]]) -> [Point; ExpandedPlacement::ANCHOR_COUNT] {
        let mut centers = self.sites.each_ref().map(|anchor| anchor.position(meshes));
        let septum = &mut centers[ExpandedPlacement::Septum.anchor_index(false)];
        let [left, right] = self.septum_clearance.each_ref().map(|anchor| anchor.position(meshes)[2]);
        let forward = (left.max(right) + 0.0008 - septum[2]).max(0.0);
        // When the lip pushes the assembly forward, raise it slightly so the
        // top of the arc still meets the underside of the nose.
        septum[1] += forward.min(0.0018);
        septum[2] += forward;
        centers
    }
}

fn face_triangles<'a>(
    mesh: usize,
    geometry: &'a NativeMeshGeometry,
    positions: &'a [Point],
) -> impl Iterator<Item = FaceTriangle> + 'a {
    geometry.draws.iter().flat_map(move |draw| {
        let start = draw.start_index as usize;
        geometry.indices.get(start..start + draw.index_count as usize)
            .into_iter().flat_map(move |indices| {
                indices.chunks_exact(3).filter_map(move |corner| {
                    let index = |i: usize| {
                        usize::try_from(i64::from(corner[i]) + i64::from(draw.base_vertex_index)).ok()
                    };
                    let vertices = [index(0)?, index(1)?, index(2)?];
                    let [a, b, c] = vertices;
                    let points = [*positions.get(a)?, *positions.get(b)?, *positions.get(c)?].map(metres);
                    points.iter().any(|p| (1.54..1.68).contains(&p[1]))
                        .then_some(FaceTriangle { mesh, vertices, points })
                })
            })
    })
}

fn front_hit(face: &[FaceTriangle], x: f32, y: f32) -> Option<(f32, SkinPoint)> {
    surface_hit(face, [x, y], [0, 1, 2], 1.0)
}

fn surface_hit(face: &[FaceTriangle], [x,y]: [f32; 2], axes: [usize; 3], side: f32) -> Option<(f32, SkinPoint)> {
    face.iter().filter_map(|triangle| {
        let [a, b, c] = triangle.points.map(|point| axes.map(|axis| point[axis]));
        let ab = [b[0] - a[0], b[1] - a[1]];
        let ac = [c[0] - a[0], c[1] - a[1]];
        let ap = [x - a[0], y - a[1]];
        let cross = |[ux, uy]: [f32; 2], [vx, vy]: [f32; 2]| ux * vy - uy * vx;
        let area = cross(ab, ac);
        if area.abs() < 1e-9 {
            return None;
        }
        let u = cross(ap, ac) / area;
        let v = cross(ab, ap) / area;
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0).then_some((
            a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]),
            SkinPoint { mesh: triangle.mesh, vertices: triangle.vertices, weights: [1.0 - u - v, u, v] },
        ))
    }).max_by(|(a, _), (b, _)| (side*a).total_cmp(&(side*b)))
}

#[derive(Clone, Copy)]
struct Transform {
    center: Point,
    pitch: f32,
    yaw: f32,
    roll: f32,
    scale: f32,
    mirror: bool,
}

impl Transform {
    fn at(placement: ExpandedPlacement, center: Point) -> Self {
        use ExpandedPlacement as P;
        let (pitch, yaw, roll, scale, mirror) = match placement {
            P::LipBottomMiddle | P::SammyEyebrow | P::LeftLobeHoop | P::RightLobeHoop => (0.0, 0.0, 0.0, 1.0, false),
            P::LeftInnerBrow | P::RightInnerBrow =>
                (0., -1.18, 0., 0.82, placement == P::RightInnerBrow),
            P::LeftHighNostril | P::RightHighNostril =>
                (0., -0.83, 0., 0.64, placement == P::RightHighNostril),
            P::Philtrum => (0., -1.5, 0., 0.78, false),
            P::LeftConch | P::RightConch => (0., 0., 0., 0.82, placement == P::RightConch),
            P::Bridge => (0.0, -1.13, 0.0, 0.84, false),
            P::Septum | P::SeptumRing | P::SeptumPincher => (-0.32, 0.0, 0.0, 1.0, false),
            P::LipTopLeft => (0.0, 0.18, std::f32::consts::PI - 0.23, 1.0, false),
            P::LipTopRight => (0.0, 0.18, std::f32::consts::PI - 0.23, 1.0, true),
            P::LipBottomLeft => (0.0, 0.18, 0.23, 1.0, false),
            P::LipBottomRight => (0.0, 0.18, 0.23, 1.0, true),
            P::LeftHelix | P::LeftSecondLobe => (0.0, 0.0, 0.0, 0.80, false),
            P::RightHelix | P::RightSecondLobe => (0.0, 0.0, 0.0, 0.80, true),
            // The measured lobe slopes inward about 4 mm per 10 mm
            // forward. Also used for the skin aperture in gauge_position.
            P::LeftPlug | P::RightPlug => (0.0, -center[0].signum() * 0.40, 0.0, 1.0, false),
            P::LeftTragus => (0.0, 0.0, 0.0, 0.65, false),
            P::RightTragus => (0.0, 0.0, 0.0, 0.65, true),
        };
        Self { center, pitch, yaw, roll, scale, mirror }
    }

    fn direction(self, [x, y, z]: Point) -> Point {
        let (sin, cos) = self.yaw.sin_cos();
        let (x, z) = (x * cos + z * sin, z * cos - x * sin);
        let (sin, cos) = self.pitch.sin_cos();
        let (y, z) = (y * cos - z * sin, z * cos + y * sin);
        let (sin, cos) = self.roll.sin_cos();
        let x_out = x * cos - y * sin;
        [
            if self.mirror { -x_out } else { x_out },
            x * sin + y * cos,
            z,
        ]
    }

    fn point(self, point: Point, origin: Point) -> Point {
        let at = self.direction(std::array::from_fn(|i| (point[i] - origin[i]) * self.scale));
        std::array::from_fn(|i| self.center[i] + at[i])
    }
}

fn bounds(points: impl Iterator<Item = Point>) -> AxisAlignedBox {
    points.fold(
        AxisAlignedBox {
            minimum: [f32::INFINITY; 4],
            maximum: [f32::NEG_INFINITY; 4],
        },
        |mut bounds, point| {
            for (axis, value) in point.into_iter().enumerate() {
                bounds.minimum[axis] = bounds.minimum[axis].min(value);
                bounds.maximum[axis] = bounds.maximum[axis].max(value);
            }
            bounds.minimum[3] = 0.0;
            bounds.maximum[3] = 0.0;
            bounds
        },
    )
}

fn fit_mesh(mesh: &mut PresentationMesh, transform: Transform, origin: Point) {
    let geometry = &mut mesh.geometry;
    for position in &mut geometry.positions {
        *position = packed(transform.point(metres(*position), origin));
    }
    for attribute in &mut geometry.attributes {
        if !matches!(
            attribute.semantic,
            VertexSemantic::Normal(_) | VertexSemantic::Tangent(_) | VertexSemantic::Other { usage: 7, index: 0 }
        ) {
            continue;
        }
        match &mut attribute.values {
            NativeVertexAttributeValues::Float3(values) => {
                for value in values {
                    *value = transform.direction(*value);
                }
            }
            NativeVertexAttributeValues::Float4(values) => {
                for [x, y, z, w] in values {
                    [*x, *y, *z] = transform.direction([*x, *y, *z]);
                    if transform.mirror {
                        *w = -*w;
                    }
                }
            }
            _ => {}
        }
    }
    if transform.mirror {
        for triangle in geometry.indices.chunks_exact_mut(3) {
            triangle.swap(1, 2);
        }
    }
    mesh.bounding_box = bounds(geometry.positions.iter().copied().map(metres));
}

/// An open circular barbell with two round ends. Use the ear donor's metal
/// material and skin palette, and preserve the donor IDs used by existing saves.
fn septum_geometry(geometry: &mut NativeMeshGeometry, lod: u8, style: ExpandedPlacement) {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut tangents = Vec::new();
    let mut bitangents = Vec::new();
    let mut indices = Vec::new();
    let (arc_steps, tube_steps, ball_steps) = if lod == 0 { (48, 14, 12) } else { (24, 8, 8) };
    let radius = 0.0046;
    let gap = match style {
        ExpandedPlacement::SeptumRing => 0.,
        ExpandedPlacement::SeptumPincher => 0.36,
        _ => 0.72,
    };
    let start = -FRAC_PI_2 + gap;
    let sweep = TAU - 2. * gap;

    let mut append = |rows: u32, cols: u32, sample: &dyn Fn(f32, f32) -> (Point, Point, Point, Point)| {
        let first = positions.len() as u32;
        for row in 0..=rows {
            for col in 0..=cols {
                let (position, normal, tangent, bitangent) = sample(row as f32 / rows as f32, col as f32 / cols as f32);
                positions.push(packed(position));
                normals.push(normal);
                tangents.push(tangent);
                bitangents.push(bitangent);
            }
        }
        for row in 0..rows {
            for col in 0..cols {
                let a = first + row * (cols + 1) + col;
                let b = a + cols + 1;
                indices.extend([a, b, a + 1, b, b + 1, a + 1]);
            }
        }
    };
    append(arc_steps, tube_steps, &|t, u| {
        let (sin, cos) = (start + sweep * t).sin_cos();
        let (z, radial) = (u * TAU).sin_cos();
        let tube = match style {
            ExpandedPlacement::SeptumPincher => 0.00004 + 0.00172 * (t * PI).sin().max(0.).powf(0.8),
            ExpandedPlacement::SeptumRing => 0.00105,
            _ => 0.00068,
        };
        let width = radius + tube * radial;
        ([cos * width, sin * width, z * tube], [cos * radial, sin * radial, z],
            [-sin, cos, 0.0], [-cos * z, -sin * z, radial])
    });
    for end in [start, start + sweep].into_iter().filter(|_| style == ExpandedPlacement::Septum) {
        let (sin, cos) = end.sin_cos();
        append(ball_steps, ball_steps, &|t, u| {
            let (r, z) = (t * PI).sin_cos();
            let (v, w) = (u * TAU).sin_cos();
            let normal = [r * w, r * v, z];
            ([radius * cos + normal[0] * 0.0012, radius * sin + normal[1] * 0.0012, z * 0.0012],
                normal, [z * w, z * v, -r], [-v, w, 0.0])
        });
    }
    replace_geometry(geometry, positions, indices, [&normals, &tangents, &bitangents]);
}

/// Flared hardware with an inner wall and a central cap for the plug setting.
/// The tunnel setting opens the cap in the character shader.
fn plug_geometry(geometry: &mut NativeMeshGeometry, lod: u8) {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut tangents = Vec::new();
    let mut bitangents = Vec::new();
    let mut indices = Vec::new();
    let steps = if lod == 0 { 64 } else { 40 };
    let mut band = |(start_x, start_radius): (f32, f32), (end_x, end_radius): (f32, f32)| {
        let dx = end_x - start_x;
        let dr = end_radius - start_radius;
        let length = dx.hypot(dr);
        let base = positions.len() as u32;
        for (x, radius) in [(start_x, start_radius), (end_x, end_radius)] {
            for step in 0..=steps {
                let (sin, cos) = (std::f32::consts::TAU * step as f32 / steps as f32).sin_cos();
                positions.push(packed([x, radius * cos, radius * sin]));
                normals.push([-dr / length, dx * cos / length, dx * sin / length]);
                tangents.push([0., -sin, cos]);
                bitangents.push([-dx / length, -dr * cos / length, -dr * sin / length]);
            }
        }
        for step in 0..steps {
            let a = base + step;
            let b = a + steps + 1;
            indices.extend([a, a + 1, b, b, a + 1, b + 1]);
        }
    };
    let profile = [(-0.0038, 0.), (-0.0038, 0.0049), (-0.0028, 0.0049),
        (-0.002, 0.00455), (0.002, 0.00455), (0.0028, 0.0049), (0.0038, 0.0049), (0.0038, 0.)];
    for pair in profile.windows(2) {
        band(pair[0], pair[1]);
    }
    band((0.0038, 0.00355), (-0.0038, 0.00355));
    replace_geometry(geometry, positions, indices, [&normals, &tangents, &bitangents]);
}

fn replace_geometry(geometry: &mut NativeMeshGeometry, positions: Vec<Point>, indices: Vec<u32>,
    [normals, tangents, bitangents]: [&[Point]; 3]) {
    use NativeVertexAttributeValues as V;
    let count = positions.len();
    for attribute in &mut geometry.attributes {
        let directions = match attribute.semantic {
            VertexSemantic::Normal(0) => Some(&normals),
            VertexSemantic::Tangent(0) => Some(&tangents),
            VertexSemantic::Other { usage: 7, index: 0 } => Some(&bitangents),
            _ => None,
        };
        match &mut attribute.values {
            V::Float2(values) => *values = vec![values.first().copied().unwrap_or_default(); count],
            V::UnsignedByte4(values) => *values = vec![values.first().copied().unwrap_or_default(); count],
            V::SignedShort2(values) => *values = vec![values.first().copied().unwrap_or_default(); count],
            V::Float3(values) => {
                if let Some(directions) = directions {
                    *values = directions.to_vec();
                } else {
                    *values = vec![values.first().copied().unwrap_or_default(); count];
                }
            }
            V::Float4(values) => {
                let first = values.first().copied().unwrap_or_default();
                if let Some(directions) = directions {
                    *values = directions.iter().map(|&[x, y, z]| [x, y, z, first[3]]).collect();
                } else {
                    *values = vec![first; count];
                }
            }
        }
    }
    geometry.positions = positions;
    geometry.indices = indices;
    geometry.draws.truncate(1);
    geometry.draws[0].base_vertex_index = 0;
    geometry.draws[0].start_index = 0;
    geometry.draws[0].index_count = geometry.indices.len() as u32;
}

fn fit_arena(
    arena: &mut PresentationArena,
    transform: Transform,
    opposite: Option<Point>,
    placement: ExpandedPlacement,
    lod: u8,
) {
    let [mesh] = arena.meshes.as_mut_slice() else {
        return;
    };
    let [model] = arena.models.as_mut_slice() else {
        return;
    };
    let [link] = model.meshes.as_slice() else {
        return;
    };
    let [instance] = arena.instances.as_mut_slice() else {
        return;
    };
    if mesh.geometry.positions.is_empty() || mesh.geometry.draws.is_empty() {
        return;
    }
    let plug = matches!(placement, ExpandedPlacement::LeftPlug | ExpandedPlacement::RightPlug);
    let origin = if plug {
        plug_geometry(&mut mesh.geometry, lod);
        [0.0; 3]
    } else if placement.septum() {
        septum_geometry(&mut mesh.geometry, lod, placement);
        [0.0; 3]
    } else {
        let original = bounds(mesh.geometry.positions.iter().copied().map(metres));
        std::array::from_fn(|i| original.minimum[i].midpoint(original.maximum[i]))
    };
    let mut transform = transform;
    if matches!(placement, ExpandedPlacement::LeftLobeHoop | ExpandedPlacement::RightLobeHoop) {
        // Seat the upper arc in the lobe and let the rest hang below.
        // Inspect each donor so an already sided mesh keeps its winding.
        transform.mirror = origin[0] * transform.center[0] < 0.;
        let extent = bounds(mesh.geometry.positions.iter().copied().map(metres));
        transform.center[1] -= 0.38 * (extent.maximum[1] - extent.minimum[1]);
    }
    let opposite = opposite.map(|center| (mesh.clone(), *link, center));
    fit_mesh(mesh, transform, origin);
    if plug {
        // Leave room in the draw bounds for the full live slider range.
        for (axis, margin) in [0.012, 0.024, 0.017].into_iter().enumerate() {
            mesh.bounding_box.minimum[axis] -= margin;
            mesh.bounding_box.maximum[axis] += margin;
        }
    }
    if let Some((mut mesh, mut link, center)) = opposite {
        fit_mesh(
            &mut mesh,
            Transform {
                center,
                mirror: true,
                ..transform
            },
            origin,
        );
        link.mesh_index = arena.meshes.len();
        // The skinning palette packs one set of matrices per mesh.
        model.total_bone_count += u16::try_from(mesh.skin_palette.len())
            .expect("the bridge stud's palette fits in the model bone count");
        arena.meshes.push(mesh);
        model.meshes.push(link);
    }
    model.bounding_box = bounds(arena.meshes.iter().flat_map(|mesh| {
        [mesh.bounding_box.minimum, mesh.bounding_box.maximum].map(|[x, y, z, _]| [x, y, z])
    }));
    let [x, y, z, _] = model.bounding_box.minimum;
    instance.bounding_box_min = [x, y, z];
    let [x, y, z, _] = model.bounding_box.maximum;
    instance.bounding_box_max = [x, y, z];
}
