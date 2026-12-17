//! Place each logo in a private copy of its decal atlas.
use super::{Image, LOCAL, MATERIALS, TEXTURES, artwork as character_texture, garment};
use skate2_formats::{
    mount::MountSet,
    recipe::{CharacterRecipe, customizations::TextureStamp},
};
use std::{collections::HashSet, sync::Arc};

const SUFFIX: &str = "#cg-placement=";
const EDGE: usize = 512;
const DECK_ATLAS: [usize; 2] = [2048, 1024];
const DECK_PATCH_ORIGIN: [usize; 2] = [384, 0];
const DECK_PATCH_SIZE: [usize; 2] = [256, 512];
const ATLAS_SUFFIX: &str = "#cg-atlas=";
type Bounds = [f32; 4];

// Retail Skate 3 CAS model StampUVConstraintQ1â€“Q4, in top/bottom/left/right order.
const TORSOS: &[(u64, [Bounds; 4])] = &[
    (
        0xe8361ff6f3db4e6d,
        [
            [0.90, 0.495, 0.045, 0.455],
            [0.965, 0.495, 0.60, 0.90],
            [0.48, 0.01, 0.16, 0.38],
            [0.48, 0.01, 0.63, 0.83],
        ],
    ),
    (
        0x801095192c838106,
        [
            [0.98, 0.48, 0.13, 0.37],
            [0.98, 0.48, 0.64, 0.86],
            [0.48, 0.25, 0.05, 0.45],
            [0.48, 0.25, 0.55, 0.95],
        ],
    ),
    (
        0xa68f7c7e30bfd4ed,
        [
            [0.99, 0.475, 0.08, 0.405],
            [0.97, 0.475, 0.61, 0.90],
            [0.46, 0.0, 0.07, 0.45],
            [0.46, 0.0, 0.59, 0.90],
        ],
    ),
    (
        0xc620cb8d10a788b4,
        [
            [0.98, 0.50, 0.18, 0.42],
            [0.98, 0.50, 0.63, 0.85],
            [0.48, 0.0, 0.18, 0.42],
            [0.48, 0.0, 0.635, 0.855],
        ],
    ),
    (
        0x9cb8c88c26a91fa1,
        [
            [0.95, 0.50, 0.10, 0.41],
            [0.98, 0.50, 0.63, 0.85],
            [0.48, 0.0, 0.145, 0.365],
            [0.48, 0.0, 0.64, 0.855],
        ],
    ),
    (
        0xa68f457e30bfe89c,
        [
            [0.99, 0.475, 0.08, 0.405],
            [0.97, 0.475, 0.61, 0.90],
            [0.46, 0.0, 0.07, 0.45],
            [0.46, 0.0, 0.59, 0.90],
        ],
    ),
    (
        0xc620d08d10a795bb,
        [
            [0.975, 0.50, 0.17, 0.39],
            [0.975, 0.50, 0.62, 0.83],
            [0.48, 0.0, 0.18, 0.40],
            [0.48, 0.0, 0.62, 0.845],
        ],
    ),
    (
        0xdb15119fd40f6f58,
        [
            [0.845, 0.485, 0.07, 0.48],
            [0.72, 0.485, 0.625, 0.87],
            [0.43, 0.015, 0.135, 0.335],
            [0.43, 0.015, 0.68, 0.88],
        ],
    ),
    (
        0x862d97f973760883,
        [
            [0.94, 0.48, 0.08, 0.42],
            [0.97, 0.48, 0.58, 0.92],
            [0.47, 0.0, 0.01, 0.47],
            [0.47, 0.0, 0.52, 0.98],
        ],
    ),
    (
        0xa37b8e2e92feebb4,
        [
            [0.965, 0.48, 0.14, 0.43],
            [0.96, 0.48, 0.615, 0.89],
            [0.47, 0.0, 0.15, 0.39],
            [0.47, 0.0, 0.625, 0.88],
        ],
    ),
    (
        0xc53f0b3dc2ebef07,
        [
            [0.97, 0.485, 0.15, 0.43],
            [0.97, 0.485, 0.68, 0.89],
            [0.47, 0.0, 0.13, 0.45],
            [0.47, 0.0, 0.59, 0.935],
        ],
    ),
    (
        0xa37b892e92fee262,
        [
            [0.965, 0.48, 0.14, 0.43],
            [0.96, 0.48, 0.615, 0.89],
            [0.47, 0.0, 0.15, 0.39],
            [0.47, 0.0, 0.625, 0.88],
        ],
    ),
    (
        0x9e190769b33f02ed,
        [
            [0.97, 0.49, 0.15, 0.37],
            [0.975, 0.50, 0.64, 0.865],
            [0.475, 0.0, 0.14, 0.37],
            [0.485, 0.0, 0.635, 0.86],
        ],
    ),
];

// Calibrated against the retail Primary Skate graphic at neutral placement.
pub const MAX_DECK_SCALE: i16 = 580;

pub(crate) fn uses_native_deck(model: u64, arena: u64) -> bool {
    super::model_projections().contains_key(&arena) || model == 0xa841_a65d_5c4d_d593
}

pub fn locations(model: u64) -> Option<&'static [Bounds; 4]> {
    let model = if super::model_projections().is_empty() {
        model
    } else {
        match model {
            0xef5f293a6134747f => 0x801095192c838106,
            0x99d51597a9cd41a6 => 0x862d97f973760883,
            _ => model,
        }
    };
    TORSOS
        .iter()
        .find(|(id, _)| *id == model)
        .map(|(_, bounds)| bounds)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub location: u8,
    pub x: i16,
    pub y: i16,
    pub scale: i16,
    pub rotation: i16,
    pub width:i16, pub height:i16, pub opacity:i16, pub mirror:bool,
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            location: 0,
            x: 0,
            y: 0,
            scale: 100,
            rotation: 0, width:100,height:100,opacity:100,mirror:false,
        }
    }
}

pub fn base_path(path: &str) -> &str {
    path.split_once(ATLAS_SUFFIX)
        .or_else(|| path.split_once(SUFFIX))
        .map_or(path, |(base, _)| base)
}

pub fn local_slot(path: &str) -> Option<usize> {
    base_path(path)
        .strip_prefix(LOCAL)?
        .parse::<usize>()
        .ok()?
        .checked_sub(1)
        .filter(|&slot| slot < MATERIALS.len())
}

impl Placement {
    pub fn read(path: &str) -> Option<Self> {
        let (values, legacy) = if let Some((_, values)) = path.split_once(ATLAS_SUFFIX) {
            (values, false)
        } else {
            (path.split_once(SUFFIX)?.1, true)
        };
        let (location, values) = values.split_once(',')?;
        Self::parse_values(location.parse().ok()?, values, legacy)
    }

    pub(super) fn parse_values(location: u8, values: &str, legacy: bool) -> Option<Self> {
        let mut values = values.split(',').map(str::parse::<i16>);
        let x = values.next()?.ok()?;
        let y = values.next()?.ok()?;
        let scale = values.next()?.ok()?;
        let rotation = values.next()?.ok()?;
        let mut optional=|default|values.next().map_or(Some(default),|r|r.ok());
        let width=optional(100)?.clamp(20,250);
        let height=optional(100)?.clamp(20,250);
        let opacity=optional(100)?.clamp(0,100);
        let mirror=optional(0)?!=0;
        if values.next().is_some()
            || !(0..4).contains(&location)
            || !(-500..=500).contains(&x)
            || !(-500..=500).contains(&y)
            || !(10..=MAX_DECK_SCALE).contains(&scale)
            || !(0..360).contains(&rotation)
        {
            return None;
        }
        Some(Self {
            location,
            x: if legacy { x.clamp(-100, 100) * 3 } else { x },
            y: if legacy { y.clamp(-100, 100) * 3 } else { y },
            scale,
            rotation,width,height,opacity,mirror,
        })
    }

    pub fn write(self, path: &mut String) {
        use std::fmt::Write as _;
        path.truncate(base_path(path).len());
        let Self {
            location,
            x,
            y,
            scale,
            rotation,..
        } = self;
        write!(path, "{ATLAS_SUFFIX}{location},{x},{y},{scale},{rotation}").unwrap();
        self.write_effects(path);
    }
    pub(super) fn write_effects(self,path:&mut String){
        use std::fmt::Write as _;
        if (self.width,self.height,self.opacity,self.mirror)!=(100,100,100,false){
            write!(path,",{},{},{},{}",self.width,self.height,self.opacity,u8::from(self.mirror)).unwrap();
        }
    }
}

pub struct Decal {
    pub alias: u64,
    pub key: u8,
    layers: Vec<Layer>,
}

#[derive(Clone)]
struct Layer {
    placement: Placement,
    artwork: Artwork,
}

impl Decal {
    fn canvas(&self) -> Image {
        let (width, height) = if self.layers[0].artwork.native_deck {
            (DECK_ATLAS[0], DECK_ATLAS[1])
        } else {
            (EDGE, EDGE)
        };
        Image {
            gif: None,
            width,
            height,
            pixels: vec![[0; 4]; width * height],
        }
    }

    pub fn render(&self) -> Image {
        let mut image = self.canvas();
        for layer in &self.layers {
            layer.artwork.paint(layer.placement, &mut image);
        }
        image
    }

    pub(crate) fn animation(self) -> Option<super::Animation> {
        let mut sources = Vec::new();
        let mut slots = Vec::new();
        for (i, layer) in self.layers.iter().enumerate() {
            if let Some(bytes) = &layer.artwork.source.gif {
                let stream = sources.iter().position(|gif| Arc::ptr_eq(gif, bytes))
                    .unwrap_or_else(|| { sources.push(bytes.clone()); sources.len() - 1 });
                slots.push((i, stream));
            }
        }
        if sources.is_empty() { return None; }
        Some(super::Animation::new(sources, move |frames| {
            let mut layers = self.layers.clone();
            for &(layer, stream) in &slots {
                layers[layer].artwork.source = frames[stream].clone();
            }
            let decal = Decal { alias: self.alias, key: self.key, layers };
            // Match the editor's aligned patch. Never rebuild the full deck atlas per frame.
            let (image, origin, minimum) = if decal.layers[0].artwork.native_deck {
                let [width, height] = DECK_PATCH_SIZE;
                let mut patch = Image { gif: None, width, height, pixels: vec![[0; 4]; width * height] };
                for layer in &decal.layers {
                    render(&layer.artwork, layer.placement, &mut patch, DECK_ATLAS, DECK_PATCH_ORIGIN);
                }
                (patch, DECK_PATCH_ORIGIN.map(|v| v as u32), [2, 4])
            } else {
                (decal.render(), [0, 0], [1, 1])
            };
            super::DecalUpdate { asset: decal.alias, origin, levels: super::mip_levels(image, minimum) }
        }))
    }

    pub fn into_live(self, location: u8) -> Option<LiveArtwork> {
        let mut background = self.canvas();
        let mut active = None;
        let mut foreground = None;
        for layer in self.layers {
            if layer.placement.location == location {
                active = Some(layer.artwork);
            } else if layer.placement.location == location + 4 {
                foreground = Some(layer);
            } else {
                layer.artwork.paint(layer.placement, &mut background);
            }
        }
        Some(LiveArtwork {
            artwork: active?,
            foreground,
            background,
        })
    }
}

pub struct LiveArtwork {
    pub artwork: Artwork,
    foreground: Option<Layer>,
    background: Image,
}

impl LiveArtwork {
    pub fn preview(&self, placement: Placement) -> (Image, [u32; 2], [usize; 2]) {
        if self.artwork.native_deck {
            let [width, height] = DECK_PATCH_SIZE;
            let mut patch = Image {
                gif: None,
                width,
                height,
                pixels: vec![[0; 4]; width * height],
            };
            render(
                &self.artwork,
                placement,
                &mut patch,
                DECK_ATLAS,
                DECK_PATCH_ORIGIN,
            );
            // The patch begins on a 128-texel boundary. Finer mips can be
            // updated independently without touching adjacent texels.
            return (patch, DECK_PATCH_ORIGIN.map(|v| v as u32), [2, 4]);
        }
        let mut image = self.background.clone();
        self.artwork.paint(placement, &mut image);
        if let Some(layer) = &self.foreground {
            layer.artwork.paint(layer.placement, &mut image);
        }
        (image, [0, 0], [1, 1])
    }
}

#[derive(Clone)]
pub struct Artwork {
    source: Arc<Image>,
    bounds: Option<[Bounds; 4]>,
    key: u8,
    ink: Option<([usize; 2], [usize; 2])>,
    native_deck: bool,
    stock_hat: bool,
    is_male: bool,
}

impl Artwork {
    fn bounds(&self, placement: Placement) -> Bounds {
        self.bounds
            .map(|all| all[placement.location as usize % 4])
            .unwrap_or(match (self.key, self.native_deck) {
                (0, _) if !self.stock_hat && self.is_male => [0.97, 0.53, 0.04, 0.46],
                (0, _) if !self.stock_hat => [0.90, 0.46, 0.06, 0.58],
                // The retail deck has an empty authored constraint and uses
                // all of Q1. The printable mesh occupies a strip inside it.
                (2, true) => [1.0, 0.5, 0.0, 0.5],
                _ => [1.0, 0.0, 0.0, 1.0],
            })
    }

    fn half_span(&self, placement: Placement) -> [f32; 2] {
        let [u,v]=self.base_span(placement);
        [u*f32::from(placement.width)*0.01,v*f32::from(placement.height)*0.01]
    }
    fn base_span(&self, placement: Placement) -> [f32; 2] {
        let [top, bottom, left, right] = self.bounds(placement);
        let (origin, end) = self
            .ink
            .unwrap_or(([0, 0], [self.source.width - 1, self.source.height - 1]));
        if self.native_deck {
            let scale = f32::from(placement.scale) / 100.0 / inverse_default(2, 0);
            if self.ink.is_none() && super::canvas::rectangular(&self.source) {
                return [scale * 0.5, scale * 0.25];
            }
            return [
                scale * 0.5 * (end[0] - origin[0] + 1) as f32 / self.source.width as f32,
                scale * 0.5 * (end[1] - origin[1] + 1) as f32 / self.source.height as f32,
            ];
        }
        let aspect = (end[0] - origin[0] + 1) as f32 / (end[1] - origin[1] + 1) as f32;
        let fit = match (self.key, self.bounds.is_some()) {
            (2, _) => 0.66,
            (1, true) => 0.54,
            (1, false) => 0.72,
            _ => 0.58,
        };
        let mut span = [(right - left) * fit * 0.5, (top - bottom) * fit * 0.5];
        span[0] = span[0].min(span[1] * aspect);
        span[1] = span[1].min(span[0] / aspect);
        span.map(|v| v * f32::from(placement.scale) / 100.0)
    }

    pub fn constrain(&self, p: &mut Placement) {
        let [top, bottom, left, right] = self.bounds(*p);
        let [u, v] = self.half_span(*p);
        let [rx, ry] = rotated_span(*p, u, v);
        let [width, height] = [right - left, top - bottom];
        if self.native_deck {
            p.x = p.x.clamp(-250, 250);
            p.y = p.y.clamp(-250, 250);
        } else if self.key != 2 {
            let reduction = (width / (2.0 * rx)).min(height / (2.0 * ry)).min(1.0);
            p.scale = (f32::from(p.scale) * reduction).floor().max(10.0) as i16;
            let limit =
                |room: f32, art: f32| ((0.5 * room - art * reduction).max(0.0) * 1000.0) as i16;
            let x = limit(width, rx);
            let y = limit(height, ry);
            p.x = p.x.clamp(-x, x);
            p.y = p.y.clamp(-y, y);
        }
    }

    pub fn deck_uses_native_uv(&self) -> bool {
        self.native_deck
    }

    fn paint(&self, placement: Placement, canvas: &mut Image) {
        render(
            self,
            placement,
            canvas,
            [canvas.width, canvas.height],
            [0, 0],
        );
    }
}

pub fn inverse_default(key: u8, location: u8) -> f32 {
    // Retail CAS default table at 0x82fe84b0, with 0x82fe8630 choosing the shirt quadrant.
    match (key, location % 4) {
        (2, _) | (1, 2..=3) => 7.0,
        _ => 5.0,
    }
}

fn rotated_span(placement: Placement, u: f32, v: f32) -> [f32; 2] {
    let (sin, cos) = f32::from(placement.rotation).to_radians().sin_cos();
    [cos.abs() * u + sin.abs() * v, sin.abs() * u + cos.abs() * v]
}

fn for_target(recipe: &mut CharacterRecipe, stamp: &TextureStamp, mut visit: impl FnMut(&mut u64)) {
    let name = ["Hat", "OuterTorso", "SkateBoard"][stamp.key as usize];
    for component in recipe.components.iter_mut().filter(|c| c.name == name) {
        for model in component
            .models
            .iter_mut()
            .filter(|m| m.asset_id == stamp.model_id)
        {
            for lod in &mut model.lods {
                for material in lod
                    .material_instances
                    .iter_mut()
                    .flat_map(|i| &mut i.materials)
                    .filter(|m| m.asset_id == stamp.material_id)
                {
                    for decal in material
                        .shader_parameters
                        .iter_mut()
                        .filter(|p| p.channel_name == "decal")
                    {
                        visit(&mut decal.asset_id);
                    }
                }
            }
        }
    }
}

pub fn prepare(
    recipe: &CharacterRecipe,
    mounts: &MountSet,
    images: &[Option<Arc<Image>>],
) -> Option<(CharacterRecipe, Vec<Decal>)> {
    let custom = recipe.customizations.as_ref()?;
    let stamps: Vec<_> = custom
        .stamps
        .iter()
        .filter(|stamp| stamp.key < 3)
        .filter_map(|stamp| {
            let bounds = locations(stamp.model_id);
            let placement =
                Placement::read(&stamp.path).or_else(|| bounds.map(|_| Placement::default()))?;
            Some((stamp, placement, bounds))
        })
        .collect();
    if stamps.is_empty() {
        return None;
    }

    let mut patched = recipe.clone();
    let mut used: HashSet<_> = recipe
        .asset_requests("createacharacter")
        .into_iter()
        .map(|r| r.source_asset_id)
        .collect();
    let mut output = Vec::new();
    for (stamp, placement, bounds) in stamps {
        let mut original = None;
        for_target(&mut patched, stamp, |id| {
            original.get_or_insert(*id);
        });
        let Some(original) = original else { continue };
        let legacy_image = || {
            if let Some(name) = super::skate3_logo(&stamp.path) {
                character_texture::read_logo_path(
                    mounts,
                    &format!("data\\content\\customgraphics\\{name}.rx2"),
                )
                .ok()
                .map(Arc::new)
            } else {
                match local_slot(&stamp.path).filter(|&i|MATERIALS[i]==stamp.stamp_material_id).or_else(||MATERIALS
                    .iter()
                    .position(|&id| id == stamp.stamp_material_id))
                {
                    Some(index) if local_slot(&stamp.path) == Some(index) => {
                        images.get(index).cloned().flatten().or_else(|| super::sharing::get(custom, index).map(Arc::new))
                    }
                    Some(index) => super::sharing::get(custom, index)
                        .map(Arc::new)
                        .or_else(|| {
                            character_texture::read_logo(mounts, original)
                                .ok()
                                .map(Arc::new)
                        }),
                    None => character_texture::read_logo(mounts,
                        super::STOCK_LOGOS.get().and_then(|logos| logos.get(&stamp.stamp_material_id)).copied().unwrap_or(original))
                        .ok()
                        .map(Arc::new),
                }
            }
        };
        let layers: Vec<_> = if garment::packed(stamp) {
            garment::read(Some(stamp))
                .into_iter()
                .flatten()
                .filter_map(|graphic| {
                    let image = match graphic.logo {
                        garment::Logo::Skate2(id) => {
                            let texture = *super::STOCK_LOGOS.get()?.get(&id)?;
                            character_texture::read_logo(mounts, texture)
                                .ok()
                                .map(Arc::new)
                        }
                        garment::Logo::Skate3(id) => {
                            let name = super::skate3_logo_id(id)?;
                            character_texture::read_logo_path(
                                mounts,
                                &format!("data\\content\\customgraphics\\{name}.rx2"),
                            )
                            .ok()
                            .map(Arc::new)
                        }
                        garment::Logo::Local(index) => images
                            .get(index)
                            .cloned()
                            .flatten()
                            .or_else(|| super::sharing::get(custom, index).map(Arc::new)),
                    }?;
                    Some((
                        graphic.placement,
                        image,
                        matches!(graphic.logo, garment::Logo::Local(_)),
                    ))
                })
                .collect()
        } else {
            legacy_image()
                .map(|image| {
                    (
                        placement,
                        image,
                        MATERIALS.contains(&stamp.stamp_material_id),
                    )
                })
                .into_iter()
                .collect()
        };
        if layers.is_empty() {
            continue;
        }
        let aliases = TEXTURES
            .into_iter()
            .chain((0x6f50u64..=0x6f75).map(|id| (id << 32) | 0x03e3_87e6));
        let Some(alias) = aliases.filter(|id| !used.contains(id)).find(|id| {
            mounts.contains_path(&format!(
                "data\\content\\createacharacter\\texture\\0x{id:016x}.rx2"
            ))
        }) else {
            continue;
        };
        used.insert(alias);
        for_target(&mut patched, stamp, |id| *id = alias);
        let component = ["Hat", "OuterTorso", "SkateBoard"][stamp.key as usize];
        let mut replaced_geometry = false;
        for lod in patched
            .components
            .iter_mut()
            .filter(|c| c.name == component)
            .flat_map(|c| &mut c.models)
            .filter(|m| m.asset_id == stamp.model_id)
            .flat_map(|m| &mut m.lods)
        {
            if let Some(&replacement) = super::model_projections().get(&lod.arena_asset_id) {
                lod.arena_asset_id = replacement;
                replaced_geometry = true;
            }
        }
        output.push(Decal {
            alias,
            key: stamp.key,
            layers: layers
                .into_iter()
                .map(|(placement, image, local)| Layer {
                    placement,
                    artwork: Artwork {
                        // The deck uses the full creator canvas. Clothing fits the visible design
                        // just like a brand logo so transparent margins don't consume its range.
                        ink: if image.gif.is_some() && stamp.key != 2 {
                            // A moving design may be transparent in its first frame.
                            Some(([0, 0], [image.width - 1, image.height - 1]))
                        } else if local && stamp.key == 2 && super::canvas::rectangular(&image) {
                            None
                        } else {
                            character_texture::ink_bounds(&image)
                        },
                        source: image,
                        bounds: bounds.copied(),
                        key: stamp.key,
                        native_deck: stamp.key == 2
                            && (replaced_geometry || stamp.model_id == 0xa841a65d5c4dd593),
                        stock_hat: matches!(
                            stamp.model_id,
                            0xa64bffffa858b94a | 0xb55699af14b1e869
                        ),
                        is_male: custom.is_male,
                    },
                })
                .collect(),
        });
    }
    (!output.is_empty()).then_some((patched, output))
}

fn render(
    artwork: &Artwork,
    placement: Placement,
    canvas: &mut Image,
    atlas: [usize; 2],
    offset: [usize; 2],
) {
    let image = &artwork.source;
    let [top, bottom, left, right] = artwork.bounds(placement);
    let [u, v] = artwork.half_span(placement);
    let [width, height] = [2.0 * u, 2.0 * v];
    let (sin, cos) = f32::from(placement.rotation).to_radians().sin_cos();
    let [rx, ry] = rotated_span(placement, u, v);
    let center = [
        (left + right) * 0.5 + f32::from(placement.x) / 1000.0,
        (bottom + top) * 0.5 + f32::from(placement.y) / 1000.0,
    ];
    let (origin, end) = artwork
        .ink
        .unwrap_or(([0, 0], [image.width - 1, image.height - 1]));
    let size: [f32; 2] = std::array::from_fn(|i| (end[i] - origin[i] + 1) as f32);
    let px = |value: f32, axis: usize, length: usize| {
        (value * atlas[axis] as f32 - offset[axis] as f32).clamp(0.0, length as f32) as usize
    };
    let [mut x0, mut x1] = [
        px(left.max(center[0] - rx), 0, canvas.width),
        (px(right.min(center[0] + rx), 0, canvas.width) + 1).min(canvas.width),
    ];
    let [mut y0, mut y1] = [
        px(1.0 - top.min(center[1] + ry), 1, canvas.height),
        (px(1.0 - bottom.max(center[1] - ry), 1, canvas.height) + 1).min(canvas.height),
    ];
    if artwork.native_deck {
        x0 = x0.max(DECK_PATCH_ORIGIN[0].saturating_sub(offset[0]));
        y0 = y0.max(DECK_PATCH_ORIGIN[1].saturating_sub(offset[1]));
        x1 = x1.min((DECK_PATCH_ORIGIN[0] + DECK_PATCH_SIZE[0]).saturating_sub(offset[0]));
        y1 = y1.min((DECK_PATCH_ORIGIN[1] + DECK_PATCH_SIZE[1]).saturating_sub(offset[1]));
    }
    for row in y0..y1 {
        let y = (1.0 - ((offset[1] + row) as f32 + 0.5) / atlas[1] as f32) - center[1];
        for col in x0..x1 {
            let x = ((offset[0] + col) as f32 + 0.5) / atlas[0] as f32 - center[0];
            let a = 0.5 + (cos * x + sin * y) / width;
            let b = 0.5 - (-sin * x + cos * y) / height;
            if (0.0..1.0).contains(&a) && (0.0..1.0).contains(&b) {
                let a=if placement.mirror{1.-a}else{a};
                let mut pixel = sample(image, origin, end, [a * size[0] - 0.5, b * size[1] - 0.5]);
                pixel[3]=(i32::from(pixel[3])*i32::from(placement.opacity)/100) as u8;
                if pixel[3] != 0 {
                    let dst = &mut canvas.pixels[row * canvas.width + col];
                    *dst = composite(pixel, *dst);
                }
            }
        }
    }
}

fn composite(front: [u8; 4], back: [u8; 4]) -> [u8; 4] {
    if front[3] == 255 || back[3] == 0 {
        return front;
    }
    let a = u32::from(front[3]) * 255;
    let b = u32::from(back[3]) * (255 - u32::from(front[3]));
    let mut pixel = std::array::from_fn(|i| {
        ((u32::from(front[i]) * a + u32::from(back[i]) * b) / (a + b)) as u8
    });
    pixel[3] = ((a + b + 127) / 255) as u8;
    pixel
}

fn sample(image: &Image, origin: [usize; 2], end: [usize; 2], xy: [f32; 2]) -> [u8; 4] {
    let [x, y] = std::array::from_fn(|i| xy[i].clamp(0.0, (end[i] - origin[i]) as f32));
    let fx = x.fract();
    let fy = y.fract();
    let x0 = x as usize + origin[0];
    let y0 = y as usize + origin[1];
    let x1 = (x0 + 1).min(end[0]);
    let y1 = (y0 + 1).min(end[1]);
    let weights = [
        (1.0 - fx) * (1.0 - fy),
        fx * (1.0 - fy),
        (1.0 - fx) * fy,
        fx * fy,
    ];
    let pixels = [
        image.pixels[y0 * image.width + x0],
        image.pixels[y0 * image.width + x1],
        image.pixels[y1 * image.width + x0],
        image.pixels[y1 * image.width + x1],
    ];
    let mut rgba = [0.0; 4];
    for (pixel, weight) in pixels.into_iter().zip(weights) {
        let alpha = f32::from(pixel[3]) * weight;
        rgba[3] += alpha;
        for channel in 0..3 {
            rgba[channel] += f32::from(pixel[channel]) * alpha;
        }
    }
    if rgba[3] < 0.5 {
        return [0; 4];
    }
    [
        (rgba[0] / rgba[3]).round() as u8,
        (rgba[1] / rgba[3]).round() as u8,
        (rgba[2] / rgba[3]).round() as u8,
        rgba[3].round() as u8,
    ]
}

