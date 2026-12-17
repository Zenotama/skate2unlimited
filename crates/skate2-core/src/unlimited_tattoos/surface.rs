//! Paint tattoo artwork into the skater's own skin texture using its mesh UVs.
use super::{Design, FRONT_TORSO, Ink, NATIVE_ZONES, Placement, ZONES};
use crate::{character::CharacterScene as Scene, custom_graphics::{self, DecalUpdate, Image, artwork}};
use skate2_formats::{
    mount::MountSet,
    recipe::CharacterRecipe,
    render::{
        NativeMeshGeometry, NativeVertexAttributeValues, OptimizedRenderMeshData,
        R_OPTI_MESH_DATA_TYPE_ID, VertexSemantic,
    },
    rw4::Arena,
};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Copy)]
struct Sample {
    texel: [usize; 2],
    chart: [f32; 2],
}

pub(crate) struct Patch {
    pub asset: u64,
    ink: Arc<Ink>,
    origin: [usize; 2],
    base: Image,
    samples: Option<Vec<Sample>>,
    minimum: [usize; 2],
}

impl Patch {
    pub fn cell(origin: [usize; 2], [width, height]: [usize; 2], ink: Arc<Ink>) -> Self {
        Self {
            asset: super::ATLAS,
            origin,
            base: Image {
                gif: None,
                width,
                height,
                pixels: vec![[255; 4]; width * height],
            },
            ink,
            samples: None,
            minimum: [2, 2],
        }
    }

    fn skin(asset: u64, base: &Image, ink: Arc<Ink>, mut samples: Vec<Sample>) -> Option<Self> {
        if samples.is_empty() {
            return None;
        }
        let [width, height] = [base.width, base.height];
        let origin =
            std::array::from_fn(|axis| samples.iter().map(|s| s.texel[axis]).min().unwrap() & !15);
        let size = std::array::from_fn(|axis| {
            ((samples.iter().map(|s| s.texel[axis]).max().unwrap() + 16) & !15)
                .min([width, height][axis])
                - origin[axis]
        });
        for sample in &mut samples {
            sample.texel[0] -= origin[0];
            sample.texel[1] -= origin[1];
        }
        let base = crop(base, origin, size);
        Some(Self {
            asset,
            origin,
            ink,
            base,
            samples: Some(samples),
            minimum: size.map(|n| (n / 16).max(1)),
        })
    }

    pub fn render(&self, placement: Placement) -> Image {
        let mut image = self.base.clone();
        let brush = self.ink.brush(placement);
        let [width, height] = [image.width, image.height];
        let mut write = |index: usize, point| {
            let ink = brush(point);
            let alpha = u16::from(ink[3]);
            if alpha == 0 {
                return;
            }
            for (old, new) in image.pixels[index][..3].iter_mut().zip(ink) {
                let dyed = (u16::from(*old) * u16::from(new) / 255) as u8;
                *old = ((u16::from(*old) * (255 - alpha) + u16::from(dyed) * alpha) / 255) as u8;
            }
        };
        if let Some(samples) = &self.samples {
            for &Sample {
                texel: [x, y],
                chart,
            } in samples
            {
                write(y * width + x, chart);
            }
        } else {
            for y in 0..height {
                for x in 0..width {
                    write(
                        y * width + x,
                        [
                            (x as f32 + 0.5) / width as f32,
                            (y as f32 + 0.5) / height as f32,
                        ],
                    );
                }
            }
        }
        image
    }

    pub(crate) fn aspect(&self) -> f32 {
        self.ink.aspect()
    }

    pub(crate) fn update(&self, placement: Placement) -> DecalUpdate {
        DecalUpdate {
            asset: self.asset,
            origin: self.origin.map(|offset| offset as u32),
            levels: custom_graphics::mip_levels(self.render(placement), self.minimum),
        }
    }
}

pub(super) fn crop(source: &Image, [x, y]: [usize; 2], [width, height]: [usize; 2]) -> Image {
    let pixels = (y..y + height)
        .flat_map(|row| {
            source.pixels[row * source.width + x..row * source.width + x + width]
                .iter()
                .copied()
        })
        .collect();
    Image {
        gif: None,
        width,
        height,
        pixels,
    }
}

pub(super) fn paste(dst: &mut Image, [x, y]: [usize; 2], source: &Image) {
    for (row, data) in source.pixels.chunks_exact(source.width).enumerate() {
        let start = (y + row) * dst.width + x;
        dst.pixels[start..start + source.width].copy_from_slice(data);
    }
}

pub(super) fn upscale(source: Image, [width, height]: [usize; 2]) -> Image {
    if [source.width, source.height] == [width, height] {
        return source;
    }
    let sample = |index: usize, from: usize, to: usize| {
        let pos =
            ((index as f32 + 0.5) * from as f32 / to as f32 - 0.5).clamp(0., (from - 1) as f32);
        let first = pos as usize;
        (first, (first + 1).min(from - 1), pos.fract())
    };
    let xs: Vec<_> = (0..width).map(|x| sample(x, source.width, width)).collect();
    let mut pixels = Vec::with_capacity(width * height);
    for y in 0..height {
        let (y0, y1, fy) = sample(y, source.height, height);
        for &(x0, x1, fx) in &xs {
            let pair = |row: usize, channel: usize| {
                let a = f32::from(source.pixels[row * source.width + x0][channel]);
                let b = f32::from(source.pixels[row * source.width + x1][channel]);
                a + (b - a) * fx
            };
            pixels.push(std::array::from_fn(|c| {
                let a = pair(y0, c);
                (a + (pair(y1, c) - a) * fy).round() as u8
            }));
        }
    }
    Image {
        gif: None,
        width,
        height,
        pixels,
    }
}

pub(super) fn apply(
    mounts: &MountSet,
    recipe: &CharacterRecipe,
    scene: &mut Scene,
    designs: &[Option<Design>; ZONES],
    artwork: &[Option<Arc<Ink>>; ZONES],
    active: Option<u8>,
    patches: &mut Vec<Patch>,
) {
    for (index, (dims, mut maps)) in skin_maps(mounts, recipe, scene, designs) {
        let texture = &mut scene.textures[index].texture;
        let Some(level) = texture.linear_levels.first() else { continue };
        let Ok(base) = artwork::decode(texture.pixel_format, level) else {
            continue;
        };
        let mut base = upscale(base, dims);
        // The interactive patch includes any underlying tattoos even when two
        // mapped body regions occupy one diffuse texture.
        let active = active.map(usize::from);
        let order = std::iter::once(FRONT_TORSO)
            .chain(NATIVE_ZONES..ZONES)
            .filter(|z| Some(*z) != active)
            .chain(active);
        let mut painted = false;
        for zone in order {
            let Some((design, ink)) = designs[zone].zip(artwork[zone].as_ref()) else {
                continue;
            };
            let Some(samples) = maps.remove(&zone) else {
                continue;
            };
            let Some(patch) = Patch::skin(texture.guid, &base, ink.clone(), samples.into_values().collect())
            else {
                continue;
            };
            paste(&mut base, patch.origin, &patch.render(design.placement));
            if Some(zone) == active {
                patches.push(patch);
            }
            painted = true;
        }
        if painted {
            custom_graphics::replace_texture(texture, base);
        }
    }
}

type ZoneMaps = BTreeMap<usize, BTreeMap<[usize; 2], Sample>>;
type TextureMaps = BTreeMap<usize, ([usize; 2], ZoneMaps)>;

fn skin_maps(
    mounts: &MountSet,
    recipe: &CharacterRecipe,
    scene: &Scene,
    designs: &[Option<Design>; ZONES],
) -> TextureMaps {
    let Some(custom) = &scene.customizations else {
        return BTreeMap::new();
    };
    let mut mapped = BTreeMap::new();
    for component in &recipe.components {
        let (colour_key, zones): (_, &[usize]) = match component.name.as_str() {
            "Rostral" => (2, &[6, 7]),
            "Arm" => (3, &[8, 9, 10, 11]),
            "OuterTorso" => (5, &[FRONT_TORSO, 8, 9, 10, 11]),
            _ => continue,
        };
        if zones.iter().all(|&zone| designs[zone].is_none()) {
            continue;
        }
        for model in &component.models {
            let Some(lod) = model.lods.iter().min_by_key(|l| l.level) else {
                continue;
            };
            let surfaces: Vec<_> = lod
                .material_instances
                .iter()
                .map(|instance| {
                    let material = instance.materials.first()?;
                    if colour_key != 3
                        && !custom.colours.iter().any(|c| {
                            c.key == colour_key
                                && c.model_id == model.asset_id
                                && c.material_id == material.asset_id
                        })
                    {
                        return None;
                    }
                    let diffuse = material
                        .shader_parameters
                        .iter()
                        .find(|p| p.channel_name == "diffuse")?
                        .asset_id;
                    scene
                        .textures
                        .iter()
                        .position(|t| t.source_asset_id == diffuse)
                })
                .collect();
            if surfaces.iter().all(Option::is_none) {
                continue;
            }
            let path = format!(
                "data\\content\\createacharacter\\model\\{}\\{}\\0x{:016x}.rx2",
                recipe.schema_name, component.name, lod.arena_asset_id
            );
            let Ok(bytes) = mounts.read_path(&path) else {
                continue;
            };
            let Ok(resources) = Arena::split_file_resources(&bytes) else {
                continue;
            };
            let Ok(arena) = Arena::parse(&resources) else {
                continue;
            };
            if std::env::var_os("SKATE2_TRACE_TATTOOS").is_some() {
                eprintln!(
                    "Tattoo mesh {}: {:?}; optimized meshes {}",
                    component.name,
                    surfaces,
                    arena
                        .dictionary
                        .iter()
                        .filter(|e| e.type_id == R_OPTI_MESH_DATA_TYPE_ID)
                        .count()
                );
            }
            for (entry, index) in arena
                .dictionary
                .iter()
                .filter(|e| e.type_id == R_OPTI_MESH_DATA_TYPE_ID)
                .zip(surfaces)
            {
                let (Some(index), Some(bytes)) = (index, arena.object_bytes(&resources, entry))
                else {
                    continue;
                };
                let Ok(mesh) = OptimizedRenderMeshData::parse(bytes) else {
                    continue;
                };
                let Ok(geometry) = mesh.decode_geometry(&arena, &resources) else {
                    continue;
                };
                let texture = &scene.textures[index].texture;
                let high_detail = colour_key != 2 && designs[8..].iter().any(Option::is_some);
                // Increase diffuse resolution only for decorated surfaces. Keep
                // the higher frequency of new ink without resampling the base twice.
                let scale = if high_detail { 6 } else { 4 };
                let proposed = [texture.width, texture.height]
                    .map(|v| v.saturating_mul(scale).min(v.max(2048)) as usize);
                let (dims, maps) = mapped
                    .entry(index)
                    .or_insert_with(|| (proposed, BTreeMap::new()));
                project(&geometry, *dims, zones, designs, !custom.is_male, maps);
                if std::env::var_os("SKATE2_TRACE_TATTOOS").is_some() {
                    let hand_overlap = maps.get(&8).zip(maps.get(&9)).map(|(left, right)| {
                        left.keys()
                            .filter(|pixel| right.contains_key(*pixel))
                            .count()
                    });
                    eprintln!(
                        "Tattoo surface {} {:016x} {:?}: {:?}, hand overlap {hand_overlap:?}",
                        component.name,
                        model.asset_id,
                        dims,
                        maps.iter()
                            .map(|(zone, entries)| (*zone, entries.len()))
                            .collect::<Vec<_>>()
                    );
                }
            }
        }
    }
    mapped
}

fn project(
    geometry: &NativeMeshGeometry,
    dims: [usize; 2],
    zones: &[usize],
    designs: &[Option<Design>; ZONES],
    female: bool,
    output: &mut ZoneMaps,
) {
    let Some(uv) = geometry.attributes.iter().find_map(|attr| {
        if attr.semantic != VertexSemantic::TextureCoordinate(0) {
            return None;
        }
        if let NativeVertexAttributeValues::Float2(uv) = &attr.values {
            Some(uv)
        } else {
            None
        }
    }) else {
        return;
    };
    if uv.len() != geometry.positions.len() || uv.is_empty() {
        return;
    }
    let extent = |axis: usize| {
        geometry
            .positions
            .iter()
            .map(|p| p[axis])
            .fold([f32::INFINITY, f32::NEG_INFINITY], |[min, max], v| {
                [v.min(min), v.max(max)]
            })
    };
    let [x, y, z] = [extent(0), extent(1), extent(2)];
    if std::env::var_os("SKATE2_TRACE_TATTOOS").is_some() && zones.contains(&8) {
        eprintln!(
            "Tattoo hand mesh bounds: X {x:?}, Y {y:?}, Z {z:?}; vertices {}",
            uv.len()
        );
    }
    let fraction = |v: f32, [lo, hi]: [f32; 2]| (v - lo) / (hi - lo).max(1e-5);
    let mut hands = [[[f32::INFINITY, f32::NEG_INFINITY]; 2]; 2];
    if zones.contains(&8) {
        for p in &geometry.positions {
            let u = fraction(p[0], x);
            if (u - 0.5).abs() * 2. <= 0.78 {
                continue;
            }
            let side = usize::from(u < 0.5);
            for (extent, value) in hands[side].iter_mut().zip([p[1], p[2]]) {
                *extent = [extent[0].min(value), extent[1].max(value)];
            }
        }
    }
    let chart = |p: [f32; 3]| {
        let [u, v, front] = [fraction(p[0], x), fraction(p[1], y), fraction(p[2], z)];
        if zones.contains(&6) {
            if front < 0.50 {
                return None;
            }
            if v >= 0.34 {
                Some((6, [(u - 0.08) / 0.84, (0.96 - v) / 0.62]))
            } else {
                Some((7, [(u - 0.22) / 0.56, (0.33 - v) / 0.30]))
            }
        } else if zones.contains(&FRONT_TORSO) && (0.275..=0.725).contains(&u) {
            (front > 0.42).then_some((FRONT_TORSO, [(u - 0.275) / 0.45, (0.975 - v) / 0.975]))
        } else {
            let side = usize::from(u < 0.50);
            let reach = (u - 0.5).abs() * 2.;
            let [depth, width] = hands[side];
            let dorsal = fraction(p[1], depth);
            let across = fraction(p[2], width);
            if reach <= 0.78 { None }
            else if dorsal > 0.38 { Some((8 + side,[across,(1.-reach)/0.22])) }
            else { Some((10 + side,[1.-across,(1.-reach)/0.22])) }
        }
    };
    for draw in &geometry.draws {
        let start = draw.start_index as usize;
        let Some(indices) = geometry
            .indices
            .get(start..start + draw.index_count as usize)
        else {
            continue;
        };
        for tri in indices.chunks_exact(3) {
            let k = |i: usize| {
                usize::try_from(i64::from(tri[i]) + i64::from(draw.base_vertex_index))
                    .ok()
                    .filter(|&j| j < uv.len())
            };
            let [Some(a), Some(b), Some(c)] = [k(0), k(1), k(2)] else {
                continue;
            };
            let positions = [a, b, c].map(|i| geometry.positions[i]);
            let points = [a, b, c].map(|i| [uv[i][0] * dims[0] as f32, uv[i][1] * dims[1] as f32]);
            raster(points, dims, |texel, bary| {
                let p = std::array::from_fn(|i| (0..3).map(|j| positions[j][i] * bary[j]).sum());
                let Some((zone, coords)) = chart(p) else {
                    return;
                };
                // The female torso atlas stores the sports bra in a separate
                // island below the chest skin, even on the same material.
                if female
                    && zone == FRONT_TORSO
                    && (texel[0] >= dims[0] / 2 || texel[1] >= dims[1] / 2)
                {
                    return;
                }
                if designs[zone].is_some() && coords.into_iter().all(|v| (0. ..=1.).contains(&v)) {
                    output.entry(zone).or_default().insert(
                        texel,
                        Sample {
                            texel,
                            chart: coords,
                        },
                    );
                }
            });
        }
    }
}

fn raster([a, b, c]: [[f32; 2]; 3], dims: [usize; 2], mut pixel: impl FnMut([usize; 2], [f32; 3])) {
    let [ab, ac] = [b, c].map(|p| [p[0] - a[0], p[1] - a[1]]);
    let area = ab[0] * ac[1] - ab[1] * ac[0];
    if !area.is_finite() || area.abs() < 1e-6 {
        return;
    }
    let range = |i: usize| {
        let lo = a[i].min(b[i]).min(c[i]).floor().max(0.) as usize;
        let hi = a[i].max(b[i]).max(c[i]).ceil().max(0.) as usize;
        lo..hi.min(dims[i])
    };
    for y in range(1) {
        for x in range(0) {
            let [u, v] = [x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]];
            let b = (u * ac[1] - v * ac[0]) / area;
            let c = (ab[0] * v - ab[1] * u) / area;
            if b >= 0. && c >= 0. && b + c <= 1. {
                pixel([x, y], [1. - b - c, b, c]);
            }
        }
    }
}
