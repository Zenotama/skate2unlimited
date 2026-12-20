//! Live Studio HUD. Keep movie timelines and scoring authoritative.
use super::*;
use crate::marker_ui::studio::PANEL;

pub(in crate::marker_ui) fn score(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::score_movie::ScoreMovie,
) -> RenderResult<()> {
    let Some((data, switch, fakie, active)) = movie.studio() else {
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
    let trick = active
        .and_then(|index| {
            part(
                &movie.root,
                &[
                    &format!("mcTrickAnim{index}"),
                    "mcTrickName",
                    "mcText",
                    "labelText",
                ],
            )
        })
        .and_then(|clip| clip.text.as_deref())
        .map(String::from_utf16_lossy)
        .unwrap_or_default();
    let name = format!("{stance}  {trick}");
    let name = name.trim();
    let mut detail = String::new();
    if active.is_some() {
        detail = format!("{}   x{}", data.sequence_score, data.multiplier.max(1.));
    }
    if data.line_score > 0 {
        detail.push_str(&format!("    Line  {}", data.line_score));
    }
    let detail = detail.trim();
    let width = (c.measure(name, 21.).max(c.measure(detail, 16.)) + 38.).clamp(108., 480.);
    let h = if name.is_empty() || detail.is_empty() {
        48.
    } else {
        75.
    };
    let x = 28.;
    let y = 692. - h;
    c.rect(x, y, width, h, paper());
    c.rect(x, y, 4., h, accent());
    if !name.is_empty() {
        c.text(name, x + 17., y + 12., 21., width - 32., WHITE);
    }
    if !detail.is_empty() {
        c.text(detail, x + 17., y + h - 31., 16., width - 32., accent());
    }
    if data.line_seconds > 0. {
        c.rect(
            x,
            y + h - 3.,
            width * (data.line_seconds / 5.).min(1.),
            3.,
            accent(),
        );
    }
    Ok(())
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
        Anchor::Objectives => (1252. - w, 234.),
    };
    c.rect(x, y, w, h, paper());
    c.rect(x, y, 3., h, accent());
    for (i, row) in lines.iter().take(16).enumerate() {
        c.text(
            row,
            x + 16.,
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
    fatal: bool,
    injury: u32,
    t: f32,
) -> RenderResult<()> {
    let mut c = canvas(a, size, out)?;
    let (x, y) = (505., 84.);
    let ink = if fatal {
        [0.93, 0.18, 0.22, 1.]
    } else {
        [0.51, 0.88, 0.79, 1.]
    };
    c.rect(x, y, 270., 89., [0.013, 0.018, 0.025, paper()[3]]);
    c.text(&score.to_string(), x + 14., y + 10., 25., 115., WHITE);
    // Illustrative condition indicator driven by damage, not a random roll.
    let health = if fatal {
        0.
    } else {
        1. / (1. + injury as f32 * 0.07)
    };
    c.text(
        if fatal { "FLATLINE" } else { "VITALS" },
        x + 160.,
        y + 11.,
        13.,
        92.,
        ink,
    );
    c.rect(x + 160., y + 31., 96., 3., PANEL);
    c.rect(x + 160., y + 31., 96. * health, 3., ink);
    let mut prev = 0.;
    for i in 0..242 {
        let value = if fatal {
            0.
        } else {
            pulse((i as f32 / 89. + t * 1.3).fract())
        };
        c.rect(
            x + 14. + i as f32,
            y + 63. + value.min(prev),
            1.,
            (value - prev).abs() + 1.5,
            ink,
        );
        prev = value;
    }
    Ok(())
}
