//! The game-specific mini maps have different native custom controls.
use super::navigation::{clock, marker, other};
use super::*;
use skate2_core::ui::minimap::{Frame, Icon};

use skate2_core::ui::apt_timeline::concatenate;
use ui::classic_motion::{Entry, Movie};

// Transform the original indexed triangles, including mirrored UVs. Custom
// controls (live world sheet and pins) are composited between these layers.
fn geometry(
    c: &mut Canvas<'_>,
    movie: &Movie,
    game: u8,
    id: i32,
    matrix: skate2_formats::apt::Matrix,
    tint: Color,
) -> bool {
    let Some(shape) = movie.geometry.shape(id) else {
        return false;
    };
    let first = c.out.len();
    for element in &shape.elements {
        let key = format!("s{game}-radar-{}", element.texture_id);
        let Some(t) = c.assets.textures.get(&key) else {
            continue;
        };
        let color = std::array::from_fn(|i| element.colour[i] * tint[i]);
        let vertices = element
            .positions
            .iter()
            .map(|&p| {
                let [u, v] = ui::point(element.texture_matrix, p);
                ui::vertex(
                    matrix,
                    p,
                    [u / t.width as f32, v / t.height as f32],
                    color,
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
    c.out.len() != first
}

fn frame_at<'a>(
    movie: &'a Movie,
    id: usize,
    label: &str,
    time: f32,
    repeat: bool,
) -> Option<&'a [Entry]> {
    let frames = movie.tracks.get(id)?.span(label)?;
    let i = (time * movie.fps) as usize;
    Some(
        &frames[if repeat {
            i % frames.len()
        } else {
            i.min(frames.len() - 1)
        }],
    )
}

// Skate 2 exposes activity pins instead of GetHUDFilmState. Only show
// magazines represented by visible pins. Pinch points select the pulse clip.
fn magazines(c: &mut Canvas<'_>, movie: &Movie, root: &Entry, states: [u8; 2], elapsed: f32) {
    let label = match states {
        [0, 0] => return,
        [0, _] => "thrash",
        [_, 0] => "smag",
        _ => "both",
    };
    let Some(icons) = frame_at(movie, 10, label, elapsed, false) else {
        return;
    };
    for icon in icons {
        let (state, shape) = match icon.child {
            4 => (states[1], 2),
            9 => (states[0], 7),
            _ => continue,
        };
        if state == 0 {
            continue;
        }
        let pulse = state == 2;
        let Some(child) = frame_at(
            movie,
            icon.child,
            if pulse { "pulse" } else { "hold" },
            elapsed,
            pulse,
        )
        .and_then(|e| e.first()) else {
            continue;
        };
        let matrix = concatenate(concatenate(root.matrix, icon.matrix), child.matrix);
        let alpha = (icon.scale >> 24) as f32 * (child.scale >> 24) as f32 / (255. * 255.);
        geometry(c, movie, 1, shape, matrix, [1., 1., 1., alpha]);
    }
}

fn rotate([x, y]: [f32; 2], angle: f32) -> [f32; 2] {
    let (s, c) = angle.sin_cos();
    [c * x - s * y, s * x + c * y]
}

fn zoom(speed: f32) -> f32 {
    // FrontEndMiniMap::GetMiniMapZoom, 128-unit tiles.
    let t = ((speed - 2.8) / 4.7).clamp(0., 1.);
    1.0562 * (0.8 + 0.2 * (t * std::f32::consts::PI).cos())
}

fn sheet_uv(
    offset: [f32; 2],
    focus: [f32; 2],
    origin: [f32; 2],
    span: f32,
    angle: f32,
    scale: f32,
) -> [f32; 2] {
    let world = rotate(offset, -angle);
    std::array::from_fn(|i| 2048.5 / 4096. + (focus[i] + world[i] / scale - origin[i]) / span)
}

fn pin_offset(delta: [f32; 2], angle: f32, scale: f32, radius: f32) -> Option<[f32; 2]> {
    let d = rotate(delta, angle);
    let distance = d[0].hypot(d[1]);
    if distance < 2. {
        return None;
    }
    let k = scale.min(radius / distance);
    Some(d.map(|v| v * k))
}

fn tiles(
    c: &mut Canvas<'_>,
    center: [f32; 2],
    focus: [f32; 2],
    layout: Option<ui::overhead::Layout>,
    angle: f32,
    scale: f32,
) {
    let (origin, span, key) = layout.map_or(([0.; 2], 4096., ui::overhead::IMAGE), |l| {
        (l.center, l.span, ui::overhead::LOCAL)
    });
    // Inverse of the icon transform, sampled from the same world sheet as the
    // challenge map. Fade the last five stage pixels as in fe_minimap.
    let point = |step: i32, r: f32, alpha: f32| {
        let (s, cos) = (step as f32 * std::f32::consts::TAU / 80.).sin_cos();
        let d = [cos * r, s * r];
        let uv = sheet_uv(d, focus, origin, span, angle, scale);
        let inside = uv.iter().all(|u| (0.0..=1.0).contains(u));
        ui::vertex(
            ui::IDENTITY,
            [center[0] + d[0], center[1] + d[1]],
            uv,
            [1., 1., 1., if inside { alpha } else { 0. }],
            c.size,
            true,
        )
    };
    let mut vertices = Vec::with_capacity(720);
    let radius = 64. * 1.0562;
    let mid = point(0, 0., 1.);
    for i in 0..80 {
        let a = point(i, radius - 5., 1.);
        let b = point(i + 1, radius - 5., 1.);
        let e = point(i, radius, 0.);
        let f = point(i + 1, radius, 0.);
        vertices.extend([mid, a, b, a, e, f, a, f, b]);
    }
    c.out.push(Batch {
        texture: Some(key.into()),
        wrapped: false,
        vertices,
    });
}

fn symbol_transform([x, y]: [f32; 2], angle: f32) -> skate2_formats::apt::Matrix {
    let (s, cos) = angle.sin_cos();
    skate2_formats::apt::Matrix {
        a: cos,
        b: s,
        c: -s,
        d: cos,
        tx: x,
        ty: y,
    }
}

fn symbol(
    c: &mut Canvas<'_>,
    key: &str,
    [x, y]: [f32; 2],
    angle: f32,
    [l, t, r, b]: [f32; 4],
    flip: bool,
) -> bool {
    if !c.assets.textures.contains_key(key) {
        return false;
    }
    let matrix = symbol_transform([x, y], angle);
    let uv = if flip {
        [1., 0., 0., 1.]
    } else {
        [0., 0., 1., 1.]
    };
    let vertices = ui::quad(matrix, [l, t, r, b], uv, WHITE, c.size, true);
    c.out.push(Batch {
        texture: Some(key.into()),
        wrapped: false,
        vertices,
    });
    true
}

pub(super) fn draw(
    c: &mut Canvas<'_>,
    frame: &Frame,
    icons: &[Icon],
    layout: Option<ui::overhead::Layout>,
    angle: f32,
    atlas_ready: bool,
    show_clock: bool,
    film: bool,
    (show, elapsed): (bool, f32),
) {
    let movie = c.assets.radar_motion[usize::from(!film)].as_ref();
    let layer = |depth| {
        let movie = movie?;
        let label = match (film, show) {
            (true, true) => "intro",
            (true, false) => "outro",
            (false, true) => "hudintro",
            (false, false) => "hudoutro",
        };
        let frame = frame_at(movie, 0, label, elapsed, false)?;
        frame.iter().find(|e| e.depth == depth)
    };
    let fade = |c: &mut Canvas<'_>, first: usize, depth| {
        if let Some(entry) = layer(depth) {
            let alpha = (entry.scale >> 24) as f32 / 255.;
            for vertex in c.out[first..].iter_mut().flat_map(|b| &mut b.vertices) {
                vertex[9] *= alpha;
            }
        }
    };

    let fallback = if film { [1088.3, 144.4] } else { [1127., 110.] };
    let center = layer(if film { 9 } else { 6 }).map_or(fallback, |e| [e.matrix.tx, e.matrix.ty]);
    let [x, y] = center;
    let fixed=skate2_core::hud_theme::current().index(skate2_core::hud_theme::Setting::MapMotion)==1;
    let arrow_angle=if fixed {angle} else {0.};
    let angle=if fixed {0.} else {angle};
    let authored = film && ui::hud_themes::skate1_stage(hud_theme::current());
    let above = if show_clock { 99. } else { 71. };
    let below = if authored { 155. } else { 96. };
    // Keep the pivot stationary even when the district name changes width.
    c.rect(x - 90., y - above, 180., above + below, [0.; 4]);
    let first = c.out.len();
    let scale = if film {
        zoom(frame.velocity[0].hypot(frame.velocity[2]))
    } else {
        0.78
    };
    if film && !atlas_ready {
        classic::arc(c, center, 0., [0.02, 0.05, 0.065, 0.48], None, 0., 67.);
    } else if film {
        tiles(c, center, frame.position, layout, angle, scale);
    } else {
        // hud2/hudminimap uses a radar with no overhead street tiles.
        let tint = if frame.no_skate_zone {
            [1., 0.46, 0.38, 1.]
        } else {
            WHITE
        };
        let drawn = movie
            .zip(layer(1))
            .is_some_and(|(m, e)| geometry(c, m, 3, 2, e.matrix, tint));
        if !drawn && c.assets.textures.contains_key("s3-radar-1") {
            classic::quadrant(c, center, "s3-radar-1", 0., tint);
        } else if !drawn {
            classic::arc(c, center, 0., [0.01, 0.06, 0.12, 0.6], None, 0., 55.);
            classic::arc(c, center, 0., [0.38, 0.72, 1., 0.75], None, 54., 55.);
        }
    }
    fade(c, first, if film { 9 } else { 1 });
    let first = c.out.len();
    let mut states = [0; 2];
    let bank = ui::studio_pins::radar_bank(hud_theme::current());
    for pin in icons
        .iter()
        .chain(&frame.dynamic_icons)
        .filter(|p| other(p, c.assets))
    {
        let Some((_, alpha)) = skate2_core::ui::minimap::placement(pin, frame.position, angle)
        else {
            continue;
        };
        if film {
            let key = pin.texture.to_ascii_lowercase();
            if let Some(i) = ["mini_smag.", "mini_thrash"]
                .iter()
                .position(|s| key.contains(*s))
            {
                states[i] = states[i].max(1 + u8::from(pin.pinch_point));
            }
        }
        let delta = [
            pin.position[0] - frame.position[0],
            pin.position[1] - frame.position[1],
        ];
        let Some([dx, dy]) = pin_offset(delta, angle, scale, if film { 59. } else { 49. }) else {
            continue;
        };
        let point = [x + dx, y + dy];
        // Rotation is already relative to the player for directional HUD
        // icons. Rotate the glyph about its projected center, not the sheet.
        if let Some(bank) = bank
            && ui::studio_pins::imported_radar_pin(
                bank,
                c.assets,
                c.out,
                c.size,
                pin,
                symbol_transform(point, -pin.rotation),
                alpha,
            )
        {
            continue;
        }
        marker(c, c.assets, c.size, pin, point, 0.54, alpha);
    }
    crate::marker_ui::online_names::radar(c.out,c.size,crate::marker_ui::IDENTITY,[x,y],frame,angle,scale,if film {59.} else {49.});
    fade(c, first, if film { 9 } else { 11 });
    let first = c.out.len();
    let north = rotate([0., if film { -46. } else { -51. }], angle);
    let at = [x + north[0], y + north[1]];
    if film {
        if !symbol(
            c,
            "s1-map-mini_icon_north",
            at,
            angle,
            [-16., -16., 16., 16.],
            false,
        ) {
            classic::label(c, "N", [at[0] - 5., at[1] - 6., 11., 14.], WHITE);
        }
    } else if c.assets.textures.contains_key("s3-radar-8") {
        let drawn = movie.zip(layer(6)).is_some_and(|(m, e)| {
            let matrix = concatenate(e.matrix, symbol_transform([0., 0.], angle));
            geometry(c, m, 3, 10, matrix, WHITE)
        });
        if !drawn {
            for (l, r, flip) in [(-8., 0., true), (0., 8., false)] {
                symbol(c, "s3-radar-8", center, angle, [l, -64., r, 0.], flip);
                symbol(c, "s3-radar-9", center, angle, [l, 0., r, 64.], flip);
            }
        }
    } else {
        classic::label(c, "N", [at[0] - 5., at[1] - 6., 11., 14.], WHITE);
    }
    fade(c, first, if film { 9 } else { 6 });
    let first = c.out.len();
    let arrow = if film {
        "s1-map-mini_icon_arrow"
    } else {
        "s3-map-mini_icon_arrow"
    };
    if !symbol(c, arrow, center, -arrow_angle, [-8., -8., 8., 8.], false) {
        ui::studio_pins::draw(
            c.assets,
            c.out,
            c.size,
            &c.assets.local_player_icon,
            center,
            false,
            Some(std::f32::consts::PI+arrow_angle),
            0.45,
            1.,
        );
    }
    if !film {
        fade(c, first, 11);
        if let Some((m, glass)) = movie.zip(layer(13)) {
            geometry(
                c,
                m,
                3,
                7,
                glass.matrix,
                [1., 1., 1., (glass.scale >> 24) as f32 / 255.],
            );
        } else {
            c.image("s3-radar-6", x - 64., y - 64., 128., 128.);
        }
    } else {
        if let Some((m, root)) = movie.zip(layer(1)) {
            magazines(c, m, root, states, elapsed);
        }
        fade(c, first, 9);
    }
    if show_clock {
        clock(c, x, y - 99.);
    }
    if hud_theme::current().index(Setting::Location) == 0
        && let Some(key) = &frame.district_name
    {
        classic::face(
            c,
            if film {
                "studio-indytype_stroke"
            } else {
                "studio-futurashadow"
            },
        );
        let label = localized(c.assets, key);
        let first = c.out.len();
        let top = if authored {
            y + 138.
        } else if film {
            y + 70.
        } else {
            y + 65.
        };
        let h = if film { 15. } else { 12. };
        let w = c.measure(&label, h).min(174.);
        classic::label(c, &label, [x - w * 0.5, top, h, 174.], WHITE);
        fade(c, first, if film { 9 } else { 11 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eastbound_north_is_left_and_tiles_follow_pins() {
        let a = -std::f32::consts::FRAC_PI_2;
        let north = rotate([0., -46.], a);
        assert!((north[0] + 46.).abs() < 0.001);
        let arrow = ui::point(symbol_transform([100., 100.], a), [0., -46.]);
        assert!((arrow[0] - 54.).abs() < 0.001);
        let world = rotate(north, -a);
        assert!((world[1] + 46.).abs() < 0.001);
        assert!(rotate([10., 0.], a)[1] < 0.);
    }
    #[test]
    fn pin_and_sheet_agree_at_both_zoom_limits_and_with_north_up() {
        let focus = [113., -52.];
        let origin = [-19., 60.];
        let delta = [27., -12.];
        for angle in [0., std::f32::consts::FRAC_PI_2, -1.3] {
            for scale in [zoom(0.), zoom(5.), zoom(20.)] {
                let offset = pin_offset(delta, angle, scale, 59.).unwrap();
                let uv = sheet_uv(offset, focus, origin, 2048., angle, scale);
                for i in 0..2 {
                    let world = (uv[i] - 2048.5 / 4096.) * 2048. + origin[i];
                    assert!((world - focus[i] - delta[i]).abs() < 0.001);
                }
                let rim = pin_offset([500., -300.], angle, scale, 59.).unwrap();
                assert!((rim[0].hypot(rim[1]) - 59.).abs() < 0.001);
            }
        }
        assert!(pin_offset([0., 0.], 0., 1., 59.).is_none());
    }

    #[test]
    #[ignore = "requires SKATE1_GAME_ROOT pointing to the English disc"]
    fn skate1_minimap_movie_on_disc() {
        let root = std::path::PathBuf::from(std::env::var_os("SKATE1_GAME_ROOT").unwrap());
        let screens =
            skate2_formats::mount::MountedBig::open(root.join("data/fe/screens.big"), false)
                .unwrap();
        let movie = Movie::load(&screens, r"hud\hud_minimap", true).unwrap();
        let intro = movie.tracks[0].span("intro").unwrap();
        assert_eq!(intro.len(), 9);
        assert_eq!(movie.tracks[0].span("outro").unwrap().len(), 10);
        let map = intro
            .last()
            .unwrap()
            .iter()
            .find(|entry| entry.depth == 9)
            .unwrap();
        assert!((map.matrix.tx - 1088.3).abs() < 0.001);
        assert!((map.matrix.ty - 144.4).abs() < 0.001);
    }

    #[test]
    fn speed_zoom_has_bounded_endpoints() {
        assert_eq!(zoom(0.), zoom(2.8));
        assert!(zoom(4.) < zoom(2.8));
        assert!((zoom(80.) / zoom(0.) - 0.6).abs() < 0.001);
    }
}
