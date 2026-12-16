//! Locate headlamps on the rendered front fascia, including cars whose lenses
//! are painted into the chassis atlas. Fit once per resident recipe and LOD.
use super::{
    DynamicObjectEffect, Mesh, PresentationMaterialValue, VehicleAnimation, vehicle_bone_index,
};
use skate2_formats::render::{NativeVertexAttributeValues as Values, VertexSemantic};

type Point = [f32; 3];
fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(v: Point) -> Point {
    let n = dot(v, v).sqrt().max(0.001);
    v.map(|x| x / n)
}
fn sub(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}
fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub(super) struct Frame {
    centre: Point,
    forward: Point,
    side: Point,
    up: Point,
}
impl Frame {
    pub(super) fn new(w: [Point; 4]) -> Self {
        let centre = std::array::from_fn(|i| (w[0][i] + w[1][i]) * 0.5);
        let rear = std::array::from_fn(|i| (w[2][i] + w[3][i]) * 0.5);
        let forward = unit(sub(centre, rear));
        let mut up = unit(cross(forward, sub(w[0], w[1])));
        if up[1] < 0. {
            up = up.map(|x| -x);
        }
        Self {
            centre,
            forward,
            side: cross(up, forward),
            up,
        }
    }
    fn local(&self, world: Point) -> Point {
        let v = sub(world, self.centre);
        [dot(v, self.side), dot(v, self.up), dot(v, self.forward)]
    }
    pub(super) fn sources(&self, positions: [Point; 2]) -> ([Point; 2], Point) {
        let pair = positions.map(|[x, y, z]| {
            std::array::from_fn(|i| {
                self.centre[i] + self.side[i] * x + self.up[i] * y + self.forward[i] * z
            })
        });
        (pair, self.forward)
    }
}

pub(super) fn fit(
    animation: &VehicleAnimation,
    meshes: &[Mesh],
    frame: &Frame,
) -> Option<[Point; 2]> {
    let palette = &animation.palette;
    let mut points = Vec::new();
    for mesh in meshes {
        if mesh.effect == DynamicObjectEffect::VehicleGlass {
            continue;
        }
        let part = &palette.skinning().parts[mesh.part];
        let scene = palette.scene();
        let arena = &scene.components[part.component_index].models[part.model_index].lods
            [part.lod_index]
            .arena;
        let model = arena.instances.iter().find_map(|i| i.render_model)?;
        let raw = &arena.meshes[arena.models[model].meshes[mesh.mesh].mesh_index];
        let geom = &raw.geometry;
        let attr = |kind| {
            geom.attributes
                .iter()
                .find(|a| a.semantic == kind)
                .map(|a| &a.values)
        };
        let Some(Values::UnsignedByte4(ids)) = attr(VertexSemantic::BlendIndices(0)) else {
            continue;
        };
        let Some(Values::Float2(uv)) = attr(VertexSemantic::TextureCoordinate(0)) else {
            continue;
        };
        let rows = palette.mesh_rows(mesh.part, mesh.mesh).ok()?.rows;
        let local = geom
            .positions
            .iter()
            .zip(ids)
            .map(|(p, id)| {
                let bone = usize::from(vehicle_bone_index(id));
                frame.local(std::array::from_fn(|i| {
                    let r = rows[bone * 3 + i];
                    p[0] * r[0] + p[1] * r[1] + p[2] * r[2] + r[3]
                }))
            })
            .collect::<Vec<_>>();
        if !local.iter().any(|p| p[2] > 0.15 && p[1] > 0.06) {
            continue;
        }
        let diffuse = raw
            .material
            .and_then(|i| arena.materials.get(i))
            .and_then(|mat| {
                mat.channels.iter().rev().find_map(|c| match &c.value {
                    PresentationMaterialValue::Raster { guid, .. }
                        if c.shader_input == "diffuse" =>
                    {
                        Some(*guid)
                    }
                    _ => None,
                })
            })
            .and_then(|guid| scene.textures.iter().find(|t| t.source_asset_id == guid))
            .and_then(|asset| crate::gpu_renderer::lens_atlas(&asset.texture));
        for draw in &geom.draws {
            let start = draw.start_index as usize;
            for tri in geom
                .indices
                .get(start..start + draw.index_count as usize)?
                .chunks_exact(3)
            {
                let index =
                    |k: usize| (i64::from(tri[k]) + i64::from(draw.base_vertex_index)) as usize;
                let [a, b, c] = [index(0), index(1), index(2)];
                let [p, q, r] = [*local.get(a)?, *local.get(b)?, *local.get(c)?];
                if p[2].max(q[2]).max(r[2]) < 0.15 {
                    continue;
                }
                let face = unit(cross(sub(q, p), sub(r, p)));
                if face[2].abs() < 0.18 {
                    continue;
                }
                for [l, m, n] in [
                    [0.33334, 0.33333, 0.33333],
                    [0.7, 0.15, 0.15],
                    [0.15, 0.7, 0.15],
                    [0.15, 0.15, 0.7],
                ] {
                    let v: Point = std::array::from_fn(|i| l * p[i] + m * q[i] + n * r[i]);
                    if v[2] < 0.15 || !(0.035..1.45).contains(&v[1]) || v[0].abs() < 0.19 {
                        continue;
                    }
                    let mut lens = 0.;
                    if let Some((w, h, pixels)) = &diffuse {
                        let coord =
                            |i: usize| (l * uv[a][i] + m * uv[b][i] + n * uv[c][i]).rem_euclid(1.);
                        let at = ((coord(1) * *h as f32) as usize * *w
                            + (coord(0) * *w as f32) as usize)
                            * 4;
                        if let Some(rgb) = pixels.get(at..at + 3) {
                            // Exclude paint masks (zero green), amber indicators and red tail lights.
                            lens = f32::from(rgb[0].min(rgb[1]).min(rgb[2])) / 255.;
                        }
                    }
                    if mesh.effect == DynamicObjectEffect::VehicleLight {
                        lens += 0.4;
                    }
                    points.push((v, lens, face[2].abs()));
                }
            }
        }
    }
    choose(&points)
}

fn choose(points: &[(Point, f32, f32)]) -> Option<[Point; 2]> {
    let extent = |i: usize| points.iter().map(|p| p.0[i].abs()).fold(0_f32, f32::max);
    let (width, top, nose) = (extent(0), extent(1), extent(2));
    let mut result = [[0.; 3]; 2];
    for (out, sign) in result.iter_mut().zip([-1., 1.]) {
        let candidates = points.iter().filter(|(p, _, _)| {
            let x = p[0] * sign / width;
            (0.37..0.97).contains(&x) && p[2] > nose * 0.56 && p[1] < top * 0.97
        });
        let best = candidates.clone().max_by(|a, b| {
            let score = |(p, t, f): &&(Point, f32, f32)| {
                t * 1.5 + f * 0.28 + 0.35 * p[2] / nose
                    - 1.8 * (p[0] / width - sign * 0.69).abs()
                    - 2.35 * (p[1] - (top * 0.57).clamp(0.18, 0.57)).abs()
            };
            score(a).total_cmp(&score(b))
        })?;
        // Centre the light on the neighbouring lens samples and keep the
        // origin on the surface. LODs with no texture use the same geometry.
        let mut sum = 0.;
        for (p, tex, _) in candidates {
            let d = sub(*p, best.0);
            let weight = (1. - dot(d, d) / 0.026).max(0.) * (0.15 + tex);
            for i in 0..3 {
                out[i] += weight * p[i];
            }
            sum += weight;
        }
        for x in out {
            *x /= sum.max(0.0001);
        }
    }
    Some(result)
}
