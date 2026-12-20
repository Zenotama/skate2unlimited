//! Reflow the mounted HUD art around the live Unlimited modules. Keep a
//! single set of game state and layout anchors even with mixed generations.
use super::*;

pub(super) fn face(c: &mut Canvas<'_>, setting: Setting) -> usize {
    let prefs = hud_theme::current();
    let style = match prefs.index(setting) {
        0 | 4 => prefs.index(Setting::PanelPalette),
        game => game,
    };
    match style {
        1 => classic::face(c, "studio-tradebldstroke"),
        2 => {
            if let Some(f) = c
                .assets
                .fonts
                .values()
                .find(|f| f.file.eq_ignore_ascii_case("helvetica_presto"))
            {
                c.font = f;
            }
        }
        3 => classic::face(c, "studio-futuraheavy"),
        _ => {}
    }
    style
}

pub(super) fn highlight(style: usize) -> Color {
    match style {
        1 => [0.99, 0.91, 0.31, 1.],
        2 => [1., 0.81, 0.46, 1.],
        3 => [0.46, 0.86, 1., 1.],
        _ => accent(),
    }
}

fn art(c: &mut Canvas<'_>, key: &str, [x, y, w, h]: [f32; 4], alpha: f32) {
    if let Ok(texture) = c.assets.texture(key) {
        let name = texture.name.clone();
        c.paint(
            [x, y, x + w, y + h],
            [0., 0., 1., 1.],
            [1., 1., 1., alpha],
            Some(&name),
        );
    }
}

// Reflected corners avoid stretching the curved edge of the Port Carverton
// panels. Both the phone and the standings have a 32px corner and 16px strip.
fn card(c: &mut Canvas<'_>, [x, y, w, h]: [f32; 4], phone: bool, alpha: f32) {
    let (edge, corner) = if phone {
        ("s3-phone-1", "s3-phone-2")
    } else {
        ("s3-board-4", "s3-board-1")
    };
    let r = 22f32.min(h * 0.5).min(w * 0.5);
    // Both textures contain a transparent margin. Keep the dark fill
    // inside the curved border, including on short clock and session cards.
    if !c.assets.textures.contains_key(edge) || !c.assets.textures.contains_key(corner) {
        c.rect(x, y, w, h, paper());
        return;
    }
    let pad = r * 0.30;
    c.rect(
        x + pad,
        y + pad,
        w - 2. * pad,
        h - 2. * pad,
        [0.009, 0.046, 0.092, alpha],
    );
    // On taller cards the top and bottom pieces do not meet. Repeat
    // the same center tile and rotated side strips as the standings.
    let inner = h - 2. * r;
    if inner > 0. {
        art(c, "s3-board-7", [x + r, y + r, w - 2. * r, inner], alpha);
        for (left, width) in [(x, r), (x + w, -r)] {
            let mut vertices = ui::quad(
                ui::IDENTITY,
                [left, y + r, left + width, y + r + inner],
                [0., 0., 1., 1.],
                [1., 1., 1., alpha],
                c.size,
                true,
            );
            for v in &mut vertices {
                (v[4], v[5]) = (1. - v[5], v[4]);
            }
            c.out.push(Batch {
                texture: Some(edge.to_owned()),
                wrapped: false,
                vertices,
            });
        }
    }
    for (top, bottom) in [(y, y + r), (y + h, y + h - r)] {
        art(c, corner, [x, top, r, bottom - top], alpha);
        art(c, edge, [x + r, top, w - 2. * r, bottom - top], alpha);
        art(c, corner, [x + w, top, -r, bottom - top], alpha);
    }
}

pub(super) fn panel(c: &mut Canvas<'_>, setting: Setting, rect: [f32; 4]) -> usize {
    use Setting::*;
    let style = face(c, setting);
    let [x, y, w, h] = rect;
    let a = paper()[3];
    match style {
        1 => {
            c.rect(x, y, w, h, [0.018, 0.017, 0.012, a * 0.85]);
            let ink = h.min(w).min(128.);
            art(
                c,
                if setting == EventsStyle {
                    "s1-event-1"
                } else {
                    "s1-corner-1"
                },
                [x + w - ink, y + h - ink, ink, ink],
                a,
            );
            if setting != MeatStyle {
                art(c, "s1-corner-24", [x, y, h.min(w) * 1.5, h], a);
            }
            if matches!(setting, ChallengeStyle | PhoneStyle | TimerStyle) {
                c.rect(x, y, w, 2., [0.95, 0.84, 0.24, a]);
            }
        }
        2 => {
            c.rect(x, y, w, h, [0.12, 0.067, 0.04, a]);
            let key = match setting {
                MeatStyle => r"homscoring_textures\1.Texture",
                TimerStyle => r"hudtimer_textures\2.Texture",
                PhoneStyle => r"hudphonelist_textures\33.Texture",
                _ => r"leaderboardhud_textures\5.Texture",
            };
            art(c, key, [x, y, w, h], a * 0.54);
            if setting != MeatStyle {
                c.rect(x + 4., y + h - 2., w - 8., 1., [1., 0.7, 0.35, a]);
            }
        }
        3 => match setting {
            MeatStyle => card(c, rect, false, a),
            EventsStyle => art(c, "s3-event-3", rect, a),
            PanelPalette | ChallengeStyle | PhoneStyle | BarStyle | ClockStyle => {
                card(c, rect, setting == PhoneStyle, a.sqrt())
            }
            _ => art(c, "s3-goal-1", rect, a),
        },
        _ => c.rect(x, y, w, h, paper()),
    }
    style
}

pub(super) fn timer(c: &mut Canvas<'_>, time: &str) -> bool {
    let style = face(c, Setting::TimerStyle);
    if movies::attempt(c, |c| movies::timer(c, time)) {
        return true;
    }
    if broadcast(Setting::TimerStyle) {
        c.rect(568., 42., 46., 40., highlight(style));
        c.rect(616., 42., 96., 40., paper());
        c.text("TIME", 575., 56., 11., 32., DARK);
        c.text(
            time,
            664. - c.measure(time, 19.).min(80.) * 0.5,
            52.,
            19.,
            80.,
            WHITE,
        );
        return true;
    }
    if hud_theme::current().index(Setting::TimerStyle) == 0 && style != 0 {
        panel(c, Setting::TimerStyle, [566., 40., 148., 46.]);
        c.text(
            time,
            640. - c.measure(time, 22.).min(124.) * 0.5,
            52.,
            22.,
            124.,
            WHITE,
        );
        return true;
    }
    if style == 0 {
        return false;
    }
    let h = match style {
        1 => {
            art(c, "s1-time-1", [532., 31., 216., 71.], paper()[3]);
            classic::face(c, "studio-skatemonospaced");
            28.
        }
        2 => {
            panel(c, Setting::TimerStyle, [566., 40., 148., 46.]);
            22.
        }
        _ => {
            classic::face(c, "studio-futurashadow");
            32.
        }
    };
    let w = c.measure(time, h).min(162.);
    classic::label(
        c,
        time,
        [640. - w * 0.5, 63. - h * 0.5, h, w],
        highlight(style),
    );
    true
}

pub(super) fn heading(c: &mut Canvas<'_>, style: usize, [x, y, w, h]: [f32; 4]) {
    match style {
        1 => art(c, "s1-board-119", [x + 8., y + h - 2., w - 16., 1.5], 0.8),
        3 => art(c, "s3-goal-1", [x, y, w, h], 0.8),
        _ => {
            c.rect(x, y, w, h, [0., 0., 0., 0.32]);
            c.rect(x + 10., y + h, w - 20., 1., [0.8, 0.88, 1., 0.28]);
        }
    }
}

// Studio can keep its original flow and choose the finish separately.
// Broadcast reorganizes the fields even on machines without linked games.
pub(super) fn broadcast(setting: Setting) -> bool {
    hud_theme::current().index(setting) == 4
}

pub(super) fn broadcast_goal(c: &mut Canvas<'_>, lines: &[String]) {
    let n = lines.len().min(16);
    let style = face(c, Setting::ChallengeStyle);
    let h = 34. * n.saturating_sub(1).max(1) as f32;
    let y = 680. - h;
    c.rect(920., y, 103., h, highlight(style));
    c.text(&lines[0], 930., y + h * 0.5 - 6., 12., 83., DARK);
    for (i, text) in lines.iter().skip(1).take(n - 1).enumerate() {
        let top = y + 34. * i as f32;
        c.rect(1026., top, 214., 33., paper());
        let w = c.measure(text, 17.).min(193.);
        c.text(text, 1229. - w, top + 8., 17., 194., WHITE);
    }
}
pub(super) fn ticker(c: &mut Canvas<'_>, lines: &[String]) {
    let style = face(c, Setting::EventsStyle);
    for (i, text) in lines.iter().take(8).enumerate() {
        let y = 85. + i as f32 * 28.;
        c.rect(36., y, 22., 25., highlight(style));
        c.rect(60., y, c.measure(text, 13.).min(305.) + 22., 25., paper());
        c.text(&(i + 1).to_string(), 43., y + 6., 12., 12., DARK);
        c.text(text, 70., y + 6., 13., 305., WHITE);
    }
}

pub(super) fn broadcast_phone(c: &mut Canvas<'_>, rows: &[(&str, &str, bool)]) {
    let style = face(c, Setting::PhoneStyle);
    for (i, &(key, label, on)) in rows.iter().enumerate() {
        let x = 32. + 196. * (i % 2) as f32;
        let y = 30. + 43. * (i / 2) as f32;
        c.rect(x, y, 193., 40., paper());
        c.prompt(
            key,
            x + 9.,
            y + 13.,
            if on { highlight(style) } else { DIM },
        );
        c.text(
            &localized(c.assets, label),
            x + 41.,
            y + 14.,
            12.,
            143.,
            if on { WHITE } else { DIM },
        );
    }
}

pub(super) fn stats(c: &mut Canvas<'_>, track: &str, fields: &[(&str, String)]) -> bool {
    let layout = hud_theme::current().index(Setting::BarStyle);
    if !matches!(layout, 1 | 3 | 4) {
        return false;
    }
    let style = face(c, Setting::BarStyle);
    let color = highlight(style);
    let wide = layout == 4;
    let cell = if wide { 112. } else { 101. };
    let width = (fields.len() as f32 * cell).max(if track.is_empty() {
        0.
    } else {
        c.measure(track, 15.).min(414.) + 54.
    });
    let mut x = 640. - width * 0.5;
    if !track.is_empty() {
        let y = if layout == 1 { 653. } else { 605. };
        panel(c, Setting::BarStyle, [x, y, width, 36.]);
        c.paint(
            [x + 11., y + 9., x + 29., y + 27.],
            [0., 0., 1., 1.],
            color,
            Some(NOTE),
        );
        c.text(track, x + 38., y + 11., 15., width - 52., WHITE);
    }
    let gap = if layout == 3 { 2. } else { 4. };
    let y = if layout == 1 { 607. } else { 644. };
    let col = width / fields.len().max(1) as f32;
    for (label, value) in fields {
        let w = col - gap;
        if wide {
            c.rect(x, y, w, 41., paper());
            c.rect(x, y, 3., 41., color);
        } else if layout == 3 {
            card(c, [x, y - 2., w, 46.], false, 1.);
        } else {
            art(c, "s1-event-1", [x, y - 5., w, 55.], 0.75);
        }
        let tx = |c: &Canvas<'_>, v: &str, h: f32| {
            if layout == 1 {
                x + w - 5. - c.measure(v, h).min(w - 12.)
            } else if wide {
                x + 10.
            } else {
                x + (w - c.measure(v, h).min(w - 12.)) * 0.5
            }
        };
        classic::label(c, label, [tx(c, label, 10.), y + 5., 10., w - 12.], color);
        classic::label(c, value, [tx(c, value, 15.), y + 19., 15., w - 12.], WHITE);
        x += col;
    }
    true
}

pub(super) fn timepiece(c: &mut Canvas<'_>, mid: f32, y: f32, time: &str) -> bool {
    let layout = hud_theme::current().index(Setting::ClockStyle);
    let style = face(c, Setting::ClockStyle);
    match layout {
        1 => {
            art(c, "s1-event-1", [mid - 70., y, 140., 48.], 0.86);
            classic::face(c, "studio-skatemonospaced");
            classic::label(
                c,
                time,
                [
                    mid - c.measure(time, 18.).min(120.) * 0.5,
                    y + 15.,
                    18.,
                    120.,
                ],
                highlight(1),
            );
        }
        3 => {
            let w = c.measure(time, 19.) + 28.;
            card(c, [mid - w * 0.5, y, w, 40.], false, 1.);
            classic::label(
                c,
                time,
                [mid - w * 0.5 + 14., y + 10., 19., w - 26.],
                highlight(3),
            );
        }
        4 => {
            let w = c.measure(time, 17.) + 22.;
            c.rect(mid - w * 0.5, y, w, 32., paper());
            c.rect(mid - w * 0.5 - 43., y, 41., 32., highlight(style));
            c.text("TIME", mid - w * 0.5 - 37., y + 11., 10., 30., DARK);
            c.text(time, mid - w * 0.5 + 10., y + 7., 17., w - 17., WHITE);
        }
        _ => return false,
    }
    true
}
