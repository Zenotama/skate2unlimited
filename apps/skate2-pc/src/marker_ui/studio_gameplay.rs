//! Live Studio HUD. Keep movie timelines and scoring authoritative.
use super::*;
use crate::marker_ui::studio::PANEL;

pub(in crate::marker_ui) fn score(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::score_movie::ScoreMovie,
) -> RenderResult<()> {
    let Some((data, switch, fakie, trick, age, fade, points)) = movie.studio() else {
        return Ok(());
    };
    let mut c = canvas(a, size, out)?;
    let stance = if fakie {
        "Fakie"
    } else if switch {
        "Switch"
    } else {
        ""
    };
    let (x, y) = (30., 615.);
    if !stance.is_empty() {
        c.rect(x, y, 30., 74., paper());
        let first = c.out.len();
        let width = c.measure(stance, 13.);
        c.text(stance, x, y, 13., 68., WHITE);
        // Rotate the glyphs together in screen pixels, preserving their aspect.
        let origin = ui::vertex(ui::IDENTITY, [x, y], [0.; 2], WHITE, size, true);
        let dest = ui::vertex(
            ui::IDENTITY,
            [x + 8., y + 37. + width * 0.5],
            [0.; 2],
            WHITE,
            size,
            true,
        );
        let aspect = size.0 as f32 / size.1.max(1) as f32;
        for v in c.out[first..].iter_mut().flat_map(|batch| &mut batch.vertices) {
            let dx = v[0] - origin[0];
            v[0] = dest[0] - (v[1] - origin[1]) / aspect;
            v[1] = dest[1] + dx * aspect;
        }
    }
    let x = x + 34.;
    let w = (c.measure(trick, 24.) + 34.).clamp(196., 450.);
    if fade > 0. {
        let tint = |mut color: [f32; 4]| {
            color[3] *= fade;
            color
        };
        let grow = 1. - (1. - age / 0.18).clamp(0., 1.).powi(3);
        let h = (16. + 8. * grow).min(24. * (w - 32.) / c.measure(trick, 24.).max(1.));
        c.rect(x, y, w, 74., tint(paper()));
        c.text(trick, x + 14., y + 33. - h, h, w - 26., tint(WHITE));
        c.text(&points.to_string(), x + 14., y + 44., 19., w - 26., tint(WHITE));
        let mult = format!("x{}", data.multiplier.max(1.));
        let mw = c.measure(&mult, 24.) + 32.;
        c.rect(x + w + 3., y, mw, 74., tint(paper()));
        c.text(&mult, x + w + 19., y + 25., 24., mw - 28., tint(accent()));
    }
    if data.line_score > 0 || data.line_seconds > 0. {
        let line = format!("Line   {}", data.line_score);
        let top = if fade > 0. { y - 40. } else { y + 34. };
        let width = (c.measure(&line, 16.) + 30.).max(174.);
        c.rect(x, top, width, 36., paper());
        c.text(&line, x + 14., top + 9., 16., width - 25., WHITE);
        let left = if data.line_max_points > 0 {
            data.line_points as f32 / data.line_max_points as f32
        } else {
            data.line_seconds / 5.
        };
        let track = if fade > 0. { w } else { width };
        c.rect(x, y + 71., track, 3., PANEL);
        c.rect(x, y + 71., track * left.clamp(0., 1.), 3., accent());
    }
    Ok(())
}

fn merge_targets(rows: &mut Vec<String>) {
    rows.retain(|s| !matches!(s.replace(' ', "").as_str(), "0/0" | "0/0.0"));
    let mut i = 1;
    while i + 1 < rows.len() {
        if rows[i] == "/" {
            let value = format!("{}/{}", rows[i - 1], rows[i + 1]);
            rows.splice(i - 1..=i + 1, [value.clone()]);
            if value == "0/0" {
                rows.remove(i - 1);
                i = i.saturating_sub(1).max(1);
            }
        } else {
            i += 1;
        }
    }
}

#[test]
fn challenge_target_is_one_row() {
    let mut rows = ["0/0", "Target", "0", "/", "7,261"].map(String::from).to_vec();
    merge_targets(&mut rows);
    assert_eq!(rows, ["Target", "0/7,261"]);
}

// Read the same live localized captions as the original movies. Never
// traverse a hidden parent, including inactive leaderboard variants.
fn collect(root: &ui::Clip, lines: &mut Vec<String>) {
    if !root.visible {
        return;
    }
    if let Some(value) = &root.text {
        let text = String::from_utf16_lossy(value);
        let text = text.trim();
        if !text.is_empty() && !text.starts_with("ID_") && lines.last().is_none_or(|v| v != text) {
            lines.push(text.to_owned());
        }
    }
    for child in root.children.values() {
        if !child
            .entry
            .name
            .as_deref()
            .is_some_and(|s| s.ends_with("glow"))
        {
            collect(&child.clip, lines)
        }
    }
}
pub(in crate::marker_ui) enum Anchor {
    Events,
    Center,
    Objectives,
}

pub(in crate::marker_ui) fn captions(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movies: &[&ui::Clip],
    anchor: Anchor,
) -> RenderResult<()> {
    let mut rows = Vec::new();
    for clip in movies {
        collect(clip, &mut rows);
    }
    let objective=matches!(anchor,Anchor::Objectives);
    if objective {merge_targets(&mut rows);}
    if rows.is_empty() {
        return Ok(());
    }
    let mut c = canvas(a, size, out)?;
    let mut lines = Vec::new();
    let mut last = String::new();
    for row in rows {
        for word in row.split_whitespace() {
            let next = if last.is_empty() {
                word.to_string()
            } else {
                format!("{last} {word}")
            };
            if c.measure(&next, 16.) > 358. && !last.is_empty() {
                lines.push(std::mem::take(&mut last));
                last = word.into()
            } else {
                last = next;
            }
        }
        if !last.is_empty() {
            lines.push(std::mem::take(&mut last));
        }
    }
    let w = lines
        .iter()
        .map(|s| c.measure(s, 16.))
        .fold(72., f32::max)
        .min(358.)
        + 34.;
    let h = lines.len().min(16) as f32 * 22. + 22.;
    let (x, y) = match anchor {
        Anchor::Events => (28., 230.),
        Anchor::Center => (640. - w * 0.5, 180.),
        Anchor::Objectives => (1252. - w, 692.-h),
    };
    c.rect(x, y, w, h, paper());
    if !objective {c.rect(x, y, 3., h, accent());}
    for (i, row) in lines.iter().take(16).enumerate() {
        c.text(
            row,
            if objective {x+(w-c.measure(row,16.))*0.5}else{x+16.},
            y + 10. + i as f32 * 22.,
            16.,
            w - 30.,
            if i == 0 { accent() } else { WHITE },
        );
    }
    Ok(())
}

pub(in crate::marker_ui) fn pop(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    label: &str,
    progress: f32,
) {
    let Ok(mut c) = canvas(a, size, out) else {
        return;
    };
    let text = c.measure(label, 16.);
    let w = (text + 42.).max(164.);
    c.rect(640. - w * 0.5, 598., w, 44., paper());
    c.text(label, 640. - text * 0.5, 610., 16., w, WHITE);
    c.rect(640. - w * 0.5, 639., w, 3., PANEL);
    c.rect(
        640. - w * 0.5,
        639.,
        w * progress.clamp(0., 1.),
        3.,
        accent(),
    );
}

fn pulse(phase: f32) -> f32 {
    let bump = |center: f32, spread: f32| (1. - (phase - center).abs() / spread).max(0.);
    -2. * bump(0.16, 0.06) + 4. * bump(0.32, 0.03) - 15. * bump(0.38, 0.04) + 7. * bump(0.44, 0.04)
        - 4. * bump(0.7, 0.11)
}
pub(in crate::marker_ui) fn monitor(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    score: u32,
    flat: f32,
    t: f32,
) -> RenderResult<usize> {
    let mut c = canvas(a, size, out)?;
    let value = score.to_string();
    let width = (c.measure(&value, 25.) + 32.).max(88.);
    c.rect(28., 636., width, 56., paper());
    c.text(
        &value,
        28. + (width - c.measure(&value, 25.)) / 2.,
        651.,
        25.,
        width,
        WHITE,
    );
    let split = c.out.len();
    let (x, y) = (982., 636.);
    c.rect(x, y, 270., 56., [0.013, 0.018, 0.025, paper()[3]]);
    let mut prev = 0.;
    for i in 0..242 {
        let f = (flat * 1.6 - (241 - i) as f32 / 241. * 0.6).clamp(0., 1.);
        let f = f * f * (3. - 2. * f);
        let ink = [0.51 + 0.42 * f, 0.88 - 0.70 * f, 0.79 - 0.57 * f, 1.];
        let value = pulse((i as f32 / 89. + t * 1.3).fract()) * (1. - f);
        c.rect(
            x + 14. + i as f32,
            y + 29. + value.min(prev),
            1.,
            (value - prev).abs() + 1.5,
            ink,
        );
        prev = value;
    }
    Ok(split)
}
