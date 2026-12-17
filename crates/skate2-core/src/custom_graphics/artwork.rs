//! Decode mounted decal textures through their original RenderWare arenas.
use super::{Image, Result};
use skate2_formats::{
    material::{LinearTextureLevel, PIXEL_FORMAT_A8R8G8B8, PIXEL_FORMAT_DXT1, PIXEL_FORMAT_DXT5, PIXEL_FORMAT_LIN_DXT5, TEXTURE_TYPE_ID, Texture},
    mount::MountSet,
    rw4::Arena,
};

pub fn decode(format: u32, level: &LinearTextureLevel) -> Result<Image> {
    let bc3 = match format {
        PIXEL_FORMAT_DXT1 => false,
        PIXEL_FORMAT_DXT5 | PIXEL_FORMAT_LIN_DXT5 => true,
        PIXEL_FORMAT_A8R8G8B8 => {
            let pixels = level
                .data
                .chunks_exact(4)
                .map(|p| [p[0], p[1], p[2], p[3]])
                .collect();
            return Ok(Image {
                gif: None,
                width: level.width as usize,
                height: level.height as usize,
                pixels,
            });
        }
        _ => return Err("Unsupported character texture format".into()),
    };
    let rgba = super::blocks::expand(level, bc3)?;
    // The character renderer uploads this atlas as BGRA8.
    let pixels = rgba
        .chunks_exact(4)
        .map(|c| [c[2], c[1], c[0], c[3]])
        .collect();
    Ok(Image {
        gif: None,
        width: level.width as usize,
        height: level.height as usize,
        pixels,
    })
}

pub fn read_logo(mounts: &MountSet, id: u64) -> Result<Image> {
    read_logo_path(mounts, &format!(
        "data\\content\\createacharacter\\texture\\0x{id:016x}.rx2"
    ))
}

pub fn read_logo_path(mounts: &MountSet, path: &str) -> Result<Image> {
    let bytes = mounts.read_path(path)?;
    let resources = Arena::split_file_resources(&bytes)?;
    let arena = Arena::parse(&resources)?;
    let entry = arena
        .dictionary
        .iter()
        .find(|e| e.type_id == TEXTURE_TYPE_ID)
        .ok_or("Logo texture object missing")?;
    let texture = Texture::parse(
        arena
            .object_bytes(&resources, entry)
            .ok_or("Logo texture header missing")?,
    )?;
    let data = arena
        .local_entry(texture.data)
        .and_then(|e| arena.object_bytes(&resources, e))
        .ok_or("Logo texture payload missing")?;
    let level = texture.decode_top_level(data)?;
    decode(texture.pixel_format, &level)
}

pub fn ink_bounds(image: &Image) -> Option<([usize; 2], [usize; 2])> {
    let mut min = [image.width, image.height];
    let mut max = [0, 0];
    for (i, _) in image.pixels.iter().enumerate().filter(|(_, p)| p[3] > 12) {
        let [x, y] = [i % image.width, i / image.width];
        min = [min[0].min(x), min[1].min(y)];
        max = [max[0].max(x), max[1].max(y)];
    }
    (min[0] <= max[0] && min[1] <= max[1]).then_some((min, max))
}

