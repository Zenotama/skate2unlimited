//! Navigation overlays share the challenge map's texture, symbols and world axes.
use super::*;
use skate2_core::ui::minimap::{Frame, Icon};

fn marker(
    c: &mut Canvas<'_>,
    a: &Assets,
    size: (u32, u32),
    pin: &Icon,
    point: [f32; 2],
    scale: f32,
    alpha: f32,
) {
    if ui::studio_pins::enabled() {
        ui::studio_pins::draw(c.out, size, &pin.texture, point, false, None, scale, alpha);
    } else if let Ok(tex) = a.texture(&pin.texture) {
        let [x, y] = point;
        let r = 15. * scale;
        c.paint(
            [x - r, y - r, x + r, y + r],
            [0., 0., 1., 1.],
            [1., 1., 1., alpha],
            Some(&tex.name),
        );
    }
}

fn other(pin: &Icon, a: &Assets) -> bool {
    pin.visible && !pin.texture.eq_ignore_ascii_case(&a.local_player_icon)
}

pub(in crate::marker_ui) fn radar(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    frame: &Frame,
    icons: &[Icon],
) -> RenderResult<()> {
    let mut c = canvas(a, size, out)?;
    let [x, y] = [1124., 141.];
    let bounds = [x - 82., y - 82., x + 82., y + 82.];
    let view = SurveyView::local([x, y], bounds, frame.position);
    let (rect, uv) = view.crop();
    c.rect(
        x - 85.,
        y - 85.,
        170.,
        170.,
        if frame.no_skate_zone {
            [0.92, 0.25, 0.1, 1.]
        } else {
            paper()
        },
    );
    c.rect(
        x - 82.,
        y - 82.,
        164.,
        164.,
        [22. / 255., 34. / 255., 38. / 255., 1.],
    );
    c.paint(rect, uv, WHITE, Some(ui::overhead::IMAGE));
    for pin in icons
        .iter()
        .chain(&frame.dynamic_icons)
        .filter(|p| other(p, a))
    {
        let Some(([dx, dy], alpha)) = skate2_core::ui::minimap::placement(pin, frame.position, 0.)
        else {
            continue;
        };
        if dx.hypot(dy) < 2. {
            continue;
        }
        marker(&mut c, a, size, pin, [x + dx, y + dy], 0.65, alpha);
    }
    let heading = frame.look[0].atan2(frame.look[1]);
    ui::studio_pins::draw(
        c.out,
        size,
        &a.local_player_icon,
        [x, y],
        false,
        Some(heading),
        0.95,
        1.,
    );
    Ok(())
}

pub(in crate::marker_ui) fn compass(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    frame: &Frame,
    icons: &[Icon],
    bearing: Bearing,
    sidekick_open: bool,
) -> RenderResult<()> {
    let mut c = canvas(a, size, out)?;
    let ink = if frame.no_skate_zone {
        [0.96, 0.28, 0.12, 1.]
    } else {
        accent()
    };
    // Keep the same forward arc but clear the raised phone's antenna on LB.
    let pitch = if sidekick_open { 0.95 } else { 3. };
    let half = 13. + 79. * pitch;
    let thin = hud_theme::current().index(hud_theme::Setting::CompassStyle) == 1;
    c.rect(
        640. - half,
        16.,
        half * 2.,
        if thin { 38. } else { 68. },
        paper(),
    );
    c.rect(
        647. - half,
        47.,
        half * 2. - 14.,
        1.,
        [0.73, 0.81, 0.85, 0.48],
    );
    // Nearer destinations take priority when several share one direction.
    let mut candidates: Vec<_> = icons
        .iter()
        .chain(&frame.dynamic_icons)
        .filter(|p| other(p, a))
        .filter_map(|pin| {
            let delta = [
                pin.position[0] - frame.position[0],
                pin.position[1] - frame.position[1],
            ];
            let (degrees, distance, alpha) = bearing.marker(delta, pin.maximum_range)?;
            Some((distance, 640. + degrees * pitch, alpha, pin))
        })
        .collect();
    candidates.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut used = Vec::<f32>::new();
    for (_, x, alpha, pin) in candidates {
        if used.iter().any(|at| (x - at).abs() < 25.) {
            continue;
        }
        used.push(x);
        let (y, scale) = if thin { (29., 0.68) } else { (66., 0.78) };
        marker(&mut c, a, size, pin, [x, y], scale, alpha);
    }
    for tick in 0..24 {
        let deg = bearing.offset((tick as f32 * 15.).to_radians());
        if deg.abs() > 79. {
            continue;
        }
        let x = 640. + deg * pitch;
        if tick % 3 == 0 {
            let name = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][tick / 3];
            let radius = 5. * name.len() as f32;
            // Leave the tick at the true bearing. Move its label just enough
            // to clear a spot on that bearing, or leave only the tick in crowds.
            let center = if thin {
                super::survey_view::label_center(x, radius, half, &used)
            } else {
                Some(x)
            };
            if let Some(at) = center {
                c.text(
                    name,
                    at - radius,
                    if thin { 21. } else { 23. },
                    13.,
                    26.,
                    if tick == 0 { ink } else { WHITE },
                );
            }
        }
        let h = if tick % 3 == 0 {
            if thin { 7. } else { 9. }
        } else {
            4.
        };
        c.rect(x - 0.75, 47. - h, 1.5, h, DIM);
    }
    for i in 0..6 {
        let w = (6 - i) as f32;
        c.rect(640. - w, 46. + i as f32, 2. * w, 1., ink);
    }
    Ok(())
}

/// Replace only the raised phone. The minimized service icons and notification
/// owner stay on the original movie and the controller still routes every input.
pub(in crate::marker_ui) fn sidekick(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    facts: &skate2_core::ui::phonelist::MarkerHudSnapshot,
    contacts: bool,
) -> RenderResult<usize> {
    let start = out.len();
    let mut c = canvas(a, size, out)?;
    let p = facts.permissions.unwrap_or_default();
    let mut rows = vec![
        ("UP", "ID_PHONELIST_GOTO_MARKER", p.use_allowed),
        ("DOWN", "ID_PHONELIST_PLACE_MARKER", p.set_allowed),
    ];
    if contacts {
        rows.push(("Y", "ID_PHONELIST_OPTIONS_TITLE", true));
    }
    if let Some(action) = ui::quick_menu_b_row(facts) {
        rows.push(("B", action, true));
    }
    let x = 32.;
    let y = 16.;
    let width = 246.;
    c.rect(x, y, width, 50. + rows.len() as f32 * 34., paper());
    c.rect(x, y, 4., 40., accent());
    c.prompt("LB", x + 17., y + 15., accent());
    c.text(
        &localized(a, "ID_PHONELIST_TITLE"),
        x + 57.,
        y + 12.,
        16.,
        width - 70.,
        WHITE,
    );
    c.rect(x + 14., y + 40., width - 28., 1., [0.68, 0.77, 0.84, 0.35]);
    for (i, (button, label, active)) in rows.iter().enumerate() {
        let mid = y + 61. + 34. * i as f32;
        let muted = [0.61, 0.68, 0.74, 0.78];
        let color = if *active { accent() } else { muted };
        if matches!(*button, "UP" | "DOWN") {
            let cx = x + 26.;
            let base = [0.53, 0.62, 0.7, 0.52];
            c.rect(cx - 9., mid - 3., 18., 6., base);
            c.rect(cx - 3., mid - 9., 6., 18., base);
            let sign = if *button == "UP" { -1. } else { 1. };
            for j in 0..5 {
                let w = 5. - j as f32;
                c.rect(
                    cx - w,
                    mid + sign * (6. + j as f32) - 0.5,
                    w * 2.,
                    1.,
                    color,
                );
            }
        } else {
            c.prompt(button, x + 17., mid - 6., color);
        }
        c.text(
            &localized(a, label),
            x + 57.,
            mid - 6.5,
            13.,
            width - 71.,
            if *active { WHITE } else { muted },
        );
    }
    ui::hud_themes::edge(&mut c.out[start..], size, -1.);

    // Align the clock with the square minimap. Vanilla has no running world
    // clock, so mark the host time explicitly instead of inventing a game hour.
    let start = c.out.len();
    let (source, hour, minute) = if let Some(h) = crate::weather::hour() {
        let minutes = (h.rem_euclid(24.) * 60.) as u16;
        ("GAME TIME", minutes / 60, minutes % 60)
    } else {
        let [_, _, _, hour, minute, _] = crate::local_calendar::now();
        ("LOCAL", hour, minute)
    };
    let (hour, period) = hud_theme::current().clock_hour(hour);
    let extra = if period.is_some() { 30. } else { 0. };
    c.rect(1039. - extra, 16., 170. + extra, 34., paper());
    c.text(source, 1050. - extra, 28., 10., 67., accent());
    c.rect(1122. - extra, 24., 1., 18., [0.68, 0.77, 0.84, 0.35]);
    let time = if period.is_some() {
        format!("{hour}:{minute:02}")
    } else {
        format!("{hour:02}:{minute:02}")
    };
    let at = 1132. - extra;
    let width = c.text(&time, at, 24., 18., 68., WHITE);
    if let Some(period) = period {
        c.text(period, at + width + 6., 30., 11., 26., accent());
    }
    ui::hud_themes::edge(&mut c.out[start..], size, 1.);
    Ok(start)
}
