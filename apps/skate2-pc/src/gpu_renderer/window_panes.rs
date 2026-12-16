//! Dynamic only. Infer repeat spacing from the glass mask. Tile boundaries
//! alone can span several rooms. Never use camera position to select a room.
use skate2_core::texture::NativeTexture;

// An axis carries repeat count in the integer part and the first frame
// position as a fraction of a period. The shader uses this for IDs only.
fn spacing(profile: &[usize]) -> Option<f32> {
    let max = *profile.iter().max()?;
    if max == 0 || profile.len() < 8 {
        return None;
    }
    let n = profile.len();
    let base = *profile.iter().min()?;
    // Downsampled BC masks retain a specular floor even on the frames.
    if max - base < max / 8 {
        return None;
    }
    let is_frame = |i: usize| (profile[i % n] - base) * 5 < (max - base) * 2;
    let mut centres = Vec::new();
    for i in 0..n {
        if !is_frame(i) || is_frame(i + n - 1) {
            continue;
        }
        let mut end = i + 1;
        while end < i + n && is_frame(end) {
            end += 1;
        }
        centres.push((i + end) as f32 * 0.5);
    }
    if !(1..=24).contains(&centres.len()) {
        return None;
    }
    let period = n as f32 / centres.len() as f32;
    if centres
        .windows(2)
        .any(|w| ((w[1] - w[0]) / period - 1.).abs() > 0.24)
        || ((centres[0] + n as f32 - centres[centres.len() - 1]) / period - 1.).abs() > 0.24
    {
        return None;
    }
    let phase = (centres[0] / period).fract().min(0.999);
    Some(centres.len() as f32 + phase)
}

fn panes(width: usize, height: usize, rgba: &[u8], channel: usize) -> Option<[f32; 2]> {
    if width < 8 || height < 8 || rgba.len() != width * height * 4 {
        return None;
    }
    let mut cols = vec![0; width];
    let mut rows = vec![0; height];
    let mut peak = 0;
    for (y, line) in rgba.chunks_exact(width * 4).enumerate() {
        for (x, pixel) in line.chunks_exact(4).enumerate() {
            let value = usize::from(pixel[channel]);
            peak = peak.max(value);
            cols[x] += value;
            rows[y] += value;
        }
    }
    if peak < 32 {
        return None;
    }
    if std::env::var_os("SKATE2_TRACE_PANE_MASKS").is_some() {
        eprintln!("MASK {width} {height} x={cols:?} y={rows:?}");
    }
    match (spacing(&cols), spacing(&rows)) {
        (None, None) => None,
        (x, y) => Some([x.unwrap_or(1.), y.unwrap_or(1.)]),
    }
}

pub(crate) fn analyse(source: &NativeTexture, skate1: bool) -> Option<[f32; 2]> {
    // Restrict eligibility before decoding. Reflective marble, lettering,
    // doors and plywood sometimes also have a regular pattern.
    let name = source.name.to_ascii_lowercase();
    if !skate1
        && (![
            "window",
            "glass",
            "tower",
            "_win_",
            "winwall",
            "highrise",
            "skyscraper",
        ]
        .iter()
        .any(|key| name.contains(key))
            || [
                "door",
                "sign",
                "storefront",
                "shop",
                "vehicle",
                "car_",
                "bus_",
                "lens",
                "lamp",
            ]
            .iter()
            .any(|key| name.contains(key)))
    {
        return None;
    }
    // Some city modules are separate glass geometry with no frame in
    // the specular channel. Use one room per UV repeat in that case.
    // Many building masks are uncompressed. Match the renderer's upload
    // channel order without changing any texture used by the material.
    let channel = if skate1 { 0 } else { 2 };
    let grid = match source.pixel_format {
        super::PIXEL_FORMAT_R5G6B5 | super::PIXEL_FORMAT_A8R8G8B8 => {
            let level = source.linear_levels.iter()
                .find(|mip| mip.width <= 512 && mip.height <= 512)?;
            let (w, h) = (level.width as usize, level.height as usize);
            if source.pixel_format == super::PIXEL_FORMAT_R5G6B5 {
                panes(w, h, &super::expand_rgb565(&level.data), channel)
            } else {
                panes(w, h, &level.data, 2 - channel)
            }
        }
        _ => super::lens_atlas(source).and_then(|(w, h, rgba)| panes(w, h, &rgba, channel)),
    };
    Some(grid.unwrap_or([1., 1.]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identifies_multiple_rooms_and_rejects_continuous_metal() {
        let mut mask = vec![255; 64 * 32 * 4];
        assert_eq!(panes(64, 32, &mask, 2), None);
        for y in 0..32 {
            for x in 0..64 {
                if x % 16 < 2 || y % 16 < 2 {
                    mask[(y * 64 + x) * 4 + 2] = 0;
                }
            }
        }
        assert_eq!(panes(64, 32, &mask, 2), Some([4.0625, 2.0625]));
        assert_eq!(panes(64, 32, &mask, 0), None);
        assert_eq!(panes(64, 32, &[], 0), None);
    }
}
