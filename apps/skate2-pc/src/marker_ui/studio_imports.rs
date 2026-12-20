//! Read optional original console UI assets into an isolated namespace.
//! Never alias a stock APT suffix or replace a mounted game resource.
use super::{BitmapFont, Font, NativeTexture, textures};
use skate2_formats::{apt::Glyph, material::*, mount::MountedBig};
use std::{collections::BTreeMap, path::Path};

type Images = BTreeMap<String, NativeTexture>;
fn import(bank: &MountedBig, path: &str, prefix: &str, images: &mut Images) -> Option<()> {
    let bytes = bank.read_path(path).ok()?;
    let atlas = textures(&bytes).ok()?;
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

// Trade Bold FntG stores 12-byte big-endian glyphs with signed bearings
// and a paletted 512x256 coverage plane in 8x4 tiles.
fn trade(data: &[u8]) -> Option<(BitmapFont, NativeTexture)> {
    let word = |d: &[u8]| u16::from_be_bytes([d[0], d[1]]);
    if data.get(..4)? != b"FntG" || data.get(0xab4..0xab8)? != [2, 0, 1, 0] {
        return None;
    }
    let mut metrics = BitmapFont {
        ascent: 38.,
        line_height: 48.,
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
    let tiles = data.get(0xac0..0x20ac0)?;
    let mut rgba = Vec::with_capacity(512 * 256 * 4);
    for y in 0..256 {
        for x in 0..512 {
            let value = tiles[(y / 4 * 64 + x / 8) * 32 + y % 4 * 8 + x % 8];
            rgba.extend_from_slice(&[255, 255, 255, (u16::from(value) * 255 / 125).min(255) as u8]);
        }
    }
    let level = LinearTextureLevel {
        level: 0,
        face: 0,
        width: 512,
        height: 256,
        width_in_blocks: 512,
        height_in_blocks: 256,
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
            height: 256,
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

pub(super) fn load(root: &Path, fonts: &mut BTreeMap<String, Font>, images: &mut Images) {
    use crate::studio_donors::archive;
    let before = images.len();
    if let Some(b) = archive(root, 1, "data/fe/screens.big") {
        for (key, file) in [
            ("s1-pad", r"controls\button_item"),
            ("s1-trick", r"screens\hudcomponents\trickdisplay"),
            ("s1-radar", r"screens\hud\hud_minimap"),
        ] {
            import(&b, &format!(r"data\fe\source\{file}.rx2"), key, images);
        }
    }
    if let Some(b) = archive(root, 1, "data/big/miscboot.big") {
        import(&b, r"data\maps\minimap.rx2", "s1-map", images);
        if let Some((metrics, t)) = b
            .read_path(r"data\fonts\tradebld.gfn")
            .ok()
            .and_then(|d| trade(&d))
        {
            font("tradebld", metrics, t, fonts, images);
        }
    }
    if let Some(b) = archive(root, 3, "data/big/miscboot.big") {
        let metrics = b
            .read_path(r"data\fe\fonts\futuraheavy.bmpfont")
            .ok()
            .and_then(|d| BitmapFont::parse(&d).ok());
        let t = b
            .read_path(r"data\fe\fonts\futuraheavy.rx2")
            .ok()
            .and_then(|d| textures(&d).ok()?.pop());
        if let (Some(metrics), Some(t)) = (metrics, t) {
            font("futuraheavy", metrics, t, fonts, images);
        }
    }
    if let Some(b) = archive(root, 3, "data/big/fedynamic.big") {
        for (key, file) in [
            ("s3-pad", r"images\buttons\xbox360\buttons"),
            ("s3-trick", r"screens\hud2\trickdisplay2"),
            ("s3-radar", r"screens\hud2\hudminimap"),
        ] {
            import(&b, &format!(r"data\fe\source\{file}.rx2"), key, images);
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
}
