//! Fixed visual language across all four packages. The same projection and
//! catch radius are used for visible markers and controller hit tests.
use super::super::{Textures, overhead, vertex};
use super::{Assets, Batch, Canvas, Color, Font, IDENTITY, WHITE, glyph_quads};
use skate2_core::{
    challenge::stuff_menu::MapPopup,
    ui::region::{Atlas, Kind, Pin, TERMINALS},
};
const SEA: Color = [0.061, 0.127, 0.15, 1.];
const NIGHT: Color = [0.035, 0.066, 0.083, 1.];
const INK: Color = [0.055, 0.102, 0.124, 1.];
const MUTED: Color = [0.59, 0.73, 0.75, 1.];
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

pub(in crate::marker_ui) fn draw(
    assets: &Assets,
    font: &Font,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    atlas: &Atlas,
    tiles: &overhead::Tiles,
    textures: &Textures,
    popup: Option<(MapPopup, usize)>,
) {
    let mut c = Canvas {
        offset: 0.,
        assets,
        font,
        size,
        out,
    };
    let moving = atlas.cursor.is_some();
    let selected = atlas.selected();
    let (center, scale) = atlas.view();
    let cx = if moving { 640. } else { 834. };
    let cy = 344.;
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
    if moving {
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
    c.rect(-1700., -1000., 4700., 1068., NIGHT);
    c.rect(-1700., 646., 4700., 1500., NIGHT);
    c.caption("TRAVEL", 30., 19., 29., 158., WHITE);
    c.caption("DIRECTORY", 202., 30., 13., 144., MINT);
    c.caption("LB", 404., 27., 15., 34., MUTED);
    for (slot, tab) in [1, 2, 3, 0].into_iter().enumerate() {
        let x = 450. + slot as f32 * 152.;
        let text = ["ALL", "SKATE 1", "SKATE 2", "SKATE 3"][tab as usize];
        let on = tab == atlas.tab;
        if on {
            c.rect(x, 0., 144., 68., INK);
            c.rect(x, 64., 144., 4., MINT);
        }
        c.caption(
            text,
            x + 30.,
            24.,
            18.,
            100.,
            if on { WHITE } else { MUTED },
        );
    }
    c.caption("RB", 1073., 27., 15., 34., MUTED);
    c.caption(
        if loading { "MAPPING..." } else { "N  /  UP" },
        1152.,
        28.,
        12.,
        102.,
        MINT,
    );
    let rows = atlas.rows().collect::<Vec<_>>();
    let filter = ["All places", "Challenges", "Teleports"][atlas.filter as usize];
    if !moving {
        c.rect(-1700., 68., 2082., 578., INK);
        c.caption(filter, 30., 92., 22., 246., WHITE);
        c.caption(&format!("{:03}", rows.len()), 310., 96., 16., 58., MUTED);
        let selected = atlas.focus == 0;
        c.rect(20., 134., 342., 48., if selected { MINT } else { NIGHT });
        c.caption(
            "View Map",
            34.,
            148.,
            19.,
            220.,
            if selected { NIGHT } else { MINT },
        );
        c.caption(
            "A",
            330.,
            151.,
            14.,
            24.,
            if selected { NIGHT } else { WHITE },
        );
        let start = atlas
            .focus
            .saturating_sub(5)
            .min(rows.len().saturating_sub(10));
        for (row, &id) in rows.iter().enumerate().skip(start).take(10) {
            let p = &atlas.pins[id];
            let active = row + 1 == atlas.focus;
            let y = 195. + (row - start) as f32 * 44.;
            let (tag, color) = label(p);
            if active {
                c.rect(20., y, 342., 42., MINT);
            } else {
                c.rect(30., y + 42., 320., 1., [0.15, 0.23, 0.25, 1.]);
            }
            c.caption(
                &name(assets, p),
                32.,
                y + 13.,
                16.,
                222.,
                if active { NIGHT } else { WHITE },
            );
            c.caption(
                tag,
                269.,
                y + 16.,
                10.,
                83.,
                if active { INK } else { color },
            );
        }
        if rows.len() > 10 {
            let total = rows.len() as f32;
            c.rect(
                371.,
                195. + 440. * start as f32 / total,
                3.,
                4400. / total,
                MINT,
            );
        }
        if rows.is_empty() {
            c.caption("No entries for this filter", 32., 212., 15., 304., MUTED);
        }
    } else {
        c.rect(21., 85., 220., 36., NIGHT);
        c.caption(
            &format!("{filter}   /   {}", rows.len()),
            35.,
            96.,
            14.,
            192.,
            MINT,
        );
    }
    let key = if moving {
        if selected.is_some() {
            "A   Select"
        } else {
            "LS   Move"
        }
    } else if atlas.focus == 0 {
        "A   View Map"
    } else {
        "A   Select"
    };
    let hints = if moving {
        [
            key,
            "D-pad   Cycle",
            "LT / RT   Zoom",
            "X   Filter",
            "Y   Fit",
            "RS   Home",
            "B   List",
        ]
    } else {
        [
            key,
            "D-pad   Browse",
            "Left / Right   Page",
            "X   Filter",
            "Y   Fit",
            "",
            "B   Back",
        ]
    };
    for (i, text) in hints.into_iter().enumerate() {
        let x = [30., 212., 417., 664., 826., 972., 1140.][i];
        c.caption(
            text,
            x,
            675.,
            15.,
            if i == 2 { 216. } else { 158. },
            if i == 0 { MINT } else { WHITE },
        );
    }
    if let Some((popup, index)) = popup {
        let local = |id: &str| assets.localize(id).unwrap_or_else(|_| id.into());
        c.rect(-1700., -1000., 4700., 2800., [0., 0., 0., 0.55]);
        c.rect(310., 246., 660., 226., NIGHT);
        c.caption(&local(popup.title()), 337., 273., 19., 606., GOLD);
        c.caption(&local(popup.description()), 337., 318., 18., 606., WHITE);
        for (n, title) in popup.options().iter().enumerate() {
            let y = 364. + n as f32 * 44.;
            if index == n {
                c.rect(330., y, 620., 41., MINT);
            }
            c.caption(
                &local(title),
                346.,
                y + 12.,
                16.,
                584.,
                if index == n { NIGHT } else { WHITE },
            );
        }
    }
}
