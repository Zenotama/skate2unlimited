//! Paint tattoo artwork into the skater's own skin texture using its mesh UVs.
use super::{Design, FRONT_TORSO, Ink, NATIVE_ZONES, Placement, ZONES};
use crate::{character::CharacterScene as Scene, custom_graphics::{self, DecalUpdate, Image, artwork}};
use skate2_formats::render::{NativeMeshGeometry, NativeVertexAttributeValues, VertexSemantic};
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
        self.render_frame(placement, [None; 2])
    }

    fn render_frame(&self, placement: Placement, frames: [Option<&Image>; 2]) -> Image {
        let mut image = self.base.clone();
        let brush = self.ink.brush(placement, frames);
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

// One worker per texture. Combine independently timed zones and both
// layers into one aligned subresource write, preserving static neighbours.
#[derive(Default)]
pub(super) struct Motion {
    sources: Vec<Arc<[u8]>>,
    patches: Vec<(Patch, Placement, [Option<usize>; 2])>,
}

impl Motion {
    pub fn add(&mut self, patch: Patch, placement: Placement) {
        let streams = [Some(patch.ink.as_ref()), patch.ink.other.as_ref().map(|o| o.0.as_ref())]
            .map(|ink| {
                let bytes = ink?.image.gif.as_ref()?;
                Some(self.sources.iter().position(|held| held == bytes).unwrap_or_else(|| {
                    self.sources.push(bytes.clone());
                    self.sources.len() - 1
                }))
            });
        if streams.iter().any(Option::is_some) {
            self.patches.push((patch, placement, streams));
        }
    }

    pub fn plan(self, image: &Image, asset: u64) -> Option<custom_graphics::Animation> {
        if self.patches.is_empty() { return None; }
        let mut origin = [image.width, image.height];
        let mut end = [0; 2];
        for (patch, _, _) in &self.patches {
            for (i, extent) in [patch.base.width, patch.base.height].into_iter().enumerate() {
                origin[i] = origin[i].min(patch.origin[i]);
                end[i] = end[i].max(patch.origin[i] + extent);
            }
        }
        let size = std::array::from_fn(|i| end[i] - origin[i]);
        let base = crop(image, origin, size);
        Some(custom_graphics::Animation::new(self.sources, move |frames| {
            let mut out = base.clone();
            for (patch, placement, streams) in &self.patches {
                let tile = patch.render_frame(*placement, streams.map(|i| i.map(|n| frames[n].as_ref())));
                let [x,y] = std::array::from_fn(|i| patch.origin[i] - origin[i]);
                if let Some(samples) = &patch.samples {
                    for &Sample { texel: [u,v], .. } in samples {
                        out.pixels[(v+y)*out.width+u+x] = tile.pixels[v*tile.width+u];
                    }
                } else {
                    paste(&mut out, [x,y], &tile);
                }
            }
            DecalUpdate {
                asset,
                origin: origin.map(|n| n as u32),
                levels: custom_graphics::mip_levels(out, size.map(|n| (n/16).max(1))),
            }
        }))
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
    scene: &mut Scene,
    designs: &[Option<Design>; ZONES],
    artwork: &[Option<Arc<Ink>>; ZONES],
    active: Option<u8>,
    patches: &mut Vec<Patch>,
) {
    for (index, (dims, mut maps)) in skin_maps(scene, designs) {
        let target = &mut scene.textures[index];
        let texture = &mut target.texture;
        let mut motion = Motion::default();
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
            } else if active.is_none() {
                motion.add(patch, design.placement);
            }
            painted = true;
        }
        if painted {
            target.animation = motion.plan(&base, texture.guid);
            custom_graphics::replace_texture(texture, base);
        }
    }
}

type ZoneMaps = BTreeMap<usize, BTreeMap<[usize; 2], Sample>>;
type TextureMaps = BTreeMap<usize, ([usize; 2], ZoneMaps)>;

fn skin_maps(scene: &Scene, designs: &[Option<Design>; ZONES]) -> TextureMaps {
    let Some(custom) = &scene.customizations else { return BTreeMap::new() };
    let mut mapped = BTreeMap::new();
    for component in &scene.components {
        let zones: &[usize] = match component.name.as_str() {
            "Rostral" => &[FRONT_TORSO, 6, 7],
            "Arm" => &[8, 9, 10, 11],
            "OuterTorso" | "InnerTorso" => &[FRONT_TORSO, 8, 9, 10, 11],
            _ => continue,
        };
        if zones.iter().all(|&zone| designs[zone].is_none()) { continue; }
        for model in &component.models {
            let Some(lod) = model.lods.iter().min_by_key(|l| l.level) else { continue };
            // Use the renderer's actual mesh/material association after CAS rebind,
            // including morphed heads. Dictionary order does not identify a face.
            for mesh in &lod.arena.meshes {
                let Some(material) = mesh.material.and_then(|id| lod.arena.materials.get(id)) else { continue };
                let Ok(guid) = crate::character::material_admission::diffuse_guid(material) else { continue };
                let Some(index) = scene.bound_texture_index(guid) else { continue };
                if !zones.contains(&6) && zones.contains(&FRONT_TORSO)
                    && !material.channels.iter().any(|ch| ch.shader_input == "decal")
                    && !lod.material_instances.iter().flat_map(|i| &i.materials).any(|mat|
                        mat.shader_parameters.iter().any(|p| p.channel_name == "diffuse" && p.asset_id == guid)
                        && custom.colours.iter().any(|c| c.key == 5 && c.model_id == model.asset_id
                            && c.material_id == mat.asset_id))
                {
                    continue;
                }
                let texture = &scene.textures[index].texture;
                // Online motion previews are at most 48px. Keep the native diffuse
                // resolution, but avoid expanding every remote skin to a 2K canvas.
                let limit = if crate::custom_graphics::online_motion::remote(custom) { 512 } else { 2048 };
                let proposed = [texture.width, texture.height]
                    .map(|v| v.saturating_mul(8).min(v.max(limit)) as usize);
                let (dims, maps) = mapped.entry(index).or_insert_with(|| (proposed, BTreeMap::new()));
                project(&mesh.geometry, *dims, zones, designs, !custom.is_male, maps);
                if std::env::var_os("SKATE2_TRACE_TATTOOS").is_some() {
                    eprintln!("Tattoo surface {} {guid:016x} {dims:?}: {:?}", component.name,
                        maps.iter().map(|(zone, entries)| (*zone, entries.len())).collect::<Vec<_>>());
                }
            }
        }
    }
    mapped
}

// The bottom of Rostral includes the upper sternum. Use one chart in bind
// space for both sides of that mesh seam, independent of each material's UVs.
fn upper_body([x, y, z]: [f32; 3]) -> Option<(usize, [f32; 2])> {
    if z < 0.005 || y < 1.065 { return None; }
    if y >= 1.485 && x.abs() <= 0.09 {
        return Some((7, [0.5 + x / 0.18, (1.575 - y) / 0.09]));
    }
    (x.abs() <= 0.215 && y <= 1.51).then_some((FRONT_TORSO, [0.5 + x / 0.43, (1.51 - y) / 0.445]))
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
        let [u, front] = [fraction(p[0], x), fraction(p[2], z)];
        // Same normalized stream conversion as surface_vertex and sample_upper_body.
        let bind = [p[0] * 2., p[1] * 2. + 0.8, p[2] * 2.];
        if zones.contains(&6) {
            if bind[1] < 1.575 { return upper_body(bind); }
            if front < 0.50 || x[1]-x[0] < 0.05 { return None; }
            Some((6, [(u - 0.08) / 0.84, (y[1] - p[1]) / (y[1] - 0.3875).max(1e-5)]))
        } else if zones.contains(&FRONT_TORSO) && bind[0].abs() <= 0.215 {
            upper_body(bind)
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
                if female && !zones.contains(&6)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neck_stops_at_collar_and_chest_has_a_shared_chart() {
        for point in [[0.,1.48,0.09], [-0.16,1.43,0.07], [0.16,1.43,0.07]] {
            assert_eq!(upper_body(point).unwrap().0, FRONT_TORSO);
        }
        assert_eq!(upper_body([0.,1.54,0.07]).unwrap().0, 7);
        assert_eq!(upper_body([0.32,1.37,0.05]), None);
        assert_eq!(upper_body([0.,1.39,-0.10]), None);
    }

    #[test]
    fn moving_ink_clears_the_previous_frame_and_can_overscan() {
        let still = Image { gif: None, width: 16, height: 16, pixels: vec![[255;4]; 256] };
        let mut source = still.clone();
        source.gif = Some(Arc::from([0u8; 2]));
        let patch = Patch::cell([16,0],[16,16],Arc::new(Ink::new(source).unwrap()));
        let mut drag = super::super::placement::Drag::new(Placement::default());
        let oversized = drag.step([0.,0.,1.],0,1.,50.);
        assert!(oversized.scale > 200);
        let mut motion = Motion::default();
        motion.add(patch, oversized);
        let plan = motion.plan(&Image { gif: None, width: 32, height: 16, pixels: vec![[255;4];512] }, 5).unwrap();
        let frame = |rgba| plan.paint(&[Arc::new(Image { pixels: vec![rgba; 256], ..still.clone() })]);
        let dark = frame([0,0,0,255]);
        assert_eq!(dark.origin, [16,0]);
        assert_ne!(dark.levels, frame([0,0,0,0]).levels);
        assert_eq!(frame([255;4]).levels, frame([0;4]).levels);
    }
}
