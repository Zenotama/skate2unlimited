//! Native render-side HUD themes using the original optional companion archives.
use super::{
    assets::{Assets, Font, MovieAsset, textures},
    clips::Clip,
    glyph_quads, quad, Colour, IDENTITY, flatten_projected,
};
use crate::gpu_renderer::{RenderResult as Result, marker_ui::Batch};
use skate2_core::{hud_theme::{Layout, Map}, texture::NativeTexture};
use skate2_formats::{
    apt::{Animation, BitmapFont, Character, Geometry, Glyph, Matrix},
    material::{LinearTextureLevel, PIXEL_FORMAT_A8R8G8B8, Texture, TextureEndian, TextureType},
    mount::MountedBig,
};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Movies {
    skate1_score: Option<usize>,
    skate3_score: Option<usize>,
    pub skate3_radar: Option<usize>,
    tiles: BTreeMap<[i32; 2], String>,
}

fn pack(name: &str) -> Result<Option<MountedBig>> {
    let path = std::env::current_exe()?.with_file_name("custom").join(name);
    if path.is_file() {
        Ok(Some(MountedBig::open(path, false)?))
    } else {
        Ok(None)
    }
}

fn picture(assets: &mut Assets, pack: &MountedBig, path: &str, prefix: &str) -> Result<()> {
    for mut image in textures(&pack.read_path(path)?)? {
        image.name.insert_str(0, prefix);
        assets.textures.insert(image.name.to_ascii_lowercase(), image);
    }
    Ok(())
}

fn movie(assets: &mut Assets, pack: &MountedBig, path: &str, owner: &str, prefix: &str, prefix_font: bool) -> Result<usize> {
    let bytes = pack.read_path(&format!("{path}.apt"))?;
    let mut movie = Animation::parse(&bytes, &pack.read_path(&format!("{path}.const"))?)?;
    if prefix_font {
        for definition in movie.characters.iter_mut().flatten() {
            if let Character::Font { name, .. } = definition {
                name.insert_str(0, prefix);
            }
        }
    }
    let geometry = Geometry::parse(&pack.read_path(&format!("{path}.geo"))?)?;
    picture(assets, pack, &format!("{path}.rx2"), prefix)?;
    let id = assets.movies.len();
    assets.movies.push(MovieAsset { texture_owner: owner.into(), movie, geometry, bytes, moved_actions: &[] });
    Ok(id)
}

impl Movies {
    pub fn load(assets: &mut Assets) -> Self {
        let mut movies = Self::default();
        for result in [movies.load_skate1(assets), movies.load_skate3(assets)] {
            if let Err(error) = result {
                eprintln!("HUD companion: {error}");
            }
        }
        movies
    }

    fn load_skate1(&mut self, assets: &mut Assets) -> Result<()> {
        let Some(pack) = pack("HUD.big")? else { return Ok(()) };
        let score = movie(assets, &pack, r"data\fe\source\screens\hudComponents\trickdisplay", "skate1_trickdisplay", "skate1_", false)?;
        for (name, file) in [
            ("NewCourierBlotStroke", "indytype_stroke"),
            ("Skate Monospaced Numbers", "skatemonospaced"),
            ("TradeBld Stroke", "tradebldstroke"),
        ] {
            let (font, texture) = read_font(&pack.read_path(&format!("data/fonts/{file}.gfn"))?, file)?;
            assets.fonts.entry(name.into()).or_insert(font);
            assets.textures.insert(texture.name.clone(), texture);
        }
        self.skate1_score = Some(score);
        self.tiles = radar_tiles(assets, &pack)?;
        Ok(())
    }

    fn load_skate3(&mut self, assets: &mut Assets) -> Result<()> {
        let Some(pack) = pack("HUD Skate 3.big")? else { return Ok(()) };
        let score = movie(assets, &pack, "data/fe/source/screens/hud2/trickdisplay2", "skate3_trickdisplay2", "skate3_", true)?;
        let radar = movie(assets, &pack, "data/fe/source/screens/hud2/hudminimap", "skate3_hudminimap", "skate3_", true)?;
        for (file, names, scale, line_height_scale) in [
            ("futurashadow", &["Futura Shadow", "FuturaOuterGlow", "Arial"][..], 0.028, 1.),
            ("futuraglow", &["Futura Glow"][..], 0.028, 1.),
            ("futuraheavy", &["Futura Std Medium"][..], 0.028, 0.9),
            ("futuraoverprint", &["Futura Overprint"][..], 0.022, 1.),
        ] {
            let base = format!("data/fe/fonts/{file}");
            let metrics = BitmapFont::parse(&pack.read_path(&format!("{base}.bmpFont"))?)?;
            let mut images = textures(&pack.read_path(&format!("{base}.rx2"))?)?;
            let mut atlas = images.pop().filter(|_| images.is_empty()).ok_or("expected one HUD font atlas")?;
            atlas.name.insert_str(0, "skate3_");
            let texture = atlas.name.to_ascii_lowercase();
            for &name in names {
                assets.fonts.insert(format!("skate3_{name}"), Font {
                    metrics: metrics.clone(), texture: texture.clone(), file: format!("skate3_{file}"),
                    scale: [scale; 2], offset: [0.; 2], line_height_scale,
                });
            }
            assets.textures.insert(texture, atlas);
        }
        picture(assets, &pack, "data/fe/source/images/icons/minimap.rx2", "skate3_")?;
        self.skate3_score = Some(score);
        self.skate3_radar = Some(radar);
        Ok(())
    }

    pub fn score(&self, layout: Layout) -> Option<usize> {
        match layout {
            Layout::Skate1 => self.skate1_score,
            Layout::Skate3 => self.skate3_score,
            _ => None,
        }
    }

    pub fn draw_city_tiles(&self, assets: &Assets, map: Map, [x, z]: [f32; 2], heading: f32,
        size: (u32, u32), out: &mut Vec<Batch>) -> bool {
        let origin = [(x / 128.).floor() as i32, (z / 128.).floor() as i32];
        if !self.tiles.contains_key(&origin) { return false; }
        let center = [1100., 176.];
        let radius: f32 = 64.;
        let (sin, cos) = skate2_core::ui::minimap::sin_cos(heading);
        const STEP: usize = 8;
        // Quads generated from the same tile grid as the ASI. Only the in-mask
        // cells are submitted and the authored icons can draw over the map.
        let mut groups = BTreeMap::<&str, Vec<[f32; 10]>>::new();
        for row in (0..128).step_by(STEP) {
            for column in (0..128).step_by(STEP) {
                let grid = [column as f32 - radius, row as f32 - radius];
                if map == Map::Skate1 && (grid[0] + 4.).hypot(grid[1] + 4.) > radius { continue; }
                let world = |[dx, dy]: [f32; 2]| [x + cos * dx + sin * dy, z - sin * dx + cos * dy];
                let [wx, wz] = world([grid[0] + 4., grid[1] + 4.]);
                let tile = [(wx / 128.).floor() as i32, (wz / 128.).floor() as i32];
                let Some(name) = self.tiles.get(&tile) else { continue };
                let Some(atlas) = assets.textures.get(name) else { continue };
                let [left, top] = [center[0] + grid[0], center[1] + grid[1]];
                let right = left + STEP as f32;
                let bottom = top + STEP as f32;
                let mut vertices = quad(IDENTITY, [left, top, right, bottom], [0., 0., 1., 1.],
                    [1., 1., 1., if map == Map::Square { 0.74 } else { 1. }], size, true);
                for (vertex, corner) in vertices.iter_mut().zip([0, 1, 2, 0, 2, 3]) {
                    let dx = if matches!(corner, 1 | 2) { STEP as f32 } else { 0. };
                    let dy = if matches!(corner, 2 | 3) { STEP as f32 } else { 0. };
                    let pixel = world([grid[0] + dx, grid[1] + dy]);
                    vertex[4] = (pixel[0] / 128. - tile[0] as f32).clamp(0., 1.);
                    vertex[5] = (pixel[1] / 128. - tile[1] as f32).clamp(0., 1.);
                }
                groups.entry(&atlas.name).or_default().extend(vertices);
            }
        }
        for (name, vertices) in groups {
            out.push(Batch { texture: Some(name.into()), wrapped: false, vertices });
        }
        true
    }
}

fn radar_tiles(assets: &mut Assets, pack: &MountedBig) -> Result<BTreeMap<[i32; 2], String>> {
    let table = pack.read_path(r"data\skate1hud\bam.xmm")?;
    if table.get(..8) != Some(b"MMAP\0\0\0\x02") || table.len() < 24 {
        return Err("invalid Skate 1 radar coordinates".into());
    }
    let count = u32::from_be_bytes(table[16..20].try_into()?) as usize;
    if table.len() != 24 + count * 16 {
        return Err("invalid Skate 1 radar entry count".into());
    }
    let mut tiles = BTreeMap::new();
    for row in table[24..].chunks_exact(16) {
        let guid = u64::from_be_bytes(row[..8].try_into()?);
        let x = f32::from_be_bytes(row[8..12].try_into()?);
        let z = f32::from_be_bytes(row[12..16].try_into()?);
        if ![x, z].iter().all(|v| v.is_finite() && v % 128.0 == 0.) { continue; }
        let Ok(packet) = pack.read_path(&format!(r"data\skate1hud\tiles\{guid:016x}.bin")) else { continue };
        let size = u32::from_be_bytes(packet.get(..4).ok_or("short Skate 1 tile")?.try_into()?) as usize;
        let data = packet.get(4..4 + size).ok_or("short Skate 1 tile header")?;
        let texture = Texture::parse(data)?;
        let encoded = &packet[4 + size..];
        let name = format!("skate1_radar_{guid:016x}.texture");
        let tile = NativeTexture {
            dictionary_index: 0, guid, name: name.clone(), texture_type: texture.texture_type,
            endian: texture.endian, width: texture.width, height: texture.height, depth: texture.depth,
            mip_levels: texture.mip_levels, pixel_format: texture.pixel_format, packed_mips: texture.packed_mips,
            mip_data_offset: texture.mip_data_offset, encoded_data: Vec::new(), linear_levels: texture.decode_levels(encoded)?,
        };
        assets.textures.insert(name.clone(), tile);
        tiles.insert([(x / 128.) as i32, (z / 128.) as i32], name);
    }
    Ok(tiles)
}

pub(super) fn edge(batches: &mut [Batch], size: (u32, u32), side: f32, compact: bool) {
    let aspect = size.0 as f32 / size.1.max(1) as f32;
    let gap = (1. - (16. / 9.) / aspect).max(0.);
    let shift = if skate2_core::hud_theme::current().screen_edges() { gap * side } else { 0. };
    let anchor = (1. - gap) * side;
    for vertex in batches.iter_mut().flat_map(|batch| &mut batch.vertices) {
        if compact {
            vertex[0] = (vertex[0] - anchor * vertex[3]).mul_add(0.83, anchor * vertex[3]);
        }
        vertex[0] += shift * vertex[3];
    }
}

pub(super) fn text(assets: &Assets, out: &mut Vec<Batch>, size: (u32, u32), units: &[u16], at: [f32; 2], height: f32, rgb: [f32; 3], right: bool) {
    let Some(font) = assets.fonts.values().find(|font| font.file.eq_ignore_ascii_case("helvetica_presto")) else { return };
    let Ok(atlas) = assets.texture(&font.texture) else { return };
    let scale = [height * font.scale[0], height * font.scale[1]];
    let width: f32 = units.iter().filter_map(|&unit| font.metrics.mapped_glyph(unit)).map(|glyph| glyph.advance * scale[0]).sum();
    let origin = [at[0] - if right { width } else { 0. }, at[1]];
    let mut vertices = Vec::new();
    for (bounds, uv) in glyph_quads(font, atlas, units, scale, origin) {
        vertices.extend(quad(IDENTITY, bounds, uv, [rgb[0], rgb[1], rgb[2], 1.], size, true));
    }
    out.push(Batch { texture: Some(atlas.name.clone()), wrapped: false, vertices });
}

pub(super) struct ScoreValues<'a> {
    pub names: [Option<&'a [u16]>; 2],
    pub score: u32,
    pub line: u32,
    pub multiplier: f32,
    pub meter: f32,
}

pub(super) fn minimalist(assets: &Assets, score: &super::score_movie::ScoreMovie, size: (u32, u32), out: &mut Vec<Batch>) {
    let Some(values) = score.theme_values() else { return };
    let shade = |bounds, rgba| Batch { texture: None, wrapped: false,
        vertices: quad(IDENTITY, bounds, [0., 0., 1., 1.], rgba, size, true) };
    out.push(shade([386., 628., 894., 688.], [0.016, 0.024, 0.032, 0.86]));
    out.push(shade([710., 640., 711., 677.], [0.88, 0.93, 0.95, 0.18]));
    for (index, units) in values.names.iter().enumerate() {
        if let Some(units) = units {
            text(assets, out, size, units, [404., 638. + index as f32 * 26.], if index == 0 { 21. } else { 14. },
                if index == 0 { [0.96, 0.97, 0.98] } else { [0.78, 0.76, 0.69] }, false);
        }
    }
    if values.score > 0 {
        let units: Vec<u16> = values.score.to_string().encode_utf16().collect();
        text(assets, out, size, &units, [874., 631.], 30., [0.96, 0.97, 0.98], true);
    }
    if values.line > 0 || values.multiplier > 1. {
        let prefix = if values.line > 0 { format!("LINE  {}", values.line) } else { String::new() };
        let label = if values.multiplier > 1. { format!("{prefix}     {}x", values.multiplier) } else { prefix };
        let units: Vec<u16> = label.encode_utf16().collect();
        text(assets, out, size, &units, [874., 665.], 14., [0.66, 0.89, 0.84], true);
    }
    if values.meter > 0. {
        out.push(shade([386., 686., 894., 688.], [1., 1., 1., 0.17]));
        out.push(shade([386., 686., 386. + 508. * values.meter, 688.], [0.55, 0.88, 0.8, 1.]));
    }
}

pub(super) fn themed_score(assets: &Assets, movie: usize, score: &super::score_movie::ScoreMovie,
    matrix: Matrix, size: (u32, u32), out: &mut Vec<Batch>) -> Result<()> {
    let Some(values) = score.theme_values() else { return Ok(()) };
    let mut root = project(assets, movie, 0, &score.root, 0)?;
    for (index, name) in values.names.iter().enumerate() {
        if let Some(name) = name && let Ok(field) = root.named(&[&format!("mcTrickAnim{index}"), "mcTrickName", "mcText", "labelText"]) {
            field.text = Some(name.to_vec());
        }
    }
    flatten_projected(assets, &root, matrix, Colour::default(), size, out, false, None)
}

pub(super) fn project(assets: &Assets, asset: usize, symbol: u32, live: &Clip, depth: u8) -> Result<Clip> {
    let timeline = live.playback.timeline().frame().unwrap_or(0);
    let native = live.definition(assets)?.movie();
    let target = assets.movies[asset].movie.characters.get(symbol as usize).and_then(Option::as_ref).and_then(Character::movie);
    let frame = native.and_then(|m| m.frames.iter().enumerate().take(timeline + 1).rev().find_map(|(frame, contents)| {
        contents.controls.iter().find_map(|control| match control {
            skate2_formats::apt::Control::Label(label) => Some((label, frame)),
            _ => None,
        })
    })).and_then(|(label, frame)| target?.label_frame(label).map(|at| at + timeline - frame))
        .unwrap_or(timeline);
    let mut root = Clip::static_frame(assets, asset, symbol, frame, 0)?;
    root.visible &= live.visible;
    if live.text.is_some() && matches!(root.definition(assets), Ok(Character::Text(_))) {
        root.text.clone_from(&live.text);
        root.properties.extend(live.properties.iter().filter(|(key, _)| key.starts_with("text_")).map(|(key, value)| (key.clone(), value.clone())));
    }
    if depth < 16 {
        for (slot, child) in &mut root.children {
            let source = if child.entry.name.is_some() {
                live.children.values().find(|actor| actor.entry.name == child.entry.name)
            } else {
                live.children.get(slot)
            };
            if let Some(source) = source && source.clip.definition(assets).is_ok() {
                child.clip = project(assets, asset, child.clip.character, &source.clip, depth + 1)?;
            }
        }
    }
    Ok(root)
}
fn read_font(bytes: &[u8], file: &str) -> Result<(Font, NativeTexture)> {
    if bytes.get(..4) != Some(b"FntG") {
        return Err("invalid Skate 1 font".into());
    }
    let u16_at = |o| -> Result<usize> {
        Ok(u16::from_be_bytes(bytes.get(o..o + 2).ok_or("short font word")?.try_into()?) as usize)
    };
    let u32_at = |o| -> Result<usize> {
        Ok(u32::from_be_bytes(bytes.get(o..o + 4).ok_or("short font dword")?.try_into()?) as usize)
    };
    let table = u32_at(20)?;
    let count = u16_at(10)?;
    let raster = u32_at(28)?;
    let nominal = u32_at(36)? as f32;
    let (w, h) = (u16_at(raster + 4)?, u16_at(raster + 6)?);
    // The original FntG alpha and stroke rasters both use 32-byte tiles.
    let (bytes_per_pixel, tile_width) = match bytes.get(raster) {
        Some(0x15) => (2, 4),
        Some(0x19) => (1, 8),
        _ => return Err("unsupported Skate 1 font atlas format".into()),
    };
    if w == 0
        || h == 0
        || w > 2048
        || h > 2048
        || w % tile_width != 0
        || h % 4 != 0
        || nominal < 1.
    {
        return Err("unsupported Skate 1 font atlas dimensions".into());
    }
    let pixels = bytes
        .get(raster + 16..raster + 16 + w * h * bytes_per_pixel)
        .ok_or("short Skate 1 font atlas")?;
    let mut bgra = vec![0; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let tile = ((y / 4) * (w / tile_width) + x / tile_width) * 32;
            let i = tile + (y % 4 * tile_width + x % tile_width) * bytes_per_pixel;
            let pixel = if bytes_per_pixel == 2 {
                let p = u16::from_be_bytes([pixels[i], pixels[i + 1]]);
                [0, 4, 8, 12].map(|shift| (((p >> shift) & 15) * 17) as u8)
            } else {
                [255, 255, 255, (u16::from(pixels[i]) * 255 / 128).min(255) as u8]
            };
            let to = (y * w + x) * 4;
            bgra[to..to + 4].copy_from_slice(&pixel);
        }
    }
    let mut glyphs = BTreeMap::new();
    let mut character_map = BTreeMap::new();
    for g in bytes
        .get(table..table + count * 12)
        .ok_or("short font glyph table")?
        .chunks_exact(12)
    {
        let code = u16::from_be_bytes([g[0], g[1]]);
        let width = g[2] as f32;
        let height = g[3] as f32;
        let u = u16::from_be_bytes([g[4], g[5]]) as f32;
        let v = u16::from_be_bytes([g[6], g[7]]) as f32;
        if u + width > w as f32 || v + height > h as f32 {
            continue;
        }
        let id = i32::from(code);
        glyphs.insert(
            id,
            Glyph {
                width,
                height,
                u,
                v,
                advance: g[8] as f32,
                x_offset: g[9] as i8 as f32,
                y_offset: nominal + g[10] as i8 as f32,
            },
        );
        character_map.insert(code, id);
    }
    let name = format!("skate1_font_{file}.texture");
    let metrics = BitmapFont {
        ascent: nominal,
        line_height: nominal,
        glyphs,
        character_map,
    };
    let font = Font {
        metrics,
        texture: name.clone(),
        file: file.into(),
        scale: [nominal.recip(); 2],
        offset: [0.; 2],
        line_height_scale: 1.,
    };
    let (width, height) = (w as u32, h as u32);
    let texture = NativeTexture {
        dictionary_index: 0,
        guid: 0,
        name,
        texture_type: TextureType::TwoDimensional,
        endian: TextureEndian::None,
        width,
        height,
        depth: 1,
        mip_levels: 1,
        pixel_format: PIXEL_FORMAT_A8R8G8B8,
        packed_mips: false,
        mip_data_offset: 0,
        encoded_data: Vec::new(),
        linear_levels: vec![LinearTextureLevel {
            level: 0,
            face: 0,
            width,
            height,
            width_in_blocks: width,
            height_in_blocks: height,
            bytes_per_block: 4,
            row_pitch: width * 4,
            data: bgra,
        }],
    };
    Ok((font, texture))
}
