//! Bake the local grip finish into the worn atlas for CE. Leave stock decks
//! alone. Match character_stamp's top-face coordinates and cutout shapes.
use super::{ce_fabric, ce_fit, ce_picture};
use crate::{
    appearance_finish::Finish,
    character::{
        CharacterScene,
        grip_surface::{COLOUR_KEY, GripSurface},
    },
};

fn cut(pattern: u8, u: f32, v: f32) -> bool {
    let cell = |x: f32| (x.rem_euclid(1.) - 0.5).abs();
    match pattern {
        1 => v.abs() < 0.037,
        2 => u > 0.,
        3 => ((u * 24.).floor() as i32 + (v * 6.).floor() as i32) & 1 != 0,
        4 => u.abs() * 8. + v.abs() * 4.4 < 1.,
        5 => (u - v * 0.3 - 0.044 * v.signum()).abs() < 0.03 && v.abs() < 0.285,
        6 => (v.abs() - 0.24).abs() < 0.016,
        7 => (u + v.abs() * 0.27).abs() < 0.018,
        8 => cell((u + v.abs() * 0.19) * 9.) < 0.15 && v.abs() >= 0.04,
        9 => (v.atan2(4. * u + 0.0001) * 12.).sin() > 0.215,
        10 => (v.abs() - 0.38).abs() < 0.02,
        11 => (v - 0.2 * (u * 19.).sin()).abs() < 0.03,
        12 => cell((4. * u + v) * 2.5).min(cell((4. * u - v) * 2.5)) < 0.055,
        13 => {
            let r = (4. * u).hypot(v);
            r < 0.39 && cell(r * 8.) < 0.18
        }
        14 => (u - 0.21 - v * 0.12).abs().min((u - 0.25 - v * 0.12).abs()) < 0.01,
        15 => cell(u * 16. + 0.5 * (v * 4.).floor()).hypot(cell(v * 4.)) < 0.18,
        _ => false,
    }
}

pub(super) fn build(scene: &CharacterScene, base: u64) -> Option<(u64, Vec<u8>)> {
    let custom = scene.customizations.as_ref()?;
    let finish = |f: Finish| f.read(&custom.colours, custom.is_male);
    let pattern = finish(Finish::GripStyle).1;
    let mode = finish(Finish::GripArt).1;
    let (ply, rails) = finish(Finish::Rails);
    let (bolt, bolts) = finish(Finish::Bolts);
    if pattern == 0 && mode == 0 && rails == 0 && bolts == 0 {
        return None;
    }
    let model = scene
        .components
        .iter()
        .find(|p| p.name == "SkateBoard")?
        .models
        .first()?;
    let lod = model.lods.iter().min_by_key(|l| l.level)?;
    let id = lod
        .material_instances
        .iter()
        .flat_map(|i| &i.materials)
        .flat_map(|m| &m.shader_parameters)
        .find(|p| p.channel_name == "diffuse")?
        .asset_id;
    let diffuse = &scene
        .textures
        .iter()
        .find(|t| t.source_asset_id == id || t.loaded_asset_id == id)?
        .texture;
    let surface = lod
        .arena
        .meshes
        .iter()
        .find_map(|m| GripSurface::of(&m.geometry, diffuse))?;
    let gain = custom
        .colours
        .iter()
        .find(|c| c.model_id == model.asset_id && c.key == COLOUR_KEY)
        .map(|c| surface.gain(c.base_rgb_bits.map(f32::from_bits)));
    let mut img = ce_fabric::texture(scene, id)?;
    let art = (mode != 0)
        .then(|| ce_fabric::texture(scene, super::GRIP_ART))
        .flatten();
    let [l, t, r, b] = surface.rectangle;
    let encode = |c: [f32; 3]| [c[2], c[1], c[0]].map(|v| (v.max(0.).sqrt() * 255.) as u8);
    let wood = encode(if rails > 0 { ply } else { surface.natural_ply });
    for (i, p) in img.pixels.iter_mut().enumerate() {
        let x = ((i % img.width) as f32 + 0.5) / img.width as f32;
        let y = ((i / img.width) as f32 + 0.5) / img.height as f32;
        p[3] = 255;
        if rails != 0
            && surface
                .rails
                .iter()
                .any(|&[a, b, c, d]| x >= a && x < c && y >= b && y < d)
        {
            p[..3].copy_from_slice(&wood);
            continue;
        }
        if !(x >= l && x < r && y >= t && y < b) {
            continue;
        }
        let u = (x - l) / (r - l) - 0.5;
        let v = (y - t) / (b - t) - 0.5;
        let hardware = [0.196, 0.255, 0.650, 0.708]
            .iter()
            .any(|a| (x - a).abs() < 0.009)
            && [0.197, 0.307].iter().any(|a| (y - a).abs() < 0.018);
        if hardware && bolts != 0 && p[1] > 95 {
            p[..3].copy_from_slice(&encode(bolt));
            continue;
        }
        if let Some(g) = gain {
            for j in 0..3 {
                let value = (p[j] as f32 / 255.).powi(2).min(g[3]) * g[2 - j];
                p[j] = (value.sqrt() * 255.) as u8;
            }
        }
        if cut(pattern, u, v) {
            p[..3].copy_from_slice(&wood);
        }
        if let Some(art) = &art
            && (u * 1.9).abs() < 0.5
        {
            let ax = ((u * 1.9 + 0.5) * art.width as f32) as usize;
            let ay = ((v + 0.5) * art.height as f32) as usize;
            let q = art.pixels[ay.min(art.height - 1) * art.width + ax.min(art.width - 1)];
            let alpha = q[3] as f32 / 255.;
            for j in 0..3 {
                p[j] = (p[j] as f32 * (1. - alpha)
                    + (if mode > 8 { wood[j] } else { q[j] }) as f32 * alpha)
                    as u8;
            }
        }
    }
    ce_fit::wearable(base, "Custom deck", &ce_picture::texture(&img)?, &[])
}

#[test]
fn grip_diamond() {
    assert!(cut(4, 0., 0.));
    assert!(!cut(4, 0.25, 0.));
    assert!(!cut(0, 0., 0.));
}
