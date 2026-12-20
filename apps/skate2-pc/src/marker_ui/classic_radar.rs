//! The game-specific mini maps have different native custom controls.
use super::navigation::{clock, marker, other};
use super::*;
use skate2_core::ui::minimap::{Frame, Icon};

fn rotate([x, y]: [f32; 2], angle: f32) -> [f32; 2] {
    let (s, c) = angle.sin_cos();
    [c * x - s * y, s * x + c * y]
}

fn zoom(speed: f32) -> f32 {
    // FrontEndMiniMap::GetMiniMapZoom, 128-unit tiles.
    let t = ((speed - 2.8) / 4.7).clamp(0., 1.);
    1.0562 * (0.8 + 0.2 * (t * std::f32::consts::PI).cos())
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
        let world = rotate(d, -angle);
        let uv = std::array::from_fn(|i| {
            2048.5 / 4096. + (focus[i] + world[i] / scale - origin[i]) / span
        });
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
) {
    let center = if film { [1088.3, 144.4] } else { [1127., 110.] };
    let [x, y] = center;
    // Keep the pivot stationary even when the district name changes width.
    c.rect(
        x - 90.,
        y - if show_clock { 99. } else { 71. },
        180.,
        if show_clock { 195. } else { 167. },
        [0.; 4],
    );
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
        if c.assets.textures.contains_key("s3-radar-1") {
            classic::quadrant(
                c,
                center,
                "s3-radar-1",
                0.,
                if frame.no_skate_zone {
                    [1., 0.46, 0.38, 1.]
                } else {
                    WHITE
                },
            );
        } else {
            classic::arc(c, center, 0., [0.01, 0.06, 0.12, 0.6], None, 0., 55.);
            classic::arc(c, center, 0., [0.38, 0.72, 1., 0.75], None, 54., 55.);
        }
    }
    for pin in icons
        .iter()
        .chain(&frame.dynamic_icons)
        .filter(|p| other(p, c.assets))
    {
        let Some((_, alpha)) = skate2_core::ui::minimap::placement(pin, frame.position, angle)
        else {
            continue;
        };
        let d = rotate(
            [
                pin.position[0] - frame.position[0],
                pin.position[1] - frame.position[1],
            ],
            angle,
        );
        let distance = d[0].hypot(d[1]);
        if distance < 2. {
            continue;
        }
        let k = scale.min((if film { 59. } else { 49. }) / distance);
        marker(
            c,
            c.assets,
            c.size,
            pin,
            [x + d[0] * k, y + d[1] * k],
            0.54,
            alpha,
        );
    }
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
        for (l, r, flip) in [(-8., 0., true), (0., 8., false)] {
            symbol(c, "s3-radar-8", center, angle, [l, -64., r, 0.], flip);
            symbol(c, "s3-radar-9", center, angle, [l, 0., r, 64.], flip);
        }
    } else {
        classic::label(c, "N", [at[0] - 5., at[1] - 6., 11., 14.], WHITE);
    }
    let arrow = if film {
        "s1-map-mini_icon_arrow"
    } else {
        "s3-map-mini_icon_arrow"
    };
    if !symbol(c, arrow, center, 0., [-8., -8., 8., 8.], false) {
        ui::studio_pins::draw(
            c.assets,
            c.out,
            c.size,
            &c.assets.local_player_icon,
            center,
            false,
            Some(std::f32::consts::PI),
            0.45,
            1.,
        );
    }
    if !film {
        c.image("s3-radar-6", x - 64., y - 64., 128., 128.);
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
        let h = if film { 15. } else { 12. };
        let w = c.measure(&label, h).min(174.);
        classic::label(
            c,
            &label,
            [x - w * 0.5, y + if film { 74. } else { 65. }, h, 174.],
            WHITE,
        );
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
    fn speed_zoom_has_bounded_endpoints() {
        assert_eq!(zoom(0.), zoom(2.8));
        assert!(zoom(4.) < zoom(2.8));
        assert!((zoom(80.) / zoom(0.) - 0.6).abs() < 0.001);
    }
}
