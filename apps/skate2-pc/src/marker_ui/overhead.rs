//! Read the city's visual stream one section at a time. A parallel, straight
//! down projection keeps rooftops and roads on the same world grid, including
//! across tile boundaries. Never change the live camera or streaming focus.
use skate2_core::{
    presentation::{PresentationArena, PresentationMaterialValue},
    ui::city_map::SIZE,
};
use skate2_formats::{
    mount::MountSet,
    render::{NativeVertexAttributeValues as Values, PRIMITIVE_TYPE_TRIANGLE_LIST, VertexSemantic},
    stream::{CollectionMap, CollectionPayload, decode_arena},
};
use std::collections::HashMap;
const STREAM: &str = r"data\content\world\stream";
pub(super) const LOCAL:&str="studio_local.texture";
pub(crate) use skate2_core::ui::region::Layout;
struct Sheet {
    layout:Layout,
    height: Vec<i16>,
    color: Vec<[u8; 4]>,
}

type Tile = (usize, usize, Vec<u8>);
fn uv(values: Option<&Values>, i: usize) -> [f32; 2] {
    match values {
        Some(Values::Float2(v)) => v.get(i).copied(),
        Some(Values::Float3(v)) => v.get(i).map(|v| [v[0], v[1]]),
        Some(Values::Float4(v)) => v.get(i).map(|v| [v[0], v[1]]),
        _ => None,
    }
    .unwrap_or_default()
}
impl Sheet {
    fn project(&mut self, a: &PresentationArena, tiles: &HashMap<u64, Tile>) {
        for inst in &a.instances {
            let Some(model) = inst.render_model.and_then(|i| a.models.get(i)) else {
                continue;
            };
            let m = inst.transform;
            for part in &model.meshes {
                let Some(mesh) = a.meshes.get(part.mesh_index) else {
                    continue;
                };
                let Some(material) = part
                    .material
                    .or(mesh.material)
                    .and_then(|i| a.materials.get(i))
                else {
                    continue;
                };
                let effect = material
                    .effect
                    .as_ref()
                    .map_or("", |e| e.serialized_name.as_str());
                if effect.starts_with("godray.")
                    || effect.starts_with("glare.")
                    || effect.starts_with("proxyworld.")
                {
                    continue;
                }
                let ocean = effect.starts_with("ocean.");
                let ground = effect.starts_with("terrain.");
                let texture = material.channels.iter().find_map(|ch| {
                    let PresentationMaterialValue::Raster { guid, .. } = &ch.value else {
                        return None;
                    };
                    if !["diffuse","skate1Diffuse","skate1TreeDiffuse","skate1SignalDiffuse"]
                        .iter().any(|key|ch.shader_input.eq_ignore_ascii_case(key)) {
                        return None;
                    }
                    tiles.get(guid)
                });
                let geo = &mesh.geometry;
                let tex = geo
                    .attributes
                    .iter()
                    .find(|v| v.semantic == VertexSemantic::TextureCoordinate(0))
                    .map(|v| &v.values);
                let mut vertices = Vec::with_capacity(geo.positions.len());
                for (i, &[x, y, z]) in geo.positions.iter().enumerate() {
                    let world = |j: usize| x * m[j] + y * m[4 + j] + z * m[8 + j] + m[12 + j];
                    let [u, v] = uv(tex, i);
                    vertices.push([(world(0)-self.layout.center[0])*4096./self.layout.span + 2048., (world(2)-self.layout.center[1])*4096./self.layout.span + 2048., world(1), u, v]);
                }
                for d in &geo.draws {
                    if d.primitive_type != PRIMITIVE_TYPE_TRIANGLE_LIST {
                        continue;
                    }
                    let Some(indices) = geo
                        .indices
                        .get(d.start_index as usize..)
                        .and_then(|v| v.get(..d.index_count as usize))
                    else {
                        continue;
                    };
                    for tri in indices.chunks_exact(3) {
                        let get = |k: usize| {
                            vertices.get((tri[k] as i64 + d.base_vertex_index as i64) as usize)
                        };
                        if let (Some(&a), Some(&b), Some(&c)) = (get(0), get(1), get(2)) {
                            self.triangle(a, b, c, texture, ocean, ground);
                        }
                    }
                }
            }
        }
    }

    fn triangle(
        &mut self,
        a: [f32; 5],
        b: [f32; 5],
        c: [f32; 5],
        texture: Option<&Tile>,
        ocean: bool,
        ground: bool,
    ) {
        let (bx, by, cx, cy) = (b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]);
        let det = bx * cy - cx * by;
        if det.abs() < 0.001 {
            return;
        }
        let limits = |i: usize| {
            (a[i].min(b[i]).min(c[i]).ceil() as usize)
                ..(a[i].max(b[i]).max(c[i]).floor() as usize)
                    .saturating_add(1)
                    .min(SIZE)
        };
        for y in limits(1) {
            for x in limits(0) {
                let (dx, dy) = (x as f32 - a[0], y as f32 - a[1]);
                let p = (dx * cy - dy * cx) / det;
                let q = (dy * bx - dx * by) / det;
                if p.min(q) < -0.00001 || p + q > 1.00001 {
                    continue;
                }
                let interp = |i: usize| a[i] + p * (b[i] - a[i]) + q * (c[i] - a[i]);
                let idx = y * SIZE + x;
                let h = (interp(2) * 32.) as i16;
                if h < self.height[idx] {
                    continue;
                }
                let color = if ocean {
                    [0; 4]
                } else if let Some((w, h, pixels)) = texture {
                    let sample =
                        |i, n: usize| ((interp(i).rem_euclid(1.) * n as f32) as usize).min(n - 1);
                    let at = (sample(4, *h) * w + sample(3, *w)) * 4;
                    if pixels[at + 3] < 105 {
                        continue;
                    }
                    [pixels[at + 2], pixels[at + 1], pixels[at], 255]
                } else if ground {
                    [78, 107, 93, 255]
                } else {
                    [128, 138, 142, 255]
                };
                self.height[idx] = h;
                self.color[idx] = color;
            }
        }
    }
}

fn visit(mounts: &MountSet, world:&str, kind: &str, mut consume: impl FnMut(PresentationArena)) -> Option<()> {
    let idx =
        CollectionMap::parse(&mounts.read_path(&format!(r"{STREAM}\{world}\{world}_{kind}.xsm")).ok()?).ok()?;
    for entry in idx
        .collections
        .iter()
        .filter(|e| world!="BAM" || e.filename.ends_with("_high"))
    {
        let Ok(xsf) = mounts.read_path(&format!(r"{STREAM}\{world}\{}.xsf", entry.filename)) else {
            continue;
        };
        let Some(payload) = xsf.get(entry.payload_offset as usize..) else {
            continue;
        };
        let Ok(file) = CollectionPayload::parse(payload, entry.asset_count) else {
            continue;
        };
        for block in &file.assets {
            let Ok(decoded) = decode_arena(&payload[block.data_range.clone()]) else {
                continue;
            };
            let Ok(a) = skate2_formats::rw4::Arena::parse(&decoded.resources) else {
                continue;
            };
            if let Ok(a) =
                skate2_core::mounted_character_scene::own_presentation_arena(&a, &decoded.resources)
            {
                consume(a);
            }
        }
    }
    Some(())
}

fn bake(mounts: &MountSet,world:&str,layout:Layout) -> Option<Vec<u8>> {
    use skate2_formats::material::{PIXEL_FORMAT_DXT1, PIXEL_FORMAT_DXT5, PIXEL_FORMAT_LIN_DXT5};
    let mut tiles = HashMap::new();
    let collect=|a:&PresentationArena, tiles:&mut HashMap<u64,Tile>| {
        for t in &a.textures {
            if tiles.len() >= 8192 || tiles.contains_key(&t.guid) {
                continue;
            }
            let bc3 = match t.pixel_format {
                PIXEL_FORMAT_DXT1 => false,
                PIXEL_FORMAT_DXT5 | PIXEL_FORMAT_LIN_DXT5 => true,
                _ => continue,
            };
            let Some(level) = t
                .linear_levels
                .iter()
                .find(|l| l.width.min(l.height) > 0 && l.width.max(l.height) <= 64)
            else {
                continue;
            };
            if let Ok(pixels) = crate::gpu_renderer::texture_bc::expand(level, bc3) {
                tiles.insert(
                    t.guid,
                    (level.width as usize, level.height as usize, pixels),
                );
            }
        }
    };
    let _=visit(mounts,world,"Tex",|a|collect(&a,&mut tiles));
    if tiles.is_empty() && world=="BAM" {
        return None;
    }
    let mut sheet = Sheet {layout,
        height: vec![i16::MIN; SIZE * SIZE],
        color: vec![[0; 4]; SIZE * SIZE],
    };
    visit(mounts,world,"Pres", |a| {
        if world!="BAM" {collect(&a,&mut tiles);}
        sheet.project(&a, &tiles);
    })?;
    if world!="BAM" {
        let painted=sheet.color.iter().filter(|p|p[3]!=0).count();
        eprintln!("Studio map {world}: {layout:?}, {} materials, {painted} pixels",tiles.len());
        if painted<256 {return None;}
    }
    drop(tiles);
    // The edge of the streamed landscape is a grid of rectangular apron
    // meshes. Fade that untextured apron with distance to actual scenery,
    // never crop roads or adjust geometry to fit a drawn coastline.
    let n = sheet.color.len();
    let mut edge: Vec<u8> = sheet
        .color
        .iter()
        .map(|p| match *p {
            [_,_,_,255] if world!="BAM" => 0,
            [128, 138, 142, 255] | [78, 107, 93, 255] | [0, 0, 0, 0] => 255,
            _ => 0,
        })
        .collect();
    if !edge.contains(&0) {
        return None;
    }
    for i in SIZE + 1..n - 1 {
        edge[i] = edge[i]
            .min(edge[i - 1].min(edge[i - SIZE]).saturating_add(2))
            .min(edge[i - SIZE - 1].min(edge[i - SIZE + 1]).saturating_add(3));
    }
    for i in (1..n - SIZE - 1).rev() {
        edge[i] = edge[i]
            .min(edge[i + 1].min(edge[i + SIZE]).saturating_add(2))
            .min(edge[i + SIZE - 1].min(edge[i + SIZE + 1]).saturating_add(3));
    }
    // The north edge contains clipped, distant backdrop polygons.
    // Feather the outer border so a pan cannot expose the texture seam.
    for (i, d) in edge.iter_mut().enumerate() {
        let (x, z) = (i % SIZE, i / SIZE);
        let border = x.min(z).min(SIZE - 1 - x).min(SIZE - 1 - z);
        let fade = 255usize.saturating_sub(border.saturating_sub(54) * 3);
        *d = (*d).max(fade as u8);
    }
    let land: Vec<bool> = sheet
        .color
        .iter()
        .zip(&edge)
        .map(|(p, &d)| p[3] != 0 && d < 255)
        .collect();
    for (i, p) in sheet.color.iter_mut().enumerate() {
        if !land[i] {
            let near = |d: usize| {
                [1, SIZE, SIZE - 1, SIZE + 1].iter().any(|k| {
                    [i.wrapping_sub(d * k), i + d * k]
                        .iter()
                        .any(|&j| land.get(j) == Some(&true))
                })
            };
            let foam = if edge[i] == 255 {
                0
            } else if near(2) {
                38
            } else if near(6) {
                19
            } else if near(13) {
                9
            } else {
                0
            };
            *p = [38 + foam, 34 + foam, 22 + foam, 255];
            continue;
        }

        let y = sheet.height[i] as f32;
        let mut shade = 1.06;
        if *p == [78, 107, 93, 255] {
            let dx = (sheet.height[i.saturating_sub(3)] as f32 - y) / 130.;
            let dy = (sheet.height[i.saturating_sub(3 * SIZE)] as f32 - y) / 130.;
            shade += ((dx + dy) * 0.38).clamp(-0.32, 0.35)
                + ((i as u32).wrapping_mul(0x9e3779b9) >> 28) as f32 * 0.009;
        }
        for d in [1, 3, 7, 14, 25, 38] {
            let h = sheet
                .height
                .get(i.wrapping_sub((SIZE + 1) * d))
                .copied()
                .unwrap_or(i16::MIN);
            if h as f32 - y > 38. * d as f32 {
                shade -= 0.075;
            }
        }
        let f = (edge[i] as f32 / 255.).clamp(0., 1.);
        let blend = f * f * (3. - 2. * f);
        for (c, bg) in p[0..3].iter_mut().zip([38., 34., 22.]) {
            *c = (((*c as f32 - 100.) * 1.12 + 100.) * shade * (1. - blend) + bg * blend) as u8;
        }
    }

    Some(sheet.color.into_flattened())
}

use skate2_core::texture::NativeTexture;
use std::sync::{Arc, Once, OnceLock};
static START: Once = Once::new();
static ATLAS: OnceLock<Option<NativeTexture>> = OnceLock::new();
pub(super) const IMAGE: &str = "studio_overhead.texture";

pub(crate) fn start(mounts: Arc<MountSet>) {
    START.call_once(|| {
        if let Err(error) = std::thread::Builder::new()
            .name("Studio overhead map".into())
            .spawn(move || {
                let start = std::time::Instant::now();
                let image = load(&mounts,"BAM",Layout::MAIN);
                eprintln!(
                    "Studio overhead map: {} in {:.2}s",
                    if image.is_some() {
                        "ready"
                    } else {
                        "using original"
                    },
                    start.elapsed().as_secs_f32()
                );
                let _ = ATLAS.set(image);
            })
        {
            let _ = ATLAS.set(None);
            eprintln!("Studio overhead map unavailable: {error}");
        }
    });
}
pub(super) fn pending() -> bool { ATLAS.get().is_none() }
pub(super) fn ready() -> Option<&'static NativeTexture> {
    ATLAS.get()?.as_ref()
}

// Preserve the full-resolution samples at
// maximum zoom, then successively smaller levels for the overview.
fn downsample(pixels: &[u8], size: usize) -> Vec<u8> {
    let mut next = Vec::with_capacity(size * size);
    for pair in pixels.chunks_exact(size * 8) {
        let (top, bottom) = pair.split_at(size * 4);
        for (a, b) in top.chunks_exact(8).zip(bottom.chunks_exact(8)) {
            for k in 0..4 {
                next.push(
                    ((a[k] as u16 + a[k + 4] as u16 + b[k] as u16 + b[k + 4] as u16 + 2) / 4) as u8,
                );
            }
        }
    }
    next
}
fn texture(mut pixels: Vec<u8>) -> NativeTexture {
    use skate2_formats::material::*;
    let mut linear_levels = Vec::new();
    let mut size = SIZE;
    for level in 0..5 {
        let width = size as u32;

        linear_levels.push(LinearTextureLevel {
            level,
            face: 0,
            width,
            height: width,
            width_in_blocks: width,
            height_in_blocks: width,
            bytes_per_block: 4,
            row_pitch: width * 4,
            data: pixels,
        });
        if level == 4 {
            break;
        }
        pixels = downsample(&linear_levels[level as usize].data, size);
        size /= 2;
    }
    NativeTexture {
        dictionary_index: 0,
        guid: 0,
        name: IMAGE.into(),
        texture_type: TextureType::TwoDimensional,
        endian: TextureEndian::None,
        width: linear_levels[0].width,
        height: linear_levels[0].height,
        depth: 1,
        mip_levels: linear_levels.len() as u32,
        pixel_format: PIXEL_FORMAT_A8R8G8B8,
        packed_mips: false,
        mip_data_offset: 0,
        encoded_data: Vec::new(),
        linear_levels,
    }
}

use std::path::{Path, PathBuf};

// Version only the artwork recipe. Lighting preferences, UI settings,
// unrelated archive changes and new executables leave this image alone.
fn cache_file(mounts: &MountSet,world:&str) -> Option<PathBuf> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut key = DefaultHasher::new();
    "studio-map-v3-full".hash(&mut key);
    if world!="BAM" {world.hash(&mut key);}
    if skate2_core::skate1_city::is_city(world) {"skate1-materials-5100".hash(&mut key);}
    let dlc = mounts.dlc_archives();
    let mut sources = std::collections::BTreeSet::new();
    for kind in ["Pres", "Tex"] {
        for suffix in ["xsm", "xst"] {
            let name = format!(r"{STREAM}\{world}\{world}_{kind}.{suffix}");
            let Some(bytes) = mounts.read_path(&name).ok() else {
                continue;
            };
            bytes.hash(&mut key);
            for archive in mounts
                .archives()
                .iter()
                .chain(dlc.iter().map(AsRef::as_ref))
            {
                if archive.archive().find_path(&name).is_some() {
                    let path = archive.data_path();
                    if let Some(source) = path.ancestors().find(|p| p.is_file()) {
                        sources.insert(source);
                    }
                }
            }
        }
    }
    for source in sources {
        let meta = source.metadata().ok()?;
        meta.len().hash(&mut key);
        meta.modified().ok()?.hash(&mut key);
    }
    let root = std::env::var_os("SKATE2_SAVE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("saves"));
    Some(
        root.join("cache")
            .join(format!("studio-map-{:016x}.png", key.finish())),
    )
}

fn read_image(path: &Path) -> Option<Vec<u8>> {
    use image::{ImageDecoder, codecs::png::PngDecoder};
    let file = std::fs::File::open(path).ok()?;
    if file.metadata().ok()?.len() > 72 * 1024 * 1024 {
        return None;
    }
    let decoder = PngDecoder::new(std::io::BufReader::new(file)).ok()?;
    if decoder.dimensions() != (SIZE as u32, SIZE as u32) || decoder.color_type() != image::ColorType::Rgba8 {
        return None;
    }
    let mut data = vec![0; SIZE * SIZE * 4];
    decoder.read_image(&mut data).ok()?;
    for p in data.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    Some(data)
}
fn store_image(path: &Path, mut pixels: Vec<u8>) -> std::io::Result<()> {
    use image::ImageEncoder;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = std::fs::File::create_new(&temp)?;
    for p in pixels.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    let result = image::codecs::png::PngEncoder::new(&mut file)
        .write_image(&pixels, SIZE as u32, SIZE as u32, image::ExtendedColorType::Rgba8)
        .map_err(std::io::Error::other);
    drop(file);
    if let Err(e) = result.and_then(|_| std::fs::rename(&temp, path)) {
        let _ = std::fs::remove_file(&temp);
        return Err(e);
    }
    Ok(())
}
pub(crate) fn load(mounts: &MountSet,world:&str,layout:Layout) -> Option<NativeTexture> {
    let cache = cache_file(mounts,world);
    if let Some(path) = &cache
        && let Some(pixels) = read_image(path)
    {
        eprintln!("Studio overhead map: loaded {}", path.display());
        return Some(texture(pixels));
    }
    let data = bake(mounts,world,layout)?;
    if let Some(path) = &cache {
        if let Err(err) = store_image(path, data.clone()) {
            eprintln!("Cannot cache {}: {err}", path.display());
        } else {
            eprintln!("Studio overhead map: created {}", path.display());
        }
    }
    Some(texture(data))
}

/// Keep at most one additional city on the GPU. Finish an in-flight bake
/// before starting another, even if the player changes maps rapidly.
#[derive(Default)]
pub(super) struct LocalAtlas {
    worker:Option<std::thread::JoinHandle<(String,Option<(Layout,NativeTexture)>)>>,
    completed:Option<(String,Option<Layout>)>,
}
impl LocalAtlas {
    pub fn unavailable(&self, world: &str) -> bool {
        self.completed.as_ref().is_some_and(|(name,layout)|name == world && layout.is_none())
    }
    pub fn update(&mut self,mounts:&Arc<MountSet>,world:&str)->Option<NativeTexture>{
        if self.worker.as_ref().is_some_and(|t| t.is_finished()) {
            if let Ok((name,result))=self.worker.take()?.join() && name==world {
                self.completed=Some((name,result.as_ref().map(|r|r.0)));
                return result.map(|r|r.1);
            }
        }
        if self.worker.is_some() || self.completed.as_ref().is_some_and(|r|r.0==world){return None;}
        let name=world.to_owned();
        let sources=skate2_core::skate3::linked().filter(|s|s.district(world).is_some())
            .map_or_else(||Arc::clone(mounts),|s|Arc::clone(&s.mounts));
        self.worker=std::thread::Builder::new().name("Studio district map".into()).spawn(move||{
            let image=Layout::for_world(&sources,&name).and_then(|layout|{
                let mut tex=load(&sources,&name,layout)?;
                tex.name=LOCAL.into();
                Some((layout,tex))
            });
            (name,image)
        }).ok();
        None
    }
    pub fn layout(&self,world:&str)->Option<Layout>{
        self.completed.as_ref().filter(|r|r.0==world)?.1
    }
}

use skate2_core::ui::map_menu::{MapCategory, MapLocation, MapMenuSnapshot};

#[derive(Default)]
pub(super) struct Preview {
    pub unavailable: bool,
    pub active: String,
    pub world: String,
    pub key: Option<u64>,
    pub layout: Option<Layout>,
    pub points: Vec<MapLocation>,
    pub mounts: Option<Arc<MountSet>>,
}
impl Preview {
    pub fn select(&mut self, snapshot: &MapMenuSnapshot, locations: &[MapLocation]) {
        let linked = skate2_core::skate3::linked();
        let stream = |world: &str| {
            linked
                .as_ref()?
                .districts
                .iter()
                .find(|d| {
                    d.spec.world.eq_ignore_ascii_case(world) || d.spec.stream.eq_ignore_ascii_case(world)
                })
                .map(|d| d.spec.stream)
        };
        if let Some(name) = stream(&self.active)
            && self.active != name
        {
            self.active = name.into();
        }
        let mut next = self.active.as_str();
        self.key = None;
        if snapshot.visible {
            if let Some(career) = &snapshot.career {
                if !matches!(&career.title, skate2_core::challenge::stuff_menu::MenuText::Copied(title) if title == skate2_core::challenge::stuff_menu::ROOT_HAL)
                {
                    next = career.preview_world.as_deref().unwrap_or(next);
                }
                self.key = career.preview_key;
            } else {
                let rows = snapshot.rows(locations);
                let row = rows.get(snapshot.selected);
                self.key = snapshot
                    .info_location
                    .or_else(|| row.and_then(|r| r.location_key));
                let category = row.map_or(snapshot.category, |r| r.category);
                if category == MapCategory::Skate1 {
                    next = skate2_core::skate1_city::map_stream();
                } else if let Some(i) = category.skate3_area()
                    && let Some(d) = linked.as_ref().and_then(|data| data.districts.get(i))
                {
                    next = d.spec.stream;
                } else if snapshot.category != MapCategory::Root && category != MapCategory::Downloaded {
                    next = "BAM";
                }
            }
        }
        if let Some(atlas) = &snapshot.atlas {
            // Preview the tab even at the root and while skating another city.
            // A local DLC location may point at its own stream.
            let preview = snapshot.career.as_ref().and_then(|c| c.preview_world.as_deref());
            next = match atlas.tab {
                1 => skate2_core::skate1_city::map_stream(),
                2 => preview.unwrap_or("BAM"),
                _ => preview.unwrap_or(next),
            };
        }
        next = stream(next).unwrap_or(next);
        if self.world != next {
            self.world = next.into();
            self.points = if skate2_core::skate1_city::is_city(next) {
                skate2_core::ui::map_menu::skate1_locations().collect()
            } else if let Some(d) = linked.as_ref().and_then(|data| data.district(next)) {
                skate2_core::ui::map_menu::skate3_locations()
                    .into_iter()
                    .filter(|p| d.spots.iter().any(|s| s.key == p.key))
                    .collect()
            } else {
                Vec::new()
            };
        }
    }
    pub fn nearest(&self, position: [f32; 2], locations: &[MapLocation]) -> Option<String> {
        let main = self.active == "BAM";
        if self.world != self.active {
            return None;
        }
        let points = if main { locations } else { &self.points };
        let distance = |p: &MapLocation| {
            let [x, z] = p.world_position;
            (x - position[0]).hypot(z - position[1])
        };
        points
            .iter()
            .filter(|p| {
                (!main || !p.icon.is_empty()) && p.world_position != [0.; 2] && !p.localization_key.is_empty()
            })
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .map(|p| p.localization_key.clone())
    }
}

// Keep a compact mip chain for each linked district. Build at most one
// sheet at a time, in tab order. The existing 4K caches and the live
// minimap texture remain independent of this overview.
#[derive(Default)]
pub(super) struct Tiles {
    worker:Option<(String,std::thread::JoinHandle<Option<NativeTexture>>)>,
    missing:std::collections::HashSet<String>,
}
pub(super) fn tile_name(world:&str)->String{
    if world=="BAM"{IMAGE.into()}else{format!("regional_{world}.texture").to_ascii_lowercase()}
}
impl Tiles {
    pub(super) fn missing(&self,world:&str)->bool{
        self.missing.contains(world) || (world=="BAM" && !pending() && ready().is_none())
    }
    pub(super) fn poll(&mut self, mounts:&Arc<MountSet>,atlas:&skate2_core::ui::region::Atlas,
             textures:&super::Textures)->Option<NativeTexture>{
        if let Some((_,worker))=&self.worker{
            if !worker.is_finished(){return None}
            let (id,worker)=self.worker.take()?;
            if let Ok(Some(texture))=worker.join(){return Some(texture)}
            self.missing.insert(id);
        }
        let selected=atlas.selected().map(|n|&atlas.pins[n].world);
        let sheet=atlas.sheets.iter()
            .filter(|s|s.world!="BAM" && (s.game==atlas.tab||atlas.tab==0)
                 && !self.missing(&s.world) && !textures.contains_key(&tile_name(&s.world)))
            .min_by_key(|s|(Some(&s.world)!=selected,s.side<300.))?;
        let world=sheet.world.clone();
        let layout=sheet.layout;
        let source=skate2_core::skate3::linked().filter(|s|s.district(&world).is_some())
            .map_or_else(||Arc::clone(mounts),|s|Arc::clone(&s.mounts));
        let name=world.clone();
        let worker=std::thread::Builder::new().name("Regional overhead".into()).spawn(move||{
            let mut tex=load(&source,&name,layout)?;
            tex.name=tile_name(&name);
            let max=if skate2_core::skate1_city::is_city(&name){2048}else{1024};
            tex.linear_levels.retain(|l|l.width<=max);
            tex.width=tex.linear_levels.first()?.width;
            tex.height=tex.width;
            tex.mip_levels=tex.linear_levels.len() as u32;
            for (n,level) in tex.linear_levels.iter_mut().enumerate(){level.level=n as _;}
            Some(tex)
        }).ok()?;
        self.worker=Some((world,worker));
        None
    }
}
