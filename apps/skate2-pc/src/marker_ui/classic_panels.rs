//! Reflow the mounted HUD art around the live Unlimited modules. Keep a
//! single set of game state and layout anchors even with mixed generations.
use super::*;

pub(super) fn face(c: &mut Canvas<'_>, setting: Setting) -> usize {
    let style = hud_theme::current().index(setting);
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
            if setting == MeatStyle {
                art(c, "s1-hom-3", [x, y + h - 8., w, 12.], a);
            } else {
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
            c.rect(x + 4., y + h - 2., w - 8., 1., [1., 0.7, 0.35, a]);
        }
        3 => {
            c.rect(x, y, w, h, [0.009, 0.046, 0.092, a]);
            match setting {
                MeatStyle => {
                    art(c, "s3-hom-1", rect, a);
                    art(c, "s3-hom-4", rect, a * 0.7);
                }
                EventsStyle => art(c, "s3-event-3", rect, a),
                ChallengeStyle | PhoneStyle | BarStyle | ClockStyle => {
                    card(c, rect, setting == PhoneStyle, a)
                }
                _ => art(c, "s3-goal-1", rect, a),
            }
        }
        _ => c.rect(x, y, w, h, paper()),
    }
    style
}

pub(super) fn timer(c: &mut Canvas<'_>, time: &str) -> bool {
    let style = face(c, Setting::TimerStyle);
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
