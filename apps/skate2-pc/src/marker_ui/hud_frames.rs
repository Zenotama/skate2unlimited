//! Screen-space layout for the Minimalist menu theme.
use super::{Assets, Batch, IDENTITY, hud_themes, main_movie, quad};
use crate::gpu_renderer::RenderResult;
use skate2_core::ui::{main_menu, pause_menu::PauseMenuSnapshot};

fn rail(
    assets: &Assets, size: (u32, u32), title: &str, selected: usize,
    rows: &[(String, bool)], out: &mut Vec<Batch>,
) {
    let step = 56.52_f32.min(388.8 / rows.len().saturating_sub(1).max(1) as f32);
    let center = |row: usize| 187.2 + row as f32 * step;
    let solid = |bounds, colour| Batch {
        texture: None, wrapped: false, vertices: quad(IDENTITY, bounds, [0., 0., 1., 1.], colour, size, true),
    };
    let first = out.len();
    out.push(solid([0., -360., 454.4, 1080.], [0.016, 0.025, 0.040, 0.82]));
    out.push(solid([454.4, -360., 455.68, 1080.], [0.67, 0.84, 0.84, 0.23]));
    let y = center(selected);
    out.push(solid([77.44, y - 21.24, 413.44, y + 21.24], [0.35, 0.62, 0.65, 0.30]));
    out.push(solid([77.44, y - 21.24, 81.92, y + 21.24], [0.61, 0.92, 0.88, 1.]));
    hud_themes::text(assets, out, size, &title.encode_utf16().collect::<Vec<_>>(), [76., 61.], 69.,
        [0.98, 0.98, 0.94], false);
    for (row, (label, enabled)) in rows.iter().enumerate() {
        let focused = row == selected;
        let (height, colour) = match (focused, enabled) {
            (true, _) => (36., [0.98, 0.99, 0.99]),
            (false, true) => (31., [0.76, 0.81, 0.85]),
            (false, false) => (31., [0.44, 0.48, 0.54]),
        };
        hud_themes::text(assets, out, size, &label.encode_utf16().collect::<Vec<_>>(),
            [107., center(row) - height * 0.5], height, colour, false);
    }
    let aspect = size.0.max(1) as f32 / size.1.max(1) as f32;
    let gap = (1. - (16. / 9.) / aspect).max(0.);
    for vertex in out[first..].iter_mut().flat_map(|batch| &mut batch.vertices) {
        vertex[0] -= gap * vertex[3];
    }
}

pub(super) fn main(
    assets: &Assets, size: (u32, u32), frame: &main_menu::Frame, out: &mut Vec<Batch>,
) -> RenderResult<()> {
    let rows = main_menu::labels(frame.new_profile).into_iter().map(|key| {
        let label = if key == "ID_SCREEN_GAME_MODE_ONLINE" {
            main_movie::ONLINE_TITLE.to_owned()
        } else {
            assets.localize(key)?
        };
        Ok((label, true))
    }).collect::<RenderResult<Vec<_>>>()?;
    rail(assets, size, "SKATE 2", frame.selected, &rows, out);
    Ok(())
}

pub(super) fn pause(
    assets: &Assets, size: (u32, u32), state: PauseMenuSnapshot,
    new_challenges: i32, new_blogs: i32, out: &mut Vec<Batch>,
) -> RenderResult<()> {
    let rows = state.options().iter().map(|&option| {
        let (key, count) = state.option_label(option, new_challenges, new_blogs);
        let mut label = assets.localize(key)?;
        if let Some(count) = count {
            label = label.replace("%d", &count.to_string());
        }
        Ok((label, state.item_enabled(option)))
    }).collect::<RenderResult<Vec<_>>>()?;
    rail(assets, size, "PAUSE", state.selected, &rows, out);
    Ok(())
}

pub(super) fn edit_skater(batches: &mut [Batch]) {
    for batch in batches {
        let name = batch.texture.as_deref().unwrap_or("").to_ascii_lowercase();
        let art = name.strip_prefix("createskater_textures\\")
            .and_then(|name| name.strip_suffix(".texture"))
            .and_then(|id| id.parse::<usize>().ok());
        match art {
            Some(1 | 2 | 17 | 18 | 98 | 99 | 137) => {
                let (shade, opacity) = match art {
                    Some(1 | 2) => (0.045, 0.94),
                    Some(98 | 99) => (0.075, 0.94),
                    _ => (0.018, 0.77),
                };
                for vertex in &mut batch.vertices {
                    vertex[6..9].fill(shade);
                    vertex[9] *= opacity;
                }
                batch.texture = None;
            }
            Some(102 | 103) => batch.vertices.clear(),
            _ if name == "helvetica_prestoglow.texture" => batch.vertices.clear(),
            _ if matches!(name.as_str(), "helvetica_presto.texture" | "markerstreak.texture") => {
                for vertex in &mut batch.vertices {
                    let brightness = match vertex[6] {
                        value if value > 0.94 => 0.99,
                        value if value > 0.45 => 0.78,
                        _ => 0.92,
                    };
                    vertex[6..9].fill(brightness);
                }
            }
            _ => {}
        }
    }
}
