//! Root navigation scenes. Keep action order and enabled state in the controllers.
//! Each scene has its own geometry and selection motion. Secondary screens
//! reserve the opposing column for the game preview or challenge details.
use super::{
    BLACK, Canvas, Color, DIM, GOLD, Line, PAPER, PINK, RED, WHITE, artwork, district, emblem,
    hud_theme, label, screens, shape, slash, star,
};
use artwork::{CYAN, GLASS, LENS, METAL, NAVY, YELLOW, gloss};

pub(super) struct Page<'a> {
    pub tag: &'a str,
    pub title: &'a str,
    pub rows: &'a [Line],
    pub sel: usize,
    pub help: &'a str,
    pub back: bool,
    pub paired: bool,
    pub motion: f32,
    pub hub: bool,
    pub prompts: Option<&'a [(&'a str, &'a str)]>,
}

fn center(c: &mut Canvas<'_>, s: &str, x: f32, y: f32, h: f32, w: f32, col: Color) {
    let size = h * (w / c.measure(s, h).max(1.)).min(1.);
    c.text(
        s,
        x - c.measure(s, size) * 0.5,
        y - size * 0.5,
        size,
        w,
        col,
    );
}

// Balance a two-line label at an actual word boundary. A short label keeps
// the same center line when the card above or below it grows.
pub(super) fn sign(
    c: &mut Canvas<'_>,
    text: &str,
    x: f32,
    mid: f32,
    base: f32,
    w: f32,
    ink: Color,
) {
    let h = (base * hud_theme::current().menu_text()).min(20.);
    let fit = |s: &str| h * (w / c.measure(s, h).max(1.)).min(1.);
    let single = fit(text);
    let split = text
        .match_indices(' ')
        .map(|(at, _)| {
            let left = &text[..at];
            let right = &text[at + 1..];
            (left, right, fit(left).min(fit(right)).min(16.))
        })
        .max_by(|a, b| a.2.total_cmp(&b.2));
    if let Some((left, right, size)) = split
        && size > single * 1.12
    {
        c.text(left, x, mid - size - 2., size, w, ink);
        c.text(right, x, mid + 2., size, w, ink);
    } else {
        c.text(text, x, mid - single * 0.5, single, w, ink);
    }
}

impl Page<'_> {
    fn origin(&self, w: f32, h: f32) -> (f32, f32) {
        // Design on the 1280x720 stage. Never use Classic's nine-position
        // anchor here, even in the live preview or on a two-choice page.
        let design = hud_theme::current().studio_layout();
        let center = 640. - w * 0.5;
        let mid = 360. - h * 0.5;
        let inset = if self.paired {
            if matches!(design, 3 | artwork::CHROME) {
                1210. - w
            } else {
                70.
            }
        } else {
            center
        };
        match design {
            2 => (inset, 644. - h),
            3 => (inset, 686. - h),
            artwork::CHROME => (inset, mid),
            _ if self.hub => (inset, mid - 8.),
            _ => (84., mid),
        }
    }
    fn number(&self) -> String {
        format!("{:02} / {:02}", self.sel + 1, self.rows.len())
    }
    fn name(&self, i: usize) -> String {
        label(&self.rows[i].text)
            .trim_start_matches('#')
            .to_uppercase()
    }
    fn prompts(&self, c: &mut Canvas<'_>, x: f32, y: f32, w: f32) {
        let row = &self.rows[self.sel];
        let action = if row.disabled {
            "Unavailable"
        } else if !row.value.is_empty() {
            "Change"
        } else {
            "Select"
        };
        let items = [("A", action), ("B", "Back")];
        screens::prompts(
            c,
            x,
            y,
            w,
            self.prompts.unwrap_or(
                &items[..if self.back || self.title == "Play" {
                    2
                } else {
                    1
                }],
            ),
        );
    }
    fn footer(&self, c: &mut Canvas<'_>, x: f32, y: f32, w: f32) {
        let keys = if self.back || self.title == "Play" {
            223.
        } else {
            123.
        };
        if self.help.is_empty() {
            let left = x + (w - keys) * 0.5;
            c.rect(left, y, keys, 43., BLACK);
            self.prompts(c, left + 12., y + 15., keys - 16.);
            return;
        }
        c.rect(x, y, w, 48., BLACK);
        self.prompts(c, x + 16., y + 17., keys);
        c.menu_row(
            self.help,
            x + keys + 19.,
            y + 18.,
            12.,
            w - keys - 32.,
            DIM,
            false,
        );
    }
    // A rotary player. The next item lives on the right of the dial.
    // Labels stay upright as the ring turns through the front detent.
    pub fn orbit(&self, c: &mut Canvas<'_>) {
        let width = if self.paired { 535. } else { 770. };
        let (x, y) = self.origin(width, 604.);
        let cx = x + width / 2.;
        let cy = y + 269.;
        let rx = width * 0.39;
        let ry = 207.;
        let point = |theta: f32, r: f32| [cx + rx * r * theta.sin(), cy + ry * r * theta.cos()];
        for i in 0..128 {
            let a = i as f32 * std::f32::consts::TAU / 128.;
            let b = a + std::f32::consts::TAU / 128.;
            shape(
                c,
                &[[cx, cy], point(a, 1.085), point(b, 1.085)],
                [0.005, 0.02, 0.07, 0.87],
            );
            for (lo, hi, col) in [
                (1.077, 1.09, WHITE),
                (1.03, 1.075, METAL[(i / 3) % METAL.len()].1),
                (0.906, 0.916, CYAN),
            ] {
                shape(
                    c,
                    &[point(a, lo), point(b, lo), point(b, hi), point(a, hi)],
                    col,
                );
            }
            shape(
                c,
                &[
                    point(a, 0.95),
                    point(a + 0.007, 0.95),
                    point(a + 0.007, 1.),
                    point(a, 1.),
                ],
                if i % 4 == 0 { WHITE } else { DIM },
            );
        }
        let rw = width * 0.56;
        gloss(c, cx - rw / 2., cy - 128., rw, 256., 122., METAL);
        gloss(
            c,
            cx - rw / 2. + 6.,
            cy - 122.,
            rw - 12.,
            244.,
            116.,
            &[(0., NAVY), (0.26, BLACK), (0.68, BLACK), (1., NAVY)],
        );
        let logo = rw * 0.63;
        c.image(screens::CHROME, cx - logo * 0.5, cy - 95., logo, logo / 3.);
        let status = if self.title == "Unlimited" {
            "MAIN MENU".to_owned()
        } else {
            self.title.to_uppercase()
        };
        center(
            c,
            &format!("{}    {}", status, self.number()),
            cx,
            cy + 13.,
            11.,
            rw - 38.,
            CYAN,
        );
        center(c, &self.name(self.sel), cx, cy + 49., 28., rw - 64., WHITE);
        for i in 0..23 {
            let on = i * self.rows.len() < (self.sel + 1) * 23;
            c.rect(
                cx - 79. + i as f32 * 7.,
                cy + 83.,
                5.,
                5.,
                if on { CYAN } else { [0.19, 0.26, 0.39, 1.] },
            );
        }
        let len = self.rows.len();
        let count = if len > 8 { 7 } else { len };
        for k in 0..count {
            let offset = if k + 1 == count {
                0
            } else if k % 2 == 0 {
                1 + k as i32 / 2
            } else {
                -1 - k as i32 / 2
            };
            let i = (self.sel as i32 + offset).rem_euclid(len as i32) as usize;
            let theta = std::f32::consts::TAU * (offset as f32 + self.motion) / count as f32;
            let [px, py] = point(theta, 1.);
            let active = i == self.sel;
            let focus = (1. - (offset as f32 + self.motion).abs()).max(0.);
            let w = width * 0.207 + focus * 27.;
            let h = 49. + focus * 15.;
            if !self.rows[i].disabled {
                c.hit(px - w / 2., py - h / 2., w, h, i, 0x1000);
            }
            gloss(
                c,
                px - w / 2. - 3.,
                py - h / 2. - 3.,
                w + 6.,
                h + 6.,
                h / 2. + 3.,
                METAL,
            );
            gloss(
                c,
                px - w / 2.,
                py - h / 2.,
                w,
                h,
                h / 2.,
                if active { LENS } else { GLASS },
            );
            let ink = if self.rows[i].disabled {
                DIM
            } else if active {
                NAVY
            } else {
                WHITE
            };
            center(c, &self.name(i), px, py, 14. + focus * 2., w - 19., ink);
            if active {
                artwork::sparkle(c, px + w * 0.34, py - h * 0.5, 13.);
            }
        }
        for side in [-1., 1.] {
            let a = cx + side * 123.;
            let b = cy + ry;
            shape(c, &[[a, b - 10.], [a + side * 11., b], [a, b + 10.]], CYAN);
        }
        self.footer(c, x + 24., y + 544., width - 48.);
    }

    // The printed spread occupies three columns. In a secondary index the
    // columns read down so Up/Down remain sequential and Left/Right edit values.
    pub fn magazine(&self, c: &mut Canvas<'_>) {
        let n = self.rows.len();
        let cover = if !self.hub || self.paired {
            0.
        } else if n == 2 {
            240.
        } else {
            366.
        };
        let width = if self.paired || !self.hub {
            516.
        } else if n == 2 {
            497.
        } else {
            687.
        };
        let height = if n == 2 && self.hub { 370. } else { 540. };
        let (x, y) = self.origin(width + cover, height);
        artwork::spread(
            c,
            x,
            y,
            width,
            height,
            self.tag,
            self.title,
            &self.number(),
            cover,
            self.motion,
        );
        let cols = if !self.hub || n == 2 { 2 } else { 3 };
        let capacity = if self.hub { 9 } else { 8 };
        let first = self.sel / capacity * capacity;
        let end = (first + capacity).min(n);
        let lines = (end - first).div_ceil(cols).max(1);
        let dx = (width - 28.) / cols as f32;
        let dy = (height - 227.) / lines as f32;
        let fy = y + height - 67.;
        // Fill the unused end of a short row with a contact print. It has
        // no number or outline, so it reads as a photo instead of a button.
        let used = (end - first) % cols;
        if self.hub
            && used != 0
            && let Ok(photo) = c.assets.texture(screens::COVER)
        {
            let key = photo.name.clone();
            let left = x + 26. + dx * used as f32;
            let right = x + width - 22.;
            let top = y + 133. + dy * (lines - 1) as f32;
            let bottom = top + dy - 27.;
            let height = (0.8 * (bottom - top) / (right - left)).min(0.84);
            c.rect(
                left - 3.,
                top - 3.,
                right - left + 6.,
                bottom - top + 6.,
                BLACK,
            );
            c.paint(
                [left, top, right, bottom],
                [0., 0.435 - height / 2., 1., 0.435 + height / 2.],
                WHITE,
                Some(&key),
            );
            slash(
                c,
                left + 14.,
                top - 8.,
                68.,
                17.,
                -7.,
                [0.94, 0.84, 0.62, 0.8],
            );
        }
        for i in (first..end).filter(|&i| i != self.sel).chain([self.sel]) {
            let idx = i - first;
            let (row, col) = if self.hub {
                (idx / cols, idx % cols)
            } else {
                (idx % lines, idx / lines)
            };
            let active = i == self.sel;
            let focus = if active { 1. - self.motion.abs() } else { 0. };
            let px = x + 17. + dx * col as f32 - 4. * focus;
            let py = y + 125. + dy * row as f32 - 6. * focus;
            let w = dx - 8. + focus * 9.;
            let h = dy - 9. + focus * 9.;
            if !self.rows[i].disabled {
                c.hit(px, py, w, h, i, 0x1000);
            }
            let fill = if active {
                YELLOW
            } else {
                [
                    BLACK,
                    [0.99, 0.12, 0.39, 1.],
                    [0.09, 0.10, 0.12, 1.],
                    [0.21, 0.19, 0.73, 1.],
                ][i % 4]
            };
            let ink = if self.rows[i].disabled {
                [0.54, 0.54, 0.54, 1.]
            } else if active {
                BLACK
            } else {
                WHITE
            };
            let skew = if i % 2 == 0 { 3. } else { -3. };
            slash(c, px + 2., py + 3., w, h, skew, BLACK);
            slash(c, px, py, w, h, skew, fill);
            if active {
                artwork::tear(c, px, py, w, -5., YELLOW, i);
            }
            if self.hub {
                c.text(
                    &format!("{:02}", i + 1),
                    px + 11.,
                    py + 10.,
                    (h * 0.29).min(38.),
                    w - 35.,
                    ink,
                );
                if self.tag == "SKATE 2" && n == 5 {
                    emblem(c, i, px + w - 38., py + 13., ink);
                } else {
                    star(c, px + w - 23., py + 21., 11., ink);
                }
                for k in 0..5 {
                    slash(c, px + 11. + k as f32 * 6., py + h - 15., 4., 7., 3., ink);
                }
                sign(c, &self.name(i), px + 10., py + h * 0.61, 16., w - 21., ink);
            } else {
                let r = &self.rows[i];
                let val = if active && !r.value.is_empty() {
                    format!("< {} >", r.value)
                } else {
                    r.value.clone()
                };
                let top = py + h * 0.5;
                let focus_label = active
                    && (val.is_empty()
                        || c.measure(&r.text, 14.) > w - 20. && c.measure(&val, 12.) <= w - 21.);
                c.menu_row(
                    &r.text,
                    px + 10.,
                    top - if val.is_empty() { 7. } else { 18. },
                    14.,
                    w - 20.,
                    ink,
                    focus_label,
                );
                if !val.is_empty() {
                    c.menu_row(
                        &val,
                        px + 11.,
                        top + 5.,
                        12.,
                        w - 21.,
                        ink,
                        active && !focus_label,
                    );
                }
            }
        }
        if !self.help.is_empty() {
            artwork::caption(c, x, fy - 33., width, self.help);
        }
        c.rect(x + 14., fy, width - 28., 43., BLACK);
        self.prompts(
            c,
            x + 28.,
            fy + 14.,
            width - if self.prompts.is_some() { 60. } else { 146. },
        );
        for i in 0..if self.prompts.is_some() { 0 } else { 14 } {
            c.rect(
                x + width - 126. + i as f32 * 7.,
                fy - 4. + (i % 2) as f32 * 7.,
                7.,
                7.,
                WHITE,
            );
        }
    }

    // Keep the central ticket in the foreground. Its neighbors recede to
    // either side, exposing the stub and name even as a card moves through.
    pub fn tickets(&self, c: &mut Canvas<'_>) {
        let w = if self.paired { 519. } else { 920. };
        let (x, y) = self.origin(w, 376.);
        let cx = x + w / 2.;
        let n = self.rows.len();
        let half = if self.paired { 1 } else { 2 };
        let total = n.min(2 * half + 1);
        let left = (total - 1) / 2;
        let delta = w / (total as f32 + 0.85);
        let mut order = (0..total)
            .map(|k| k as i32 - left as i32)
            .collect::<Vec<_>>();
        order.sort_by(|a, b| b.abs().cmp(&a.abs()));
        for off in order {
            let i = (self.sel as i32 + off).rem_euclid(n as i32) as usize;

            let pos = (off as f32 + self.motion.clamp(-0.48, 0.48)).clamp(
                -(left as f32) - 0.15,
                total as f32 - 1. - left as f32 + 0.15,
            );
            let focus = (1. - (off as f32 + self.motion).abs()).max(0.);
            let active = i == self.sel;
            let tw = (delta * (1. + 0.68 * focus)).min(w);
            let px = (cx + pos * delta - tw / 2. - if total % 2 == 0 { delta * 0.42 } else { 0. })
                .clamp(x, x + w - tw);
            let py = y + 41. + 24. * pos.abs() - focus * 27.;
            let th = 212. + focus * 48.;
            if !self.rows[i].disabled {
                c.hit(px, py, tw, th, i, 0x1000);
            }
            let col = if active { PINK } else { PAPER };
            c.rect(px + 6., py + 7., tw, th, BLACK);
            c.rect(px, py, tw, th, col);
            let ox = if off < 0 {
                px + 10.
            } else if off > 0 {
                px + tw * 0.4
            } else {
                px + 14.
            };
            let max = if active { tw - 26. } else { tw * 0.55 };
            c.text(
                &format!("{:02}", i + 1),
                ox,
                py + 18.,
                if active { 62. } else { 27. },
                max,
                BLACK,
            );
            for k in 0..21 {
                c.rect(
                    px + tw * k as f32 / 21.,
                    py + th - 51.,
                    tw / 32.,
                    1.8,
                    BLACK,
                );
            }
            for k in 0..30 {
                c.rect(
                    px + tw * (0.07 + k as f32 * 0.028),
                    py + th - 37.,
                    1. + (k * 7 % 3) as f32,
                    23.,
                    BLACK,
                );
            }
            sign(
                c,
                &self.name(i),
                ox,
                py + th - 86.,
                if active { 22. } else { 12. },
                max,
                if self.rows[i].disabled {
                    [0.4, 0.4, 0.4, 1.]
                } else {
                    BLACK
                },
            );
            if active {
                c.menu_row(
                    &self.title.to_uppercase(),
                    ox,
                    py + 101.,
                    13.,
                    max,
                    BLACK,
                    false,
                );
                if tw > 210. {
                    star(c, px + tw - 42., py + 45., 26., PAPER);
                }
            }
        }
        self.footer(c, x, y + 319., w);
    }
    // A bank of storefronts, each bound to a destination. The focused one
    // raises its sign above the roofline. Side streets scroll into view.
    pub fn street(&self, c: &mut Canvas<'_>) {
        let w = if self.paired { 520. } else { 1046. };
        let (x, y) = self.origin(w, 441.);
        let n = self.rows.len();
        let count = n.min(if self.paired { 3 } else { 6 });
        let first = self.sel.saturating_sub(count / 2).min(n - count);
        let dx = w / count as f32;
        district(c, x, y + 65., w);
        c.menu_row(
            &self.title.to_uppercase(),
            x + 162.,
            y + 76.,
            18.,
            w - 270.,
            WHITE,
            false,
        );
        c.text(&self.number(), x + w - 82., y + 78., 12., 78., WHITE);
        for i in first..first + count {
            let active = i == self.sel;
            let level = (1. - (i as f32 - self.sel as f32 + self.motion).abs()).max(0.);
            let h = 122. + ((i * 47 + 9) % 44) as f32 + level * 62.;
            let px = x + (i - first) as f32 * dx;
            let py = y + 375. - h;
            if !self.rows[i].disabled {
                c.hit(px + 4., py, dx - 7., h, i, 0x1000);
            }
            let col = if active { GOLD } else { [0.65, 0.12, 0.02, 1.] };
            c.rect(px + 4., py, dx - 7., h, BLACK);
            c.rect(px + 11., py - 14., dx * 0.3, 14., BLACK);
            c.rect(px + dx - 26., py - 34., 3., 36., BLACK);
            for j in 0..((h - 90.) / 16.) as usize {
                for k in 0..7 {
                    let light = if (i + j * 11 + k * 7) % 5 < 2 {
                        col
                    } else {
                        [0.19, 0.13, 0.1, 1.]
                    };
                    c.rect(
                        px + 15. + (dx - 30.) * k as f32 / 7.,
                        py + 12. + 16. * j as f32,
                        (dx - 60.) / 7.,
                        9.,
                        light,
                    );
                }
            }
            slash(
                c,
                px,
                py + h - 82. - level * (h - 92.),
                dx - 8.,
                55.,
                9.,
                col,
            );
            let sy = py + h - 82. - level * (h - 92.);
            sign(
                c,
                &self.name(i),
                px + 10.,
                sy + 27.5,
                16.,
                dx - 23.,
                if active {
                    BLACK
                } else if self.rows[i].disabled {
                    DIM
                } else {
                    WHITE
                },
            );
            if active && level > 0.62 {
                star(c, px + dx / 2., y + 331., 30., GOLD);
            }
            for j in 0..5 {
                c.rect(
                    px + dx * 0.30 + (j as f32 * dx * 0.08),
                    y + 359.,
                    6.,
                    15.,
                    col,
                );
            }
        }
        c.rect(x, y + 375., w, 13., BLACK);
        c.rect(x, y + 375., w, 2., RED);
        for j in 0..24 {
            c.rect(x + w * j as f32 / 24., y + 381., w / 42., 2., GOLD);
        }
        self.footer(c, x, y + 389., w);
    }
}
