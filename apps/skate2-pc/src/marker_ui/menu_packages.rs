//! Unlimited's live menu rows in the two imported front-end styles.
//! Only the original game banks supply art. A missing bank keeps text and
//! focus visible, including the route back to Studio and Original.
use super::{Batch, Canvas, DIM, Line, WHITE, accent, enter, hud_theme, screens};

// Use the opening paper track of pause_options and the visible portion of
// core_menu's animatein. The list owns no script or input state.
pub(super) fn animate_list(
    assets: &super::Assets,
    batches: &mut [Batch],
    elapsed: f32,
) -> Option<()> {
    let (key, depth, begin, end) = match hud_theme::current().menu_game() {
        1 => ("s1-menu", 9, 1, 10),
        3 => ("s3-menu", 74, 11, 30),
        _ => return None,
    };
    let movie = assets.panel_motion.get(key)?;
    let playhead = elapsed.max(0.) * movie.fps;
    let frame = begin + playhead as usize;
    if frame >= end {
        return Some(());
    }
    let item = movie
        .tracks
        .first()?
        .frames
        .get(frame)?
        .iter()
        .find(|v| v.depth == depth)?;
    // Only interpolate adjacent instances of this layer, never a label
    // jump or a missing frame. Integer frame times keep their authored pose.
    let next = movie.tracks.first()?.frames.get(frame + 1)
        .filter(|_| frame + 1 < end)
        .and_then(|items| items.iter().find(|v| v.depth == depth && v.child == item.child))
        .unwrap_or(item);
    let mix = |a: f32, b: f32| a + (b - a) * playhead.fract();
    let alpha = mix((item.scale >> 24) as f32, (next.scale >> 24) as f32) / 255.;
    let scale_xy = [mix(item.matrix.a, next.matrix.a), mix(item.matrix.d, next.matrix.d)];
    let offset = mix(item.matrix.ty, next.matrix.ty);
    let (mut low, mut high) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    if depth == 9 {
        for v in batches.iter().flat_map(|b| &b.vertices) {
            for i in 0..2 {
                low[i] = low[i].min(v[i]);
                high[i] = high[i].max(v[i]);
            }
        }
    }
    for v in batches.iter_mut().flat_map(|b| &mut b.vertices) {
        if depth == 9 {
            for (i, scale) in scale_xy.into_iter().enumerate() {
                let pivot = (low[i] + high[i]) * 0.5;
                v[i] = pivot + (v[i] - pivot) * scale;
            }
        } else {
            v[1] -= offset / 360. * v[3];
        }
        v[9] *= alpha;
    }
    Some(())
}

pub(super) fn motion(batches: &mut [Batch], elapsed: f32, game: usize) {
    // Fallback for missing banks and secondary sheets without their own movie.
    // The Skate 1 picker positions at 21 and 43 are different states.
    let end = if game == 1 { 22. } else { 19. };
    let q = (1. - elapsed / (0.016 * end)).clamp(0., 1.);
    if q == 0. {
        return;
    }
    for v in batches.iter_mut().flat_map(|b| &mut b.vertices) {
        if game == 1 {
            v[0] += 40. / 640. * q * v[3];
            v[9] *= 1. - q;
        } else {
            v[1] += 50. / 360. * q * q * v[3];
            v[9] *= 1. - q * q;
        }
    }
}

fn paper(c: &mut Canvas<'_>, [x, y, w, h]: [f32; 4]) {
    c.rect(x, y, w, h, [0.024, 0.021, 0.018, 0.91]);
    if c.assets.textures.contains_key("s1-menu-18") {
        c.paint(
            [x, y, x + w, y + h],
            [0., 0., 1., 1.],
            [1., 0.97, 0.89, 0.15],
            Some("s1-menu-18"),
        );
    }
}

pub(in crate::marker_ui) fn surface(c: &mut Canvas<'_>, rect: [f32; 4]) -> bool {
    let [x, y, w, h] = rect;
    match hud_theme::current().menu_game() {
        1 => {
            paper(c, rect);
            c.rect(x, y, w, 3., accent());
        }
        3 => {
            c.rect(x, y, w, h, [0.01, 0.04, 0.085, 0.86]);
            c.rect(x, y, w, 32., [0.035, 0.13, 0.21, 0.94]);
            c.rect(x, y + 32., w, 1., accent());
        }
        _ => return false,
    }
    true
}

pub(in crate::marker_ui) fn select(c: &mut Canvas<'_>, [x, y, w, h]: [f32; 4]) {
    if hud_theme::current().menu_game()==3 && screens::movies::specialized::glow(c,[x,y,w,h]).is_some(){return;}
    c.rect(x, y, w, h, accent());
    match hud_theme::current().menu_game() {
        1 => arrow(c, x, y + h / 2.),
        3 => c.rect(x, y, 3., h, WHITE),
        _ => {}
    }
}

pub(in crate::marker_ui) fn arrow(c: &mut Canvas<'_>, x: f32, y: f32) {
    if screens::movies::specialized::pointer(c,x,y).is_some(){return;}
    if c.assets.textures.contains_key("s1-picker-11") {
        let edge = x - 2.;
        c.paint(
            [edge - 44., y - 22., edge, y + 22.],
            [1., 1., 0., 0.],
            WHITE,
            Some("s1-picker-11"),
        );
    } else {
        c.text(">", x - 19., y - 7., 14., 18., accent());
    }
}

// core_menu mIcon labels on sprite 160. The shapes reference texture
// numbers, not the frame numbers. Unmatched PC entries get no fake icon.
fn icon(label: &str) -> Option<&'static str> {
    Some(match label.to_ascii_lowercase().as_str() {
        "replay" | "replay editor" => "s3-menu-86",
        "map" | "challenge map" => "s3-menu-88",
        "exit to desktop" | "quit" | "quit game" | "quit session" | "exit" => "s3-menu-90",
        "extras" => "s3-menu-92",
        "contacts" => "s3-menu-98",
        "trick guide" | "trick book" => "s3-menu-110",
        "settings" | "options" | "theme settings" => "s3-menu-112",
        "skate park" | "skate.park" => "s3-menu-114",
        "free skate" | "freeskate" => "s3-menu-118",
        "skate.reel" => "s3-menu-122",
        "profile" | "skate profile" => "s3-menu-124",
        "start" | "start game" => "s3-menu-128",
        "players" | "party play" => "s3-menu-130",
        "leaderboards" => "s3-menu-150",
        "music" | "music player" => "s3-menu-152",
        "continue career" | "resume career" => "s3-menu-154",
        _ => return None,
    })
}

// core_menu depth 3 is a highlight on top of the backing at depth 1.
// Do not place either when a PC-only setting has no action glyph.
fn category(c: &mut Canvas<'_>, key: &'static str, x: f32, y: f32, active: bool) {
    let Some(track) = c
        .assets
        .panel_motion
        .get("s3-menu")
        .and_then(|m| m.tracks.get(164))
    else {
        c.image(key, x - 20., y - 20., 40., 40.);
        return;
    };
    // Sprite 164 plays frames 1..10 on focus and 11..20 on blur.
    thread_local! {
        static FOCUS: std::cell::Cell<(&'static str, &'static str, std::time::Instant)> =
            std::cell::Cell::new(("", "", std::time::Instant::now()));
    }
    let i = FOCUS.with(|f| {
        let (current, previous, since) = f.get();
        if active && current != key {
            f.set((key, current, std::time::Instant::now()));
            return 0;
        }
        let tick = (since.elapsed().as_millis() / 16).min(9) as usize;
        if active {
            tick
        } else if previous == key {
            10 + tick
        } else {
            19
        }
    });
    let Some(frame) = track.frames.get(i) else {
        return;
    };
    for (depth, texture) in [(1, "s3-menu-80"), (3, "s3-menu-83"), (5, key)] {
        if let Some(e) = frame.iter().find(|e| e.depth == depth)
            && c.assets.textures.contains_key(texture)
        {
            let r = 32. * e.matrix.a;
            let alpha = (e.scale >> 24) as f32 / 255.;
            c.paint(
                [x - r, y - r, x + r, y + r],
                [0., 0., 1., 1.],
                [1., 1., 1., alpha],
                Some(texture),
            );
        }
    }
}

pub(super) fn list(
    c: &mut Canvas<'_>,
    tag: &str,
    title: &str,
    rows: &[Line],
    selected: usize,
    help: &str,
    back: bool,
    wide: bool,
    paired: bool,
    prompts: Option<&[(&str, &str)]>,
) {
    let one = hud_theme::current().menu_game() == 1;
    c.assets.package_motion.focus("picker",selected);
    let main = tag == "SKATE 2" && title == "Unlimited";
    let party = tag == "PARTY PLAY";
    let scene = one && (main || party) && screens::movies::backdrop(c, party).is_some();
    let first = c.out.len();
    // Preserve the free column for the career photo or secondary sheet.
    let card = scene && party;
    let w = if card {
        340.
    } else if wide {
        514.
    } else {
        424.
    };
    let x = if scene && main {
        318.
    } else if card {
        246.
    } else if paired || matches!(tag, "CONTACTS" | "SETTINGS") {
        56.
    } else if one {
        (1280. - w) / 2.
    } else {
        184.
    };
    let pitch = if card {
        46.
    } else if one {
        40.
    } else {
        51.
    };
    let count = rows.len().min(if card {
        6
    } else if one {
        10
    } else {
        8
    });
    let start = selected.saturating_sub(count / 2).min(rows.len() - count);
    let icons = !one
        && rows
            .iter()
            .any(|r| icon(&r.text).is_some_and(|k| c.assets.textures.contains_key(k)));
    let h = 153.
        + count as f32 * pitch
        + if help.is_empty() && tag != "SETTINGS" {
            0.
        } else {
            31.
        };
    let y = if card {
        79.
    } else if tag == "CONTACTS" {
        38.
    } else {
        (720. - h) * 0.5
    };
    let tint = accent();
    let bottom = if card { 589. } else { y + h };
    if card {
        // The mounted card already supplies its header, red player
        // area and footer. Split the live rows within that area.
        for i in 1..count {
            c.rect(
                x + 21.,
                y + 104. + pitch * i as f32,
                w - 42.,
                1.,
                [1., 1., 1., 0.22],
            );
        }
    } else if one {
        paper(c, [x, y, w, h]);
        c.rect(x, y, w, 3., tint);
        c.rect(x + 22., y + 79., w - 44., 1., [1., 1., 1., 0.34]);
    } else {
        c.rect(x, y, w, 76., [0.009, 0.036, 0.068, 0.91]);
        c.rect(x, y + 74., w, 2., tint);
        c.rect(
            x,
            y + 92. + pitch * count as f32,
            w,
            h - 92. - pitch * count as f32,
            [0.009, 0.036, 0.068, 0.89],
        );
    }
    let breadcrumb = !one && screens::movies::breadcrumb(c, tag, title, x + 20., y + 26.).is_some();
    if !breadcrumb && !card {
        c.text(tag, x + 21., y + 13., 10., w - 140., tint);
    }
    let page = format!("{:02} / {:02}", (selected + 1).min(rows.len()), rows.len());
    c.text(
        &page,
        x + w - 23. - c.measure(&page, 11.),
        y + if card { 34. } else { 13. },
        11.,
        110.,
        DIM,
    );
    let title = if one {
        title.to_uppercase()
    } else {
        title.to_owned()
    };
    let size = 28. * ((w - 47.) / c.measure(&title, 28.).max(1.)).clamp(0.6, 1.);
    if !breadcrumb {
        c.text(&title, x + 20., y + 62. - size, size, w - 40., WHITE);
    }
    for (i, row) in rows.iter().skip(start).take(count).enumerate() {
        let active = i + start == selected;
        let cy = y + (if card { 104. } else { 84. }) + pitch * (i as f32 + 0.5);
        if !row.disabled { c.hit(x, cy-pitch*0.5, w, pitch, i+start, 0x1000); }
        let left = if one {
            x + 32.
        } else if icons {
            x + 66.
        } else {
            x + 20.
        };
        let right = x + w - 19.;
        if one {
            if active {
                arrow(c, left - 5., cy);
                c.rect(
                    left,
                    cy + 16.,
                    (c.measure(&row.text, 17.) + 3.).min(w - 56.),
                    1.,
                    tint,
                );
            }
        } else {
            let fill = if active {
                [0.04, 0.33, 0.49, 0.95]
            } else {
                [0.012, 0.044, 0.077, 0.81]
            };
            let margin = if icons { 27. } else { 0. };
            let glow = active && screens::movies::attempt(c, |c|
                screens::movies::specialized::glow(c, [x+margin, cy-21., w-margin, 42.]));
            if !glow { c.rect(x + margin, cy - 21., w - margin, 42., fill); }
            if let Some(key) = icon(&row.text).filter(|k| c.assets.textures.contains_key(*k)) {
                category(c, key, x + 27., cy, active);
            }
            if active && !glow {
                c.rect(x + w - 4., cy - 21., 4., 42., tint);
            }
        }
        let color = if row.disabled {
            [0.54, 0.59, 0.61, 1.]
        } else if active && one {
            tint
        } else {
            WHITE
        };
        let size = if row.value.is_empty() { 17. } else { 15. };
        let value = if !row.value.is_empty() && active && !row.disabled {
            format!("< {} >", row.value)
        } else {
            row.value.clone()
        };
        let span = right - left;
        let vw = if value.is_empty() {
            0.
        } else {
            (c.measure(&value, 15.) + 4.).min(span * 0.51)
        };
        let lw = if vw == 0. { span } else { span - vw - 12. };
        let value_scroll = active && c.measure(&value, 15.) > vw;
        c.row_text(
            &row.text,
            left,
            cy - size * 0.5,
            size,
            lw,
            color,
            active && !value_scroll,
        );
        if vw > 0. {
            c.row_text(
                &value,
                right - vw,
                cy - 7.5,
                15.,
                vw,
                if active { color } else { DIM },
                value_scroll,
            );
        }
    }
    if !help.is_empty() {
        let size = (12. * (w - 44.) / c.measure(help, 12.).max(1.)).min(12.);
        c.text(
            help,
            x + 20.,
            bottom - if card { 111. } else { 66. },
            size,
            w - 40.,
            DIM,
        );
    }
    let action = match rows.get(selected) {
        Some(r) if r.disabled => "Unavailable",
        Some(r) if !r.value.is_empty() => "Change",
        _ => "Select",
    };
    let defaults = [("A", action), ("B", "Back")];
    screens::prompts(
        c,
        x + 20.,
        bottom - 33.,
        w - 40.,
        prompts.unwrap_or(&defaults[..if back { 2 } else { 1 }]),
    );
    if !card || screens::movies::party_card(c, first).is_none() {
        enter(c.assets, tag, title.as_str(), &mut c.out[first..]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_motion_lands_on_unmodified_layout() {
        for game in [1, 3] {
            let mut batch = Batch {
                texture: None,
                wrapped: false,
                vertices: vec![Default::default()],
            };
            batch.vertices[0][3] = 1.;
            batch.vertices[0][9] = 0.79;
            let original = batch.vertices.clone();
            motion(std::slice::from_mut(&mut batch), 1., game);
            assert_eq!(batch.vertices, original);
            motion(std::slice::from_mut(&mut batch), 0.12, game);
            let v = batch.vertices[0];
            assert!(v[9] > 0. && v[9] < 0.79);
            assert_eq!(v[0] != 0., game == 1);
            assert_eq!(v[1] != 0., game == 3);
        }
    }
}
