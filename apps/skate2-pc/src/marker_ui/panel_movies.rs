//! Panel-specific bindings for the mounted display lists. The host owns the
//! data and visibility. The movie owns the hierarchy, transforms and timing.
use super::*;
#[path="package_motion.rs"]
pub(in crate::marker_ui) mod motion;
#[path = "package_results.rs"]
pub(super) mod results;
#[path = "specialized_menus.rs"]
pub(in crate::marker_ui) mod specialized;
use skate2_core::ui::apt_timeline::{IDENTITY, concatenate};
use skate2_formats::apt::Matrix;
use std::time::Instant;
use ui::classic_motion::{Entry, Movie};

#[derive(Clone, Copy)]
struct Node<'a> {
    movie: &'a Movie,
    key: &'static str,
    id: usize,
    frame: usize,
    time: f32,
    matrix: Matrix,
    colour: ui::Colour,
}

#[cfg(test)]
thread_local! {
    static BOARD_TIME: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

// Use one clock per simultaneously visible movie. A new overlay or a change
// of game starts its own intro. Never key this on frequently changing scores.
fn elapsed(key: &'static str) -> f32 {
    #[cfg(test)]
    if matches!(key, "s1-online" | "s3-board" | "s1-board" | "s3-online-results") && let Some(time) = BOARD_TIME.get() {
        return time;
    }
    thread_local! {static CLOCKS:std::cell::RefCell<std::collections::HashMap<&'static str,(Instant,Instant)>>=Default::default();}
    CLOCKS.with(|clocks| {
        let now = Instant::now();
        let mut clocks = clocks.borrow_mut();
        let (start, last) = clocks.entry(key).or_insert((now, now));
        if now.duration_since(*last).as_millis() > 240 {
            *start = now;
        }
        *last = now;
        now.duration_since(*start).as_secs_f32()
    })
}
fn stage<'a>(a: &'a Assets, key: &'static str) -> Option<Node<'a>> {
    Some(Node {
        movie: a.panel_motion.get(key)?,
        key,
        id: 0,
        frame: 0,
        time: elapsed(key),
        matrix: IDENTITY,
        colour: ui::Colour::default(),
    })
}

impl<'a> Node<'a> {
    fn entries(self) -> Option<&'a [Entry]> {
        Some(
            self.movie
                .tracks
                .get(self.id)?
                .frames
                .get(self.frame)?
                .as_slice(),
        )
    }
    fn place(self, e: &Entry) -> Self {
        Self {
            id: e.child,
            frame: 0,
            matrix: concatenate(self.matrix, e.matrix),
            colour: self.colour.append(e.scale, e.bias),
            ..self
        }
    }
    fn at(self, depth: i32) -> Option<Self> {
        Some(self.place(self.entries()?.iter().find(|e| e.depth == depth)?))
    }
    fn path(mut self, depths: &[i32]) -> Option<Self> {
        for &d in depths {
            self = self.at(d)?;
        }
        Some(self)
    }
    fn anim(mut self, label: &str) -> Option<Self> {
        let frames = &self.movie.tracks.get(self.id)?;
        let span = frames.span(label)?;
        self.frame =
            frames.start(label)? + ((self.time * self.movie.fps) as usize).min(span.len() - 1);
        Some(self)
    }
    fn cycle(mut self) -> Self {
        if let Some(t) = self.movie.tracks.get(self.id) {
            self.frame = (self.time * self.movie.fps) as usize % t.frames.len().max(1);
        }
        self
    }
    fn shift(mut self, x: f32, y: f32) -> Self {
        self.matrix = concatenate(
            self.matrix,
            Matrix {
                tx: x,
                ty: y,
                ..IDENTITY
            },
        );
        self
    }
    fn scale(mut self, x: f32, y: f32) -> Self {
        self.matrix = concatenate(
            self.matrix,
            Matrix {
                a: x,
                d: y,
                ..IDENTITY
            },
        );
        self
    }
    fn art(self, c: &mut Canvas<'_>) {
        self.draw(c, 0, None);
    }

    // The two Skate strike sprites reveal a strip from left to right.
    // Their masks are untextured shapes, not visible red artwork.
    fn strike(self, c: &mut Canvas<'_>, mask_width: f32) -> Option<()> {
        let mask = self.at(21)?.matrix;
        let edge = mask.tx + mask.a * mask_width;
        self.at(23)?.draw(c, 0, Some(edge));
        Some(())
    }

    fn draw(self, c: &mut Canvas<'_>, level: u8, right: Option<f32>) {
        if level > 8 || self.colour.apply(WHITE)[3] <= 0.001 {
            return;
        }
        if let Some(entries) = self.entries() {
            for e in entries {
                self.place(e).draw(c, level + 1, right);
            }
            return;
        }
        let Some(shape) = self.movie.geometry.shape(self.id as i32) else {
            return;
        };
        for e in &shape.elements {
            let key = format!("{}-{}", self.key, e.texture_id);
            let texture = c.assets.textures.get(&key);
            if e.texture_id != 0 && texture.is_none() {
                continue;
            }
            let tint = self.colour.apply(e.colour);
            let vertices = e
                .positions
                .iter()
                .map(|point| {
                    let mut p = *point;
                    if let Some(edge) = right.filter(|_| self.matrix.a > 0.) {
                        p[0] = p[0]
                            .min((edge - self.matrix.tx - self.matrix.c * p[1]) / self.matrix.a);
                    }
                    let [u, v] = ui::point(e.texture_matrix, p);
                    let uv =
                        texture.map_or([0., 0.], |t| [u / t.width as f32, v / t.height as f32]);
                    ui::vertex(self.matrix, p, uv, tint, c.size, true)
                })
                .collect();
            c.out.push(Batch {
                texture: texture.map(|_| key),
                wrapped: false,
                vertices,
            });
        }
    }
    fn label(self, c: &mut Canvas<'_>, value: &str, limit: f32, tint: Option<Color>) -> Option<()> {
        self.text_run(c, value, limit, tint, false)
    }
    fn text_run(
        self,
        c: &mut Canvas<'_>,
        value: &str,
        limit: f32,
        tint: Option<Color>,
        auto: bool,
    ) -> Option<()> {
        let field = self.movie.tracks.get(self.id)?.text.as_ref()?;
        let font = c.font;
        let cap = font.metrics.mapped_glyph(72)?;
        let b = field.bounds;
        let max = if auto {
            limit.max(1.)
        } else {
            (b.right - b.left - 4.).min(limit).max(1.)
        };
        let h = field.height * 0.76;
        let width = c.measure(value, h).max(1.);
        let sy = h / cap.height;
        let sx = sy * font.scale[0] / font.scale[1]
            * crate::marker_ui::studio::type_width()
            * (max / width).min(1.);
        let left = match field.alignment {
            1 => b.right - 2. - width.min(max),
            2 => (b.left + b.right - width.min(max)) * 0.5,
            _ => b.left + 2.,
        };
        let top = b.top + 2. + (field.height - h) * 0.75;
        let colour = self
            .colour
            .apply(tint.unwrap_or_else(|| ui::rgba(field.colour).map(|v| v as f32 / 255.)));
        let units: Vec<_> = value.trim_start_matches('#').encode_utf16().collect();
        let mut vertices = Vec::new();
        for (rect, uv) in ui::glyph_quads(
            font,
            &c.assets.textures[&font.texture],
            &units,
            [sx, sy],
            [left, top - (cap.y_offset + font.metrics.ascent) * sy],
        ) {
            vertices.extend(ui::quad(self.matrix, rect, uv, colour, c.size, true));
        }
        if !vertices.is_empty() {
            c.out.push(Batch {
                texture: Some(font.texture.clone()),
                wrapped: false,
                vertices,
            });
        }
        Some(())
    }
}

// Roll back the entire panel if a different revision lacks a named clip.
// Invisible reference bounds keep the dock from cancelling slide/zoom tracks.
pub(in crate::marker_ui::studio::menus) fn attempt(
    c: &mut Canvas<'_>,
    draw: impl FnOnce(&mut Canvas<'_>) -> Option<()>,
) -> bool {
    let start = c.out.len();
    let font = c.font;
    let ok = draw(c).is_some() && c.out.len() > start;
    c.font = font;
    if !ok {
        c.out.truncate(start);
    }
    ok
}
fn bounds(c: &mut Canvas<'_>, rect: [f32; 4]) {
    c.out.push(Batch {
        texture: None,
        wrapped: false,
        vertices: ui::quad(IDENTITY, rect, [0.; 4], [0.; 4], c.size, true),
    });
}
fn style(setting: Setting) -> usize {
    hud_theme::current().index(setting)
}

pub(super) fn timer(c: &mut Canvas<'_>, value: &str) -> Option<()> {
    let film = match style(Setting::TimerStyle) {
        1 => true,
        3 => false,
        _ => return None,
    };
    let low = value
        .rsplit(':')
        .next()?
        .parse::<u32>()
        .is_ok_and(|s| s <= 5)
        && value
            .split_once(':')
            .is_none_or(|(m, _)| m.parse::<u32>() == Ok(0));
    let (root, depth) = if film {
        let root = stage(c.assets, "s1-time")?.anim("intro")?;
        bounds(c, [540., 605., 674., 670.]);
        root.at(1)?.cycle().art(c);
        classic::face(c, "studio-skatemonospaced");
        (root, 3)
    } else {
        bounds(c, [561., 605., 722., 663.]);
        classic::face(c, "studio-futuraheavy");
        (stage(c.assets, "s3-time")?.anim("hudintro")?, 1)
    };
    let mut clock = root.at(depth)?;
    if low {
        clock.time = clock.time.fract();
    }
    let field = clock
        .anim(if low { "flash" } else { "normal" })?
        .path(if film { &[1, 1] } else { &[1, 1, 1] })?;
    if !film {
        field
            .shift(1., 1.5)
            .label(c, value, 200., Some([0., 0., 0., 0.85]))?;
    }
    field.label(
        c,
        value,
        200.,
        Some(if low { [1., 0.36, 0.2, 1.] } else { WHITE }),
    )
}

// The central slot in both movies is a free-standing message. Keep long
// instructions and lists in the multi-row layout with word wrapping.
pub(super) fn message(c: &mut Canvas<'_>, rows: &[String]) -> Option<()> {
    let [text] = rows else { return None };
    if text.contains('\n') || text.chars().count() > 64 {
        return None;
    }
    let (key, depth) = match style(Setting::ChallengeStyle) {
        1 => {
            classic::face(c, "studio-tradebldstroke");
            classic::face(c, "studio-newcourierblotstroke");
            ("s1-center", 1)
        }
        3 => {
            classic::face(c, "studio-futurashadow");
            ("s3-center", 5)
        }
        _ => return None,
    };
    stage(c.assets, key)?
        .at(depth)?
        .anim("intro")?
        .path(&[1, 1, 1])?
        .label(c, text, 820., None)
}

pub(super) fn events(c: &mut Canvas<'_>, lines: &[String]) -> Option<()> {
    let film = match style(Setting::EventsStyle) {
        1 => true,
        3 => false,
        _ => return None,
    };
    let container = if film {
        let root = stage(c.assets, "s1-event")?;
        classic::face(c, "studio-tradebldstroke");
        root.at(1)?.anim("intro")?.art(c);
        root.at(3)?
    } else {
        classic::face(c, "studio-futuraheavy");
        stage(c.assets, "s3-event")?.anim("intro")?.at(1)?
    };
    for (i, text) in lines.iter().take(5).enumerate() {
        let mut row = container.at(1 + i as i32 * 2)?;
        let age = row.time;
        let frames = row.movie.tracks.get(row.id)?.span("intro")?.len();
        row.time = (age - i as f32 * 0.035).max(0.);
        let shown = row.time * row.movie.fps >= frames as f32;
        let field = row
            .anim(if shown { "shown" } else { "intro" })?
            .path(&[1, 1])?;
        if !film {
            field
                .shift(1., 1.5)
                .label(c, text, 246., Some([0., 0., 0., 0.85]))?;
        }
        field.label(c, text, 246., None)?;
    }
    Some(())
}

// Keep one score field for the two-row Spot Battle counter. Longer
// objectives retain every instruction in the native result slots.
// Turn HUD data is independent of ObjectiveHUD. Preserve the native
// current/best split even when both values are identical.
pub(super) fn turn_score(c: &mut Canvas<'_>, title: &str, now: &str, best: &str) -> Option<()> {
    match style(Setting::ChallengeStyle) {
        1 => {
            let film = stage(c.assets, "s1-goal")?.anim("introInitiate")?;
            bounds(c, [906., 516., 1186., 580.]);
            classic::face(c, "studio-tradebldstroke");
            let score = if best == "0" {
                now.to_string()
            } else {
                format!("{now} / {best}")
            };
            film.path(&[25, 1])?.label(c, &score, 272., None)?;
            classic::face(c, "studio-newcourierblotstroke");
            film.path(&[31, 1, 1])?.label(c, title, 278., None)?;
        }
        3 => {
            let primary = stage(c.assets, "s3-dpo")?
                .anim("intro")?
                .path(&[1, 23])?
                .anim("idle")?;
            bounds(c, [1010., 365., 1198., 435.]);
            primary.at(4)?.art(c);
            classic::face(c, "studio-futurashadow");
            let heading = primary.path(&[16, 1])?;
            heading.label(c, title, 168., None)?;
            let params = primary.at(21)?;
            // The exported numeric fields are single-character auto-size
            // placeholders. Right align the run, retaining each field's
            // baseline, transform and ink.
            let title_box = heading.movie.tracks.get(heading.id)?.text.as_ref()?.bounds;
            let mut right = heading.matrix.tx + (title_box.right - 2.) * heading.matrix.a;
            for (depth, value) in [(3, best), (2, " / "), (1, now)] {
                if best == "0" && depth != 1 {
                    continue;
                }
                let field = params.at(depth)?;
                let def = field.movie.tracks.get(field.id)?.text.as_ref()?;
                let width =
                    c.measure(value, def.height * 0.76)
                        .min(if best == "0" { 160. } else { 70. });
                right -= width;
                let mut field = field;
                field.matrix.tx = right;
                field.text_run(c, value, width, None, true)?;
            }
        }
        _ => return None,
    }
    Some(())
}

pub(super) fn objective(c: &mut Canvas<'_>, rows: &[String]) -> Option<()> {
    let (title, rest) = rows.split_first()?;
    let count = rest.len();
    if count > 4 {
        return None;
    }
    match style(Setting::ChallengeStyle) {
        1 => {
            let root = stage(c.assets, "s1-goal")?.anim("introInitiate")?;
            classic::face(c, "studio-tradebldstroke");
            if count == 1 && rest[0].chars().any(|ch| ch.is_ascii_digit()) {
                bounds(c, [906., 516., 1186., 580.]);
                root.path(&[25, 1])?.label(c, &rest[0], 272., Some(WHITE))?;
            } else {
                if count > 3 {
                    return None;
                }
                bounds(c, [868., 540., 1190., 578. + count as f32 * 26.]);
                for (i, value) in rest.iter().enumerate() {
                    let result = root.at(17 - i as i32 * 8)?.anim("checkbox")?;
                    result.at(3)?.art(c);
                    result.path(&[7, 1])?.label(c, value, 244., Some(WHITE))?;
                }
            }
            root.path(&[31, 1, 1])?
                .label(c, title, 278., Some(panels::highlight(1)))?;
        }
        3 => {
            // The bottom rail stays on the safe edge as the checklist grows.
            let delta = 28. * count.saturating_sub(1) as f32;
            let hud = stage(c.assets, "s3-goal")?.shift(0., -delta).anim("introCycle")?.at(1)?;
            let back = hud.at(1)?;
            bounds(c, [889., 589. - delta, 1197., 679.]);
            back.at(1)?.anim(&count.max(1).to_string())?.art(c);
            back.at(8)?.shift(0., delta).art(c);
            back.at(11)?.scale(1., 1. + delta / 32.).art(c);
            back.at(14)?.anim("title")?.art(c);
            classic::face(c, "studio-futuraheavy");
            for d in [1, 2] {
                hud.path(&[60, d])?.label(c, title, 192., None)?;
            }
            for (i, text) in rest.iter().enumerate() {
                let row = hud.path(&[16, 1 + i as i32 * 13])?.anim("normal")?;
                row.at(8)?.art(c);
                classic::face(c, "studio-futuraglow");
                row.path(&[1, 1])?
                    .label(c, text, 244., Some([0., 0., 0., 0.9]))?;
                classic::face(c, "studio-futuraheavy");
                row.path(&[3, 1])?.label(c, text, 244., None)?;
            }
        }
        _ => return None,
    }
    Some(())
}

// Nine-slice instance on the S3 standings. The authored 80x80 clip has
// 32px corners and 16px center tiles. Resize the middle and keep each
// reflected edge's own texture transform.
fn board_glass(c: &mut Canvas<'_>, frame: Node<'_>, w: f32, h: f32) -> Option<()> {
    let sx = (w - 64.) / 16.;
    let sy = (h - 64.) / 16.;
    for (d, dx, dy, x, y) in [
        (1, 0., 0., 1., 1.),
        (3, 8. * (sx - 1.), 0., sx, 1.),
        (5, 8. * (sx - 1.), 8. * (sy - 1.), sx, sy),
        (7, w - 80., 0., 1., 1.),
        (9, w - 80., h - 80., 1., 1.),
        (11, 0., h - 80., 1., 1.),
        (13, 8. * (sx - 1.), h - 80., sx, 1.),
        (15, 0., 8. * (sy - 1.), 1., sy),
        (17, w - 80., 8. * (sy - 1.), 1., sy),
    ] {
        frame.shift(dx, dy).at(d)?.scale(x, y).art(c);
    }
    Some(())
}

// mcLG_SkateAnimation lives in stage space. Docking it with the player
// strips would drag the entire scoreboard across the screen on every letter.
pub(in crate::marker_ui) fn penalty_overlay(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::hud_leaderboard_movie::LeaderboardMovie,
) -> RenderResult<()> {
    if style(Setting::ChallengeStyle) != 1 || !movie.root.visible || movie.shows_skate3_letters() {
        return Ok(());
    }
    let Some((_, n, start)) = movie.penalty else {
        return Ok(());
    };
    let Some(bank) = a.panel_motion.get("s1-skate") else {
        return Ok(());
    };
    let age = start.elapsed().as_secs_f32();
    if !(1..=5).contains(&n) {
        return Ok(());
    }
    let mut c = canvas(a, size, out)?;
    attempt(&mut c, |c| {
        let mut burst = stage(a, "s1-skate")?.at(113)?;
        if age * bank.fps >= bank.tracks.get(burst.id)?.span("skate")?.len() as f32 {
            return None;
        }
        burst.time = age;
        let burst = burst.anim("skate")?;
        for e in burst.entries()? {
            // E,T,A,K,S occupy odd depths 11..19 in reverse order.
            // Only show letters earned so far. Keep the authored ink layers.
            if e.depth < 11 || (21 - 2 * n as i32..=19).contains(&e.depth) {
                burst.place(e).art(c);
            }
        }
        if n == 5 {
            burst.strike(c, 518.)?;
        }
        Some(())
    });
    Ok(())
}

/// The freeskate HUD uses the small player-number tile from onlinehud.
/// Register that tile beside the name rather than drawing the contest table.
pub(super) fn player_tile(c: &mut Canvas<'_>, slot: u8, x: f32, y: f32) -> Option<()> {
    let mut tile = stage(c.assets, "s1-online")?.at(1)?.anim("1player")?
        .at(1)?.anim("intro")?.at(113)?.anim("online")?.at(7)?;
    tile.matrix.tx = x;
    // The badge is registered at its vertical midpoint. The roster
    // supplies the top edge, and advances by 25 units per row.
    tile.matrix.ty = y + 12.5;
    tile.matrix.d *= 0.9;
    tile.anim(&format!("p{}", slot % 8 + 1))?.art(c);
    Some(())
}

pub(super) fn board(
    c: &mut Canvas<'_>,
    movie: &ui::hud_leaderboard_movie::LeaderboardMovie,
) -> Option<()> {
    let rows = &movie.studio_rows;
    let lobby = movie.lobby();
    let count = if lobby { movie.members.len() } else { rows.len() };
    if !(1..=8).contains(&count) {
        return None;
    }
    let skate = rows.iter().any(|row| row.letters.is_some());
    match if lobby { hud_theme::current().lobby_style() } else { style(Setting::ChallengeStyle) } {
        1 if skate && (2..=4).contains(&count) => {
            let root = stage(c.assets, "s1-skate")?.anim(&format!("intro{count}"))?;
            classic::face(c, "studio-tradebldstroke");
            let y = if count == 2 {
                609.
            } else if count == 3 {
                579.
            } else {
                549.
            };
            bounds(c, [875., y - 30., 1240., y + 30. * count as f32]);
            let title = root.at(139)?;
            classic::label(
                c,
                &movie.studio_title,
                [
                    title.matrix.tx - 70.,
                    y - 23. + title.matrix.ty - 521.,
                    17. * title.matrix.d,
                    300.,
                ],
                title.colour.apply(panels::highlight(1)),
            );
            for (i, row) in rows.iter().enumerate() {
                let mut line = root.at(85 - i as i32 * 28)?;
                let n = row.letters.unwrap_or(0).min(5);
                // Row labels wait while sprite 77 plays on stage. An existing
                // penalty should already be settled when the panel reopens.
                if n > 0 {
                    line.time = movie
                        .penalty
                        .filter(|(p, count, _)| *p == row.player && *count == n)
                        .map_or(f32::MAX, |(_, _, t)| t.elapsed().as_secs_f32());
                    line =
                        line.anim(["", "letterS", "letterK", "letterA", "letterT", "letterE"][n])?;
                }
                for d in [1, 3, 9] {
                    line.at(d)?.art(c);
                }
                if row.active {
                    line.at(5)?.art(c);
                }
                line.at(7)?
                    .anim(if row.active { "leader" } else { "follower" })?
                    .path(&[1, 1])?
                    .label(c, &row.name, 180., Some(WHITE))?;
                for k in 0..n {
                    let letter = line.at(11 + 2 * k as i32)?;
                    // Unawarded glyphs are parked off the right of the stage.
                    if letter.matrix.tx < line.matrix.tx + 300. * line.matrix.a {
                        letter.art(c);
                    }
                }
                if n == 5 {
                    line.strike(c, 2.)?;
                }
            }
        }
        1 if !skate => {
            let root = stage(c.assets, "s1-online")?;
            let players = if count == 1 {
                "1player".to_string()
            } else {
                format!("{count}players")
            };
            let base = root.at(1)?.anim(&players)?.at(1)?;
            let table = base.anim("intro")?;
            bounds(
                c,
                [
                    base.matrix.tx - 166.,
                    base.matrix.ty - 120.,
                    base.matrix.tx + 145.,
                    base.matrix.ty - 67. + 25. * (count - 1) as f32,
                ],
            );
            classic::face(c, "studio-tradebldstroke");
            table.path(&[131, 1])?.label(
                c,
                &movie.studio_title,
                190.,
                Some(panels::highlight(1)),
            )?;
            for (i, row) in rows.iter().enumerate() {
                let line = table.at(113 - i as i32 * 16)?.anim("online")?;
                for d in [1, 3, 5] {
                    line.at(d)?.art(c);
                }
                line.at(7)?.anim(&format!("p{}", row.player + 1))?.art(c);
                // The turn pointer follows the skater in control. The
                // name colour identifies the highlighted player independently.
                if row.active {
                    table.at(129)?.shift(0., 25. * i as f32).art(c);
                }
                let color = Some(if row.highlight {
                    panels::highlight(1)
                } else {
                    WHITE
                });
                line.path(&[9, 1])?.label(c, &row.name, 148., color)?;
                line.path(&[11, 1])?.label(c, &row.score, 77., color)?;
                line.path(&[13, 1])?
                    .label(c, &row.rank.to_string(), 26., color)?;
            }
        }
        3 => {
            let table = stage(c.assets, "s3-board")?
                .anim("intro")?
                .at(1)?
                .anim("none")?;
            // mVariant keeps its allocated row only for named contests.
            let variant = if lobby {
                movie.members.first().map(|p| p.variant).filter(|s| !s.is_empty())
            } else { None }.or_else(|| movie.studio_variant.as_deref().filter(|s| !s.is_empty()));
            let gap = if variant.is_some() { 24. } else { 0. };
            let h = 54. + gap + 24. * count as f32;
            classic::face(c, "studio-futuraheavy");
            // Layout 11 omits scores and numeric ranks. Size the glass around
            // the longest label instead of reserving a match score column.
            let w = if lobby {
                let min = (c.measure(&movie.studio_title, 16.72) + 36.)
                    .max(c.measure(variant.unwrap_or_default(), 13.68) + 36.);
                movie.members.iter().fold(min, |w, p| w.max(c.measure(&p.name, 14.) + 95.))
                    .clamp(174., 284.)
            } else { 284. };
            bounds(c, [889., 360., 900. + w, 360. + h]);
            board_glass(c, table.at(1)?, w, h)?;
            for d in [1, 2] {
                table
                    .shift(16., 0.)
                    .path(&[98, d])?
                    .label(c, &movie.studio_title, w - 26., None)?;
            }
            if let Some(variant) = variant {
                let band = table.at(93)?;
                band.at(1)?.scale((w - 16.) / 16., 1.).art(c);
                for d in [3, 4] {
                    band.shift(16., 0.).at(d)?.label(c, variant, w - 36., None)?;
                }
            }
            for i in 0..count {
                // S3CE layout 11 keeps the host marker independent of the
                // local highlight. The city movie may have truncated its rows.
                let (focus, arrow, slot, label) = if lobby {
                    let p = &movie.members[i];
                    (p.local, p.host, i32::from(p.slot % 8), p.name.as_str())
                } else {
                    let row = &rows[i];
                    // In a match the moving arrow is a turn indicator.
                    (row.highlight, row.active, row.player, row.name.as_str())
                };
                let base = table.shift(0., gap - 24.);
                let line = base.at(109 + i as i32 * 16)?;
                let under = base.at(77 + i as i32 * 2)?;
                let ink = if focus { DARK } else { WHITE };
                let backer = if !focus {
                    "normal"
                } else if i == 0 {
                    "top"
                } else {
                    "bot"
                };
                let mut under = under.anim(backer)?.scale((w - 26.) / 24., 1.);
                under.colour = under
                    .colour
                    .append(if focus { 0xe0ffffff } else { 0x68ffffff }, 0);
                under.art(c);
                line.at(1)?.anim(&slot.to_string())?.art(c);
                if arrow {
                    line.path(&[5, 1])?.cycle().art(c);
                }
                if lobby {
                    line.at(7)?.text_run(c, label, w - 95., Some(ink), true)?;
                    let field = line.at(7)?.matrix;
                    c.text(movie.members[i].client, field.tx + w - 84., field.ty + 5., 10., 42., ink);
                    continue;
                }
                let row = &rows[i];
                line.at(7)?.label(c, label, 102., Some(ink))?;
                let rank = row.rank.to_string();
                classic::face(c, "studio-futuraglow");
                line.path(&[8, 1])?.label(c, &rank, 24., None)?;
                classic::face(c, "studio-futuraheavy");
                line.path(&[8, 2])?.label(c, &rank, 24., None)?;
                if let Some(n) = row.letters {
                    line.at(12)?.anim(&n.min(5).to_string())?.art(c);
                } else {
                    line.at(11)?.label(c, &row.score, 84., Some(ink))?;
                }
            }
        }
        _ => return None,
    }
    Some(())
}

pub(super) fn history(
    c: &mut Canvas<'_>,
    title: Option<&str>,
    target: Option<&str>,
    attempt: Option<&str>,
    heading: &str,
    tricks: &[String],
    gestures: [Option<&ui::Clip>; 2],
) -> Option<()> {
    let film = match style(Setting::ChallengeStyle) {
        1 => true,
        3 => false,
        _ => return None,
    };
    let root = stage(c.assets, if film { "s1-abd" } else { "s3-abd" })?;
    if tricks.len() > 5 {
        return None;
    }
    classic::face(
        c,
        if film {
            "studio-tradebldstroke"
        } else {
            "studio-futuraheavy"
        },
    );
    if !tricks.is_empty() {
        let count = format!("{}tricks", tricks.len());
        let list = if film {
            root.at(1)?
        } else {
            root.at(1)?.anim("low")?.at(1)?
        }
        .anim(&count)?;
        for e in list.entries()? {
            // Depth 2 in skatetrick is a cyan authoring mask, not art.
            // Keep the ink backing and omit its masked transition layer.
            if (film && e.depth == 1) || (!film && e.depth <= 5) {
                list.place(e).art(c);
            }
        }
        list.path(if film { &[15, 1] } else { &[16, 1] })?.label(
            c,
            heading,
            258.,
            Some(panels::highlight(if film { 1 } else { 3 })),
        )?;
        for (i, name) in tricks.iter().enumerate() {
            let d = (if film { 13 } else { 14 }) - 2 * i as i32;
            let field = if film {
                list.at(d)?.anim("small")?.path(&[1, 1])?
            } else {
                list.path(&[d, 1])?
            };
            field.label(c, name, 240., Some(WHITE))?;
        }
    }
    if let Some(text) = title {
        root.path(if film { &[17, 2] } else { &[13, 1] })?.label(
            c,
            text,
            280.,
            Some(panels::highlight(if film { 1 } else { 3 })),
        )?;
    }
    for (v, d, gesture) in [
        (target, if film { 20 } else { 8 }, gestures[0]),
        (attempt, if film { 42 } else { 3 }, gestures[1]),
    ] {
        if v.is_some() || gesture.is_some() {
            let text = v.unwrap_or_default();
            let row = root.at(d)?.anim("intro")?;
            if film {
                if let Some(bg) = row.at(1) {
                    bg.art(c);
                }
                row.path(&[19, 1])?.label(c, text, 310., Some(WHITE))?;
            } else {
                let field = row.path(&[1, 2])?;
                classic::face(c, "studio-futuraglow");
                field.label(c, text, 310., Some([0., 0., 0., 0.9]))?;
                classic::face(c, "studio-futuraheavy");
                field.label(c, text, 310., Some(WHITE))?;
            }
            if let Some(item) = gesture {
                let socket = row.entries()?.iter().find(|e| e.gesture)
                    .map(|e| row.place(e))
                    .unwrap_or_else(|| row.shift(31., 38.).scale(0.9, 0.9));
                gameplay::flick(c, item, socket.matrix, socket.colour).ok()?;
            }
        }
    }
    Some(())
}

pub(super) fn phone(c: &mut Canvas<'_>, rows: &[(&str, &str, bool)]) -> Option<()> {
    if style(Setting::PhoneStyle) != 3 || !(2..=6).contains(&rows.len()) {
        return None;
    }
    let menu = stage(c.assets, "s3-phone")?
        .anim("hudintro")?
        .at(1)?
        .anim("maximized")?
        .at(1)?
        .anim(&rows.len().to_string())?;
    classic::face(c, "studio-futuraheavy");
    // The movie only has the button rail; labels sit outside it.
    menu.at(6)?.art(c);
    for (i, &(button, label, enabled)) in rows.iter().enumerate() {
        let (x, y) = (
            menu.at(17 - i as i32 * 2)?.matrix.tx,
            menu.at(17 - i as i32 * 2)?.matrix.ty,
        );
        let color = if enabled { WHITE } else { DIM };
        c.prompt(button, x - 9., y - 6., color);
        let field = menu.path(&[29 - i as i32 * 2, 1])?;
        let text = localized(c.assets, label);
        // Both passes must share advances, including the space glyph.
        field
            .shift(1., 1.5)
            .label(c, &text, 276., Some([0., 0., 0., 0.92]))?;
        field.label(c, &text, 276., Some(color))?;
    }
    Some(())
}

// The native controller owns the song queue and lifetime. Bind the full
// metadata before Skate 2 shortens its labels to fit its own card.
pub(in crate::marker_ui) fn now_playing(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    fields: &[String; 3],
    elapsed: f32,
    exit: Option<f32>,
) -> bool {
    let game = hud_theme::current().menu_game();
    let key = match game {
        1 => "s1-song",
        3 => "s3-song",
        _ => return false,
    };
    let Ok(mut c) = canvas(assets, size, out) else { return false };
    attempt(&mut c, |c| {
        let mut root = stage(c.assets, key)?;
        root.time = exit.unwrap_or(elapsed);
        let root = root.anim(if exit.is_some() { "outro" } else { "intro" })?;
        if game == 1 {
            let card = root.at(2)?;
            card.at(1)?.art(c);
            root.at(11)?.art(c);
            classic::face(c, "studio-tradebld");
            for (depth, text) in (4..=6).zip(fields) {
                card.at(depth)?.label(c, text, 207., None)?;
            }
        } else {
            let card = root.at(1)?;
            card.art(c);
            classic::face(c, "studio-futuraheavy");
            for (depth, text) in (24..=26).zip(fields) {
                let line = card.at(depth)?;
                line.shift(1., 1.5).label(c, text, 239., Some([0., 0., 0., 0.94]))?;
                line.label(c, text, 239., Some(WHITE))?;
            }
            card.at(27)?.label(c, "TRAX", 68., None)?;
        }
        Some(())
    })
}

// Skate 1 has an action overlay with two D-pad slots rather than a six
// command phone. Repeat the paired strips for the extra Unlimited commands.
// The song card has its own circular stamp and three authored text tracks.
pub(super) fn song(c: &mut Canvas<'_>, track: &str, fields: &[(&str, String)]) -> Option<()> {
    let root = stage(c.assets, "s1-song")?.anim("intro")?;
    let card = root.at(2)?;
    bounds(c, [95., 550., 459., 679.]);
    card.at(1)?.art(c);
    root.at(11)?.art(c);
    classic::face(c, "studio-tradebld");
    let (artist, song) = track.split_once(" - ").unwrap_or((track, ""));
    card.at(4)?.label(c, artist, 207., None)?;
    card.at(5)?.label(c, song, 207., None)?;
    card.at(6)?
        .label(c, &ui::native_hud::stats_line(fields), 207., None)
}

pub(super) fn action(c: &mut Canvas<'_>, rows: &[(&str, &str, bool)]) -> Option<()> {
    if style(Setting::PhoneStyle) != 1 {
        return None;
    }
    let overlay = stage(c.assets, "s1-action")?.at(1)?;
    let sheet = overlay.at(1)?.anim("two")?;
    classic::face(c, "studio-tradebld");
    // One marker sheet, including the left-hand spine. Unlimited commands
    // use the separate LB paper label, not another pair of marker sheets.
    let extra = rows.len().saturating_sub(2);
    let paper = overlay.at(29)?.anim("lb_intro")?.at(1)?;
    let pitch = sheet.at(27)?.matrix.ty - sheet.at(25)?.matrix.ty;
    // Register the 256px command slips to the marker sheet. Keep the
    // spine above all the slips and the button prompts above the spine.
    let slip = |i: usize| {
        let mut s = paper;
        s.matrix = sheet
            .shift(123., 92. + pitch * i as f32)
            .scale(1.375, 1.)
            .matrix;
        s
    };
    for i in (1..=extra).rev() {
        for depth in [3, 5] {
            slip(i).at(depth)?.art(c);
        }
    }
    for depth in [1, 3, 5] {
        sheet.at(depth)?.art(c);
    }
    let stretch = pitch * extra as f32 / 144.;
    sheet
        .at(18)?
        .shift(0., 90. * stretch)
        .scale(1., 1. + stretch)
        .art(c);
    for (i, &(key, label, on)) in rows.iter().enumerate() {
        let color = if on { DARK } else { [0.30, 0.31, 0.32, 0.82] };
        let button = if i == 0 {
            sheet.at(25)?
        } else {
            sheet.at(27)?.shift(0., pitch * (i - 1) as f32)
        };
        let text = if i < 2 {
            sheet.at(if i == 0 { 24 } else { 23 })?
        } else {
            let mut label = slip(i - 1).path(&[7, 1])?;
            label.matrix = sheet
                .at(23)?
                .shift(0., pitch * (i - 1) as f32)
                .scale(20. / 24., 20. / 24.)
                .matrix;
            label
        };
        let (x, y) = (button.matrix.tx - 9., button.matrix.ty - 6.);
        if style(Setting::Symbols) != 5 || !c.game_prompt(5, key, x, y, color, 1.45) {
            c.prompt(key, x, y, color);
        }
        text.label(c, &localized(c.assets, label), 232., Some(color))?;
    }
    Some(())
}

// Menu artwork is separate from the list, so scrolling and changing
// selection never restart the scene. Leave the preview column unobstructed.
pub(in crate::marker_ui::studio::menus) fn backdrop(c: &mut Canvas<'_>, party: bool) -> Option<()> {
    let start = c.out.len();
    if party {
        let mut root = stage(c.assets, "s1-party")?;
        if let Some((_,t))=c.assets.package_motion.open(c.assets, root.key,"from_menu"){root.time=t;}
        let root=root.anim("from_menu")?;
        for d in [1, 6, 14, 17, 19, 22, 25, 27, 31] {
            if let Some(layer) = root.at(d) {
                let first=c.out.len();
                layer.art(c);
                c.assets.package_motion.save(root.key,d,&c.out[first..]);
            }
        }
    } else {
        let root = stage(c.assets, "s1-main")?.anim("from_mainintro")?;
        for depth in [27, 42, 50] {
            if let Some(layer) = root.at(depth) {
                layer.cycle().art(c);
            }
        }
    }
    (c.out.len() > start).then_some(())
}

// Carry the live rows on mcBackground. In the last frame of from_menu
// its origin is (225, 208). Convert the offset in NDC back to movie space
// before applying the frame's rotation, scale and translation.
pub(in crate::marker_ui::studio::menus) fn party_card(
    c: &mut Canvas<'_>,
    first: usize,
) -> Option<()> {
    let mut root=stage(c.assets,"s1-party")?;
    if let Some((_,t))=c.assets.package_motion.open(c.assets, root.key,"from_menu"){root.time=t;}
    let card=root.anim("from_menu")?.at(27)?;
    let rest=Node{time:f32::MAX,..root}.anim("from_menu")?.at(27)?;
    motion::transform(&mut c.out[first..],c.size,card.matrix,rest.matrix,card.colour.apply(WHITE)[3]);
    c.assets.package_motion.save(root.key,27,&c.out[first..]);
    Some(())
}

pub(in crate::marker_ui::studio::menus) fn breadcrumb(
    c: &mut Canvas<'_>,
    mode: &str,
    title: &str,
    x: f32,
    y: f32,
) -> Option<()> {
    let age=c.assets.package_motion.age("category",None);
    // The core_menu hub carries this label at depth 43. Use its held
    // position here so the root entrance is applied exactly once.
    let mut root=stage(c.assets,"s3-menu")?;
    if age!=f32::MAX {root.time=f32::MAX;}
    let root=root.anim("animatein")?;
    let mut bar = root.at(43)?;
    bar.matrix.tx = x;
    bar.matrix.ty += y - 131.;
    // Both text boxes are auto-sized in core_menu. Keep the arrow
    // between them and let the subcolumn bounce on entry.
    bar.time = if age==f32::MAX {root.time} else {age};
    let bar = bar.anim("bounce")?;
    let mode = if mode.eq_ignore_ascii_case(title) {
        "UNLIMITED"
    } else {
        mode
    };
    let width = c.measure(mode, 16.72).min(155.);
    bar.path(&[4, 1])?
        .text_run(c, mode, width, Some(DIM), true)?;
    bar.shift(width - 75., 0.).at(6)?.art(c);
    bar.shift(width - 75., 0.)
        .path(&[1, 1])?
        .text_run(c, title, 340. - width, Some(WHITE), true)
}

// The first game has a dedicated player handoff. Its paper changes colour
// by player, independently of the assigned physical controller.
pub(super) fn handoff(c: &mut Canvas<'_>, v: &skate2_core::PressADialog) -> Option<()> {
    let name = v.name.trim_start_matches('#');
    let round = format!("Round {}", v.round);
    let pad = format!("Controller {}", v.controller + 1);
    match hud_theme::current().menu_game() {
        1 => {
            let root = stage(c.assets, "s1-turn")?.anim("intro")?;
            root.at(1)?
                .anim(&format!("p{}", v.player_turn.clamp(1, 4)))?
                .art(c);
            root.at(4)?.art(c);
            classic::face(c, "studio-newcourierblot");
            root.path(&[9, 1])?.label(c, &round, 316., None)?;
            classic::face(c, "studio-tradebld");
            let turn = root.path(&[7, 1])?;
            // Clear the slanted bottom edge of the round strip.
            let text = turn.at(1)?.shift(0., 15.);
            text.label(c, name, 295., Some(WHITE))?;
            text.shift(0., 28.).label(c, &pad, 295., None)?;
            let button = turn.at(2)?;
            c.prompt("A", button.matrix.tx - 10., button.matrix.ty - 6., WHITE);
            turn.at(4)?.label(c, "Continue", 154., None)?;
        }
        3 => {
            // No Party Play movie in the third game. Use sk8popup's
            // expanding frame and keep its button row separate.
            popup_frame(c, 250., 220.)?;
            centered(c, &round, 275., 16., 466., accent());
            centered(c, name, 310., 30., 466., WHITE);
            centered(c, &pad, 360., 16., 466., DIM);
            prompts(c, 580., 417., 170., &[("A", "Continue")]);
        }
        _ => return None,
    }
    Some(())
}

fn centered(c: &mut Canvas<'_>, s: &str, y: f32, h: f32, width: f32, ink: Color) {
    let x = 640. - c.measure(s, h).min(width) / 2.;
    c.text(s, x, y, h, width, ink);
}

fn popup_frame(c: &mut Canvas<'_>, y: f32, height: f32) -> Option<(&'static str,usize)> {
    let game = hud_theme::current().menu_game();
    let key = match game {
        1 => "s1-popup",
        3 => "s3-popup",
        _ => return None,
    };
    let mut root = stage(c.assets,key)?;
    if let Some((_,time))=c.assets.package_motion.open(c.assets, key,"intro"){root.time=time;}
    let root = root.anim("intro")?;
    let panel = root.at(3)?;
    let first=c.out.len();
    root.at(1)?.art(c);
    c.assets.package_motion.save(key,1,&c.out[first..]);
    let first=c.out.len();
    if game == 1 {
        // mcPanel_Bottom shares 192 px of transparent overlap with the cap.
        let panel = panel.shift(0., y - panel.matrix.ty);
        panel.at(1)?.art(c);
        panel.shift(0., height - 256.).path(&[2, 1])?.art(c);
    } else {
        for (depth, edge) in [(21, y), (1, y + height)] {
            let border = panel.at(depth)?;
            border
                .shift(0., edge - border.matrix.ty)
                .scale(1.42, 1.)
                .art(c);
        }
    }
    Some((key,first))
}

pub(super) fn modal(
    c: &mut Canvas<'_>,
    title: &str,
    lines: &[String],
    options: &[impl AsRef<str>],
    selected: usize,
    buttons: &[(&str, &str)],
) -> Option<()> {
    let film = hud_theme::current().menu_game() == 1;
    let count = options.len().min(7);
    let start = selected.saturating_sub(3).min(options.len() - count);
    let pitch = ((450. - count as f32 * 34.) / lines.len().max(1) as f32).min(23.);
    let h = (154. + pitch * lines.len() as f32 + 34. * count as f32).max(256.);
    let y = 360. - h * 0.5;
    let (key,first)=popup_frame(c, y, h)?;
    c.assets.package_motion.focus("picker",selected);
    if film {
        classic::face(c, "studio-newcourierblotstroke");
    }
    centered(
        c,
        title,
        y + 15.,
        24.,
        500.,
        if film { accent() } else { WHITE },
    );
    classic::face(
        c,
        if film {
            "studio-tradebld"
        } else {
            "studio-futurashadow"
        },
    );
    let mut top = y + 64.;
    for line in lines {
        centered(c, line, top, pitch * 0.73, 510., WHITE);
        top += pitch;
    }
    top += 12.;
    for (i, item) in options.iter().enumerate().skip(start).take(count) {
        let text = localized(c.assets, item.as_ref());
        if film {
            let x = 640. - c.measure(&text, 18.).min(416.) / 2.;
            if i == selected {
                super::super::packages::arrow(c, x - 4., top + 10.);
            }
            c.text(
                &text,
                x,
                top,
                18.,
                416.,
                if i == selected { accent() } else { WHITE },
            );
        } else {
            if i == selected {
                super::super::packages::select(c, [401., top - 7., 478., 31.]);
            }
            centered(
                c,
                &text,
                top,
                16.,
                450.,
                if i == selected { DARK } else { WHITE },
            );
        }
        top += 34.;
    }
    prompts(
        c,
        640. - 74. * buttons.len() as f32,
        y + h - 35.,
        148. * buttons.len() as f32,
        buttons,
    );
    c.assets.package_motion.save(key,3,&c.out[first..]);
    Some(())
}

// The results list is an external component of endchallengeoptions.
// Keep its live rows and bindings while using the movie for presentation.
// mcMiddleInfo overshoots at 210% while the external leaderboard
// remains at normal size. Reserve the full table before the prompt strip.
fn film_table(top: f32, scale: f32, count: usize) -> (f32, f32, f32) {
    let pitch = (142. / count as f32).min(37.);
    let y = top + 72. * scale;
    let footer = 537_f32.max(y + 54. + pitch * count as f32);
    (y, pitch, footer)
}

pub(super) fn standings(
    c: &mut Canvas<'_>,
    tag: &str,
    title: &str,
    heads: &[String],
    rows: &[Vec<String>],
    highlight: i32,
    buttons: &[(&str, &str)],
) -> Option<()> {
    if rows.is_empty() || rows.len() > 8 || heads.len() > 4 {
        return None;
    }
    let first = c.out.len();
    let (x, y, width, pitch, footer, transition) = match hud_theme::current().menu_game() {
        1 => {
            let root = stage(c.assets, "s1-results")?.anim("intro")?;
            // The first depth is the authored fade behind the paper. The
            // host can hold its white transition until the dialog closes.
            root.at(1)?.art(c);
            let middle = root.at(26)?;
            let m = middle.matrix;
            let (y, pitch, footer) = film_table(m.ty, m.d, rows.len());
            let sheet = root.at(3)?;
            let lift = (m.ty - 64. * m.d - sheet.matrix.ty - 58.).min(0.);
            // mcWhite_main and the splatters sit alongside the title in
            // the root. Move the entire header in stage coordinates so the
            // black letters never separate from their white ink backing.
            let header = root.shift(0., lift);
            let sheet = header.at(3)?;
            let before = c.out.len();
            sheet.art(c);
            let mounted_sheet = before < c.out.len();
            if !mounted_sheet {
                c.rect(
                    sheet.matrix.tx,
                    sheet.matrix.ty - 63.,
                    476.,
                    114.,
                    [0.95, 0.92, 0.83, 0.96],
                );
            }
            let before_ink = c.out.len();
            for d in (8..=22).step_by(2) {
                if let Some(ink) = header.at(d) {
                    ink.art(c);
                }
            }
            classic::face(c, "studio-newcourierblot");
            let tint = (before_ink == c.out.len() && mounted_sheet).then_some(WHITE);
            header.path(&[24, 1])?.label(c, tag, 366., tint)?;
            let paper = root.at(36)?;
            paper.at(1)?.art(c);
            paper.at(8)?.art(c);
            let before = c.out.len();
            middle.at(1)?.art(c);
            // Some banks supply the timeline without its tiled backing.
            // Keep the backing and the score table on mcMiddleInfo as it
            // slides in from below at 210% and settles at (415, 283).
            if before == c.out.len() {
                super::super::packages::surface(
                    c,
                    [m.tx - 13. * m.a, m.ty - 49. * m.d, 482. * m.a, 104. * m.d],
                );
            }
            classic::face(c, "studio-newcourierblotstroke");
            middle.path(&[5, 1])?.label(c, title, 324., None)?;
            classic::face(c, "studio-tradebld");
            (402., y, 482., pitch, footer, None)
        }
        3 => {
            let root = stage(c.assets, "s3-results")?.anim("intro")?.at(1)?;
            let anchor = root.at(52)?;
            let x = (anchor.matrix.tx - root.matrix.tx) / root.matrix.a;
            let y = (anchor.matrix.ty - root.matrix.ty) / root.matrix.d;
            let width = 536.;
            // mResults is inset 16 px from the 568 px panel.
            let frame = stage(c.assets, "s3-board")?.at(1)?.at(1)?;
            let mut frame = frame;
            frame.matrix = IDENTITY;
            frame.matrix.tx = x - 16.;
            frame.matrix.ty = y - 16.;
            // The host can still be showing a white end-of-round flash.
            // Keep a dark inset behind the translucent glass until it clears.
            c.rect(
                x - 10.,
                y - 10.,
                width + 20.,
                164. + 39. * rows.len() as f32,
                [0.006, 0.022, 0.049, 0.86],
            );
            board_glass(c, frame, width + 32., 176. + 39. * rows.len() as f32)?;
            classic::face(c, "studio-futurashadow");
            c.text(tag, x, y, 14., width, accent());
            c.text(title, x, y + 24., 26., width, WHITE);
            (
                x,
                y + 70.,
                width,
                39.,
                y + 119. + rows.len() as f32 * 39.,
                Some(root),
            )
        }
        _ => return None,
    };
    let film = transition.is_none();
    let label = |c: &mut Canvas<'_>, row: &[String], top: f32, h: f32, colour| {
        let stops = if row.len() == 3 {
            [0., 0.16, 0.68, 1., 1.]
        } else {
            [0., 0.15, 0.54, 0.77, 1.]
        };
        for (i, value) in row.iter().take(4).enumerate() {
            let left = stops[i] * width + 9.;
            let right = if i + 1 == row.len() {
                width
            } else {
                stops[i + 1] * width
            };
            c.text(value, x + left, top, h, right - left - 7., colour);
        }
    };
    if film {
        c.rect(
            x,
            y - 7.,
            width,
            38. + rows.len() as f32 * pitch,
            [0., 0., 0., 0.78],
        );
    }
    label(c, heads, y, 13., accent());
    for (i, row) in rows.iter().enumerate() {
        let active = i as i32 == highlight;
        let top = y + 24. + i as f32 * pitch;
        if active {
            super::super::packages::select(c, [x, top, width, pitch - 2.]);
        } else {
            c.rect(x, top, width, pitch - 2., [0., 0., 0., 0.35]);
        }
        let height = (pitch - 6.).min(17.);
        label(
            c,
            row,
            top + (pitch - height) * 0.5,
            height,
            if active { DARK } else { WHITE },
        );
    }
    if film {
        // Preserve the live controls even while the paper is flying in.
        c.rect(x, footer - 11., width, 38., [0., 0., 0., 0.86]);
    }
    prompts(c, x + 8., footer, width - 16., buttons);
    if let Some(root) = transition {
        for v in c.out[first..].iter_mut().flat_map(|b| &mut b.vertices) {
            v[0] *= root.matrix.a;
            v[1] *= root.matrix.d;
            v[9] *= root.colour.apply(WHITE)[3];
        }
    }
    Some(())
}

pub(super) fn meat(c: &mut Canvas<'_>, score: &str) -> Option<()> {
    if style(Setting::MeatStyle) != 3 {
        return None;
    }
    let root = stage(c.assets, "s3-hom")?.anim("intro")?;
    let badge = root.at(1)?.anim("startanim")?;
    bounds(c, [60., 535., 360., 672.]);
    badge.at(1)?.anim("normal")?.art(c);
    classic::face(c, "studio-futuraheavy");
    badge.at(15)?.label(
        c,
        &c.assets
            .localize("ID_MISSION_TEMPLATE_HALLOFMEAT_TITLE")
            .unwrap_or_else(|_| "Hall of Meat".into()),
        196.,
        Some(WHITE),
    )?;
    badge.path(&[13, 1])?.label(c, score, 272., Some(WHITE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires SKATE1_GAME_ROOT"]
    fn mounted_online_players_has_eight_name_value_pairs() {
        let bank = crate::studio_donors::archive(
            std::path::Path::new("."), 1, "data/fe/screens.big",
        ).unwrap();
        let movie = Movie::load(&bank, r"hud\hud_online_players", true).unwrap();
        for frame in &movie.tracks[0].frames {
            for depth in 1..=8 {
                let at = |d| frame.iter().find(|e| e.depth == d).unwrap();
                let (name, score) = (at(depth), at(depth + 8));
                assert_eq!(name.matrix.ty, score.matrix.ty);
                assert!(score.matrix.tx > name.matrix.tx);
                assert!(movie.tracks[name.child].text.is_some());
                assert!(movie.tracks[score.child].text.is_some());
            }
        }
    }

    #[test]
    #[ignore = "requires SKATE1_GAME_ROOT and SKATE3_DATA"]
    fn mounted_challenge_paths_survive_the_whole_intro() {
        let root = std::path::Path::new(".");
        for (game, file, label, paths) in [
            (
                1,
                r"challenge\partyplaypresscontinue",
                "intro",
                &[&[7, 1, 1][..], &[7, 1, 4], &[9, 1]][..],
            ),
            (
                1,
                r"hudcomponents\endchallengeoptions",
                "intro",
                &[&[24, 1][..], &[26, 5, 1]][..],
            ),
            (1, r"popup\sk8popup", "intro", &[&[3][..]][..]),
            (3, r"popup\sk8popup", "intro", &[&[3][..]][..]),
            (
                3,
                r"hudcomponents\endchallengeoptions",
                "intro",
                &[&[1][..]][..],
            ),
            (
                1,
                r"hudcomponents\objectivehud",
                "introInitiate",
                &[&[31, 1, 1][..], &[25, 1]][..],
            ),
            (
                3,
                r"hud2\hudobjective2",
                "introCycle",
                &[&[1, 60, 1][..], &[1, 60, 2]][..],
            ),
            (
                3,
                r"hud2\dpo",
                "intro",
                &[
                    &[1, 23, 16, 1][..],
                    &[1, 23, 21, 1],
                    &[1, 23, 21, 2],
                    &[1, 23, 21, 3],
                ][..],
            ),
            (
                1,
                r"main\chyron",
                "intro",
                &[&[2, 4][..], &[2, 5], &[2, 6]][..],
            ),
            (
                3,
                r"hud2\leaderboardhud",
                "intro",
                &[
                    &[1][..],
                    &[1, 93, 3],
                    &[1, 93, 4],
                    &[1, 109, 7],
                    &[1, 109, 8, 1],
                    &[1, 109, 8, 2],
                    &[1, 109, 11],
                    &[1, 125, 7],
                    &[1, 125, 11],
                ][..],
            ),
            (3, r"hud2\homscoring", "intro", &[&[1][..]][..]),
        ] {
            let bank = crate::studio_donors::archive(
                root,
                game,
                if game == 1 {
                    "data/fe/screens.big"
                } else {
                    "data/big/fedynamic.big"
                },
            )
            .unwrap();
            let movie = Movie::load(&bank, file, game == 1).expect(file);
            let frames = movie.tracks[0].span(label).expect(file);
            assert!(frames.len() > 1);
            for i in 0..=frames.len() {
                let stage = Node {
                    movie: &movie,
                    key: "test",
                    id: 0,
                    frame: 0,
                    time: (i as f32 + 0.5) / movie.fps,
                    matrix: IDENTITY,
                    colour: ui::Colour::default(),
                }
                .anim(label)
                .unwrap();
                if game == 1 && file == r"hudcomponents\endchallengeoptions" {
                    let m = stage.at(26).unwrap().matrix;
                    for count in 2..=8 {
                        let (top, pitch, footer) = film_table(m.ty, m.d, count);
                        assert!(top - 7. >= m.ty + 64. * m.d, "title at frame {i}");
                        assert!(
                            top + 31. + pitch * (count as f32) < footer - 11.,
                            "buttons at frame {i}, {count} rows"
                        );
                    }
                }
                for &path in paths {
                    let node = stage.path(path).expect(file);
                    if path.len() > 1 {
                        assert!(movie.tracks[node.id].text.is_some());
                    }
                }
            }
        }
    }
}

// The game still drives the NIS events and sound cues. Only substitute
// the display list after finding every layer in the mounted game.
pub(in crate::marker_ui) fn celebration(
    assets: &Assets, size: (u32, u32), out: &mut Vec<Batch>,
    killed: bool, state: i32, seconds: f32,
) -> bool {
    let setting = if killed { Setting::KilledStyle } else { Setting::OwnedStyle };
    let key = match (killed, style(setting)) {
        (false, 1) => "s1-owned",
        (false, 2) => "s3-owned",
        (true, 1) => "s3-killed",
        _ => return false,
    };
    let Some(mut root) = stage(assets, key) else { return false; };
    let Ok(mut c) = canvas(assets, size, out) else { return false; };
    let tick = (seconds * root.movie.fps) as usize;
    if key == "s1-owned" {
        let Some(mut title) = stage(assets, "s1-owned-label") else { return false; };
        let (corner, sprite) = match state / 2 {
            0 => ("BottomRight", 13),
            1 => ("TopRight", 16),
            2 => ("BottomLeft", 14),
            _ => ("TopLeft", 15),
        };
        let track = &root.movie.tracks[0];
        let Some(first) = track.start(&format!("intro{corner}")) else { return false; };
        let Some(hold) = track.start(&format!("hold{corner}")) else { return false; };
        let Some(exit) = track.start(&format!("outro{corner}")) else { return false; };
        let index = if state % 2 == 0 { (first + tick).min(hold) } else { exit + tick };
        if index >= first + 92 { return true; }
        root.frame = index;
        title.frame = index;
        // The base movie supplies the paper, grain and cuts. Its four
        // empty placeholders are filled by the English language movie.
        root.art(&mut c);
        if let Some(e) = title.entries().and_then(|items| items.iter().find(|e| e.child == sprite)) {
            let mut label = title.place(e);
            label.frame = index - first;
            banner_tree(&mut c, label, index - first, "", 0);
        }
    } else {
        let track = &root.movie.tracks[0];
        let Some(first) = track.start("Start") else { return false; };
        let Some(end) = track.start("Finish") else { return false; };
        root.frame = first + tick;
        if root.frame < end {
            classic::face(&mut c, "studio-futuraheavy");
            banner_tree(&mut c, root, tick, if killed { "KILLED IT" } else { "OWNED" }, 0);
        }
    }
    true
}

fn banner_tree(c: &mut Canvas<'_>, node: Node<'_>, age: usize, text: &str, level: u8) {
    if level > 8 || node.colour.apply(WHITE)[3] <= 0.001 { return; }
    let Some(track) = node.movie.tracks.get(node.id) else { return; };
    if track.text.is_some() {
        let _ = node.label(c, text, 1269., None);
    } else if let Some(entries) = node.entries() {
        for e in entries {
            // The solid black rectangle on the Owned stage is a clip mask.
            if node.key == "s3-owned" && node.id == 0 && e.child == 1 { continue; }
            let mut child = node.place(e);
            let mut local = age;
            if let Some(t) = node.movie.tracks.get(e.child).filter(|t| t.frames.len() > 1) {
                local = track.frames[..node.frame].iter().rev().take_while(|frame|
                    frame.iter().any(|p| p.child == e.child && p.depth == e.depth)).count();
                child.frame = local.min(t.frames.len() - 1);
            }
            banner_tree(c, child, local, text, level + 1);
        }
    } else {
        node.art(c);
    }
}
