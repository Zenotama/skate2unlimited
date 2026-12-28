//! Original Studio themes. Draw the printed and polished surfaces behind the
//! existing list so values, disabled entries and focus all follow the same input.
use super::{BLACK, Canvas, Color, WHITE, screens, shape, slash, star};
use crate::marker_ui::{Batch, quad};

pub(super) const CHROME: usize = 4;
pub(super) const MAGAZINE: usize = 5;
pub(super) const CYAN: Color = [0.32, 0.96, 1., 1.];
pub(super) const YELLOW: Color = [1., 0.91, 0.015, 1.];
const INK: Color = [0.018, 0.018, 0.025, 1.];
const STOCK: Color = [0.97, 0.953, 0.88, 1.];
const MAGENTA: Color = [1., 0.07, 0.40, 1.];
const NAVY: Color = [0.018, 0.045, 0.125, 1.];
const METAL: &[(f32, Color)] = &[
    (0., WHITE),
    (0.18, [0.62, 0.77, 0.94, 1.]),
    (0.41, WHITE),
    (0.48, [0.12, 0.21, 0.34, 1.]),
    (0.7, [0.45, 0.55, 0.73, 1.]),
    (0.94, WHITE),
    (1., [0.25, 0.4, 0.55, 1.]),
];
const GLASS: &[(f32, Color)] = &[
    (0., [0.32, 0.45, 0.63, 1.]),
    (0.09, [0.17, 0.24, 0.43, 1.]),
    (0.46, [0.08, 0.11, 0.22, 1.]),
    (0.49, NAVY),
    (0.88, [0.04, 0.075, 0.18, 1.]),
    (1., [0.19, 0.27, 0.53, 1.]),
];
const LENS: &[(f32, Color)] = &[
    (0., WHITE),
    (0.18, [0.78, 1., 1., 1.]),
    (0.44, CYAN),
    (0.49, [0.08, 0.78, 0.99, 1.]),
    (0.90, CYAN),
    (1., WHITE),
];

// Interpolate the reflections in vertex colors across a rounded strip.
// Adjacent strips share their boundary coordinates, including at the caps.
fn gloss(c: &mut Canvas<'_>, x: f32, y: f32, w: f32, h: f32, r: f32, stops: &[(f32, Color)]) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let inset = |t: f32| {
        let dy = (r - h * t.min(1. - t)).max(0.);
        r - (r * r - dy * dy).max(0.).sqrt()
    };
    for pair in stops.windows(2) {
        let [(t0, a), (t1, b)] = [pair[0], pair[1]];
        let steps = if inset(t0) > 0. || inset(t1) > 0. {
            ((t1 - t0) * h / r * 10.).ceil().clamp(3., 80.) as i32
        } else {
            1
        };
        let edge = |i: i32| {
            let u = i as f32 / steps as f32;
            // Concentrate samples at the top and bottom tangencies.
            let f = if t0 == 0. && t1 == 1. {
                0.5 - 0.5 * (u * std::f32::consts::PI).cos()
            } else if t0 == 0. {
                u * u
            } else if t1 == 1. {
                u * (2. - u)
            } else {
                u
            };
            let t = t0 + (t1 - t0) * f;
            let color: Color = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f);
            (inset(t), y + h * t, color)
        };
        for i in 0..steps {
            let (l, top, col) = edge(i);
            let (m, bottom, next) = edge(i + 1);
            shape(
                c,
                &[
                    [x + l, top],
                    [x + w - l, top],
                    [x + w - m, bottom],
                    [x + m, bottom],
                ],
                col,
            );
            if let Some(v) = c.out.last_mut().map(|b| &mut b.vertices) {
                let start = v.len() - 6;
                for j in [2, 4, 5] {
                    v[start + j][6..].copy_from_slice(&next);
                }
            }
        }
    }
}

fn sparkle(c: &mut Canvas<'_>, x: f32, y: f32, r: f32) {
    for (u, v) in [(r, 0.), (-r, 0.), (0., r), (0., -r)] {
        shape(
            c,
            &[
                [x + u, y + v],
                [x - v * 0.12, y + u * 0.12],
                [x + v * 0.12, y - u * 0.12],
            ],
            WHITE,
        );
    }
}

pub(super) fn console(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    tag: &str,
    title: &str,
    number: &str,
    travel: f32,
) {
    gloss(
        c,
        x - 5.,
        y + 4.,
        w + 10.,
        h,
        34.,
        &[(0., NAVY), (1., BLACK)],
    );
    gloss(c, x - 5., y - 4., w + 10., h, 34., METAL);
    gloss(
        c,
        x,
        y,
        w,
        h - 9.,
        30.,
        &[(0., [0., 0., 0., 1.]), (0.33, [0., 0., 0., 1.]), (1., NAVY)],
    );
    let logo = (w - 55.).min(341.);
    let left = x + (w - logo) * 0.5;
    c.image(screens::CHROME, left, y + 5., logo, logo / 3.);
    let yy = y + 126.;
    let name = if tag == "SKATE 2" && title == "Unlimited" {
        "Main Menu"
    } else {
        title
    };
    c.menu_row(
        &name.to_uppercase(),
        x + 24.,
        yy,
        15.,
        w - 149.,
        CYAN,
        false,
    );
    c.text(number, x + w - 101., yy + 2., 12., 81., WHITE);
    for i in 0..13 {
        let top = y + 41. + i as f32 * 3.8;
        let width = 9. + (6. - (i - 6i32).abs() as f32) * 1.1;
        for at in [x + 10., x + w - 10. - width] {
            c.rect(at, top, width, 1.5, [0.26, 0.42, 0.61, 1.]);
        }
    }
    if travel.abs() > 0.001 {
        sparkle(
            c,
            left + logo * (0.08 + 0.84 * (1. - travel.abs())),
            y + logo / 6.,
            16.,
        );
    }
}

pub(super) fn button(c: &mut Canvas<'_>, x: f32, y: f32, w: f32, on: bool, focus: f32) {
    if on {
        gloss(
            c,
            x - 4.,
            y - 4.,
            w + 8.,
            47.,
            23.,
            &[(0., [0.3, 0.89, 1., 0.5]), (1., [0., 0.18, 1., 0.5])],
        );
    }
    gloss(c, x, y, w, 39., 19.5, METAL);
    gloss(
        c,
        x + 2.,
        y + 2.,
        w - 4.,
        35.,
        17.5,
        if on { LENS } else { GLASS },
    );
    gloss(
        c,
        x + 7.,
        y + 7.,
        25.,
        25.,
        12.5,
        if on { GLASS } else { METAL },
    );
    if on {
        shape(
            c,
            &[[x + 17., y + 14.], [x + 25., y + 19.5], [x + 17., y + 25.]],
            CYAN,
        );
        sparkle(c, x + w - 24. - (1. - focus) * w * 0.7, y + 3., 11.);
    } else {
        gloss(c, x + 12., y + 12., 15., 15., 7.5, GLASS);
    }
}

// Keep torn edges fixed across frames. A second, coarser frequency breaks
// the silhouette into big missing pieces with a fine fringe of paper fibres.
fn tear(c: &mut Canvas<'_>, x: f32, y: f32, w: f32, depth: f32, col: Color, seed: usize) {
    let p = |i: usize| {
        let hash =
            |n: usize| ((n * 79 + n * n * 41 + seed * 29 + n * seed * 13) % 113) as f32 / 113.;
        [
            x + w * i as f32 / 96.,
            y + depth * (0.18 + 0.44 * hash(i) + 0.38 * hash(i / 5)),
        ]
    };
    for i in 0..96 {
        let a = p(i);
        let b = p(i + 1);
        shape(c, &[[a[0], y], [b[0], y], b, a], col);
    }
}

fn print(c: &mut Canvas<'_>, x: f32, y: f32, w: f32, angle: f32) {
    let h = w * 1.25;
    let (s, a) = angle.sin_cos();
    let matrix = crate::marker_ui::Matrix {
        a,
        b: s,
        c: -s,
        d: a,
        tx: x,
        ty: y,
    };
    for (pad, dx, dy, ink, texture) in [
        (7., 7., 8., [0., 0., 0., 0.48], None),
        (6., 0., 0., STOCK, None),
        (0., 0., 0., [1.; 4], Some(screens::COVER)),
    ] {
        c.out.push(Batch {
            texture: texture.map(str::to_owned),
            wrapped: false,
            vertices: quad(
                matrix,
                [dx - pad, dy - pad, w + dx + pad, h + dy + pad],
                [0., 0., 1., 1.],
                ink,
                c.size,
                true,
            ),
        });
    }
}

pub(super) fn spread(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    tag: &str,
    title: &str,
    number: &str,
    width: f32,
    travel: f32,
) {
    let at = y + 12.;
    if width > 0. {
        // On unpaired hub screens the cover peeks out from behind the contents.
        let yy = y + (h - width * 1.25) * 0.5;
        let angle = 0.075 + 0.055 * travel;
        // Pivot vertically at the middle of the cover, keeping both corners
        // inside the safe area even at the bottom anchor during a quick flick.
        let top = yy - 0.5 * width * angle.sin() - 4.;
        print(c, x + w + 2., top, width, angle);
        slash(
            c,
            x + w + width * 0.5 - 65.,
            top + width * 0.5 * angle.sin() - 12.,
            115.,
            29.,
            -10.,
            [0.94, 0.84, 0.62, 0.78],
        );
    }
    c.rect(x + 6., at + 6., w, h - 18., INK);
    c.rect(x, at, w, h - 24., STOCK);
    tear(c, x, at, w, -13., STOCK, 5);
    tear(c, x, y + h - 12., w, 13., STOCK, 11);
    for i in 0..15 {
        let px = x + w - 154. + i as f32 * 9.;
        for j in 0..5 {
            c.rect(px, y + 22. + j as f32 * 6., 2., 2., [0., 0., 0., 0.21]);
        }
    }
    slash(c, x + 9., y + 19., w - 131., 23., 6., INK);
    c.menu_row(tag, x + 21., y + 25., 10., w - 157., YELLOW, false);
    slash(c, x + w - 111., y + 21., 101., 24., -3., MAGENTA);
    c.text(number, x + w - 97., y + 27., 11., 81., WHITE);
    let name = if tag == "SKATE 2" && title == "Unlimited" {
        "Contents"
    } else {
        title
    };
    let title = name.trim_start_matches('#').to_uppercase();
    let tw = w - 107.;
    let size = 41. * (tw / c.measure(&title, 41.).max(1.)).min(1.);
    let top = y + 75. - size * 0.5;
    c.text(&title, x + 17., top + 2., size, tw, MAGENTA);
    c.text(&title, x + 15., top, size, tw, INK);
    if width > 0. {
        for (r, col) in [(33., INK), (29., YELLOW), (21., INK)] {
            star(c, x + w - 53., y + 78., r, col);
        }
    } else {
        print(c, x + w - 79., y + 48., 55., -0.1 + travel * 0.1);
    }
    c.rect(x + 13., y + 103., w - 114., 4., INK);
    for i in 0..12 {
        c.rect(x + 15. + i as f32 * 8., y + 109., 4., 4., INK);
    }
}

pub(super) fn clipping(c: &mut Canvas<'_>, x: f32, y: f32, w: f32, index: usize, on: bool) {
    if on {
        slash(c, x - 2., y + 3., w + 4., 39., -7., INK);
        slash(c, x - 5., y, w + 6., 39., 6., YELLOW);
        tear(c, x + 1., y, w, -4., YELLOW, index);
        for j in 0..3 {
            slash(c, x - 9. + j as f32 * 5., y + 6., 3., 26., 7., MAGENTA);
        }
    } else {
        c.rect(x + 9., y + 39., w - 20., 1., [0., 0., 0., 0.35]);
    }
    slash(
        c,
        x + 13.,
        y + 7.,
        37.,
        25.,
        4.,
        if on { MAGENTA } else { INK },
    );
    c.text(
        &format!("{:02}", index + 1),
        x + 21.,
        y + 13.,
        12.,
        28.,
        WHITE,
    );
}

pub(super) fn caption(c: &mut Canvas<'_>, x: f32, y: f32, w: f32, text: &str) {
    let ink_width = (c.measure(text, 12.) + 23.).min(w - 52.);
    slash(c, x + 25., y + 2., ink_width, 23., -7., MAGENTA);
    slash(c, x + 18., y, ink_width, 23., -5., INK);
    c.menu_row(text, x + 28., y + 6., 11., ink_width - 16., WHITE, false);
}
