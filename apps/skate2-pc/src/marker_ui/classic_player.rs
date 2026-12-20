//! Event bindings for the mounted display lists. Symbol numbers and depths
//! are local to the two trick movies, not global FE identifiers.
use super::*;
use skate2_core::ui::{
    apt_timeline::{IDENTITY, concatenate},
    trick_backend::LandingGrade,
};
use skate2_formats::apt::Matrix;
use ui::classic_motion::{Entry, Movie};

struct Player<'a> {
    movie: &'a Movie,
    h: &'a Trick<'a>,
    film: bool,
    points: &'a str,
    total: &'a str,
    width: f32,
    line: String,
    grade: String,
    score_width: f32,
    line_width: f32,
    custom: bool,
}
#[derive(Clone, Copy)]
struct Pose {
    m: Matrix,
    colour: ui::Colour,
    slot: usize,
}

pub(super) fn draw(
    c: &mut Canvas<'_>,
    h: &Trick<'_>,
    movie: &Movie,
    film: bool,
    points: &str,
    total: &str,
    width: f32,
) {
    let line = c
        .assets
        .localize("ID_SCORING_HUD_LINE")
        .unwrap_or_else(|_| "Line".into());
    let grade = match h.motion.grade {
        Some(LandingGrade::Clean) => c
            .assets
            .localize("ID_SCORING_HUD_CLEAN")
            .unwrap_or_else(|_| "Clean".into()),
        Some(LandingGrade::Sketchy) => c
            .assets
            .localize("ID_SCORING_HUD_SKETCHY")
            .unwrap_or_else(|_| "Sketchy".into()),
        None => String::new(),
    };
    face(c, "studio-futuraheavy");
    let score_width = c.measure(points, 32.);
    if film {
        face(c, "studio-tradebldstroke");
    }
    let line_width = c.measure(&line, if film { 19. } else { 15. });
    let player = Player {
        movie,
        h,
        film,
        points,
        total,
        width,
        line,
        grade,
        score_width,
        line_width,
        custom: hud_theme::current().index(Setting::TrickAccent) != 0,
    };
    player.visit(
        c,
        0,
        Pose {
            m: IDENTITY,
            colour: ui::Colour::default(),
            slot: 0,
        },
        0,
    );
}

impl Player<'_> {
    fn sample(&self, id: usize, slot: usize) -> Option<&[Entry]> {
        let track = self.movie.tracks.get(id)?;
        let h = self.h;
        let t = h.motion;
        let fps = self.movie.fps;
        let frame = |age: f32| (age * fps) as usize;
        let at = |label: &str, age: f32| {
            let span = track.span(label)?;
            Some(span[frame(age).min(span.len() - 1)].as_slice())
        };
        let once = |label: &str, age: f32| track.span(label)?.get(frame(age)).map(Vec::as_slice);
        let looping = |label: &str, age: f32| {
            let span = track.span(label)?;
            Some(span[frame(age) % span.len()].as_slice())
        };
        let tier = match h.multiplier {
            3. => 3,
            2. => 2,
            1.5 => 1,
            _ => 0,
        };
        let exit = t.exit;
        let has_score = h.fade > 0. && !h.trick.is_empty();
        let line = h.has_line;
        let sketchy = t.grade == Some(LandingGrade::Sketchy);
        match (self.film, id) {
            (_, 0) => {
                if let Some(age) = exit {
                    return at(if self.film && t.bail { "bail" } else { "outro" }, age);
                }
                if self.film
                    && sketchy
                    && let Some(f) = once("sketchy", t.landing)
                {
                    return Some(f);
                }
                at("intro", t.group)
            }
            (_, 5) => {
                if !has_score {
                    return None;
                }
                if let Some(age) = t.set.or(exit.filter(|_| !self.film)) {
                    // The S1 names fly away in 13 frames. S3 grades and dissolves overlap.
                    let delay = if self.film { 0.85 } else { 0. };
                    if age >= delay {
                        return once(["0Outro", "1Outro", "2Outro"][slot], age - delay);
                    }
                }
                at(["0", "0-1", "1-2"][slot], h.age)
            }
            (true, 9) => {
                if let Some(age) = exit {
                    once("outro", age)
                } else {
                    at("intro", t.group)
                }
            }
            (true, 75) => {
                if h.stance.is_empty() {
                    once("outro", t.stance)
                } else {
                    at("intro", t.stance)
                }
            }
            (true, 78) | (false, 18) => {
                if !has_score {
                    return None;
                }
                if let Some(age) = t.set.or(exit.filter(|_| !self.film)) {
                    if !self.film && age >= track.span("set")?.len() as f32 / fps {
                        return once("hide", age - track.span("set")?.len() as f32 / fps);
                    }
                    once("set", age)
                } else {
                    at("hold", t.sequence)
                }
            }
            (true, 69) => {
                if line {
                    at("intro", t.line)
                } else {
                    once("set", t.line)
                }
            }
            (true, 62) => {
                if !line {
                    return once("off", t.line);
                }
                let n = track.span("on")?.len();
                if frame(t.line) < n {
                    at("on", t.line)
                } else {
                    looping("pulse", t.line - n as f32 / fps)
                }
            }
            (true, 43) => {
                if tier == 3 {
                    let frames = track.span("3")?;
                    // The last action jumps back to frame 32 (two lead-in frames).
                    let i = frame(t.tier);
                    let pos = if i < frames.len() || frames.len() <= 2 {
                        i
                    } else {
                        2 + (i - 2) % (frames.len() - 2)
                    };
                    frames.get(pos).map(Vec::as_slice)
                } else {
                    at(["1", "1.5", "2"][tier], 0.)
                }
            }
            (true, 60) => at("dot", 0.),
            (true, 50 | 55 | 61) => {
                let threshold = match id {
                    50 => 3.,
                    55 => 2.,
                    _ => 1.5,
                };
                // UpdateMultiplier explicitly hides both inactive clips.
                if h.multiplier == threshold {
                    at("on", t.tier)
                } else {
                    None
                }
            }
            (false, 17) => at(
                match t.grade {
                    Some(LandingGrade::Clean) => "clean",
                    Some(LandingGrade::Sketchy) => "sketchy",
                    _ => "none",
                },
                t.landing,
            ),
            (false, 16) => {
                if sketchy {
                    once("sketchy", t.landing)
                } else {
                    None
                }
            }
            (false, 24) => {
                if line {
                    at("show", t.line)
                } else {
                    once("hide", t.line)
                }
            }
            (false, 23) => at(if h.total >= 100000 { "small" } else { "large" }, 0.),
            (false, 33) => {
                if h.stance.is_empty() {
                    once("empty", t.stance)
                } else {
                    at(
                        if h.stance == "Fakie" {
                            "fakie"
                        } else {
                            "switch"
                        },
                        t.stance,
                    )
                }
            }
            (false, 78) => {
                if !line && !has_score && t.last_total == 0 {
                    return None;
                }
                if line || has_score && exit.is_none() {
                    at("all", t.line)
                } else {
                    once(
                        if t.bail { "clear" } else { "clearlong" },
                        exit.unwrap_or(t.line),
                    )
                }
            }
            (false, 49) => {
                let end = track.frames.len().saturating_sub(track.span("end")?.len());
                let elapsed = if line { 1. - h.left } else { 1. };
                track
                    .frames
                    .get((elapsed * end as f32) as usize)
                    .map(Vec::as_slice)
            }
            (false, 41 | 48 | 66 | 77) => at(["x1", "x1.5", "x2", "x3"][tier], t.tier),
            (false, 59 | 70) => track.frames.get(frame(t.tier) % 4).map(Vec::as_slice),
            _ => track.frames.first().map(Vec::as_slice),
        }
    }
    fn visit(&self, c: &mut Canvas<'_>, id: usize, p: Pose, depth: u8) {
        if depth > 12 || p.colour.apply(WHITE)[3] <= 0. {
            return;
        }
        let Some(track) = self.movie.tracks.get(id) else {
            return;
        };
        if track.frames.is_empty() {
            if let Some(base) = self.movie.colours[id] {
                self.text(c, id, p, base);
            } else {
                self.shape(c, id, p);
            }
            return;
        }
        let Some(entries) = self.sample(id, p.slot) else {
            return;
        };
        let h = self.h;
        for e in entries {
            let mut child = Pose {
                m: concatenate(p.m, e.matrix),
                colour: p.colour.append(e.scale, e.bias),
                slot: p.slot,
            };
            match (self.film, id, e.child) {
                (_, 0, 5) => {
                    child.slot = match (self.film, e.depth) {
                        (true, 40) | (false, 46) => 0,
                        (true, 38) | (false, 44) => 1,
                        (true, 34) | (false, 40) => 2,
                        _ => continue,
                    };
                    if self.film && child.slot != 0 && !h.stance.is_empty() {
                        child.m.ty -= 24.;
                    }
                }
                (true, 0, 91) | (false, 0, 85) => continue, // separate context movie
                (true, 0, 69) | (false, 0, 24) if h.total == 0 && h.motion.last_total == 0 => {
                    continue;
                }
                (true, 0, 75) | (false, 0, 34)
                    if h.stance.is_empty() && h.motion.last_stance.is_empty() =>
                {
                    continue;
                }
                (true, 0, 62) if !h.has_line && h.motion.last_total == 0 => continue,
                (true, 62, 25) => continue, // the animated fill mask is applied in shape()
                (true, 62, 18) if h.multiplier < 3. => continue,
                (false, 17, 13 | 16) => {
                    child.m.tx += self.score_width + 6. - if e.child == 16 { 120.9 } else { 0. }
                }
                _ => {}
            }
            self.visit(c, e.child, child, depth + 1);
        }
    }

    fn shape(&self, c: &mut Canvas<'_>, id: usize, p: Pose) {
        let Some(shape) = self.movie.geometry.shape(id as i32) else {
            return;
        };
        let bar = self.film && (27..=42).contains(&id);
        for e in &shape.elements {
            let key = format!("s{}-trick-{}", if self.film { 1 } else { 3 }, e.texture_id);
            let Some(t) = c.assets.textures.get(&key) else {
                continue;
            };
            let mut colour = p.colour.apply(e.colour);
            if self.custom && (bar || (!self.film && matches!(id, 36 | 38 | 40 | 45..=47 | 61))) {
                colour[..3].copy_from_slice(&self.h.ink[..3]);
            }
            let vertices = e
                .positions
                .iter()
                .map(|&pos| {
                    let mut pos = pos;
                    if bar {
                        pos[0] = pos[0].min(-127. + 249. * self.h.left);
                    }
                    let uv = ui::point(e.texture_matrix, pos);
                    ui::vertex(
                        p.m,
                        pos,
                        [uv[0] / t.width as f32, uv[1] / t.height as f32],
                        colour,
                        c.size,
                        true,
                    )
                })
                .collect();
            c.out.push(Batch {
                texture: Some(key),
                wrapped: false,
                vertices,
            });
        }
    }
    // Generate glyphs in symbol space. Applying the entire parent matrix here
    // preserves rotation, squash and independent colour transforms on ghost text.
    fn text(&self, c: &mut Canvas<'_>, id: usize, p: Pose, base: u32) {
        let h = self.h;
        let name = [h.trick, h.previous[0], h.previous[1]][p.slot].trim_start_matches('#');
        let (text, font, height, mut x, y, limit) = match (self.film, id) {
            (true, 2) => (name, "indytype_stroke", 15., 0., 4., self.width / 1.75),
            (true, 64) => (
                self.total,
                "skatemonospaced",
                19.,
                self.line_width + 8.,
                13.,
                210.,
            ),
            (true, 66) => (self.line.as_str(), "tradebldstroke", 19., 0., 13., 110.),
            (true, 73) => (
                if h.stance.is_empty() {
                    h.motion.last_stance
                } else {
                    h.stance
                },
                "indytype_stroke",
                19.,
                0.,
                5.,
                165.,
            ),
            (true, 76) => (self.points, "skatemonospaced", 26., 0., 9., 320.),
            (false, 2) => (name, "futuraheavy", 17., 0., 3., self.width / 1.16),
            (false, 7 | 10) => (self.points, "futuraheavy", 32., 0., 6., 320.),
            (false, 12 | 14) => (self.grade.as_str(), "futuraheavy", 16., 0., 7., 150.),
            (false, 19 | 20) => (
                self.total,
                "futuraheavy",
                15.,
                self.line_width + 7.,
                3.,
                170.,
            ),
            (false, 21 | 22) => (self.line.as_str(), "futuraheavy", 15., 0., 3., 100.),
            (false, 74 | 75) => ("1.5", "futuraheavy", 20., 50., 6., 64.),
            _ => return,
        };
        if text.is_empty() {
            return;
        }
        let glow = !self.film && matches!(id, 7 | 19 | 21 | 74);
        if !self.film {
            face(c, "studio-futuraheavy");
        }
        face(c, &format!("studio-{font}"));
        if glow {
            face(c, "studio-futuraglow");
        }
        let cap = height * (limit / c.measure(text, height).max(1.)).min(1.);
        if !self.film && matches!(id, 74 | 75) {
            x -= c.measure(text, cap) * 0.5;
        }
        let f = c.font;
        let Some(g) = f.metrics.mapped_glyph(72) else {
            return;
        };
        let sy = cap / g.height;
        let sx = sy * f.scale[0] / f.scale[1] * crate::marker_ui::studio::type_width();
        let units: Vec<_> = text.encode_utf16().collect();
        let origin = [x, y - (g.y_offset + f.metrics.ascent) * sy];
        // The original script replaces the score field colour at each tier.
        let base = if self.film && id == 76 && !self.custom {
            0xff00_0000
                | match self.h.multiplier {
                    1.5 => 14314497,
                    2. => 14331392,
                    3. => 10267444,
                    _ => 13684409,
                }
        } else {
            base
        };
        let colour = p.colour.apply(ui::rgba(base).map(|v| v as f32 / 255.));
        let mut layer = |font: &ui::assets::Font, tint: Color| {
            let mut vertices = Vec::new();
            for (bounds, uv) in ui::glyph_quads(
                font,
                &c.assets.textures[&font.texture],
                &units,
                [sx, sy],
                origin,
            ) {
                vertices.extend(ui::quad(p.m, bounds, uv, tint, c.size, true));
            }
            if !vertices.is_empty() {
                c.out.push(Batch {
                    texture: Some(font.texture.clone()),
                    wrapped: false,
                    vertices,
                });
            }
        };
        // Shadow has the same advances but eleven extra texels of coverage.
        // Share the foreground baseline and scale so both follow the same arc.
        if !self.film
            && matches!(id, 2 | 7 | 19 | 21)
            && let Some(shadow) = c.assets.fonts.get("studio-futurashadow")
        {
            layer(shadow, [0., 0., 0., colour[3] * 0.9]);
        }
        layer(f, colour);
    }
}
