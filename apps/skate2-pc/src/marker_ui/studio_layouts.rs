//! Alternate Studio sheets. The visible list is always indexed in controller
//! order, including disabled items. Only the two root menus use a second axis.
use super::{Canvas, Color, DARK, DIM, Line, Setting, WHITE, accent, hud_theme, screens};

#[path = "studio_artwork.rs"]
mod artwork;
use artwork::{CHROME, MAGAZINE};

const PAPER: Color = [1., 0.96, 0.83, 1.];
const BLACK: Color = [0.027, 0.022, 0.026, 1.];
const GOLD: Color = [1., 0.69, 0.16, 1.];
const RED: Color = [0.84, 0.19, 0.045, 1.];
const PINK: Color = [1., 0.23, 0.42, 1.];

fn shape(c: &mut Canvas<'_>, points: &[[f32; 2]], color: Color) {
    use crate::marker_ui::{Batch, IDENTITY, vertex};
    if c.out
        .last()
        .is_none_or(|b| b.texture.is_some() || b.wrapped)
    {
        c.out.push(Batch {
            texture: None,
            wrapped: false,
            vertices: Vec::new(),
        });
    }
    let verts = &mut c.out.last_mut().unwrap().vertices;
    for i in 2..points.len() {
        for j in [0, i - 1, i] {
            verts.push(vertex(IDENTITY, points[j], [0.; 2], color, c.size, true));
        }
    }
}

fn slash(c: &mut Canvas<'_>, x: f32, y: f32, w: f32, h: f32, lean: f32, color: Color) {
    shape(
        c,
        &[[x + lean, y], [x + w + lean, y], [x + w, y + h], [x, y + h]],
        color,
    );
}

fn star(c: &mut Canvas<'_>, x: f32, y: f32, r: f32, color: Color) {
    let point = |i: usize| {
        let a = std::f32::consts::TAU * (i as f32 / 10. - 0.25);
        let size = if i % 2 == 0 { r } else { r * 0.43 };
        [x + size * a.cos(), y + size * a.sin()]
    };
    for i in 0..10 {
        shape(c, &[[x, y], point(i), point(i + 1)], color);
    }
}

// A printed city silhouette, crossing wires, winged badge and paint flecks.
// All ornaments are triangles on the same resolution-independent canvas as type.
fn district(c: &mut Canvas<'_>, x: f32, y: f32, w: f32) {
    for i in 0..32 {
        let at = x + i as f32 * w / 32.;
        let h = 8. + ((i * 17 + i * i * 7) % 41) as f32;
        c.rect(at, y - h, w / 32. + 0.4, h, BLACK);
        if i % 4 == 1 {
            c.rect(at + 3., y - h - 8., 2., 9., BLACK);
        }
        for j in 0..3 {
            if h > 16. && (i + j) % 3 != 0 {
                c.rect(at + 3. + 4. * j as f32, y - h + 4., 2., 4., GOLD);
            }
        }
    }
    for i in 0..2 {
        let px = x + w * (0.52 + 0.35 * i as f32);
        slash(c, px, y - 59., 4., 60., 6., BLACK);
        c.rect(px - 6., y - 53., 25., 3., BLACK);
    }
    for j in 0..2 {
        let wire = |t: f32| {
            [
                x + w * (0.52 + 0.35 * t) + j as f32 * 9.,
                y - 51. + (42. + j as f32 * 23.) * t * (1. - t),
            ]
        };
        for i in 0..16 {
            let [a, b] = wire(i as f32 / 16.);
            let [u, v] = wire((i + 1) as f32 / 16.);
            shape(c, &[[a, b], [u, v], [u, v + 1.6], [a, b + 1.6]], BLACK);
        }
    }
    // The scenery may be bright sky behind the counter. Give it the
    // same solid ink backing as the wordmark and keep the flecks at the edges.
    slash(c, x, y - 1., w, 41., 0., BLACK);
    slash(c, x + w - 94., y + 5., 92., 28., 6., [0.46, 0.1, 0.035, 1.]);
    for i in 0..50 {
        let px = x + ((i * 67 + 13) % 211) as f32 / 211. * w;
        let py = y + ((i * i * 71 + 3) % 43) as f32;
        if px > x + 147. && py > y + 5. && py < y + 32. {
            continue;
        }
        let r = 1. + (i % 3) as f32;
        shape(
            c,
            &[[px, py], [px + r, py - 2.], [px + 2. * r, py + r]],
            RED,
        );
        if i % 9 == 0 {
            c.rect(px, y + 39., r, 7. + i as f32 * 0.37, BLACK);
        }
    }
    let cx = x + 79.;
    for sign in [-1., 1.] {
        for i in 0..4 {
            let top = y + 5. + i as f32 * 7.;
            let tip = cx + sign * (72. - i as f32 * 11.);
            shape(
                c,
                &[
                    [cx, top],
                    [tip, top - 11.],
                    [tip - 9. * sign, top - 3.],
                    [cx, top + 6.],
                ],
                GOLD,
            );
        }
    }
    for (r, col) in [(32., PAPER), (29., BLACK), (24., RED)] {
        shape(
            c,
            &[
                [cx, y + 20. - r],
                [cx + r, y + 20.],
                [cx, y + 20. + r],
                [cx - r, y + 20.],
            ],
            col,
        );
    }
    star(c, cx, y + 20., 16., PAPER);
}

fn movement(tag: &str, title: &str, sel: usize, len: usize, layout: usize) -> f32 {
    use std::{cell::RefCell, time::Instant};
    struct Focus {
        key: (String, String, usize, usize),
        index: usize,
        at: Instant,
        last: Instant,
        offset: f32,
    }
    thread_local! {
        static FOCUS: RefCell<[Option<Focus>;2]> = const { RefCell::new([None,None]) };
    }
    let prefs = hud_theme::current();
    let duration = [0.2, 0.11, 0.34][prefs.index(Setting::MotionSpeed)];
    FOCUS.with(|state| {
        let mut states = state.borrow_mut();
        let entry = &mut states[usize::from(tag == "SKATE 2")];
        let now = Instant::now();
        let f = entry.get_or_insert_with(|| Focus {
            key: (tag.into(), title.into(), layout, len),
            index: sel,
            at: now,
            last: now,
            offset: 0.,
        });
        let residual = f.offset
            * (1. - f.at.elapsed().as_secs_f32() / duration)
                .max(0.)
                .powi(3);
        if f.key.0 != tag
            || f.key.1 != title
            || f.key.2 != layout
            || f.key.3 != len
            || f.last.elapsed().as_secs_f32() > 0.45
            || prefs.index(Setting::Animation) == 4
        {
            *entry = None;
            return 0.;
        }
        f.last = now;
        if sel == f.index {
            return residual;
        }
        let mut step = sel as i32 - f.index as i32;
        if step.unsigned_abs() as usize > len / 2 {
            step -= step.signum() * len as i32;
        }
        f.offset = (residual + step as f32).clamp(-1., 1.);
        f.index = sel;
        f.at = now;
        f.offset
    })
}

fn label(text: &str) -> String {
    let prefs = hud_theme::current();
    if prefs.index(Setting::Case) == 1 {
        super::sentence(text.trim_start_matches('#'))
    } else if prefs.index(Setting::Type) == 1 || prefs.studio_layout() == 3 {
        text.to_uppercase()
    } else {
        text.to_owned()
    }
}

fn counter(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    rows: &[Line],
    selected: usize,
    tint: Color,
) {
    let step = w / rows.len() as f32;
    for (i, item) in rows.iter().enumerate() {
        let on = i == selected;
        let col = if on {
            tint
        } else if item.disabled {
            [0.55, 0.6, 0.64, 0.2]
        } else {
            [0.58, 0.66, 0.69, 0.7]
        };
        c.rect(
            x + i as f32 * step,
            y - if on { 2. } else { 0. },
            step - (step * 0.2).min(3.),
            if on { 6. } else { 2. },
            col,
        );
    }
}

// Transport controls, download tray, puzzle, sliders and power glyphs.
fn emblem(c: &mut Canvas<'_>, id: usize, x: f32, y: f32, col: Color) {
    match id {
        0 => shape(c, &[[x, y], [x + 19., y + 11.], [x, y + 22.]], col),
        1 => {
            c.rect(x + 8., y, 5., 12., col);
            shape(
                c,
                &[[x + 2., y + 9.], [x + 19., y + 9.], [x + 10., y + 17.]],
                col,
            );
            c.rect(x, y + 20., 21., 3., col);
        }
        2 => {
            for (dx, dy) in [(0., 0.), (0., 12.), (12., 12.), (14., -2.)] {
                c.rect(x + dx, y + dy, 9., 9., col);
            }
        }
        3 => {
            for (i, dx) in [5., 16., 9.].iter().enumerate() {
                let py = y + i as f32 * 9.;
                c.rect(x, py, 23., 2., col);
                c.rect(x + dx - 2., py - 2., 5., 6., col);
            }
        }
        _ => {
            c.rect(x, y + 1., 3., 20., col);
            c.rect(x, y, 10., 3., col);
            c.rect(x, y + 19., 10., 3., col);
            c.rect(x + 6., y + 10., 12., 3., col);
            shape(
                c,
                &[[x + 15., y + 4.], [x + 23., y + 11.], [x + 15., y + 18.]],
                col,
            );
        }
    }
}

fn hub_hint(count: usize, sel: usize) -> &'static str {
    if count == 5 {
        [
            "Choose online or offline",
            "Manage downloaded content",
            "Manage installed mods",
            "Adjust gameplay and display",
            "Return to desktop",
        ][sel]
    } else if count == 2 {
        ["Join a session or host one", "Skate New San Van"][sel]
    } else {
        ""
    }
}

fn rail(
    c: &mut Canvas<'_>,
    rows: &[Line],
    sel: usize,
    tag: &str,
    title: &str,
    help: &str,
    back: bool,
    residual: f32,
) {
    let main = tag == "SKATE 2";
    let play = main && rows.len() == 2;
    let tint = accent();
    let count = rows.len().min(5);
    let start = sel.saturating_sub(2).min(rows.len() - count);
    let pitch = if play { 290. } else { 218. };
    let width = pitch * count as f32;
    let x = 640. - width * 0.5;
    let y = match hud_theme::current().menu_slot() / 3 {
        0 => 134.,
        2 => 471.,
        _ => 425.,
    };
    c.rect(x, y - 77., width - 5., 48., [0.012, 0.033, 0.05, 0.96]);
    c.text(
        if play { "PLAY" } else { title },
        x + 17.,
        y - 65.,
        22.,
        width - 160.,
        WHITE,
    );
    c.text(
        &format!("{:02}   /   {:02}", sel + 1, rows.len()),
        x + width - 99.,
        y - 59.,
        12.,
        86.,
        tint,
    );
    for (i, row) in rows.iter().enumerate().skip(start).take(count) {
        let at = x + (i - start) as f32 * pitch;
        let focus = (1. - (i as f32 - sel as f32 + residual).abs()).max(0.);
        let top = y - 17. * focus;
        let fill =
            std::array::from_fn(|k| [0.035, 0.065, 0.09, 0.95][k] * (1. - focus) + tint[k] * focus);
        let ink = if row.disabled {
            DIM
        } else if focus > 0.56 {
            DARK
        } else {
            WHITE
        };
        c.rect(at, top, pitch - 5., 112. + 17. * focus, fill);
        if main && rows.len() == 5 {
            emblem(c, i, at + 15., top + 15., ink);
        } else {
            c.text(&format!("{:02}", i + 1), at + 15., top + 13., 20., 64., ink);
        }
        for n in 0..5 {
            c.rect(
                at + pitch - 53. + 6. * n as f32,
                top + 15.,
                2.,
                if n == 2 { 14. } else { 7. },
                ink,
            );
        }
        c.menu_row(
            &label(&row.text),
            at + 14.,
            top + 65.,
            16.,
            pitch - 32.,
            ink,
            i == sel,
        );
    }
    c.rect(x, y + 118., width - 5., 65., [0.012, 0.033, 0.05, 0.96]);
    let hint = if main && matches!(rows.len(), 2 | 5) {
        hub_hint(rows.len(), sel)
    } else {
        help
    };
    c.menu_row(
        hint,
        x + 16.,
        y + 141.,
        13.,
        (width - 326.).max(1.),
        DIM,
        false,
    );
    let buttons = [
        (
            "A",
            if rows[sel].disabled {
                "Unavailable"
            } else {
                "Select"
            },
        ),
        ("B", "Back"),
    ];
    screens::prompts(
        c,
        x + width - 265.,
        y + 142.,
        250.,
        &buttons[..if back || play { 2 } else { 1 }],
    );
    counter(c, x, y + 119., width - 5., rows, sel, tint);
}

// Keep paired artwork and the settings preview in their own column. Numeric
// controls still use left/right, even under a horizontal home menu.
pub(super) fn draw(
    c: &mut Canvas<'_>,
    tag: &str,
    title: &str,
    rows: &[Line],
    sel: usize,
    help: &str,
    back: bool,
    wide: bool,
    paired: bool,
    prompts: Option<&[(&str, &str)]>,
) {
    let prefs = hud_theme::current();
    let layout = prefs.studio_layout();
    let residual = movement(tag, title, sel, rows.len(), layout);
    let hub = tag == "SKATE 2" || (title == "Paused" && tag == "UNLIMITED");
    if layout == 1 && hub && !paired && prompts.is_none() {
        rail(c, rows, sel, tag, title, help, back, residual);
        return;
    }
    let play = tag == "SKATE 2" && rows.len() == 2;
    let title = if play { "Play" } else { title };
    let count = rows.len().min(match layout {
        2 | CHROME | MAGAZINE => 8,
        _ => 9,
    });
    let start = sel.saturating_sub(count / 2).min(rows.len() - count);
    let slot = prefs.menu_slot();
    let w = if wide {
        prefs.window(474., 430., 490., 526.)
    } else {
        prefs.window(385., 344., 390., 446.)
    };
    let cover = layout == MAGAZINE && hub && !paired && prompts.is_none();
    let cover_width = if !cover {
        0.
    } else if play {
        242.
    } else {
        358.
    };
    let span = w + cover_width;
    let x = if paired && !prefs.right() {
        62.
    } else {
        [62., 640. - span * 0.5, 1218. - span][slot % 3]
    };
    let pitch = match layout {
        2 => 49.,
        CHROME => 46.,
        MAGAZINE => 44.,
        _ => 42.,
    };
    let top = match layout {
        3 => 161.,
        CHROME => 155.,
        MAGAZINE => 121.,
        _ => 90.,
    };
    let padding = match layout {
        CHROME => 26.,
        MAGAZINE => 22.,
        _ => 0.,
    };
    let total = top + count as f32 * pitch + padding + if help.is_empty() { 64. } else { 96. };
    let total = if cover {
        total.max(cover_width * 1.25 + 43.)
    } else {
        total
    };
    let y = [32., (720. - total) * 0.5, 688. - total][slot / 3];
    let at = y
        + top
        + if cover && help.is_empty() {
            (total - 220. - pitch * count as f32).max(0.) * 0.35
        } else {
            0.
        };
    let tint = match layout {
        2 => PINK,
        3 => GOLD,
        CHROME => artwork::CYAN,
        MAGAZINE => artwork::YELLOW,
        _ => accent(),
    };
    let counter_text = format!("{:02} / {:02}", sel + 1, rows.len());
    let base = [0.022, 0.032, 0.044, prefs.opacity()];
    if layout == CHROME {
        artwork::console(c, x, y, w, total, tag, title, &counter_text, residual);
    } else if layout == MAGAZINE {
        artwork::spread(
            c,
            x,
            y,
            w,
            total,
            tag,
            title,
            &counter_text,
            cover_width,
            residual,
        );
    } else {
        let mut heading = title.to_owned();
        match layout {
            2 => {
                slash(c, x + 12., y, w - 18., 79., 12., PINK);
                c.rect(x - 3., y + 7., w, 72., PAPER);
                c.text(tag, x + 14., y + 16., 10., w - 124., BLACK);
                for i in 0..23 {
                    c.rect(
                        x + w - 91. + i as f32 * 3.,
                        y + 17.,
                        if (i * i + 2 * i) % 7 < 3 { 2. } else { 1. },
                        21.,
                        BLACK,
                    );
                }
                c.text(&counter_text, x + w - 91., y + 49., 11., 78., BLACK);
            }
            3 => {
                slash(c, x - 12., at - 64., w + 14., 57., 13., RED);
                slash(c, x - 6., at - 67., w + 8., 56., 13., BLACK);
                district(c, x, y + 56., w);
                c.menu_row(tag, x + 156., y + 70., 11., w - 246., GOLD, false);
                c.text(&counter_text, x + w - 81., y + 70., 11., 80., PAPER);
                heading = heading.trim_start_matches('#').to_uppercase();
            }
            _ => {
                c.rect(x, y, w, 78., base);
                c.rect(x, y, 54., 78., tint);
                c.text(&format!("{:02}", sel + 1), x + 10., y + 27., 20., 39., DARK);
                c.text(tag, x + 69., y + 13., 10., w - 170., tint);
                c.text(&counter_text, x + w - 83., y + 13., 10., 75., DIM);
                counter(c, x, y + 79., w, rows, sel, tint);
            }
        }
        let tx = x + if layout == 1 { 69. } else { 15. };
        let tw = w - if layout == 3 { 36. } else { 126. };
        let th = 28. * (tw / c.measure(&heading, 28.).max(1.)).min(1.);
        let ty = at - 41. - th * 0.5;
        if layout == 3 {
            c.text(&heading, tx + 2., ty + 3., th, tw, RED);
        }
        c.text(
            &heading,
            tx,
            ty,
            th,
            tw,
            if layout == 2 { BLACK } else { WHITE },
        );
    }
    let visible = start..start + count;
    // Paint the selected ticket last so that its lip overlaps the two tickets behind it.
    for i in visible.clone().filter(|&i| i != sel).chain([sel]) {
        let row = &rows[i];
        let d = i as f32 - sel as f32 + residual;
        let focus = (1. - d.abs()).max(0.);
        let py = at + (i - start) as f32 * pitch;
        let active = i == sel;
        let px = x + match layout {
            CHROME => 12. + 6. * focus,
            MAGAZINE => 10. + 16. * focus + if i % 2 == 0 { 1. } else { -1. },
            2 => 26. * focus - 2. * d.abs(),
            3 => 18. * focus + 6. - (i % 3) as f32 * 4.,
            _ => 0.,
        };
        let w = match layout {
            CHROME => w - 24.,
            MAGAZINE => w - 20.,
            _ => w,
        };
        let pad = match layout {
            CHROME => {
                artwork::button(c, px, py, w, active, focus);
                40.
            }
            MAGAZINE => {
                artwork::clipping(c, px, py, w, i, active);
                61.
            }
            2 => {
                c.rect(px + 3., py + 5., w, 50., BLACK);
                c.rect(
                    px,
                    py,
                    w,
                    if active { 53. } else { 48. },
                    if active { PINK } else { PAPER },
                );
                if active {
                    for k in 0..4 {
                        slash(c, px + w - 27. + k as f32 * 5., py + 3., 2.5, 7., 3., BLACK);
                    }
                    shape(
                        c,
                        &[[px, py + 15.], [px + 6., py + 24.], [px, py + 33.]],
                        BLACK,
                    );
                }
                for n in 0..7 {
                    c.rect(px + 48., py + n as f32 * 7., 1.5, 4., BLACK);
                }
                c.text(
                    &format!("{:02}", i + 1),
                    px + 11.,
                    py + 17.,
                    13.,
                    33.,
                    BLACK,
                );
                62.
            }
            3 => {
                slash(
                    c,
                    px - 3.,
                    py,
                    w + 5.,
                    40.,
                    10.,
                    if active { PAPER } else { RED },
                );
                slash(
                    c,
                    px,
                    py + 1.,
                    w,
                    37.,
                    10.,
                    if active { GOLD } else { base },
                );
                if active {
                    star(c, px + 21., py + 20., 11., BLACK);
                } else {
                    slash(c, px + 15., py + 11., 4., 17., 5., GOLD);
                }
                40.
            }
            _ => {
                c.rect(px, py, w, 39., if active { tint } else { base });
                c.rect(px + 8., py + 15., 6., 9., if active { DARK } else { DIM });
                27.
            }
        };
        let light = active || layout == 2 || layout == MAGAZINE;
        let ink = match (light, row.disabled) {
            (true, true) => [0.33, 0.28, 0.29, 1.],
            (true, false) => BLACK,
            (false, true) => [0.61, 0.64, 0.66, 1.],
            _ => WHITE,
        };
        let avail = w - pad - 17.;
        let val = if active && !row.disabled && !row.value.is_empty() {
            format!("< {} >", row.value)
        } else {
            row.value.clone()
        };
        let vw = if val.is_empty() {
            0.
        } else {
            (c.measure(&val, 14. * prefs.menu_text()) + 12.).min(
                (avail - c.measure(&label(&row.text), 15. * prefs.menu_text()) - 5.)
                    .max(avail * 0.48),
            )
        };
        let py = py + if layout == 2 { 17. } else { 12. };
        let name = label(&row.text);
        let scroll_value =
            active && vw > 0. && c.measure(&name, 15. * prefs.menu_text()) <= avail - vw;
        c.menu_row(
            &name,
            px + pad,
            py,
            15.,
            avail - vw,
            ink,
            active && !scroll_value,
        );
        if vw > 0. {
            c.menu_row(
                &val,
                px + w - vw - 10.,
                py + 1.,
                13.,
                vw - 7.,
                if light { ink } else { tint },
                scroll_value,
            );
        }
    }
    let fh = if help.is_empty() { 43. } else { 75. };
    let fy = if layout == MAGAZINE {
        y + total - fh - 25.
    } else {
        at + pitch * count as f32 + 12.
    };
    if cover && tag == "SKATE 2" && matches!(rows.len(), 2 | 5) && help.is_empty() {
        artwork::caption(c, x, fy - 33., w, hub_hint(rows.len(), sel));
    }
    let (x, w) = if matches!(layout, CHROME | MAGAZINE) {
        (x + 12., w - 24.)
    } else {
        (x, w)
    };
    if layout == CHROME {
        counter(c, x + 13., fy - 2., w - 26., rows, sel, tint);
    } else {
        c.rect(x, fy, w, fh, BLACK);
        if layout == MAGAZINE {
            for i in 0..14 {
                c.rect(
                    x + w - 107. + i as f32 * 7.,
                    fy - 4. + (i % 2) as f32 * 7.,
                    7.,
                    7.,
                    WHITE,
                );
            }
        }
    }
    if layout == 2 {
        counter(c, x, fy, w, rows, sel, tint);
    }
    if layout == 3 {
        for j in 0..6 {
            slash(c, x + w - 62. + j as f32 * 9., fy - 4., 5., 10., 4., RED);
        }
    }
    let mut baseline = fy + 15.;
    if !help.is_empty() {
        c.menu_row(help, x + 16., baseline, 11., w - 32., DIM, false);
        baseline += 32.;
    }
    let action = if rows[sel].disabled {
        "Unavailable"
    } else if rows[sel].value.is_empty() {
        "Select"
    } else {
        "Change"
    };
    let defaults = [("A", action), ("B", "Back")];
    screens::prompts(
        c,
        x + 16.,
        baseline,
        w - 32.,
        prompts.unwrap_or(&defaults[..if back || play { 2 } else { 1 }]),
    );
}
