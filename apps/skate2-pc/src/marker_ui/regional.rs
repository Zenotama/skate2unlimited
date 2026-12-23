//! Cross-city cursor for the All tab. Individual tabs use Studio's
//! full-resolution map, current category icons and ordinary picker.
use super::super::{Textures, overhead, vertex};
use super::{Assets, Batch, Canvas, Color, IDENTITY, WHITE, glyph_quads};
use skate2_core::ui::region::{Atlas, Kind, Pin, TERMINALS};
const SEA: Color = [22. / 255., 34. / 255., 38. / 255., 1.];
const NIGHT: Color = [0.022, 0.034, 0.055, 0.91];
const MINT: Color = [0.31, 0.94, 0.78, 1.];
const GOLD: Color = [1., 0.77, 0.34, 1.];
const CORAL: Color = [1., 0.51, 0.37, 1.];

impl Canvas<'_> {
    // Fit long localized names without inheriting the selected package font width.
    fn caption(&mut self, s: &str, x: f32, y: f32, h: f32, w: f32, color: Color) {
        let font = self.font;
        let Some(cap) = font.metrics.mapped_glyph(72) else {
            return;
        };
        let sheet = &self.assets.textures[&font.texture];
        let units: Vec<_> = s.trim_start_matches('#').encode_utf16().collect();
        let width = units
            .iter()
            .filter_map(|&u| font.metrics.mapped_glyph(u))
            .map(|g| g.advance)
            .sum::<f32>();
        let sy = h / cap.height;
        let sx = (sy * font.scale[0] / font.scale[1]).min(w / width.max(1.));
        let origin = [x, y - (cap.y_offset + font.metrics.ascent) * sy];
        for (b, uv) in glyph_quads(font, sheet, &units, [sx, sy], origin) {
            self.paint(b, uv, color, Some(&sheet.name));
        }
    }
    fn ring(&mut self, x: f32, y: f32, inner: f32, outer: f32, color: Color) {
        if self
            .out
            .last()
            .is_none_or(|b| b.texture.is_some() || b.wrapped)
        {
            self.out.push(Batch {
                texture: None,
                vertices: Vec::new(),
                wrapped: false,
            });
        }
        let vertices = &mut self.out.last_mut().unwrap().vertices;
        let count = if outer > 10. { 64 } else { 16 };
        let edge = |n: i32, r: f32| {
            let (sin, cos) = (n as f32 * std::f32::consts::TAU / count as f32).sin_cos();
            vertex(
                IDENTITY,
                [x + r * cos, y + r * sin],
                [0.; 2],
                color,
                self.size,
                true,
            )
        };
        for i in 0..count {
            let (a, b, c, d) = (
                edge(i, inner),
                edge(i, outer),
                edge(i + 1, outer),
                edge(i + 1, inner),
            );
            vertices.extend([a, b, c, a, c, d]);
        }
    }
}
fn name(a: &Assets, p: &Pin) -> String {
    a.localize(&p.title)
        .unwrap_or_else(|_| p.title.trim_start_matches('#').replace('_', " "))
}
fn label(p: &Pin) -> (&'static str, Color) {
    match p.kind {
        Kind::Challenge => ("CHALLENGE", GOLD),
        Kind::Retry => ("REPLAY", CORAL),
        Kind::Property => ("PROPERTY", GOLD),
        Kind::Travel if TERMINALS.iter().take(2).any(|s| s.key == p.key) => ("FERRY", MINT),
        Kind::Travel if TERMINALS.iter().any(|s| s.key == p.key) => ("SHUTTLE", MINT),
        Kind::Travel => ("TRAVEL", MINT),
    }
}

pub(super) fn draw(
    c: &mut Canvas<'_>,
    atlas: &Atlas,
    tiles: &overhead::Tiles,
    textures: &Textures,
) {
    let assets = c.assets;
    let selected = atlas.selected();
    let (center, scale) = atlas.view();
    let cx = 640.;
    let cy = 358.;
    let project = |[x, y]: [f32; 2]| [cx + (x - center[0]) * scale, cy + (y - center[1]) * scale];
    c.rect(-1700., -1000., 4700., 2800., SEA);
    let mut loading = false;
    for s in atlas
        .sheets
        .iter()
        .filter(|s| atlas.tab == 0 || s.game == atlas.tab)
    {
        let [x, y] = project(s.origin);
        let side = s.side * scale;
        let (x, y) = (x - side / 2., y - side / 2.);
        if x > 1600. || y > 720. || x + side < -320. || y + side < 0. {
            continue;
        }
        let tile = overhead::tile_name(&s.world);
        if textures.contains_key(&tile) {
            c.paint(
                [x, y, x + side, y + side],
                [0., 0., 1., 1.],
                WHITE,
                Some(&tile),
            );
        } else {
            loading |= !tiles.missing(&s.world);
            c.rect(x, y, side, side, [0.08, 0.172, 0.19, 1.]);
        }
    }
    let spacing = 96.;
    let grid = [0.64, 0.89, 0.87, 0.065];
    for n in -12..12 {
        c.rect(
            n as f32 * spacing + (cx - center[0] * scale).rem_euclid(spacing) + 640.,
            68.,
            1.,
            580.,
            grid,
        );
    }
    for n in 0..8 {
        c.rect(
            -500.,
            n as f32 * spacing + (cy - center[1] * scale).rem_euclid(spacing),
            2300.,
            1.,
            grid,
        );
    }
    for s in atlas
        .sheets
        .iter()
        .filter(|s| atlas.tab == 0 || s.game == atlas.tab)
    {
        let [x, y] = project(s.origin);
        let side = s.side * scale;
        let (x, y) = (x - side / 2., y - side / 2.);
        let w = side.min(202.);
        if y < 65. || y > 622. || w < 48. || x > 1280. || x + w < 0. {
            continue;
        }
        c.rect(x, y, w, 22., [0.025, 0.052, 0.071, 0.91]);
        c.rect(x, y, 3., 22., [MINT, GOLD, CORAL][(s.game - 1) as usize]);
        let title = match s.world.as_str() {
            "DIST_TrainingFacility_Online" => "Training Facility",
            "DLC_MaloofMoneyCup" => "Maloof Cup",
            "DLC_Rob_Fantasy_Plaza" => "Fantasy Plaza",
            "DLC_DW_MegaCompund" => "Mega Compound",
            _ => s.title.trim_start_matches("DLC "),
        };
        c.caption(&title.to_uppercase(), x + 8., y + 6., 10., w - 13., WHITE);
    }
    // A dashed sea crossing joins the actual ferry pins, never the unrelated
    // local coordinate origins of the two cities.
    if atlas.tab == 0 {
        let endpoint = |id: usize| {
            atlas
                .pins
                .iter()
                .find(|p| p.key == TERMINALS[id].key)
                .map(|p| project(p.point))
        };
        if let (Some([x, y]), Some([u, v])) = (endpoint(0), endpoint(1)) {
            let count = (((x - u).hypot(y - v) / 9.) as usize).clamp(1, 500);
            for j in 0..count {
                let t = j as f32 / count as f32;
                let a = x + (u - x) * t;
                let b = y + (v - y) * t;
                if (0.0..1280.).contains(&a) && (70.0..625.).contains(&b) {
                    c.ring(a, b, 0., 1.75, MINT);
                }
            }
        }
    }
    for n in atlas.rows() {
        let p = &atlas.pins[n];
        let [x, y] = project(p.point);
        if !(0.0..1280.).contains(&x) || !(65.0..641.).contains(&y) {
            continue;
        }
        let (_, colour) = label(p);
        let r = if scale < 0.5 {
            3.0
        } else if scale < 1.3 {
            4.0
        } else {
            5.5
        };
        c.ring(x, y, 0., r + 1.5, NIGHT);
        if p.kind == Kind::Travel {
            c.ring(x, y, 0., r, colour);
        } else {
            c.ring(x, y, r * 0.32, r, colour);
        }
        if TERMINALS.iter().any(|s| s.key == p.key) {
            c.ring(x, y, r + 2., r + 3., WHITE);
        }
    }
    if let Some(player) = atlas
        .player
        .filter(|_| atlas.tab == 0 || atlas.tab == atlas.home)
    {
        let [x, y] = project(player);
        c.ring(x, y, 0., 8., NIGHT);
        c.ring(x, y, 0., 6., WHITE);
        c.ring(x, y, 0., 3., [0.1, 0.54, 1., 1.]);
    }
    if let Some(pin) = selected.map(|n| &atlas.pins[n]) {
        let [x, y] = project(pin.point);
        c.ring(x, y, 7., 12., NIGHT);
        c.ring(x, y, 8.5, 10.5, label(pin).1);
    }
    {
        c.ring(cx, cy, 18., 24., NIGHT);
        c.ring(cx, cy, 19.5, 22.5, WHITE);
        for (x, y) in [(-29., -1.), (19., -1.)] {
            c.rect(cx + x, cy + y, 10., 2., WHITE);
        }
        for y in [-29., 19.] {
            c.rect(cx - 1., cy + y, 2., 10., WHITE);
        }
        if let Some(pin) = selected.map(|n| &atlas.pins[n]) {
            let (tag, color) = label(pin);
            c.rect(cx - 170., cy + 44., 340., 65., NIGHT);
            c.rect(cx - 170., cy + 44., 4., 65., color);
            c.caption(
                &format!("SKATE {}    /    {tag}", pin.game),
                cx - 152.,
                cy + 55.,
                11.,
                230.,
                color,
            );
            c.caption(&name(assets, pin), cx - 152., cy + 78., 18., 300., WHITE);
        }
    }
    c.rect(-1700., -1000., 4700., 1076., SEA);
    c.rect(-1700., 640., 4700., 1500., SEA);
    let label = ["All places", "Challenges", "Teleports"][atlas.filter as usize];
    c.rect(54., 84., 206., 31., NIGHT);
    c.text(
        &format!("{label}   /   {}", atlas.rows().count()),
        67.,
        93.,
        12.,
        181.,
        WHITE,
    );
    if loading {
        c.rect(1076., 84., 150., 31., NIGHT);
        c.text("Loading maps", 1089., 93., 12., 124., WHITE);
    }
}
