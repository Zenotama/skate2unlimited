//! Panel-specific bindings for the mounted display lists. The host owns the
//! data and visibility. The movie owns the hierarchy, transforms and timing.
use super::*;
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

// Use one clock per simultaneously visible movie. A new overlay or a change
// of game starts its own intro. Never key this on frequently changing scores.
fn elapsed(key: &'static str) -> f32 {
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
        self.draw(c, 0);
    }
    fn draw(self, c: &mut Canvas<'_>, level: u8) {
        if level > 8 || self.colour.apply(WHITE)[3] <= 0.001 {
            return;
        }
        if let Some(entries) = self.entries() {
            for e in entries {
                self.place(e).draw(c, level + 1);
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
                .map(|&p| {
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
pub(super) fn attempt(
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
            film.path(&[31, 1, 1])?.label(c, title, 278., None)?;
        }
        3 => {
            let primary = stage(c.assets, "s3-dpo")?
                .anim("intro")?
                .path(&[1, 23])?
                .anim("idle")?;
            bounds(c, [1010., 365., 1198., 435.]);
            primary.at(4)?.art(c);
            classic::face(c, "studio-futuraheavy");
            primary.path(&[16, 1])?.label(c, title, 168., None)?;
            let params = primary.at(21)?;
            // The exported numeric fields are single-character auto-size
            // placeholders. Right align the run, retaining each field's
            // baseline, transform and ink.
            let mut right = 214.;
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
                field.matrix.tx = params.matrix.tx + right;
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
            let hud = stage(c.assets, "s3-goal")?.anim("introCycle")?.at(1)?;
            let back = hud.at(1)?;
            let delta = 28. * count.saturating_sub(1) as f32;
            bounds(c, [889., 589., 1197., 679. + delta]);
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

pub(super) fn board(
    c: &mut Canvas<'_>,
    movie: &ui::hud_leaderboard_movie::LeaderboardMovie,
) -> Option<()> {
    let rows = &movie.studio_rows;
    let count = rows.len();
    if !(1..=8).contains(&count) {
        return None;
    }
    let skate = rows.iter().any(|row| row.letters.is_some());
    match style(Setting::ChallengeStyle) {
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
                // The first portion of each letter label waits for the full
                // screen effect. Start at the in-row landing on a new penalty.
                thread_local! {
                    static LETTERS: std::cell::Cell<[(usize, f32); 4]> = const { std::cell::Cell::new([(0,0.);4]) };
                }
                let age = LETTERS.with(|state| {
                    let mut slots = state.get();
                    if root.time == 0. || slots[i].0 != n {
                        slots[i] = (n, if root.time == 0. { -10. } else { root.time });
                        state.set(slots);
                    }
                    root.time - slots[i].1
                });
                if n > 0 {
                    line.time = 150. / root.movie.fps + age;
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
                    line.at(11 + 2 * k as i32)?.art(c);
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
                if row.active || row.highlight {
                    table.at(129)?.shift(0., 25. * i as f32).art(c);
                }
                let color = Some(if row.active || row.highlight {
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
            let variant = movie.studio_variant.as_deref().filter(|s| !s.is_empty());
            let gap = if variant.is_some() { 24. } else { 0. };
            let h = 54. + gap + 24. * count as f32;
            bounds(c, [889., 360., 1184., 360. + h]);
            board_glass(c, table.at(1)?, 284., h)?;
            classic::face(c, "studio-futuraheavy");
            for d in [1, 2] {
                table
                    .shift(16., 0.)
                    .path(&[98, d])?
                    .label(c, &movie.studio_title, 260., None)?;
            }
            if let Some(variant) = variant {
                let band = table.at(93)?;
                band.at(1)?.scale(268. / 16., 1.).art(c);
                for d in [3, 4] {
                    band.shift(16., 0.).at(d)?.label(c, variant, 244., None)?;
                }
            }
            for (i, row) in rows.iter().enumerate() {
                let focus = row.active || row.highlight;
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
                let mut under = under.anim(backer)?.scale(258. / 24., 1.);
                under.colour = under
                    .colour
                    .append(if focus { 0xe0ffffff } else { 0x68ffffff }, 0);
                under.art(c);
                line.at(1)?.anim(&row.player.to_string())?.art(c);
                if focus {
                    line.path(&[5, 1])?.cycle().art(c);
                }
                line.at(7)?.label(c, &row.name, 102., Some(ink))?;
                line.path(&[8, 2])?
                    .label(c, &row.rank.to_string(), 24., Some(WHITE))?;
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
    for (v, d) in [
        (target, if film { 20 } else { 8 }),
        (attempt, if film { 42 } else { 3 }),
    ] {
        if let Some(text) = v {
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
    #[ignore = "requires SKATE1_GAME_ROOT and SKATE3_DATA"]
    fn mounted_challenge_paths_survive_the_whole_intro() {
        let root = std::path::Path::new(".");
        for (game, file, label, paths) in [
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
