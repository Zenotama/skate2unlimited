//! Bake the channels that CE cannot draw procedurally into one diffuse map.
//! Keep the original jeans UV islands, reserving separate rows for the
//! cylindrical boxer shell, belt webbing and hardware. Coordinates are
//! top-origin, with guard pixels around each band for filtered sampling.
use super::{Image, artwork};
use crate::{belts::Belt, character::CharacterScene, pants_fit};
const SIDE: usize = 512;
const CLOTH: usize = 384;
const STRAP: usize = 480;

pub(super) fn texture(scene: &CharacterScene, id: u64) -> Option<Image> {
    let asset = scene
        .textures
        .iter()
        .find(|t| t.source_asset_id == id || t.loaded_asset_id == id)?;
    artwork::decode(
        asset.texture.pixel_format,
        asset.texture.linear_levels.first()?,
    )
    .ok()
}

pub(super) fn uv([u, v]: [f32; 2], liner: bool) -> [f32; 2] {
    let area = if liner {
        (CLOTH, STRAP)
    } else if u >= 7.99 && v >= 9.99 {
        return [0.5, (505. + 4. * (v - 10.5).clamp(-1., 1.)) / 512.];
    } else if u >= 7.99 {
        (STRAP, 496)
    } else {
        (0, CLOTH)
    };
    let (u, v) = if area.0 == STRAP {
        (u - 8., v - 8.)
    } else {
        (u, v)
    };
    [
        u,
        (area.0 as f32 + 2.5 + v.clamp(0., 1.) * (area.1 - area.0 - 5) as f32) / SIDE as f32,
    ]
}

fn rgb([r, g, b]: [u8; 3]) -> [u8; 4] {
    [b, g, r, 255]
}

fn webbing(belt: Belt, u: f32, v: f32) -> [u8; 4] {
    let run = u * 39.;
    let mut c = match belt.strap {
        2 => [81, 49, 33],
        3 => [134, 109, 79],
        4 => [118, 38, 46],
        5 => [88, 97, 66],
        6 => {
            [if ((run * 2.).floor() + (v * 3.).floor()) as i32 % 2 == 0 {
                36
            } else {
                205
            }; 3]
        }
        7 => {
            if (v - 0.5).abs() < 0.12 {
                [227, 191, 99]
            } else {
                [32, 48, 77]
            }
        }
        _ => [38, 33, 31],
    };
    if belt.cut == 3 && ((v - 0.5).abs() - 0.235).abs() < 0.08 && (run.fract() - 0.5).abs() < 0.14 {
        c = [167, 157, 140];
    }
    if !(0.08..=0.92).contains(&v) && (run * 3.).fract() < 0.7 {
        c = c.map(|x| x / 2 + 56);
    }
    rgb(c)
}

fn shorts(style: u8, u: f32, v: f32, swatch: Option<&Image>, original: Option<&Image>) -> [u8; 4] {
    let y = 1.036 - v * 0.281;
    let x = u * 16.;
    let t = (y - 0.745) / 0.052;
    let band = 1. - (((1.055 - y) / 0.109).rem_euclid(1.) * 2. - 1.).abs();
    let mut ink = match style {
        1 | 2 if swatch.is_some() => sample(
            swatch.unwrap(),
            u,
            ((style - 1) as f32 * 64. + 2.5 + band * 59.) / 128.,
        ),
        3 => rgb([33; 3]),
        4 => rgb([112; 3]),
        5 => {
            let dx = ((x + 0.5 * t.floor()).rem_euclid(1.) - 0.5).abs();
            let dy = t.rem_euclid(1.) - 0.5;
            if (dx - 0.145).hypot(dy - 0.12) < 0.18 || (dy < 0.12 && dy > dx - 0.33) {
                rgb([209, 14, 27])
            } else {
                rgb([247, 241, 230])
            }
        }
        6 => {
            if ((x * 3.).fract() - 0.5).abs() < 0.07 {
                rgb([25, 56, 115])
            } else {
                rgb([171, 203, 233])
            }
        }
        7 => {
            if ((x * 1.5 + 0.5 * (t * 1.5).floor()).rem_euclid(1.) - 0.5)
                .hypot((t * 1.5).rem_euclid(1.) - 0.5)
                < 0.145
            {
                rgb([246, 240, 228])
            } else {
                rgb([19, 30, 57])
            }
        }
        8 => match (
            ((x * 2.).fract() - 0.5).abs() > 0.25,
            ((t * 2.).rem_euclid(1.) - 0.5).abs() > 0.25,
        ) {
            (true, true) => rgb([133, 19, 30]),
            (false, false) => rgb([244, 236, 226]),
            _ => rgb([188, 128, 128]),
        },
        _ => original.map_or(rgb([132; 3]), |im| sample(im, u, v)),
    };
    let shade = if v < 0.09 {
        0.57
    } else if v < 0.105 {
        0.8
    } else {
        1. - 0.045 * (u * 849.).sin() * (band * 167.).sin().abs()
    };
    for p in &mut ink[..3] {
        *p = (*p as f32 * shade) as u8;
    }
    ink
}

fn sample(image: &Image, u: f32, v: f32) -> [u8; 4] {
    let x = ((u * image.width as f32) as usize).min(image.width - 1);
    let y = ((v * image.height as f32) as usize).min(image.height - 1);
    let [b, g, r, _] = image.pixels[y * image.width + x];
    [b, g, r, 255]
}

pub(super) fn atlas(
    scene: &CharacterScene,
    denim: &Image,
    original: Option<&Image>,
) -> Option<Image> {
    let c = scene.customizations.as_ref()?;
    let belt = Belt::read(&c.colours, c.is_male);
    let swatch = texture(scene, pants_fit::SWATCH_ID);
    let style = if swatch.is_some() {
        pants_fit::underwear(&c.colours, c.is_male).max(1)
    } else {
        3
    };
    let mut pixels = Vec::with_capacity(SIDE * SIDE);
    for y in 0..SIDE {
        let v = |start: usize, end: usize| {
            ((y as f32 - start as f32 - 2.) / (end - start - 5) as f32).clamp(0., 1.)
        };
        for x in 0..SIDE {
            let u = (x as f32 + 0.5) / SIDE as f32;
            pixels.push(if y < CLOTH {
                sample(denim, u, v(0, CLOTH))
            } else if y < STRAP {
                shorts(style, u, v(CLOTH, STRAP), swatch.as_ref(), original)
            } else if y < 496 {
                webbing(belt, u, v(STRAP, 496))
            } else {
                let m = (95 + (y - 496) * 10) as u8;
                rgb([m, m, m - 4])
            });
        }
    }
    Some(Image {
        gif: None,
        width: SIDE,
        height: SIDE,
        pixels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_fabrics_never_sample_each_other() {
        for v in [0., 0.5, 1.] {
            for (point, liner, range) in [
                ([0.25, v], false, 0..CLOTH),
                ([0.25, v], true, CLOTH..STRAP),
                ([8.25, 8. + v], false, STRAP..496),
                ([8.25, 10. + v], false, 496..SIDE),
            ] {
                let [s, t] = uv(point, liner);
                assert!((0.0..=1.0).contains(&s));
                assert!(range.contains(&((t * SIDE as f32) as usize)));
            }
        }
    }
}
