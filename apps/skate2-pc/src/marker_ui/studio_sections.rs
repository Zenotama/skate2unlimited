//! Alternative navigation for the store, destination picker and long lists.
//! Up/down follows the controller's ordered data. The active record opens
//! in place, leaving left/right available for values and paging.
use super::{
    BLACK, CHROME, Canvas, Color, DIM, GOLD, Line, MAGAZINE, PAPER, PINK, RED, WHITE, accent,
    artwork, district, hud_theme, label, movement, screens, slash, star,
};
use crate::marker_ui::Batch;
use artwork::{CYAN, METAL, NAVY, YELLOW, gloss};

const RAIL: usize = 1;
const STACK: usize = 2;
const DISTRICT: usize = 3;

#[derive(Clone, Copy)]
struct Index {
    style: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    sel: usize,
    len: usize,
    slide: f32,
}
pub(super) struct Cell {
    pub x: f32,
    pub mid: f32,
    pub w: f32,
    pub ink: Color,
    pub on: bool,
}

fn serial(c: &mut Canvas<'_>, x: f32, y: f32, w: f32, h: f32) {
    for j in 0..35 {
        let unit = w / 35.;
        c.rect(
            x + j as f32 * unit,
            y,
            unit * if (j * 5 + j * j) % 11 < 5 { 0.86 } else { 0.34 },
            h,
            BLACK,
        );
    }
}

impl Index {
    fn new(tag: &str, title: &str, len: usize, sel: usize, rect: [f32; 3]) -> Self {
        let [x, y, w] = rect;
        let style = hud_theme::current().studio_layout();
        let sel = sel.min(len.saturating_sub(1));
        let slide = movement(tag, title, sel, len, style);
        Self {
            style,
            x,
            y,
            w,
            sel,
            len,
            slide,
        }
    }
    fn tint(self) -> Color {
        match self.style {
            STACK => PINK,
            DISTRICT => GOLD,
            CHROME => CYAN,
            MAGAZINE => YELLOW,
            _ => accent(),
        }
    }
    fn heading(self, c: &mut Canvas<'_>, tag: &str, title: &str) {
        let Self { x, y, w, style, .. } = self;
        let num = if self.len == 0 {
            String::new()
        } else {
            format!("{:02} / {:02}", self.sel + 1, self.len)
        };
        let mut left = x + 15.;
        let ink = match style {
            STACK => {
                slash(c, x + 9., y - 6., w - 18., 65., 7., PINK);
                c.rect(x, y, w, 66., PAPER);
                serial(c, x + w - 92., y + 10., 80., 17.);
                BLACK
            }
            DISTRICT => {
                district(c, x, y + 19., w);
                slash(c, x - 4., y + 27., w, 42., 9., RED);
                slash(c, x, y + 24., w - 4., 41., 9., BLACK);
                c.rect(x, y + 2., w, 24., BLACK);
                WHITE
            }
            CHROME => {
                gloss(c, x, y, w, 68., 32., METAL);
                gloss(c, x + 3., y + 3., w - 6., 62., 29., artwork::GLASS);
                for k in 0..9 {
                    let h = 6. + ((k * 17 + self.sel * 7) % 21) as f32;
                    c.rect(x + 21. + 4. * k as f32, y + 48. - h, 2., h, CYAN);
                }
                left += 51.;
                WHITE
            }
            MAGAZINE => {
                artwork::tear(c, x, y, w, -6., PAPER, 6);
                c.rect(x, y, w, 66., PAPER);
                slash(c, x + 10., y + 7., w - 119., 19., 4., BLACK);
                slash(c, x + w - 103., y + 7., 90., 19., 4., PINK);
                star(c, x + w - 34., y + 46., 16., BLACK);
                star(c, x + w - 34., y + 46., 12., YELLOW);
                BLACK
            }
            _ => {
                c.rect(x, y, w, 66., BLACK);
                c.rect(x, y, 6., 66., self.tint());
                for j in 0..15 {
                    c.rect(x + 16. + j as f32 * 6., y + 61., 3., 3., self.tint());
                }
                WHITE
            }
        };
        let tag_ink = match style {
            STACK => BLACK,
            MAGAZINE => WHITE,
            _ => self.tint(),
        };
        c.menu_row(
            tag,
            left + 2.,
            y + 11.,
            10.,
            x + w - left - 106.,
            tag_ink,
            false,
        );
        if style != STACK {
            c.text(&num, x + w - 87., y + 11., 10., 78., ink);
        }
        if style == STACK {
            c.text(&num, x + w - 89., y + 39., 11., 82., BLACK);
        }
        c.menu_row(
            &title.trim_start_matches('#').to_uppercase(),
            left,
            y + 34.,
            20.,
            x + w
                - left
                - if style == STACK {
                    103.
                } else if style == MAGAZINE {
                    61.
                } else {
                    24.
                },
            ink,
            false,
        );
    }

    // Destination and category links can open out into a full card. Keep
    // sliders and artist controls in rows so their values stay comparable.
    fn browse(self, c: &mut Canvas<'_>, mut draw: impl FnMut(&mut Canvas<'_>, usize, Cell)) {
        let Self {
            x,
            y,
            w,
            sel,
            len,
            slide,
            style,
        } = self;
        match style {
            STACK => {
                let total = len.min(5);
                let first = sel.saturating_sub(2).min(len - total);
                let mut top = y + 84.;
                for i in first..first + total {
                    let on = i == sel;
                    let f = (1. - (i as f32 - sel as f32 + slide).abs()).max(0.);
                    let h = 49. + 91. * f;
                    let left = x + 12. + if i % 2 == 0 { 0. } else { 9. } - 11. * f;
                    let width = w - 38. + 30. * f;
                    c.hit(left, top, width, h - 2., i, 0x1000);
                    c.rect(left + 5., top + 6., width, h + 9., BLACK);
                    c.rect(left, top, width, h + 5., if on { PINK } else { PAPER });
                    for j in 0..10 {
                        c.rect(left + 63., top + j as f32 * h / 10., 1.5, h / 17., BLACK);
                    }
                    let number = format!("{:02}", i + 1);
                    c.text(&number, left + 10., top + 13., 15. + 13. * f, 50., BLACK);
                    if f > 0.45 {
                        let at = top + h - 33.;
                        serial(c, left + 76., at, width - 92., 24.);
                        star(c, left + 31., at + 9., 14., BLACK);
                    }
                    draw(
                        c,
                        i,
                        Cell {
                            x: left + 76.,
                            mid: top + 21. + 21. * f,
                            w: width - 92.,
                            ink: BLACK,
                            on,
                        },
                    );
                    top += h;
                }
            }
            MAGAZINE => {
                let first = sel / 8 * 8;
                let end = (first + 8).min(len);
                let rows = (end - first).div_ceil(2).max(1);
                let pitch = 88.;
                let step = (w - 22.) * 0.5;
                c.rect(x, y + 66., w, pitch * rows as f32 + 22., PAPER);
                artwork::tear(c, x, y + 88. + pitch * rows as f32, w, 6., PAPER, 7);
                for i in first..end {
                    let on = i == sel;
                    let f = if on { 1. - slide.abs() } else { 0. };
                    let l = x + 13. + ((i - first) / rows) as f32 * step - 4. * f;
                    let t = y + 79. + ((i - first) % rows) as f32 * pitch - 4. * f;
                    let width = step - 6. + 7. * f;
                    c.hit(l, t, width, pitch - 5., i, 0x1000);
                    let ink = if on { BLACK } else { WHITE };
                    let fill = if on {
                        YELLOW
                    } else {
                        [BLACK, [0.17, 0.13, 0.57, 1.], [0.90, 0.04, 0.23, 1.]][i % 3]
                    };
                    slash(
                        c,
                        l,
                        t,
                        width,
                        pitch - 6. + 6. * f,
                        if i % 2 == 0 { 2. } else { -2. },
                        fill,
                    );
                    c.text(&format!("{:02}", i + 1), l + 10., t + 10., 20., 76., ink);
                    if on {
                        star(c, l + width - 21., t + 21., 12., BLACK);
                    }
                    for j in 0..5 {
                        slash(
                            c,
                            l + 11. + 6. * j as f32,
                            t + pitch - 17.,
                            4.,
                            7.,
                            -3.,
                            ink,
                        );
                    }
                    draw(
                        c,
                        i,
                        Cell {
                            x: l + 9.,
                            mid: t + 49.,
                            w: width - 18.,
                            ink,
                            on,
                        },
                    );
                }
            }
            CHROME => {
                // Circular spindle and a sliding bank of chapter buttons.
                let count = len.min(7);
                let start = sel.saturating_sub(3).min(len - count);
                let cy = y + 262.;
                let cx = x + w - 51.;
                for (radius, material) in [
                    (57., METAL),
                    (50., artwork::GLASS),
                    (34., METAL),
                    (28., artwork::LENS),
                ] {
                    gloss(
                        c,
                        cx - radius,
                        cy - radius,
                        2. * radius,
                        2. * radius,
                        radius,
                        material,
                    );
                }
                let a = (sel as f32 - slide) * std::f32::consts::TAU / len.max(1) as f32;
                let (u, v) = a.sin_cos();
                gloss(
                    c,
                    cx + 41. * u - 4.,
                    cy - 41. * v - 4.,
                    8.,
                    8.,
                    4.,
                    artwork::LENS,
                );
                let n = format!("{:02}", sel + 1);
                c.text(&n, cx - c.measure(&n, 15.) * 0.5, cy - 8., 15., 49., NAVY);
                for i in start..start + count {
                    let on = i == sel;
                    let d = (i - start) as f32 - (count as f32 - 1.) * 0.5;
                    let f = (1. - (i as f32 - sel as f32 + slide).abs()).max(0.);
                    let at = x + d * d * 8. + 11. * (1. - f);
                    let b = w - 141. + 19. * f;
                    let mid = cy + 51. * d;
                    c.hit(at, mid - 19., b, 41., i, 0x1000);
                    artwork::button(c, at, mid - 19., b, on, f);
                    draw(
                        c,
                        i,
                        Cell {
                            x: at + 42.,
                            mid,
                            w: b - 56.,
                            ink: if on { NAVY } else { WHITE },
                            on,
                        },
                    );
                }
            }
            _ => self.rows(c, draw),
        }
    }

    // A short window travels with the selection. Rows on either side
    // displace as the selected row opens to make room for the value.
    fn rows(self, c: &mut Canvas<'_>, mut draw: impl FnMut(&mut Canvas<'_>, usize, Cell)) {
        let Self {
            style,
            x,
            y,
            w,
            sel,
            len,
            slide,
        } = self;
        let total = len.min(match style {
            RAIL => 6,
            STACK => 6,
            DISTRICT => 8,
            CHROME => 7,
            _ => 8,
        });
        let first = sel.saturating_sub(total / 2).min(len - total);
        let pitch = match style {
            RAIL => 50.,
            STACK => 53.,
            DISTRICT => 42.,
            CHROME => 49.,
            _ => 43.,
        };
        let grow = match style {
            RAIL => 27.,
            STACK => 31.,
            CHROME => 10.,
            _ => 14.,
        };
        let start = y
            + 81.
            + (if style == CHROME {
                (7 - total) as f32 * 21.
            } else {
                0.
            });
        if len == 0 {
            return;
        }
        let height = pitch * total as f32 + grow;
        match style {
            RAIL => {
                c.rect(x, start, w * 0.11, height, BLACK);
                c.rect(x + 6., start + 7., 3., height - 14., DIM);
            }
            DISTRICT => {
                c.rect(x + w - 29., start - 13., 10., height + 15., BLACK);
                c.rect(x + w - 26., start - 13., 4., height + 15., GOLD);
            }
            MAGAZINE => {
                c.rect(x, y + 65., w, height + 26., PAPER);
                artwork::tear(c, x, start + height + 10., w, 7., PAPER, 13);
            }
            _ => {}
        }
        let mut at = start;
        for i in first..first + total {
            let on = i == sel;
            let d = i as f32 - sel as f32 + slide;
            let f = (1. - d.abs()).max(0.);
            let h = pitch + grow * f;
            let mid = at + h * 0.5;
            c.hit(x, at, w, h - 3., i, 0x1000);
            let number = format!("{:02}", i + 1);
            let (left, right, ink) = match style {
                RAIL => {
                    let shift = 18. * (1. - f);
                    c.rect(
                        x + 46. + shift,
                        at,
                        w - 46. - shift,
                        h - 4.,
                        if on {
                            self.tint()
                        } else {
                            [0.025, 0.054, 0.079, 0.95]
                        },
                    );
                    c.rect(
                        x + 3.,
                        mid - 7.,
                        10.,
                        14.,
                        if on { self.tint() } else { DIM },
                    );
                    c.text(
                        &number,
                        x + 17.,
                        mid - 6.,
                        12.,
                        29.,
                        if on { self.tint() } else { WHITE },
                    );
                    (x + 61. + shift, x + w - 14., if on { BLACK } else { WHITE })
                }
                STACK => {
                    let l = x + if i % 2 == 0 { 5. } else { 19. } + 19. * f;
                    let b = w - 43.;
                    c.rect(l + 3., at + 5., b, h - 1., BLACK);
                    c.rect(l, at, b, h - 2., if on { PINK } else { PAPER });
                    for j in 0..8 {
                        c.rect(l + 44., at + (h - 3.) * j as f32 / 8., 1.6, h / 14., BLACK);
                    }
                    c.text(&number, l + 9., mid - 7., 14., 33., BLACK);
                    if on {
                        serial(c, l + 7., mid + 13., 31., 9.);
                    }
                    (l + 55., l + b - 12., BLACK)
                }
                DISTRICT => {
                    let l = x + ((total - 1 - (i - first)) as f32) * 6. + 15. * (1. - f);
                    slash(c, l, at + 2., x + w - l - 41., h - 4., 8., RED);
                    slash(
                        c,
                        l - 3.,
                        at,
                        x + w - l - 42.,
                        h - 5.,
                        8.,
                        if on { GOLD } else { BLACK },
                    );
                    star(
                        c,
                        x + w - 24.,
                        mid,
                        if on { 16. } else { 8. },
                        if on { WHITE } else { RED },
                    );
                    c.text(
                        &number,
                        l + 13.,
                        mid - 6.,
                        11.,
                        33.,
                        if on { BLACK } else { GOLD },
                    );
                    (l + 45., x + w - 55., if on { BLACK } else { WHITE })
                }
                CHROME => {
                    let protrude = 58. * (1. - (d * 0.22).powi(2)).clamp(0., 1.);
                    let l = x + 59. - protrude;
                    let b = w - 61. + protrude;
                    artwork::button(c, l, mid - 20., b, on, f);
                    (l + 43., l + b - 18., if on { NAVY } else { WHITE })
                }
                _ => {
                    let l = x + 14. - f * 7.;
                    let b = w - 28. + 14. * f;
                    let fill = if on {
                        YELLOW
                    } else if i % 3 == 0 {
                        [0.17, 0.16, 0.56, 1.]
                    } else {
                        BLACK
                    };
                    slash(c, l, at, b, h - 4., if i % 2 == 0 { 4. } else { -4. }, fill);
                    c.text(
                        &number,
                        l + 9.,
                        mid - 8.,
                        14.,
                        36.,
                        if on { BLACK } else { PINK },
                    );
                    if on {
                        artwork::tear(c, l, at, b, -4., YELLOW, i);
                    }
                    (l + 47., l + b - 11., if on { BLACK } else { WHITE })
                }
            };
            draw(
                c,
                i,
                Cell {
                    x: left,
                    mid: mid - 1.,
                    w: right - left,
                    ink,
                    on,
                },
            );
            at += h;
        }
        if len > total {
            let unit = (w - 16.) / len as f32;
            c.rect(x + 8., start + height + 16., w - 16., 3., BLACK);
            c.rect(
                x + 8. + unit * first as f32,
                start + height + 16.,
                unit * total as f32,
                3.,
                self.tint(),
            );
        }
    }
}

impl Cell {
    fn title(&self, c: &mut Canvas<'_>, s: &str, disabled: bool) {
        let ink = if disabled {
            [0.53, 0.56, 0.59, 1.]
        } else {
            self.ink
        };
        c.menu_row(s, self.x, self.mid - 7., 14., self.w, ink, self.on);
    }
    fn pair(&self, c: &mut Canvas<'_>, name: &str, value: &str, disabled: bool) {
        if value.is_empty() {
            self.title(c, name, disabled);
            return;
        }
        let ink = if disabled {
            [0.49, 0.51, 0.53, 1.]
        } else {
            self.ink
        };
        let width = (c.measure(value, 13.) + 9.).clamp(self.w * 0.3, self.w * 0.53);
        if self.on && !disabled && value.starts_with("< ") {
            let left = self.x + self.w - width;
            c.hit(left, self.mid - 16., width * 0.5, 32., usize::MAX, 4);
            c.hit(
                left + width * 0.5,
                self.mid - 16.,
                width * 0.5,
                32.,
                usize::MAX,
                8,
            );
        }
        let long = self.on && c.measure(value, 13.) > width;
        c.menu_row(
            name,
            self.x,
            self.mid - 7.,
            14.,
            self.w - width - 6.,
            ink,
            self.on && !long,
        );
        c.menu_row(
            value,
            self.x + self.w - width,
            self.mid - 6.5,
            13.,
            width,
            ink,
            long,
        );
    }
}

pub(in crate::marker_ui::studio) fn strip(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    buttons: &[(&str, &str)],
) {
    match hud_theme::current().studio_layout() {
        STACK => {
            c.rect(x, y + 4., w, 43., PINK);
            c.rect(x, y, w, 43., BLACK);
        }
        DISTRICT => {
            slash(c, x - 4., y + 4., w, 41., 9., RED);
            slash(c, x, y, w, 41., 9., BLACK);
        }
        CHROME => {
            gloss(c, x, y, w, 44., 22., METAL);
            gloss(c, x + 2., y + 2., w - 4., 40., 20., artwork::GLASS);
        }
        MAGAZINE => {
            artwork::tear(c, x, y, w, -5., BLACK, 7);
            c.rect(x, y, w, 42., BLACK);
            c.rect(x, y, 7., 42., YELLOW);
        }
        _ => {
            c.rect(x, y, w, 42., BLACK);
            c.rect(x, y, w, 2., accent());
        }
    }
    screens::prompts(c, x + 19., y + 15., w - 32., buttons);
}

// Match the silhouette of the parent menu. Explicit Fade, Zoom and Rise
// still take precedence over each layout's default travel.
pub(in crate::marker_ui::studio) fn entrance(batches: &mut [Batch], t: f32, style: usize) {
    for v in batches.iter_mut().flat_map(|b| &mut b.vertices) {
        let [x, y, _, w, ..] = *v;
        match style {
            RAIL => v[0] -= 0.18 * t * w,
            STACK => {
                v[1] -= 0.21 * t * w;
                v[0] += (y + 0.45 * w) * t * 0.075;
            }
            DISTRICT => {
                v[0] += 0.09 * t * w;
                v[1] -= (0.18 * w - x * 0.04) * t;
            }
            CHROME => {
                v[0] = x * (1. - 0.21 * t) + 0.11 * w * t;
                v[1] = y * (1. - 0.21 * t);
            }
            MAGAZINE => {
                v[0] = x * (1. - 0.23 * t) - 0.13 * t * w;
                v[1] += 0.072 * t * x;
            }
            _ => {}
        }
        v[9] *= 1. - 0.84 * t;
    }
}

pub(super) fn list(
    c: &mut Canvas<'_>,
    tag: &str,
    title: &str,
    rows: &[Line],
    sel: usize,
    help: &str,
    back: bool,
    buttons: Option<&[(&str, &str)]>,
) {
    let prefs = hud_theme::current();
    let style = prefs.studio_layout();
    let rooms = title == "Lobby Browser";
    let w = if rooms {
        790.
    } else {
        prefs.window(506., 452., 514., 548.)
    };
    let rect = match style {
        RAIL => [64., 66., w],
        STACK => [78., 135., w],
        DISTRICT => [1215. - w, 135., w],
        CHROME => [1204. - w, 79., w],
        _ => [69., 81., w],
    };
    let index = Index::new(tag, title, rows.len(), sel, rect);
    let [x, y, _] = rect;
    index.heading(c, if rooms { "ONLINE" } else { tag }, title);
    let cards = !rooms && !rows.is_empty() && rows.iter().all(|r| r.value.is_empty());
    if cards {
        index.browse(c, |c, i, cell| {
            cell.title(c, &label(&rows[i].text), rows[i].disabled)
        });
    } else {
        index.rows(c, |c, i, cell| {
            let r = &rows[i];
            let text = label(&r.text);
            let val = if cell.on && !r.value.is_empty() && !r.disabled {
                format!("< {} >", r.value)
            } else {
                r.value.clone()
            };
            cell.pair(c, &text, &val, r.disabled);
        });
    }
    let n = rows.len().min(match style {
        RAIL | STACK => 6,
        CHROME => 7,
        _ => 8,
    }) as f32;
    let bottom = y + match style {
        RAIL => 135. + n * 50.,
        STACK if cards => 198. + n.min(5.) * 49.,
        STACK => 142. + n * 53.,
        DISTRICT => 124. + n * 42.,
        CHROME if rows.is_empty() => 109.,
        CHROME => 461.,
        MAGAZINE if cards => 103. + 88. * (n * 0.5).ceil(),
        _ => 128. + n * 43.,
    };
    let mut fy = bottom;
    if !help.is_empty() {
        let lines = c.lines(help, 12., w - 30.);
        let count = lines.len().min(2);
        c.rect(x, fy, w, 16. + count as f32 * 17., BLACK);
        for (j, line) in lines.iter().take(2).enumerate() {
            c.menu_row(
                line,
                x + 14.,
                fy + 10. + j as f32 * 17.,
                12.,
                w - 30.,
                WHITE,
                false,
            );
        }
        fy += 20. + count as f32 * 17.;
    }
    let action = match rows.get(sel) {
        None | Some(Line { disabled: true, .. }) => "Unavailable",
        Some(r) if !r.value.is_empty() => "Change",
        _ => "Select",
    };
    let defaults = [("A", action), ("B", "Back")];
    let keys = buttons.unwrap_or(&defaults[..if back { 2 } else { 1 }]);
    strip(c, x, fy, w, keys);
}

#[path = "studio_wardrobe.rs"]
mod wardrobe;
pub(in crate::marker_ui::studio) use wardrobe::draw as skater;
#[path = "studio_atlas.rs"]
pub(in crate::marker_ui::studio) mod atlas;

pub(in crate::marker_ui::studio) fn heading(
    c: &mut Canvas<'_>,
    [x, y, w, h]: [f32; 4],
    tag: &str,
    title: &str,
) {
    let style = hud_theme::current().studio_layout();
    let index = Index {
        style,
        x,
        y,
        w,
        sel: 0,
        len: 0,
        slide: 0.,
    };
    c.rect(x, y + 54., w, (h - 54.).max(0.), BLACK);
    c.rect(x, y + h - 4., w, 4., index.tint());
    index.heading(c, tag, title);
}
