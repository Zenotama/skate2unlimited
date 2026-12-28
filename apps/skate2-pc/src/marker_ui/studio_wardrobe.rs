//! The store keeps its native 4-column catalogue, focus window and item data.
//! Render every control inside the chosen layout, including color picking.
use super::*;
use crate::marker_ui::studio::{EditSkaterView, Menu, menus, wheel};
use skate2_core::ui::edit_skater::EditSkaterRow;

fn name(v: &EditSkaterView, i: usize) -> &str {
    let n = v.rows.len();
    match (v.menu, i) {
        (Menu::EditSkaterMain, 0) => "Body",
        (Menu::EditSkaterMain, 3) => "Style",
        (Menu::EditSkaterMain, 5) => "Browse by game",
        (Menu::Gestures, _) if n >= 4 && i >= n - 4 => {
            ["D-pad Up", "D-pad Right", "D-pad Left", "D-pad Down"][i - (n - 4)]
        }
        _ => &v.rows[i].title,
    }
}

fn controls(c: &mut Canvas<'_>, v: &EditSkaterView, i: usize, cell: Cell, adjusting: bool) {
    let row = &v.rows[i];
    let name = name(v, i);
    let Cell { x, mid, w, ink, on } = cell;
    if adjusting {
        if let Some(key) = ["RS", "LS", "LB", "RB", "Y"].get(i) {
            c.prompt(key, x, mid - 6., ink);
        }
        c.menu_row(name, x + 44., mid - 7., 14., w - 44., ink, on);
    } else if row.status == "disabled" {
        cell.pair(c, name, &row.subtitle, true);
    } else if !row.colours.is_empty() {
        let index = row.value.max(0) as usize;
        let first = index
            .saturating_sub(3)
            .min(row.colours.len().saturating_sub(7));
        let step = (w * 0.48 / 7.).min(21.);
        c.menu_row(name, x, mid - 7., 14., w - step * 7. - 8., ink, on);
        for (j, rgb) in row.colours.iter().skip(first).take(7).enumerate() {
            let at = x + w - (7 - j) as f32 * step;
            if j + first == index {
                c.rect(at - 2., mid - step * 0.5 - 2., step + 2., step + 4., ink);
            }
            let [r, g, b] = rgb.map(|v| f32::from(v) / 255.);
            c.rect(at, mid - step * 0.5, step - 2., step, [r, g, b, 1.]);
        }
    } else if matches!(row.kind.as_str(), "morph" | "slider") {
        let range = if row.kind == "slider" { 10. } else { 100. };
        let t = (row.value as f32 / range).clamp(0., 1.);
        c.slider_label(name, x, mid - 7., 14., w * 0.55, ink, on);
        let left = x + w * 0.60;
        if on {
            let knob = left + w * 0.38 * t;
            c.hit(left - 6., mid - 16., knob - left + 6., 32., usize::MAX, 4);
            c.hit(
                knob,
                mid - 16.,
                left + w * 0.38 + 6. - knob,
                32.,
                usize::MAX,
                8,
            );
        }
        c.rect(left, mid - 2., w * 0.38, 4., [0.46, 0.47, 0.47, 0.87]);
        c.rect(left, mid - 2., w * 0.38 * t, 4., ink);
        c.rect(left + w * 0.38 * t - 3., mid - 7., 6., 14., ink);
    } else if row.subtitle.is_empty() {
        cell.title(c, name, false);
    } else {
        cell.pair(c, name, &format!("< {} >", row.subtitle), false);
    }
}

fn tile(
    c: &mut Canvas<'_>,
    index: Index,
    row: &EditSkaterRow,
    i: usize,
    x: f32,
    y: f32,
    pitch: f32,
) {
    let on = i == index.sel;
    let focus = if on { 1. - index.slide.abs() } else { 0. };
    let w = pitch - 6.;
    let y = y - 3. * focus;
    if row.status != "disabled" {
        c.hit(x, y, w, w, i, 0x1000);
    }
    let edge = if on { index.tint() } else { BLACK };
    let shade = [0.152, 0.168, 0.2, 0.98];
    match index.style {
        STACK => {
            c.rect(x + 3., y + 4., w, w, BLACK);
            c.rect(x, y, w, w, if on { PINK } else { PAPER });
            c.rect(x + 4., y + 4., w - 8., w - 13., shade);
            serial(c, x + 6., y + w - 7., w * 0.54, 5.);
        }
        DISTRICT => {
            slash(
                c,
                x - 3.,
                y + 2.,
                w - 1.,
                w,
                6.,
                if on { GOLD } else { RED },
            );
            slash(c, x, y + 4., w - 7., w - 6., 6., BLACK);
        }
        CHROME => {
            gloss(c, x, y, w, w, 18., if on { artwork::LENS } else { METAL });
            gloss(c, x + 3., y + 3., w - 6., w - 6., 16., artwork::GLASS);
        }
        MAGAZINE => {
            slash(c, x - 1., y + 2., w, w, 3., if on { YELLOW } else { PAPER });
            c.rect(x + 3., y + 4., w - 6., w - 8., BLACK);
        }
        _ => {
            c.rect(x, y, w, w, edge);
            c.rect(x + 3., y + 3., w - 6., w - 6., shade);
        }
    }
    let size = w - 16. + 4. * focus;
    if let Some(path) = &row.texture {
        c.image(
            path,
            x + (w - size) * 0.5,
            y + (w - size) * 0.5 - if index.style == STACK { 4. } else { 0. },
            size,
            size,
        );
    } else {
        c.menu_row(&row.title, x + 6., y + w * 0.43, 11., w - 12., WHITE, false);
    }
    if row.is_new || row.favorite == Some(true) {
        let badge = if row.favorite == Some(true) {
            "FAV"
        } else {
            "NEW"
        };
        c.rect(x + 4., y + 4., 34., 15., BLACK);
        c.text(badge, x + 8., y + 7., 9., 30., index.tint());
    }
    if row.status == "owned" {
        c.rect(x + w - 22., y + w - 8., 16., 4., WHITE);
    }
    if on {
        c.rect(x, y + w - 4., w, 5., edge);
        if index.style == CHROME {
            artwork::sparkle(c, x + w - 6., y + 4., 12.);
        }
        if index.style == MAGAZINE {
            star(c, x + w - 7., y + 6., 11., PINK);
        }
    }
}

pub(in crate::marker_ui::studio) fn draw(c: &mut Canvas<'_>, v: &EditSkaterView, title: &str) {
    let style = hud_theme::current().studio_layout();
    let rect = match style {
        RAIL => [44., 53., 454.],
        STACK => [89., 103., 435.],
        DISTRICT => [794., 107., 433.],
        CHROME => [755., 66., 466.],
        _ => [77., 70., 419.],
    };
    let [x, y, w] = rect;
    let adjusting = matches!(v.menu, Menu::GraphicAdjust | Menu::TattooAdjust);
    let grid = v.menu.movie_mode() == "thumbs";
    let index = Index::new("EDIT SKATER", title, v.rows.len(), v.selected, rect);
    let start = c.out.len();
    c.out.push(Batch {
        texture: None,
        wrapped: false,
        vertices: Vec::new(),
    });
    let filter = v.source_filter.map(|s| format!("COLLECTION   /   {s}"));
    index.heading(c, filter.as_deref().unwrap_or("EDIT SKATER"), title);
    if let Some(picker) = &v.colour_picker {
        c.rect(x, y + 75., w, 342., BLACK);
        // The color triangles bypass Canvas::paint. Move the complete wheel,
        // including the slider and cursor, in one stage-space transform.
        let first = c.out.len();
        c.out.push(Batch {
            texture: None,
            wrapped: false,
            vertices: Vec::new(),
        });
        wheel(c, c.size, BLACK, picker.colour);
        let aspect = c.size.0 as f32 / c.size.1.max(1) as f32;
        let dx = (x + w * 0.5 - 220.) / 640. * ((16. / 9.) / aspect).min(1.);
        let dy = (y - 24.) / 360. * (aspect / (16. / 9.)).min(1.);
        for p in c.out[first..].iter_mut().flat_map(|b| &mut b.vertices) {
            p[0] += dx;
            p[1] -= dy;
        }
    } else if v.rows.is_empty() {
        c.rect(x, y + 78., w, 49., BLACK);
        c.text("No items available", x + 17., y + 94., 14., w - 34., WHITE);
    } else if grid {
        let pitch = match style {
            STACK => 87.,
            MAGAZINE => 92.,
            CHROME => 89.,
            _ => 85.,
        };
        let left = x + (w - 4. * pitch) * 0.5;
        for (k, row) in v.rows.iter().skip(v.window_start).take(16).enumerate() {
            let col = k % 4;
            let line = k / 4;
            let shift = match style {
                STACK => {
                    if line % 2 == 0 {
                        -12.
                    } else {
                        12.
                    }
                }
                DISTRICT => 18. - 12. * line as f32,
                CHROME => [9., -5., -5., 9.][line],
                _ => 0.,
            };
            tile(
                c,
                index,
                row,
                v.window_start + k,
                left + col as f32 * pitch + shift,
                y + 81. + line as f32 * pitch,
                pitch,
            );
        }
    } else {
        if !adjusting
            && v.rows.iter().all(|r| {
                r.subtitle.is_empty()
                    && r.colours.is_empty()
                    && !matches!(r.kind.as_str(), "slider" | "morph")
            })
        {
            index.browse(c, |c, i, cell| controls(c, v, i, cell, false));
        } else {
            index.rows(c, |c, i, cell| controls(c, v, i, cell, adjusting));
        }
    }
    let info = y + 466.;
    if adjusting {
        c.rect(x, info, w, 58., BLACK);
        c.text(
            if v.menu == Menu::TattooAdjust {
                "D-pad left / right   Ink color"
            } else {
                "D-pad   Width / Height"
            },
            x + 13.,
            info + 9.,
            12.,
            w - 24.,
            index.tint(),
        );
        c.text(
            "X   Mirror       LT / RT   Opacity",
            x + 13.,
            info + 33.,
            12.,
            w - 24.,
            WHITE,
        );
    } else if let Some(row) = v.rows.get(v.selected) {
        let desc = if row.description == row.title || row.title.is_empty() && grid {
            ""
        } else {
            row.description.trim_start_matches('#')
        };
        if grid {
            c.rect(x, info, w, 57., BLACK);
            let label = if row.title.is_empty() {
                &row.description
            } else {
                &row.title
            };
            c.menu_row(label, x + 13., info + 8., 14., w - 26., WHITE, true);
            let status = if row.cost > 0 && row.status != "owned" {
                format!("$ {}", row.cost)
            } else {
                row.status.to_uppercase()
            };
            c.menu_row(
                &format!("{status}      $ {}", v.wallet),
                x + 13.,
                info + 32.,
                11.,
                w - 26.,
                index.tint(),
                false,
            );
        }
        if !desc.is_empty() {
            let left = if grid {
                if x < 640. { 775. } else { 54. }
            } else {
                x
            };
            let lines = c.lines(desc, 12., w - 26.);
            let top = if grid { 548. } else { info };
            c.rect(left, top, w, 13. + lines.len().min(3) as f32 * 16., BLACK);
            for (k, line) in lines.iter().take(3).enumerate() {
                c.text(
                    line,
                    left + 13.,
                    top + 8. + 16. * k as f32,
                    12.,
                    w - 26.,
                    DIM,
                );
            }
        }
    }
    if v.graphic_preview.is_some() {
        let left = if x < 640. { x + w + 20. } else { x - 244. };
        c.paint(
            [left, y, left + 224., y + 112.],
            [0., 0., 1., 1.],
            WHITE,
            Some("custom_graphics_slot_preview.texture"),
        );
    }
    let favorite = match v.rows.get(v.selected).and_then(|row| row.favorite) {
        Some(true) => "Unfavorite",
        Some(false) => "Favorite",
        None => "",
    };
    let mut keys: Vec<(&str, &str)> = vec![
        ("A", v.help_a.as_str()),
        ("B", v.help_b.as_str()),
        (
            "X",
            if v.menu == Menu::TattooSources {
                "Switch layer"
            } else if v.source_filter.is_some() {
                "Collection"
            } else {
                &v.help_x
            },
        ),
        ("Y", &v.help_y),
        ("RB", favorite),
        ("START", &v.help_start),
    ];
    keys.retain(|(_, s)| !s.trim_start_matches('#').is_empty());
    if !adjusting && v.colour_picker.is_none() {
        keys.push(("LT / RT", "Rotate"));
    }
    let width = (keys.len() as f32 * 166. + 34.).min(1180.);
    if !keys.is_empty() {
        let left = match style {
            RAIL => x,
            STACK => 90.,
            DISTRICT | CHROME => x + w - width,
            _ => x,
        };
        strip(c, left.clamp(45., 1235. - width), 650., width, &keys);
    }
    menus::enter(c.assets, "EDIT SKATER", title, &mut c.out[start..]);
}
