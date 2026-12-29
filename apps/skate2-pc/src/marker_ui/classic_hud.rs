//! Stage-space translations of hudcomponents/trickdisplay and hud2/trickdisplay2.
//! The mounted art is optional. Each layout still works without its archive.
use super::*;
#[path = "classic_player.rs"]
mod player;

pub(super) fn motion(a: &Assets, style: usize) -> Option<&ui::classic_motion::Movie> {
    let (slot, key) = match style {
        5 => (0, "s1-trick-6"),
        6 => (1, "s3-trick-50"),
        _ => return None,
    };
    a.textures.contains_key(key).then_some(())?;
    a.trick_motion[slot].as_ref()
}

fn art(c: &mut Canvas<'_>, key: &str, [x, y, w, h]: [f32; 4], alpha: f32) -> bool {
    if !c.assets.textures.contains_key(key) {
        return false;
    }
    c.paint(
        [x, y, x + w, y + h],
        [0., 0., 1., 1.],
        [1., 1., 1., alpha],
        Some(key),
    );
    true
}

pub(super) fn face(c: &mut Canvas<'_>, name: &str) {
    // The English Skate 1 scripts name NewCourierBlot, but the mounted
    // typewriter atlases are shipped under the IndyType file names.
    let fallback = match name {
        "studio-newcourierblot" => "studio-indytype",
        "studio-newcourierblotstroke" => "studio-indytype_stroke",
        _ => name,
    };
    if let Some(f) = c.assets.fonts.get(name).or_else(|| c.assets.fonts.get(fallback)) {
        c.font = f;
    }
}

pub(super) fn label(c: &mut Canvas<'_>, text: &str, [x, y, h, w]: [f32; 4], color: Color) {
    let cap = h * (w / c.measure(text, h).max(1.)).min(1.);
    let top = y + (h - cap) * 0.5;
    let font=c.font;
    let Some(metric)=font.metrics.mapped_glyph(72) else{return;};
    let Some(atlas)=c.assets.textures.get(&font.texture) else{return;};
    let sy=cap/metric.height;
    let sx=sy*font.scale[0]/font.scale[1]*ui::studio::type_width();
    let units:Vec<_>=text.trim_start_matches('#').encode_utf16().collect();
    // Glyph bounds include bearings and outline pixels outside the advance.
    // Fit the text once, then submit whole glyphs without row scrolling.
    for (dx,dy,tint) in [(1.,1.5,[0.,0.,0.,0.8*color[3]]),(0.,0.,color)] {
        let origin=[x+dx,top+dy-(metric.y_offset+font.metrics.ascent)*sy];
        for (b,uv) in ui::glyph_quads(font,atlas,&units,[sx,sy],origin){
            c.paint(b,uv,tint,Some(&atlas.name));
        }
    }
}

pub(super) struct Trick<'a> {
    pub stance: &'a str,
    pub trick: &'a str,
    pub previous: [&'a str; 2],
    pub motion: &'a ui::classic_motion::Clock,
    pub age: f32,
    pub fade: f32,
    pub points: u32,
    pub multiplier: f32,
    pub total: u32,
    pub left: f32,
    pub has_line: bool,
    pub ink: Color,
}

impl Trick<'_> {
    pub fn draw(&self, c: &mut Canvas<'_>, film: bool) -> RenderResult<()> {
        if self.fade <= 0. && !self.has_line && self.stance.is_empty() {
            return Ok(());
        }
        let score = |value| -> RenderResult<String> {
            Ok(String::from_utf16(&ui::score_movie::format_score(
                c.assets, value,
            )?)?)
        };
        // labelText uses GetFormattedCurrentSequenceScore, including on landing.
        let points = score(self.points)?;
        let movie = motion(c.assets, if film { 5 } else { 6 });
        let total = score(if movie.is_some() && !self.has_line {
            self.motion.last_total
        } else {
            self.total
        })?;
        let prefs = hud_theme::current();
        let width = prefs.window(306., 268., 322., 460.);
        // The dock measures the whole score group, including transparent vertices.
        // A disappearing stance, multiplier or name must never move the pivot.
        c.rect(24., 410., 110. + width, 274., [0.; 4]);
        if let Some(movie) = movie {
            player::draw(c, self, movie, film, &points, &total, width);
            return Ok(());
        }
        if film {
            self.film(c, &points, &total);
        } else {
            self.dial(c, &points, &total);
        }
        if self.fade <= 0. {
            return Ok(());
        }
        face(
            c,
            if film {
                "studio-indytype_stroke"
            } else {
                "studio-futurashadow"
            },
        );
        // Compose the nested mcTrickAnim -> mcTrickName -> mcText transforms.
        // The name recedes to slot 1, then slot 2 as a new trick is registered.
        let (x, y, h, step) = if film {
            (114., 506., 26., 27.)
        } else {
            (125., 514., 20., 22.)
        };
        let phase = (self.age / if film { 0.176 } else { 0.16 }).clamp(0., 1.);
        let t = if film {
            phase
        } else {
            1. - (1. - phase).powi(2)
        };
        let rows = [self.trick, self.previous[0], self.previous[1]];
        for (i, name) in rows.iter().enumerate().rev() {
            if name.is_empty() {
                continue;
            }
            let slot = if i == 0 { 0. } else { i as f32 - 1. + t };
            let old = slot.min(1.);
            let cap = h - (if film { 10. } else { 6. }) * old;
            let y = y
                - slot * step
                - if film && !self.stance.is_empty() {
                    old * 24.
                } else {
                    0.
                };
            let alpha = (1. - slot * 0.31) * self.fade;
            if !film {
                let h = cap * (width / c.measure(name, cap).max(1.)).min(1.);
                for (dx, dy) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
                    c.text(
                        name,
                        x + old * 7. + dx,
                        y + (cap - h) * 0.5 + dy,
                        h,
                        width,
                        [0., 0.05, 0.11, 0.64 * alpha],
                    );
                }
            }
            label(
                c,
                name,
                [x + old * 7., y, cap, width],
                [1., 0.99, 0.91, alpha],
            );
        }
        Ok(())
    }

    fn film(&self, c: &mut Canvas<'_>, points: &str, total: &str) {
        let alpha = if self.has_line { 1. } else { self.fade };
        let custom = hud_theme::current().index(Setting::TrickAccent) != 0;
        if alpha > 0. {
            // mcInk grows about the left edge of the score. The source GEO
            // reflects both axes of the splatter.
            if c.assets.textures.contains_key("s1-trick-6") {
                let grow = if self.has_line {
                    1.
                } else {
                    (self.age / 0.272).clamp(0., 1.)
                };
                let rx = 104. + 36. * grow;
                let ry = 94. + 36. * grow;
                c.paint(
                    [164. - rx, 552. - ry, 164. + rx, 552. + ry],
                    [1., 1., 0., 0.],
                    [1., 1., 1., alpha],
                    Some("s1-trick-6"),
                );
            }
            art(c, "s1-trick-10", [105., 459., 128., 128.], alpha);
        }
        if !self.stance.is_empty() {
            art(c, "s1-trick-70", [39., 434., 256., 128.], 1.);
            face(c, "studio-indytype_stroke");
            label(
                c,
                self.stance,
                [104., 479., 19., 139.],
                [0.87, 0.86, 0.77, 1.],
            );
        }
        if self.fade > 0. {
            face(c, "studio-skatemonospaced");
            label(
                c,
                points,
                [115., 544., 37., 245.],
                [1., 0.96, 0.87, self.fade],
            );
        }
        if alpha <= 0. {
            return;
        }
        // mcLinebar, 249px sliding mask, one active multiplier badge.
        let mult = self.multiplier;
        let (fill, length) = if mult >= 3. {
            ("s1-trick-32", 249.)
        } else if mult >= 2. {
            ("s1-trick-30", 189.)
        } else if mult >= 1.5 {
            ("s1-trick-28", 249.)
        } else {
            ("s1-trick-26", 128.)
        };
        let remaining = (249. * self.left).min(length);
        let mut color = if custom { self.ink } else { WHITE };
        color[3] = alpha;
        let frame = art(c, "s1-trick-19", [103., 586.5, 256., 64.], alpha);
        if c.assets.textures.contains_key(fill) {
            let tile = if mult >= 3. { 256. } else { 64. };
            let mut u = 0.;
            while u < remaining {
                let len = (remaining - u).min(tile);
                c.paint(
                    [106. + u, 601., 106. + u + len, 633.],
                    [0., 0., len / tile, 1.],
                    color,
                    Some(fill),
                );
                u += len;
            }
        } else {
            c.rect(106., 614., 249., 6., [0., 0., 0., alpha * 0.75]);
            c.rect(
                106.,
                614.,
                remaining,
                6.,
                [self.ink[0], self.ink[1], self.ink[2], alpha],
            );
        }
        art(c, "s1-trick-44", [103., 586.5, 256., 64.], alpha);
        for (level, key, rect) in [
            (1.5, "s1-trick-56", [168., 601.5, 64., 32.]),
            (2., "s1-trick-51", [228., 585.5, 64., 64.]),
            (3., "s1-trick-47", [266., 551.5, 128., 128.]),
        ] {
            let on = mult == level;
            if (on && !art(c, key, rect, alpha)) || (!on && !frame) {
                label(
                    c,
                    &format!("x{level}"),
                    [rect[0] + rect[2] * 0.5 - 18., 596., 14., 44.],
                    [1., 1., 1., if on { alpha } else { alpha * 0.48 }],
                );
            }
        }
        if self.has_line {
            face(c, "studio-tradebldstroke");
            let title = localized(c.assets, "ID_SCORING_HUD_LINE");
            let w = c.measure(&title, 19.).min(112.);
            label(
                c,
                &title,
                [104., 640., 19., 112.],
                if custom {
                    self.ink
                } else {
                    [0.91, 0.87, 0.56, 1.]
                },
            );
            face(c, "studio-skatemonospaced");
            label(c, total, [112. + w, 639., 22., 205.], WHITE);
        }
    }
    fn dial(&self, c: &mut Canvas<'_>, points: &str, total: &str) {
        face(c, "studio-futuraheavy");
        let center = [164., 604.];
        let alpha = if self.has_line { 1. } else { self.fade };
        if !self.stance.is_empty() {
            let key = if self.stance == "Switch" {
                "s3-trick-27"
            } else {
                "s3-trick-30"
            };
            if c.assets.textures.contains_key("s3-trick-25") {
                for (dy, v) in [(540., [0., 1.]), (604., [1., 0.])] {
                    c.paint(
                        [100., dy, 164., dy + 64.],
                        [0., v[0], 1., v[1]],
                        WHITE,
                        Some("s3-trick-25"),
                    );
                }
            }
            if !art(c, key, [91., 570., 32., 64.], 1.) {
                label(c, self.stance, [48., 596., 12., 54.], WHITE);
            }
        }
        if alpha <= 0. {
            return;
        }
        let custom = hud_theme::current().index(Setting::TrickAccent) != 0;
        let mut tint = if custom { self.ink } else { WHITE };
        tint[3] = alpha;
        let mult = self.multiplier;
        let key = if mult >= 3. {
            "s3-trick-39"
        } else if mult >= 2. {
            "s3-trick-37"
        } else {
            "s3-trick-35"
        };
        let left = if self.has_line { self.left } else { 1. };
        // multiTimer_mc covers the coloured ring clockwise from twelve o'clock.
        if c.assets.textures.contains_key(key) {
            quadrant(c, center, "s3-trick-42", 0., [1., 1., 1., alpha]);
            quadrant(c, center, key, 1. - left, tint);
            quadrant(c, center, "s3-trick-50", 0., [1., 1., 1., alpha]);
            if mult >= 2. {
                art(c, "s3-trick-60", [100., 540., 128., 128.], alpha * 0.44);
            }
        } else {
            arc(
                c,
                center,
                0.,
                [0.02, 0.07, 0.16, alpha * 0.8],
                None,
                0.,
                44.,
            );
            arc(
                c,
                center,
                1. - left,
                [self.ink[0], self.ink[1], self.ink[2], alpha],
                None,
                38.,
                44.,
            );
        }
        if mult > 1. {
            let badge = if mult >= 3. {
                "s3-trick-67"
            } else {
                "s3-trick-71"
            };
            if mult < 2. || !art(c, badge, [132., 572., 64., 64.], alpha) {
                let text = format!("x{mult}");
                let h = 18.;
                label(
                    c,
                    &text,
                    [164. - c.measure(&text, h).min(59.) * 0.5, 595., h, 60.],
                    [1., 1., 1., alpha],
                );
            }
        }
        if self.fade > 0. {
            label(c, points, [232., 573., 32., 220.], [1., 1., 1., self.fade]);
        }
        if self.has_line {
            let title = localized(c.assets, "ID_SCORING_HUD_LINE");
            let line = format!("{}  {total}", title.trim());
            label(
                c,
                &line,
                [234., 619., 15., 245.],
                if custom {
                    self.ink
                } else {
                    [0.61, 0.82, 1., 1.]
                },
            );
        }
    }
}

// The GEO for these faces stores just the top-right quadrant. Mirror at
// both axes, with the timer clipped in polar space, not by a shrinking UV.
pub(super) fn quadrant(c: &mut Canvas<'_>, center: [f32; 2], key: &str, start: f32, tint: Color) {
    if c.assets.textures.contains_key(key) {
        arc(c, center, start, tint, Some(key), 0., 64.);
    }
}

pub(super) fn arc(
    c: &mut Canvas<'_>,
    [x, y]: [f32; 2],
    start: f32,
    color: Color,
    key: Option<&str>,
    inner: f32,
    outer: f32,
) {
    if start >= 1. {
        return;
    }
    let point = |fraction: f32, r: f32| {
        let (sin, cos) = (fraction * std::f32::consts::TAU).sin_cos();
        let scale = if key.is_some() {
            r / sin.abs().max(cos.abs())
        } else {
            r
        };
        let (dx, dy) = (sin * scale, -cos * scale);
        ui::vertex(
            ui::IDENTITY,
            [x + dx, y + dy],
            [dx.abs() / 64., 1. - dy.abs() / 64.],
            color,
            c.size,
            true,
        )
    };
    let steps = if key.is_some() { 8 } else { 64 };
    let mut vertices = Vec::with_capacity(steps * 6);
    for i in 0..steps {
        let a = start.max(i as f32 / steps as f32);
        let b = (i + 1) as f32 / steps as f32;
        if b <= a {
            continue;
        }
        vertices.extend([point(a, inner), point(a, outer), point(b, outer)]);
        if inner > 0. {
            vertices.extend([point(a, inner), point(b, outer), point(b, inner)]);
        }
    }
    c.out.push(Batch {
        texture: key.map(str::to_owned),
        wrapped: false,
        vertices,
    });
}
