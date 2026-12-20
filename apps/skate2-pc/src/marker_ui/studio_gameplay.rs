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
    self::trick(
        a,
        size,
        out,
        switch,
        fakie,
        trick,
        age,
        fade,
        points,
        data.multiplier,
        data.line_score as u32,
        if data.line_max_points > 0 {
            data.line_points as f32 / data.line_max_points as f32
        } else {
            data.line_seconds / 5.
        },
        data.line_score > 0 || data.line_seconds > 0.,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn trick(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    switch: bool,
    fakie: bool,
    trick: &str,
    age: f32,
    fade: f32,
    points: u32,
    multiplier: f32,
    total: u32,
    left: f32,
    has_line: bool,
) -> RenderResult<()> {
    let prefs = hud_theme::current();
    let style = prefs.index(Setting::TrickStyle);
    if style == 4 {
        return Ok(());
    }
    let mut c = canvas(a, size, out)?;
    let stance = if fakie {
        "Fakie"
    } else if switch {
        "Switch"
    } else {
        ""
    };
    let (x, y) = (30., 615.);
    let w = prefs.window(c.measure(trick, 24.) + 34., 196., 288., 450.);
    let tint = |mut color: [f32; 4]| {
        color[3] *= fade;
        color
    };
    let grow = 1. - (1. - age / 0.18).clamp(0., 1.).powi(3);
    let ink = match prefs.index(Setting::TrickAccent) {
        2 if multiplier>=3. => [1.,0.31,0.18,1.],
        2 if multiplier>=2. => [1.,0.71,0.08,1.],
        2 => [0.27,0.92,0.81,1.],
        0 if style==5 => [0.82,0.96,0.15,1.],
        0 if style==6 => [0.26,0.72,1.,1.],
        _ => accent(),
    };
    let art = |c:&mut Canvas<'_>,key:&str,[x,y,w,h]:[f32;4],color| {
        if a.textures.contains_key(key){
            c.paint([x,y,x+w,y+h],[0.,0.,1.,1.],color,Some(key));
        }
    };
    if style == 3 {
        if fade > 0. {
            c.rect(x, y, w, 40., tint(paper()));
            let h = (15. + 5. * grow).min(20. * (w - 24.) / c.measure(trick, 20.).max(1.));
            c.text(trick, x + 12., y + 29. - h, h, w - 23., tint(WHITE));
        }
        return Ok(());
    }
    // Keep the same projected footprint when the stance tag is absent.
    if !stance.is_empty() || fade > 0. || has_line {
        c.rect(x, y, 30., 74., if stance.is_empty() { [0.; 4] } else { paper() });
    }
    if !stance.is_empty() && style == 6 && a.textures.contains_key("s3-trick-27") {
        c.image(if fakie { "s3-trick-30" } else { "s3-trick-27" },x,y+5.,32.,64.);
    } else if !stance.is_empty() {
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
        for v in c.out[first..]
            .iter_mut()
            .flat_map(|batch| &mut batch.vertices)
        {
            let dx = v[0] - origin[0];
            v[0] = dest[0] - (v[1] - origin[1]) / aspect;
            v[1] = dest[1] + dx * aspect;
        }
    }
    let x = x + 34.;

    if fade > 0. {
        let mult = format!("x{}", multiplier.max(1.));
        let h = (16. + 8. * grow).min(24. * (w - 32.) / c.measure(trick, 24.).max(1.));
        let mw = prefs.window(c.measure(&mult, 24.) + 32., 78., 90., 108.);
        if style == 5 || style == 6 {
            let film = style == 5;
            c.rect(x,y,w,74.,tint(paper()));
            if film {
                art(&mut c,"s1-trick-79",[x,y,w,74.],tint(WHITE));
                art(&mut c,"s1-trick-44",[x,y+57.,w,15.],tint(WHITE));
            } else {
                c.rect(x,y,w,3.,tint(ink));
                art(&mut c,"s3-trick-79",[x,y+3.,w,68.],tint([1.,1.,1.,0.48]));
            }
            c.text(trick,x+12.,y+32.-h,h,w-23.,tint(WHITE));
            c.text(&points.to_string(),x+12.,y+38.,18.,w-24.,tint(ink));
        } else if style == 1 {
            // Ticket: points lead, with the trick printed on a contrasting stub.
            c.rect(x, y, w, 43., tint(paper()));
            c.text(
                &points.to_string(),
                x + 12.,
                y + 8.,
                25.,
                w - 24.,
                tint(WHITE),
            );
            c.rect(x, y + 43., w, 28., tint(ink));
            c.text(
                trick,
                x + 12.,
                y + 49.,
                h.min(15. + grow),
                w - 23.,
                tint(DARK),
            );
        } else {
            c.rect(x, y, w, 74., tint(paper()));
            c.text(trick, x + 14., y + 33. - h, h, w - 26., tint(WHITE));
            c.text(
                &points.to_string(),
                x + 14.,
                y + 44.,
                19.,
                w - 26.,
                tint(WHITE),
            );
        }
        let mx = x + w + 3.;
        let badge = match (style,multiplier) {
            (5,1.5)=>"s1-trick-56", (5,2.)=>"s1-trick-51", (5,3.)=>"s1-trick-47",
            (6,2.)=>"s3-trick-71", (6,3.)=>"s3-trick-67", _=>"",
        };
        let mid = mx+mw*0.5;
        if style == 6 && a.textures.contains_key("s3-trick-39") {
            for (dx,u) in [(-37.,[1.,0.]),(0.,[0.,1.])] {
                for (dy,v) in [(0.,[0.,1.]),(37.,[1.,0.])] {
                    c.paint([mid+dx,y+dy,mid+dx+37.,y+dy+37.],[u[0],v[0],u[1],v[1]],tint(WHITE),Some("s3-trick-39"));
                }
            }
        } else {
            c.rect(mx,y,mw,74.,tint(if style==2 {ink} else {paper()}));
        }
        if a.textures.contains_key(badge) {
            let r = if style==5 {36.} else {29.};
            let ry = if multiplier==1.5 {r*0.5} else {r};
            art(&mut c,badge,[mid-r,y+37.-ry,2.*r,2.*ry],tint(WHITE));
        } else {
            let mh = 24. * ((mw - 12.) / c.measure(&mult, 24.).max(1.)).min(1.);
            c.text(&mult,mid-c.measure(&mult,mh)*0.5,y+37.-mh/2.,mh,mw-10.,tint(if style==2 {DARK} else {ink}));
        }
    }
    if has_line {
        let line = format!("Line   {total}");
        let top = if fade > 0. { y - 40. } else { y + 34. };
        let width = if style == 2 {
            w + 3.
                + prefs.window(
                    c.measure(&format!("x{}", multiplier.max(1.)), 24.) + 32.,
                    78.,
                    90.,
                    108.,
                )
        } else {
            prefs.window(c.measure(&line, 16.) + 30., 174., 190., 228.)
        };
        c.rect(x, top, width, 36., paper());
        c.text(&line, x + 14., top + 9., 16., width - 25., WHITE);
        if style == 2 {
            let seg = (width - 162.) / 12.;
            for i in 0..12 {
                c.rect(
                    x + 148. + seg * i as f32,
                    top + 10.,
                    seg - 2.,
                    16.,
                    if (i as f32) < left * 12. {
                        ink
                    } else {
                        PANEL
                    },
                );
            }
            return Ok(());
        }
        let track = if fade > 0. { w } else { width };
        c.rect(x, y + 71., track, 3., PANEL);
        c.rect(x, y + 71., track * left.clamp(0., 1.), 3., ink);
        if style==5 && left>0. {
            art(&mut c,"s1-trick-32",[x,y+68.,track*left.clamp(0.,1.),7.],WHITE);
        }
    }
    Ok(())
}

fn merge_targets(rows: &mut Vec<String>, paired: bool) {
    let mut i = 1;
    while i + 1 < rows.len() {
        if rows[i] == "/" {
            let value = format!("{}/{}", rows[i - 1], rows[i + 1]);
            rows.splice(i - 1..=i + 1, [value]);
        } else {
            i += 1;
        }
    }
    // A fresh Spot Battle has no best score yet. Keep the current zero
    // under its heading so the card does not resize on the first score.
    let only_score = paired && rows.len() == 2;
    rows.retain_mut(|row| {
        if matches!(row.replace(' ', "").as_str(), "0/0" | "0/0.0") {
            if !only_score { return false; }
            *row = "0".into();
        }
        true
    });
}

#[test]
fn fresh_spot_shows_the_turn_value_without_an_empty_target() {
    let mut rows = ["Score", "0", "/", "0"].map(String::from).to_vec();
    merge_targets(&mut rows, true);
    assert_eq!(rows, ["Score", "0"]);
}

#[test]
fn challenge_target_is_one_row() {
    let mut rows = ["0/0", "Target", "0", "/", "7,261"]
        .map(String::from)
        .to_vec();
    merge_targets(&mut rows, false);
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
            .is_some_and(|s| s.to_ascii_lowercase().contains("glow"))
        {
            collect(&child.clip, lines)
        }
    }
}
pub(in crate::marker_ui) enum Anchor<'a> {
    Events,
    Center(&'a ui::Clip),
    Objectives { standings: bool },
    Timer,
}

pub(in crate::marker_ui) fn captions(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movies: &[&ui::Clip],
    anchor: Anchor<'_>,
) -> RenderResult<()> {
    let mut rows = Vec::new();
    for clip in movies {
        collect(clip, &mut rows);
    }
    // Turn changes also post the current instruction to the central
    // message movie. Keep announcements that aren't already on the left.
    if let Anchor::Center(root) = anchor
        && root.visible
        && let Some(text) =
            visible_child(root, &["mcTitle", "label"]).and_then(|c| c.text.as_deref())
    {
        let title = String::from_utf16_lossy(text);
        rows.retain(|row| !row.eq_ignore_ascii_case(title.trim()));
    }
    if matches!(anchor, Anchor::Timer) {
        if let Some(time) = rows.first() {
            timer(&mut canvas(a, size, out)?, time);
        }
        return Ok(());
    }
    let objective = matches!(anchor, Anchor::Objectives { .. });
    let paired = matches!(anchor, Anchor::Objectives { standings: true });
    if objective {
        merge_targets(&mut rows, paired);
    }
    if rows.is_empty() {
        return Ok(());
    }
    let mut c = canvas(a, size, out)?;
    let prefs = hud_theme::current();
    let max_width = if paired { standings_width() } else { prefs.window(392., 256., 330., 392.) } - 34.;
    let mut lines = Vec::new();
    let mut last = String::new();
    for row in rows {
        for word in row.split_whitespace() {
            let next = if last.is_empty() {
                word.to_string()
            } else {
                format!("{last} {word}")
            };
            if c.measure(&next, 16.) > max_width && !last.is_empty() {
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
    let w = if paired { standings_width() } else { prefs.window(w, 256., 330., 392.) };
    let h = lines.len().min(16) as f32 * 22. + 22.;
    let (x, y) = match anchor {
        Anchor::Events => (28., 230.),
        Anchor::Center(_) => (640. - w * 0.5, 180.),
        Anchor::Timer => unreachable!(),
        Anchor::Objectives { .. } => (1252. - w, 692. - h),
    };
    c.rect(x, y, w, h, paper());
    if lines.len() > 1 {
        c.rect(x, y, w, 31., [0., 0., 0., 0.32]);
        c.rect(x + 10., y + 31., w - 20., 1., [0.8, 0.88, 1., 0.28]);
    }
    for (i, row) in lines.iter().take(16).enumerate() {
        c.text(
            row,
            if objective {
                x + (w - c.measure(row, 16.).min(w - 30.)) * 0.5
            } else {
                x + 16.
            },
            // Center the heading above the divider and the body below it.
            y + if lines.len() == 1 { (h - 16.) * 0.5 }
                else if i == 0 { 8. }
                else { 41. + (i - 1) as f32 * 22. },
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
    let width = hud_theme::current().window(c.measure(&value, 25.) + 32., 106., 164., 220.);
    c.rect(28., 636., width, 56., paper());
    c.text(
        &value,
        28. + (width - c.measure(&value, 25.).min(width - 10.)) / 2.,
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

pub(super) fn timer(c: &mut Canvas<'_>, time: &str) {
    let w = 148.;
    c.rect(566., 40., w, 46., paper());
    c.rect(566., 84., w, 2., accent());
    c.text(
        time,
        640. - c.measure(time, 22.).min(124.) * 0.5,
        52.,
        22.,
        126.,
        WHITE,
    );
}

fn standings_width() -> f32 {
    hud_theme::current().window(320., 272., 320., 380.)
}

pub(in crate::marker_ui) fn board(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::hud_leaderboard_movie::LeaderboardMovie,
) -> RenderResult<()> {
    if !movie.root.visible || movie.studio_rows.is_empty() {
        return Ok(());
    }
    let mut c = canvas(a, size, out)?;
    let rows = &movie.studio_rows;
    let w = standings_width();
    let x = 1240. - w;
    let y = 680. - 40. - rows.len() as f32 * 34.;
    c.rect(x, y, w, 38., paper());
    c.text(
        &movie.studio_title,
        x + 14.,
        y + 11.,
        16.,
        w - 28.,
        accent(),
    );
    for (i, row) in rows.iter().enumerate() {
        let top = y + 40. + 34. * i as f32;
        let focus = row.active || row.highlight;
        let fg = if focus { DARK } else { WHITE };
        c.rect(x, top, w, 32., if focus { accent() } else { paper() });
        if row.letters.is_none() {
            c.text(&row.rank.to_string(), x + 10., top + 9., 14., 26., fg);
        } else if row.active {
            c.text(">", x + 9., top + 7., 17., 19., fg);
        }
        c.text(&row.name, x + 34., top + 9., 14., w - 166., fg);
        if let Some(n) = row.letters {
            for (idx, letter) in ["S", "K", "A", "T", "E"].iter().enumerate() {
                let lx = x + w - 123. + 23. * idx as f32;
                c.rect(lx, top + 4., 21., 24., if idx < n { WHITE } else { DARK });
                c.text(
                    letter,
                    lx + 10.5 - c.measure(letter, 14.) / 2.,
                    top + 9.,
                    14.,
                    20.,
                    if idx < n {
                        DARK
                    } else {
                        [0.49, 0.55, 0.61, 1.]
                    },
                );
            }
        } else {
            c.text(
                &row.score,
                x + w - 12. - c.measure(&row.score, 14.).min(118.),
                top + 9.,
                14.,
                119.,
                fg,
            );
        }
    }
    Ok(())
}

fn visible_child<'a>(mut clip: &'a ui::Clip, path: &[&str]) -> Option<&'a ui::Clip> {
    for key in path {
        clip = &clip
            .children
            .values()
            .find(|child| {
                child
                    .entry
                    .name
                    .as_deref()
                    .is_some_and(|n| n.eq_ignore_ascii_case(key))
            })?
            .clip;
        if !clip.visible {
            return None;
        }
    }
    Some(clip)
}

pub(in crate::marker_ui) fn history(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::hud_abd_movie::AbdMovie,
) -> RenderResult<()> {
    let root = &movie.root;
    if !root.visible {
        return Ok(());
    }
    let mut c = canvas(a, size, out)?;
    let w = hud_theme::current().window(320., 260., 320., 384.);
    let mut y = 674.;
    let label = |path: &[&str]| {
        visible_child(root, path)
            .and_then(|v| v.text.as_deref())
            .map(String::from_utf16_lossy)
            .filter(|s| !s.is_empty() && s != "RS" && !s.starts_with("ID_"))
    };
    if let Some(title) = label(&["mcTitle", "label"]) {
        let target = label(&["mcTrick_set", "mcTrick", "labeltext"]);
        let attempt = label(&["mcTrick_copy", "mcTrick", "labeltext"]);
        let h = 39. + 26. * (usize::from(target.is_some()) + usize::from(attempt.is_some())) as f32;
        y -= h;
        c.rect(30., y, w, h, paper());
        c.text(&title, 44., y + 10., 16., w - 28., accent());
        let mut line = y + 36.;
        for (tag, text) in [("SET", target), ("TRY", attempt)] {
            if let Some(text) = text {
                c.text(tag, 44., line + 1., 11., 39., DIM);
                c.text(&text, 89., line, 14., w - 70., WHITE);
                line += 26.;
            }
        }
        y -= 12.;
    }
    let mut tricks = Vec::new();
    for i in 0..movie.num_active_tricks {
        if let Some(name) = label(&[
            "mcABD",
            "mPositionHolder",
            &format!("mcTrickName{i}"),
            "mcAbdtext",
            "labelText",
        ]) {
            tricks.push(name);
        }
    }
    if !tricks.is_empty() {
        let count = tricks.len().min(10);
        y -= 36. + count as f32 * 25.;
        c.rect(30., y, w, 33., paper());
        let mut heading = Vec::new();
        if let Some(panel) = visible_child(root, &["mcABD", "mPositionHolder"]) {
            collect(panel, &mut heading);
        }
        let heading = heading
            .iter()
            .find(|v| !tricks.contains(v) && v.as_str() != "RS")
            .map_or("Already been done", String::as_str);
        c.text(heading, 44., y + 9., 14., w - 26., accent());
        for (i, row) in tricks.iter().take(count).enumerate() {
            let top = y + 35. + 25. * i as f32;
            c.rect(30., top, w, 24., paper());
            c.text(row, 44., top + 5., 14., w - 26., WHITE);
        }
    }
    Ok(())
}
