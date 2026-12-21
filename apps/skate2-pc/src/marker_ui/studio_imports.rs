//! Read optional original console UI assets into an isolated namespace.
//! Never alias a stock APT suffix or replace a mounted game resource.
use super::{BitmapFont, Font, NativeTexture, textures};
use skate2_formats::{apt::Glyph, material::*, mount::MountedBig};
use std::{collections::BTreeMap, path::Path};

type Images = BTreeMap<String, NativeTexture>;
fn import(bank: &MountedBig, path: &str, prefix: &str, images: &mut Images) -> Option<()> {
    let bytes = bank.read_path(path).ok()?;
    let atlas = textures(&bytes).ok()?;
    if prefix == "s1-results" && atlas.iter().all(|t| t.name.is_empty()) {
        // The first game's endchallengeoptions bank has an unnamed TOC.
        // The dictionary is in filename order ("10", "100", ... "8",
        // "82"). Match the APT shape tiles only on this exact layout.
        // In particular shape 49 has four adjacent tiles at 0/256/384/448.
        const TILES: [(u32, u32, u32); 37] = [
            (10, 64, 64), (100, 128, 128), (103, 64, 64), (12, 64, 64), (15, 64, 32),
            (17, 64, 64), (19, 64, 64), (22, 64, 32), (24, 16, 32), (25, 64, 64),
            (27, 16, 32), (28, 64, 64), (31, 64, 32), (33, 64, 64), (35, 64, 64),
            (45, 64, 128), (46, 128, 128), (47, 32, 128), (48, 256, 128), (54, 128, 128),
            (55, 64, 128), (56, 256, 128), (68, 256, 64), (69, 256, 32), (72, 64, 128),
            (73, 256, 128), (76, 512, 64), (77, 64, 128), (78, 64, 64), (79, 512, 128),
            (8, 32, 32), (82, 256, 64), (85, 128, 64), (88, 128, 64), (91, 128, 64),
            (94, 128, 64), (97, 128, 64),
        ];
        if atlas.len() != TILES.len() || atlas.iter().zip(TILES).any(|(t, (_, w, h))|
            t.width as u32 != w || t.height as u32 != h)
        {
            return None;
        }
        for (mut t, (id, _, _)) in atlas.into_iter().zip(TILES) {
            t.name = format!("{prefix}-{id}");
            images.insert(t.name.clone(), t);
        }
        return Some(());
    }
    for mut t in atlas {
        let suffix = t
            .name
            .rsplit(['\\', '/'])
            .next()?
            .split('.')
            .next()?
            .to_ascii_lowercase();
        t.name = format!("{prefix}-{suffix}");
        images.insert(t.name.clone(), t);
    }
    Some(())
}

fn font(
    name: &str,
    metrics: BitmapFont,
    mut t: NativeTexture,
    fonts: &mut BTreeMap<String, Font>,
    images: &mut Images,
) {
    t.name = format!("studio-{name}");
    fonts.insert(
        t.name.clone(),
        Font {
            metrics,
            texture: t.name.clone(),
            file: name.into(),
            scale: [1.; 2],
            offset: [0.; 2],
            line_height_scale: 1.,
        },
    );
    images.insert(t.name.clone(), t);
}

// FntG glyphs use 12-byte big-endian records. Plain faces have an 8x4
// coverage tile. Stroked faces (including score digits) use 4x4 RGB5A3.
fn skate_font(data: &[u8]) -> Option<(BitmapFont, NativeTexture)> {
    let word = |d: &[u8]| u16::from_be_bytes([d[0], d[1]]);
    if data.get(..4)? != b"FntG" || data.len() < 40 {
        return None;
    }
    let offset = u32::from_be_bytes(data[28..32].try_into().ok()?) as usize;
    let header = data.get(offset..)?.get(..16)?;
    let outlined = match &header[..8] {
        [25, 2, 0, 64, 2, 0, 1, 0] => false,
        [21, 8, 0, 32, 2, 0, 2, 0] => true,
        _ => return None,
    };
    let height = if outlined { 512 } else { 256 };
    let mut metrics = BitmapFont {
        ascent: data[18] as f32,
        line_height: data[39] as f32,
        glyphs: BTreeMap::new(),
        character_map: BTreeMap::new(),
    };
    let start = u32::from_be_bytes(data[20..24].try_into().ok()?) as usize;
    for g in data
        .get(start..start.checked_add(12 * usize::from(word(&data[10..])))?)?
        .chunks_exact(12)
    {
        let code = word(g);
        let id = i32::from(code);
        metrics.character_map.insert(code, id);
        metrics.glyphs.insert(
            id,
            Glyph {
                width: g[2] as f32,
                height: g[3] as f32,
                u: word(&g[4..]) as f32,
                v: word(&g[6..]) as f32,
                advance: g[8] as f32,
                x_offset: g[9] as i8 as f32,
                y_offset: g[10] as i8 as f32,
            },
        );
    }
    let tiles = data
        .get(offset + 16..)?
        .get(..512 * height * if outlined { 2 } else { 1 })?;
    let mut rgba = Vec::with_capacity(512 * height * 4);
    for y in 0..height {
        for x in 0..512 {
            if outlined {
                let pixel = word(&tiles[2 * ((y / 4 * 128 + x / 4) * 16 + y % 4 * 4 + x % 4)..]);
                let (v, a) = if pixel & 0x8000 != 0 {
                    ((pixel & 31) * 255 / 31, 255)
                } else {
                    ((pixel & 15) * 17, ((pixel >> 12) & 7) * 255 / 7)
                };
                rgba.extend_from_slice(&[v as u8, v as u8, v as u8, a as u8]);
            } else {
                let value = tiles[(y / 4 * 64 + x / 8) * 32 + y % 4 * 8 + x % 8];
                rgba.extend_from_slice(&[
                    255,
                    255,
                    255,
                    (u16::from(value) * 255 / 125).min(255) as u8,
                ]);
            }
        }
    }
    let level = LinearTextureLevel {
        level: 0,
        face: 0,
        width: 512,
        height: height as _,
        width_in_blocks: 512,
        height_in_blocks: height as _,
        bytes_per_block: 4,
        row_pitch: 2048,
        data: rgba,
    };
    Some((
        metrics,
        NativeTexture {
            dictionary_index: 0,
            guid: 0,
            name: String::new(),
            texture_type: TextureType::TwoDimensional,
            endian: TextureEndian::None,
            width: 512,
            height: height as _,
            depth: 1,
            mip_levels: 1,
            pixel_format: PIXEL_FORMAT_A8R8G8B8,
            packed_mips: false,
            mip_data_offset: 0,
            encoded_data: vec![],
            linear_levels: vec![level],
        },
    ))
}

pub(super) fn load(
    root: &Path,
    fonts: &mut BTreeMap<String, Font>,
    images: &mut Images,
    radar_motion: &mut [Option<crate::marker_ui::classic_motion::Movie>;2],
    panels: &mut BTreeMap<&'static str,crate::marker_ui::classic_motion::Movie>,
) -> [Option<crate::marker_ui::classic_motion::Movie>; 2] {
    use crate::marker_ui::classic_motion::Movie;
    let mut motion = [None, None];
    use crate::studio_donors::archive;
    let before = images.len();
    if let Some(b) = archive(root, 1, "data/fe/screens.big") {
        radar_motion[0] = Movie::load(&b, r"hud\hud_minimap", true);
        motion[0] = Movie::load(&b, r"hudcomponents\trickdisplay", true);
        if let Some(pad)=Movie::buttons(&b){panels.insert("s1-pad",pad);}
        for (key, file) in [
            ("s1-picker", r"controls\menupicker"),
            ("s1-menu", r"screens\options\pause_options"),
            ("s1-main", r"screens\main\mainmenu"),
            ("s1-party", r"screens\main\partyplay"),
            ("s1-turn", r"screens\challenge\partyplaypresscontinue"),
            ("s1-popup", r"screens\popup\sk8popup"),
            ("s1-results", r"screens\hudcomponents\endchallengeoptions"),
            ("s1-song", r"screens\main\chyron"),
            ("s1-center", r"screens\hudcomponents\centralhud"),
            ("s1-event", r"screens\hud\hud_online_eventlog"),
            ("s1-corner", r"screens\hudcomponents\inkbottomright"),
            ("s1-time", r"screens\hudcomponents\timerhud"),
            ("s1-goal", r"screens\hudcomponents\objectivehud"),
            ("s1-board", r"screens\hudcomponents\leaderboard"),
            ("s1-online", r"screens\hudcomponents\onlinehud"),
            ("s1-skate", r"screens\hudcomponents\skatehud"),
            ("s1-abd", r"screens\hudcomponents\skatetrick"),
            ("s1-action", r"screens\hudcomponents\actionoverlay"),
            ("s1-hom", r"screens\hudcomponents\medicalbill"),
            ("s1-pad", r"controls\button_item"),
            ("s1-trick", r"screens\hudcomponents\trickdisplay"),
            ("s1-radar", r"screens\hud\hud_minimap"),
        ] {
            import(&b, &format!(r"data\fe\source\{file}.rx2"), key, images);
            if let Some(path) = file.strip_prefix("screens\\")
                && !matches!(key,"s1-trick"|"s3-trick"|"s1-radar"|"s3-radar"|"s1-board"|"s1-hom")
                && let Some(movie) = Movie::load(&b,path,key.starts_with("s1-")) {
                panels.insert(key,movie);
            }
        }
    }
    if let Some(b) = archive(root, 1, "data/big/miscboot.big") {
        import(&b, r"data\maps\minimap.rx2", "s1-map", images);
        for face in [
            "tradebld",
            "indytype_stroke",
            "skatemonospaced",
            "tradebldstroke",
            "newcourierblotstroke",
            "newcourierblot",
        ] {
            if let Some((metrics, t)) = b
                .read_path(&format!(r"data\fonts\{face}.gfn"))
                .ok()
                .and_then(|d| skate_font(&d))
            {
                font(face, metrics, t, fonts, images);
            }
        }
    }
    if let Some(b) = archive(root, 3, "data/big/miscload.big") {
        let mut radar = Images::new();
        import(&b, r"data\maps\minimap.rx2", "s3-map", &mut radar);
        if let Some(t) = radar.remove("s3-map-mini_icon_arrow") {
            images.insert(t.name.clone(), t);
        }
    }
    if let Some(b) = archive(root, 3, "data/big/miscboot.big") {
        for face in ["futuraheavy", "futurashadow", "futuraglow"] {
            let metrics = b
                .read_path(&format!(r"data\fe\fonts\{face}.bmpfont"))
                .ok()
                .and_then(|d| BitmapFont::parse(&d).ok());
            let t = b
                .read_path(&format!(r"data\fe\fonts\{face}.rx2"))
                .ok()
                .and_then(|d| textures(&d).ok()?.pop());
            if let (Some(metrics), Some(t)) = (metrics, t) {
                font(face, metrics, t, fonts, images);
            }
        }
    }
    if let Some(b) = archive(root, 3, "data/big/fedynamic.big") {
        radar_motion[1] = Movie::load(&b, r"hud2\hudminimap", false);
        motion[1] = Movie::load(&b, r"hud2\trickdisplay2", false);
        for (key, file) in [
            ("s3-menu", r"screens\main\core_menu"),
            ("s3-popup", r"screens\popup\sk8popup"),
            ("s3-results", r"screens\hudcomponents\endchallengeoptions"),
            ("s3-pad", r"images\buttons\xbox360\buttons"),
            ("s3-trick", r"screens\hud2\trickdisplay2"),
            ("s3-time", r"screens\hud2\hudtimer"),
            ("s3-abd", r"screens\hud2\hudabd"),
            ("s3-board", r"screens\hud2\leaderboardhud"),
            ("s3-center", r"screens\hud2\hudcentral"),
            ("s3-event", r"screens\hud2\hud_online_eventlog2"),
            ("s3-dpo", r"screens\hud2\dpo"),
            ("s3-goal", r"screens\hud2\hudobjective2"),
            ("s3-phone", r"screens\hud2\hudphonelist"),
            ("s3-hom", r"screens\hud2\homscoring"),
            ("s3-radar", r"screens\hud2\hudminimap"),
        ] {
            import(&b, &format!(r"data\fe\source\{file}.rx2"), key, images);
            if let Some(path) = file.strip_prefix("screens\\")
                && !matches!(key,"s1-trick"|"s3-trick"|"s1-radar"|"s3-radar"|"s1-board"|"s1-hom")
                && let Some(movie) = Movie::load(&b,path,key.starts_with("s1-")) {
                panels.insert(key,movie);
            }
        }
        for icon in "1up activities deathrace demo domination follow gate gate_final gate_next hom landmark photographer pro prochallenge skate skater smag spotfilm spotfound spotkilled spotowned spotphoto spotracegate street teleport thrasher tutorial vert".split_whitespace(){
            if let Some(mut t)=b.read_path(&format!(r"data\fe\source\images\icons\mini_{icon}.rx2")).ok().and_then(|d|textures(&d).ok()?.pop()){
                t.name=format!("s3-map-mini_{icon}");images.insert(t.name.clone(),t);
            }
        }
    }
    eprintln!(
        "Studio: {} optional textures, Trade Bold {}, Futura Heavy {}",
        images.len() - before,
        images.contains_key("studio-tradebld"),
        images.contains_key("studio-futuraheavy")
    );
    eprintln!(
        "Studio trick timelines S1={} S3={}",
        motion[0].is_some(),
        motion[1].is_some()
    );
    eprintln!("Studio panel timelines: {:?}",panels.keys().collect::<Vec<_>>());
    eprintln!("Studio radar timelines: Skate 1={} Skate 3={}",radar_motion[0].is_some(),radar_motion[1].is_some());
    motion
}

// The Xbox atlases have different amounts of asymmetric transparent padding.
// Measure the visible glyph once, while the compressed texture is on the CPU.
pub(super) fn prompt_bounds(images:&Images)->BTreeMap<String,[f32;4]> {
    images.iter().filter_map(|(key,t)|{
        let name=key.rsplit(['/', '\\']).next()?;
        if !(name.starts_with("button_") || name.starts_with("s1-pad-") || name.starts_with("s3-pad-"))
            || !matches!(t.pixel_format,PIXEL_FORMAT_DXT5|PIXEL_FORMAT_LIN_DXT5) {return None;}
        let rgba=crate::gpu_renderer::texture_bc::expand(t.linear_levels.first()?,true).ok()?;
        let w=t.width as usize;
        let (mut l, mut r, mut top, mut b)=(w,0,t.height as usize,0);
        for (i,v) in rgba.chunks_exact(4).enumerate() {
            if v[3] < 50 {continue;}
            l=l.min(i%w); r=r.max(i%w+1); top=top.min(i/w); b=b.max(i/w+1);
        }
        (r>l && b>top).then(||(t.name.clone(),[l as f32,top as f32,r as f32,b as f32]))
    }).collect()
}

#[test]
#[ignore = "requires SKATE1_GAME_ROOT and SKATE3_DATA"]
fn mounted_package_assets_and_entry_tracks() {
    let mut images = Default::default();
    let mut panels = Default::default();
    load(
        std::path::Path::new("."),
        &mut Default::default(),
        &mut images,
        &mut [None, None],
        &mut panels,
    );
    for key in [
        "s1-menu-18",
        "s1-picker-11",
        "s1-results-45",
        "s1-results-48",
        "s1-results-56",
        "s1-results-68",
        "s3-menu-80",
        "s3-menu-83",
        "s3-menu-112",
        "s3-menu-88",
        "s3-menu-130",
        "s3-menu-154",
    ] {
        assert!(images.contains_key(key), "{key}");
    }
    for (key, label, depths) in [
        ("s1-main", "from_mainintro", &[27, 42, 50][..]),
        ("s1-party", "from_menu", &[27, 31]),
        ("s1-turn", "intro", &[1, 4, 7, 9]),
        ("s1-results", "intro", &[3, 24, 26, 36]),
        ("s3-results", "intro", &[1]),
        ("s3-menu", "animatein", &[43, 74]),
    ] {
        let track = &panels[key].tracks[0];
        let settled = track.span(label).unwrap().last().unwrap();
        for depth in depths {
            assert!(settled.iter().any(|item| item.depth == *depth), "{key} depth {depth}");
        }
    }
    let category = &panels["s3-menu"].tracks[164];
    for frame in &category.frames[..20] {
        for depth in [1,3,5] {
            assert!(frame.iter().any(|item|item.depth==depth));
        }
    }
    for (key, depth, start, end) in [("s1-menu", 9, 1, 10), ("s3-menu", 74, 11, 30)] {
        let m = &panels[key];
        let frames = &m.tracks[0].frames;
        let at = |i: usize| frames[i].iter().find(|e| e.depth == depth).unwrap();
        assert!(at(start).scale >> 24 < at(end).scale >> 24);
        assert_eq!(at(end).scale >> 24, 255);
        if depth == 9 {
            assert!(at(start).matrix.a < 0.3);
            assert_eq!(at(end).matrix.a, 1.);
        } else {
            assert_eq!(at(start).matrix.ty, -50.);
            assert_eq!(at(end).matrix.ty, 0.);
        }
    }
}
