//! Published APT coordinates are in 1280x720 stage units. Only bind visual
//! layers. Host controllers still own every selection, preview and action.
use super::*;
#[path = "package_hubs.rs"]
pub(in crate::marker_ui::studio::menus) mod hubs;

pub(in crate::marker_ui::studio::menus) fn pointer(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
) -> Option<()> {
    picker_arrow(c, x, y, "arrow1")
}

fn picker_arrow(c: &mut Canvas<'_>, x: f32, y: f32, label: &str) -> Option<()> {
    let root = stage(c.assets, "s1-picker")?;
    let frame = (c.assets.package_motion.age("picker", None) * root.movie.fps) as usize;
    let mut arrow = Node {
        id: 22,
        frame: frame.min(15),
        ..root
    }
    .at(1)?
    .anim(label)?
    .at(1)?;
    arrow.frame = if frame < 60 { frame } else { 20 + frame % 40 };
    arrow.matrix = concatenate(
        Matrix {
            tx: x - 2.,
            ty: y,
            a: 0.69,
            d: 0.69,
            ..IDENTITY
        },
        arrow.matrix,
    );
    arrow.entries()?;
    let start = c.out.len();
    arrow.art(c);
    (c.out.len() > start).then_some(())
}

type Rect = [f32; 4];
const INK: Color = [0.062, 0.055, 0.05, 1.];
const GOLD: Color = [1., 0.83, 0.1, 1.];
const BLUE: Color = [0.24, 0.84, 1., 1.];

fn game() -> usize {
    hud_theme::current().menu_game()
}

// Hold the last frame before the next label. Do not play into the exit,
// the next page, or the demo content on the authoring stage.
#[derive(Clone, Copy)]
struct Entrance<'a> {
    now: Node<'a>,
    rest: Node<'a>,
    depth: Option<i32>,
}
impl<'a> Entrance<'a> {
    fn new(a: &'a Assets, key: &'static str, label: &'static str) -> Option<Self> {
        let mut root = stage(a, key)?;
        let (label, time) = a
            .package_motion
            .open(a, key, label)
            .unwrap_or((label, root.time));
        // core_menu signals IntroComplete on frame 5. SetCategory then
        // dispatches animatein (0xc5ce), rather than starting it on load.
        let lead = if key == "s3-menu" && label == "animatein" {
            root.movie.tracks[0].span("intro")?.len() as f32 / root.movie.fps
        } else {
            0.
        };
        root.time = (time - lead).max(0.);
        let now = if time < lead {
            Node { time, ..root }.anim("intro")?
        } else {
            root.anim(label)?
        };
        let rest = Node {
            time: f32::MAX,
            ..root
        }
        .anim(label)?;
        Some(Self {
            now,
            rest,
            depth: None,
        })
    }
    fn at(self, d: i32) -> Option<Self> {
        Some(Self {
            now: self.now.at(d)?,
            rest: self.rest.at(d)?,
            depth: self.depth.or(Some(d)),
        })
    }
    // Carry live text, UVs, thumbnails and nested host controls with their
    // authored parent. Undo letterboxing before applying the relative transform.
    fn carry(self, c: &mut Canvas<'_>, start: usize) {
        motion::transform(
            &mut c.out[start..],
            c.size,
            self.now.matrix,
            self.rest.matrix,
            self.now.colour.apply(WHITE)[3],
        );
        if let Some(d) = self.depth {
            c.assets
                .package_motion
                .save(self.now.key, d, &c.out[start..]);
        }
    }
    fn art(self, c: &mut Canvas<'_>) {
        let start = begin(c);
        self.now.art(c);
        if let Some(d) = self.depth {
            c.assets
                .package_motion
                .save(self.now.key, d, &c.out[start..]);
        }
    }
}

// Canvas coalesces adjacent untextured draws. Keep animated sections separate.
pub(super) fn begin(c: &mut Canvas<'_>) -> usize {
    let n = c.out.len();
    c.out.push(Batch {
        texture: None,
        wrapped: false,
        vertices: Vec::new(),
    });
    n
}
fn location(n: Node<'_>) -> [f32; 2] {
    [n.matrix.tx, n.matrix.ty]
}
fn layers(c: &mut Canvas<'_>, root: Node<'_>, depths: &[i32]) -> Option<()> {
    for &d in depths {
        let first = begin(c);
        root.at(d)?.art(c);
        if root.id == 0 {
            c.assets.package_motion.save(root.key, d, &c.out[first..]);
        }
    }
    Some(())
}

// The panel control consists of independently sized fills and four rotated
// corner stamps. Its design-time 16px square is not the final panel size.
fn panel3(c: &mut Canvas<'_>, [x, y, w, h]: Rect, title: &str) -> Option<()> {
    panel_frame3(c, [x, y, w, h])?;
    c.rect(x, y + 49., w, 1., [0.58, 0.82, 0.95, 0.42]);
    c.rect(
        x + 14.,
        y + 48.,
        (c.measure(title, 20.) + 12.).min(w - 28.),
        3.,
        BLUE,
    );
    c.text(title, x + 17., y + 14., 20., w - 34., WHITE);
    Some(())
}

pub(super) fn panel_frame3(c: &mut Canvas<'_>, [x, y, w, h]: Rect) -> Option<()> {
    let panel = stage(c.assets, "s3-panel")?.at(1)?;
    let parts = panel.at(17)?;
    let shadow = panel.at(1)?;
    for (d, dx, dy) in [
        (1, 0., 0.),
        (5, w - 24., 0.),
        (7, w - 24., h - 24.),
        (9, 0., h - 24.),
    ] {
        shadow.shift(x - 240. + dx, y - 120. + dy).at(d)?.art(c);
    }
    let p = parts.shift(x - parts.matrix.tx, y - parts.matrix.ty);
    for (d, dx, dy) in [
        (3, 0., 0.),
        (5, w - 16., 0.),
        (7, w - 16., h - 16.),
        (9, 0., h - 16.),
    ] {
        // panelTopLeft and its rotated copies are white masks. Bind the
        // colour of the adjacent header/core fill, including its opacity.
        let fill = p.at(if dy == 0. { 15 } else { 13 })?.at(1)?;
        let paint = fill
            .movie
            .geometry
            .shape(fill.id as i32)?
            .elements
            .first()?;
        let mut corner = p.shift(dx, dy).at(d)?;
        corner.colour.scale = fill
            .colour
            .apply(paint.colour)
            .map(|v| (255. * v).round() as u8);
        corner.art(c);
    }
    for (d, l, t, width, height) in [
        (15, 8., 0., w - 16., 8.),
        (15, 0., 8., w, 42.),
        (13, 0., 50., w, h - 58.),
        (13, 8., h - 8., w - 16., 8.),
    ] {
        let mut fill = p.at(d)?;
        fill.matrix.tx = x + l;
        fill.matrix.ty = y + t;
        fill.scale(width / 16., height / 16.).art(c);
    }
    Some(())
}

// menu_part_glow is a 640-stage control. Expand only the two mFills,
// keeping the mirrored end caps and their three edge lights unscaled in X.
pub(in crate::marker_ui::studio::menus) fn glow(
    c: &mut Canvas<'_>,
    [x, y, w, h]: Rect,
) -> Option<()> {
    let mut root = stage(c.assets, "s3-glow")?.at(1)?;
    let age = c.assets.package_motion.age("picker", None);
    if age != f32::MAX {
        root.time = age;
    }
    root.matrix = Matrix {
        tx: x + w / 2.,
        ty: y + h / 2.,
        d: h / 52.,
        ..IDENTITY
    };
    let light = root.cycle();
    let base = light.at(11)?;
    let size = (w - 32.).max(16.);
    let first = c.out.len();
    for strip in [light.at(1)?, base.at(1)?] {
        for (d, sign) in [(1, -1.), (9, 1.)] {
            let mut edge = strip.at(d)?;
            edge.matrix.tx = x + w / 2. + sign * (size / 2. + if strip.id == 7 { 12. } else { 8. });
            edge.art(c);
        }
        let mut fill = strip.at(4)?;
        fill.matrix.tx = x + w / 2. - size / 2.;
        fill.scale(size / 16., 1.).art(c);
    }
    for (d, sign) in [(11, -1.), (19, 1.)] {
        let mut cap = base.at(d)?;
        cap.matrix.tx = x + w / 2. + sign * size / 2.;
        cap.art(c);
    }
    (c.out.len() > first).then_some(())
}

fn strip(c: &mut Canvas<'_>, [x, y, w, h]: Rect, film: bool, light: bool) {
    if film {
        c.rect(x, y, w, h, if light { INK } else { GOLD });
        super::super::super::packages::arrow(c, x, y + h / 2.);
    } else {
        if glow(c, [x, y, w, h]).is_some() {
            return;
        }
        c.rect(x, y, w, h, [0.065, 0.43, 0.64, 1.]);
        c.rect(x, y, w, 2., BLUE);
        c.rect(x, y + h - 2., w, 2., BLUE);
        c.rect(x, y, 4., h, WHITE);
    }
}
fn footer(c: &mut Canvas<'_>, [x, y, w, h]: Rect, buttons: &[(&str, &str)]) {
    c.rect(x, y, w, h, [0.015, 0.02, 0.03, 0.89]);
    prompts(c, x + 16., y + (h - 12.) / 2., w - 32., buttons);
}
fn body(c: &mut Canvas<'_>, lines: &[String], [x, y, w, h]: Rect, color: Color) {
    let pitch = (h / lines.len().max(1) as f32).min(25.);
    for (i, line) in lines.iter().enumerate() {
        let size = (pitch * 0.69).min(15.);
        c.text(
            line,
            x,
            y + pitch * i as f32,
            size * (w / c.measure(line, size).max(1.)).min(1.),
            w,
            color,
        );
    }
}
fn rows(
    c: &mut Canvas<'_>,
    items: &[Line],
    selected: usize,
    [x, y, w, h]: Rect,
    limit: usize,
    light: bool,
) {
    let n = limit.min(items.len());
    let first = selected.saturating_sub(n / 2).min(items.len() - n);
    let pitch = h / limit as f32;
    for (i, row) in items.iter().skip(first).take(n).enumerate() {
        let top = y + pitch * i as f32;
        let active = first + i == selected;
        if !row.disabled { c.hit(x, top, w, pitch, i+first, 0x1000); }
        let film = game() == 1;
        if !film
            && let Some(picker) = stage(c.assets, "s3-picker")
            && let Some(rule) = picker.path(&[1, 1, 1, 1, 1, 1, 1])
        {
            let rule = Node {
                matrix: Matrix {
                    tx: x,
                    ty: top + pitch - 2.,
                    a: w / 256.,
                    ..IDENTITY
                },
                ..rule
            };
            rule.art(c);
        }
        if active {
            strip(c, [x, top, w, pitch - 2.], film, light);
        }
        let fg = if active && film {
            if light { GOLD } else { INK }
        } else if light {
            INK
        } else {
            WHITE
        };
        let fg = if row.disabled {
            [fg[0], fg[1], fg[2], 0.54]
        } else {
            fg
        };
        let size = (pitch * 0.48).min(if row.value.is_empty() { 18. } else { 15. });
        let right = if row.value.is_empty() {
            0.
        } else {
            (c.measure(&row.value, size) + 14.).min(w * 0.43)
        };
        let y = top + (pitch - size) * 0.5 - 1.;
        c.row_text(&row.text, x + 12., y, size, w - right - 28., fg, active);
        if right > 0. {
            c.row_text(
                &row.value,
                x + w - right - 6.,
                y,
                size,
                right - 10.,
                fg,
                active,
            );
        }
    }
    if n < items.len() {
        let tick = h / items.len() as f32;
        c.rect(
            x + w + 2.,
            y + tick * first as f32,
            3.,
            tick * n as f32,
            if light { INK } else { WHITE },
        );
    }
}

fn book<'a>(c: &mut Canvas<'a>) -> Option<Entrance<'a>> {
    let page = Entrance::new(c.assets, "s1-book", "from_game")?;
    layers(c, page.now, &[1, 3, 5, 7, 17, 19])?;
    page.at(21)
}

fn phone<'a>(c: &mut Canvas<'a>, category: i32) -> Option<Entrance<'a>> {
    let stage = Entrance::new(c.assets, "s1-phone", "from_game")?;
    // Sidekick registration enables the shared backdrop, without bands.
    hubs::backdrop(c);
    stage.at(1)?.art(c);
    let case = stage.at(11)?;
    let front = case.now.anim("intro")?;
    let start = begin(c);
    front.art(c);
    c.assets
        .package_motion
        .save(stage.now.key, 11, &c.out[start..]);
    // The shortcut rail slides along the keyboard, outside the tilting LCD.
    // Stop on the open frame even when browsing a long playlist.
    let mut rail = stage.now.at(18)?;
    rail.frame = ((rail.time * rail.movie.fps) as usize).min(50);
    if let Some(strip) = rail.at(1) {
        for depth in [1, 3, 5, 7, 9, 15] {
            if let Some(icon) = strip.at(depth) {
                icon.anim(if depth == category { "on" } else { "off" }).unwrap_or(icon).art(c);
            }
        }
    }
    // The Sidekick lid moves independently of the case. The display
    // artwork inside it is tilted even with an identity parent transform.
    let lid = front.at(6)?;
    let mut now = lid.shift(260., 170.);
    now.matrix = concatenate(
        now.matrix,
        Matrix {
            a: 0.99,
            b: -0.074,
            c: 0.067,
            d: 0.99,
            ..IDENTITY
        },
    );
    let rest = Node {
        matrix: Matrix {
            tx: 302.,
            ty: 144.,
            ..IDENTITY
        },
        ..case.rest
    };
    Some(Entrance {
        now,
        rest,
        depth: Some(11),
    })
}

// The exported tab symbol has no placement on the control's root track.
// Expand its center independently so the end caps stay at native scale.
fn tabs(c: &mut Canvas<'_>, names: &[&str], current: usize, x: f32, y: f32, w: f32) {
    let width = (w / names.len() as f32).min(219.);
    for (i, &name) in names.iter().enumerate() {
        let active = i == current;
        let x = x + i as f32 * width;
        if let Some(t) = stage(c.assets, "s3-tabs") {
            c.assets.package_motion.focus("tabs", current);
            let tab = Node {
                id: 92,
                time: c.assets.package_motion.age("tabs", Some(i)),
                ..t
            }
            .shift(x + 6., y);
            if let Some(t) = tab
                .anim(if active { "selected" } else { "unselected" })
                .and_then(|t| t.at(if active { 14 } else { 1 }))
            {
                let (left, middle, right) = if active { (1, 3, 5) } else { (4, 1, 7) };
                if let Some(edge) = t.at(left) {
                    edge.art(c);
                }
                if let Some(edge) = t.shift(width - 52., 0.).at(right) {
                    edge.art(c);
                }
                if let Some(mid) = t.at(middle) {
                    mid.scale((width - 36.) / 16., 1.).art(c);
                }
            }
        }
        c.rect(x + 6., y, width - 12., 26., if active { BLUE } else { INK });
        c.text(
            name,
            x + 19.,
            y + 6.,
            13.,
            width - 34.,
            if active { INK } else { DIM },
        );
    }
}

// Use the title and artist fields inside mcSongs0. The housing already
// rotates the LCD, so remove the tilt on the imported list before binding.
fn phone_songs(
    c: &mut Canvas<'_>,
    items: &[Line],
    selected: usize,
    editing: bool,
    x: f32,
    y: f32,
) -> Option<()> {
    let (key, depth, next, field, controls) = if editing {
        ("s1-edit", 29, 45, 13, 0)
    } else {
        ("s1-audio", 58, 63, 1, 3)
    };
    let mut page = stage(c.assets, key)?.at(5)?;
    if !editing {
        page = page.anim("musicplayer")?;
        rows(
            c,
            items.get(..controls)?,
            selected,
            [x + 23., y + 55., 714., 93.],
            3,
            false,
        );
    }
    page.matrix = IDENTITY;
    let mut first = page.at(depth)?;
    let pitch = page.at(next)?.matrix.ty - first.matrix.ty;
    first.matrix.tx = x + 60.;
    first.matrix.ty = y + 60. + controls as f32 * 31.;
    let cap = ((y + 373. - first.matrix.ty) / pitch).floor().max(1.) as usize;
    let start = selected
        .saturating_sub(cap / 2)
        .min(items.len().saturating_sub(cap))
        .max(controls);
    for (i, row) in items.iter().skip(start).take(cap).enumerate() {
        c.assets.package_motion.focus("songs", selected);
        first.time = c.assets.package_motion.age("songs", Some(i + start));
        let active = i + start == selected;
        let cell = first.shift(0., pitch * i as f32).anim(if active {
            "highlight"
        } else {
            "unhighlight"
        })?;
        let t = cell.matrix.ty;
        if !row.disabled { c.hit(x+22., t, 714., pitch, i+start, 0x1000); }
        if active {
            c.rect(x + 20., t, 720., pitch - 1., [0.1, 0.34, 0.52, 1.]);
        }
        let (song, artist) = row.text.split_once("  /  ").unwrap_or((&row.text, ""));
        let tint = if active || row.value == "Playing" {
            GOLD
        } else {
            WHITE
        };
        c.text(&row.value, x + 28., t + 9., 12., 75., tint);
        cell.at(field)?.label(c, song, 355., Some(tint))?;
        cell.at(field + 1)?.label(c, artist, 238., Some(tint))?;
    }
    Some(())
}

fn songs(
    c: &mut Canvas<'_>,
    track: Entrance<'_>,
    items: &[Line],
    selected: usize,
    editing: bool,
) -> Option<()> {
    let content = track.rest.at(58)?.anim("musicplayer")?;
    let mut first = content.at(43)?;
    let second = content.at(57)?;
    let pitch = second.matrix.ty - first.matrix.ty;
    let [x, y] = location(first);
    let controls = if editing { 0 } else { 3 };
    if items.len() < controls {
        return None;
    }
    if !editing {
        rows(
            c,
            &items[..3],
            selected,
            [x - 32., y - 112., 730., 93.],
            3,
            false,
        );
    }
    let cap = if editing { 12 } else { 9 };
    let start = selected
        .saturating_sub(cap / 2)
        .min(items.len().saturating_sub(cap))
        .max(controls);
    let dy = if editing { -95. } else { 0. };
    c.text("Song", x + 25., y + dy - 16., 11., 286., BLUE);
    c.text("Artist", x + 363., y + dy - 16., 11., 283., BLUE);
    for (i, row) in items.iter().skip(start).take(cap).enumerate() {
        c.assets.package_motion.focus("songs", selected);
        first.time = c.assets.package_motion.age("songs", Some(i + start));
        let active = i + start == selected;
        let dy = dy + i as f32 * pitch;
        if !row.disabled { c.hit(x-32., y+dy, 730., pitch, i+start, 0x1000); }
        let cell = first
            .shift(0., dy)
            .anim(if active { "selected" } else { "unselected" })?;
        let (song, artist) = row.text.split_once("  /  ").unwrap_or((&row.text, ""));
        if active {
            c.rect(x - 32., y + dy, 730., pitch - 1., [0.05, 0.21, 0.32, 1.]);
        }
        let tint = Some(if active || row.value == "Playing" {
            BLUE
        } else {
            WHITE
        });
        cell.at(1)?.label(c, song, 310., tint)?;
        cell.at(2)?.label(c, artist, 283., tint)?;
        if editing {
            cell.at(5)?
                .anim(if row.value == "On" { "on" } else { "off" })?
                .art(c);
        }
        if row.value == "Playing" {
            cell.at(9)?.anim("on")?.art(c);
        }
    }
    Some(())
}

// Both panels in mcMenu are registered at the same point in the design
// movie. Set their live offsets here, as for the external preview feed.
// The host exposes four world options. Keep the three animated slider
// slots in their original order and put Security below the last slot.
fn slider_bars(
    c: &mut Canvas<'_>,
    instance: Node<'_>,
    i: usize,
    active: bool,
    count: f32,
) -> Option<()> {
    let [vx, vy] = location(instance.at(1)?);
    let mut bar = instance.at(6)?.at(1)?;
    bar.time = c.assets.package_motion.age("picker", Some(i));
    for index in 0..10 {
        bar.matrix.tx = vx + index as f32 * 21.;
        bar.matrix.ty = vy + 3.;
        bar.anim(if (index as f32) < count {
            if active { "on" } else { "on_noglow" }
        } else {
            "off"
        })?
        .art(c);
    }
    Some(())
}

pub(in crate::marker_ui::studio::menus) fn free_skate(
    c: &mut Canvas<'_>,
    items: &[Line],
    selected: usize,
    can_switch: bool,
    preview: Option<&str>,
) -> Option<()> {
    let split = items.len().checked_sub(4)?;
    if !(2..=3).contains(&split) {
        return None;
    }
    let switch_skater = can_switch && selected == split - 2;
    let player = &c.assets.package_motion;
    player.focus("picker", selected);
    if game() == 3 {
        // freeskate_options 0x924 disables auto-centering. The original
        // mContent contains just traffic, pedestrians and AI skaters.
        let stage = Entrance::new(c.assets, "s3-free", "intro")?.at(1)?;
        let first = begin(c);
        let [x, y] = location(stage.rest.at(1)?);
        let mut content = stage.rest.at(86)?;
        content.matrix.tx = x + 16.;
        content.matrix.ty = y + 58.;
        const WIDTH: f32 = 260. + 32.;
        const HEIGHT: f32 = 204. + 58. + 52.;
        panel3(c, [x, y, WIDTH, HEIGHT], "Free Skate")?;
        for (j, depth) in [67, 33, 1].into_iter().enumerate() {
            let index = split + j;
            let item = &items[index];
            let active = selected == index;
            let control = content.at(depth)?;
            let mut instance =
                self::stage(c.assets, if j < 2 { "s3-slider" } else { "s3-selector" })?.at(1)?;
            instance.matrix = control.matrix;
            if j < 2 {
                instance.time = player.age("picker", Some(index));
                instance = instance.anim(if active { "selected" } else { "unselected" })?;
            }
            let label = instance.at(3)?;
            let left = label.matrix.tx;
            let top = label.matrix.ty;
            if active {
                glow(
                    c,
                    [
                        x + 11.,
                        top - 2.,
                        WIDTH - 22.,
                        if j == 2 { 50. } else { 60. },
                    ],
                )?;
            }
            c.row_text(&item.text, left + 6., top + 3., 18., 216., WHITE, active);
            if j < 2 {
                slider_bars(c, instance, index, active, item.value.parse().ok()?)?;
                c.text(&item.value, left + 220., top + 33., 15., 40., WHITE);
            } else {
                c.text(&item.value, left + 6., top + 25., 15., 214., BLUE);
            }
        }
        prompts(
            c,
            x + 20.,
            y + HEIGHT - 29.,
            WIDTH - 40.,
            &[("A", "Start"), ("B", "Back")],
        );
        // The host adds Security and character/location selection. Keep
        // these out of the three registered rows, retaining host order.
        let side = x + WIDTH + 24.;
        panel3(c, [side, y, 742., HEIGHT], "Skater / Location")?;
        let row_width = if preview.is_some() { 312. } else { 694. };
        for (j, index) in (0..split).chain([split + 3]).enumerate() {
            rows(
                c,
                &items[index..=index],
                usize::from(index != selected),
                [side + 18., y + 68. + j as f32 * 45., row_width, 45.],
                1,
                false,
            );
        }
        if let Some(key) = preview {
            c.image(key, side + 342., y + 65., 384., 216.);
        }
        // Start already has a button in the original world panel. Keep
        // the per-choice hint inside the narrow column beside the photo.
        let base = y + HEIGHT - 46.;
        if switch_skater {
            prompts(c, side + 21., base, row_width, &[("X", "Switch skater")]);
        } else {
            c.text(
                "Left / Right   Change",
                side + 21.,
                base,
                13.,
                row_width,
                WHITE,
            );
        }
        stage.carry(c, first);
        return Some(());
    }
    let scene = Entrance::new(c.assets, "s1-free", "from_other")?;
    hubs::backdrop(c);
    layers(c, scene.now, &[1, 3, 5, 7, 9, 11, 13, 15, 17])?;
    let menu = scene.at(19)?;
    let first = begin(c);
    let mut screen = menu.rest;
    screen.time = player.age("picker", None);
    let screen = screen.anim(if selected >= split {
        "1text"
    } else if selected == split - 1 {
        "3location"
    } else {
        "2characters"
    })?;
    fn offset(mut node: Node<'_>, x: f32) -> Node<'_> {
        node.matrix.tx += x;
        node
    }
    let mut world = offset(screen.at(1)?, -66.);
    let picture = offset(screen.at(41)?, 336.);
    let slot = selected.saturating_sub(split).min(3);
    let before = player
        .previous("picker")
        .unwrap_or(selected)
        .saturating_sub(split)
        .min(3);
    let movement = match (slot, before > slot) {
        (0, _) => "10",
        (1, true) => "21",
        (1, false) => "01",
        (2, true) => "32",
        (2, false) => "12",
        (3, _) => "23",
        _ => unreachable!(),
    };
    if before == slot {
        world.time = f32::MAX;
    }
    let world = world.anim(movement)?;
    classic::face(c, "studio-tradebld");
    for (n, title) in [(world, "Free Skate"), (picture, "Skater / Location")] {
        let image = n.at(1)?;
        image.art(c);
        let [x, y] = location(image);
        c.rect(x + 14., y + 11., 366., 366., [0.02, 0.02, 0.015, 0.76]);
        c.text(title, x + 38., y + 24., 23., 324., GOLD);
    }
    let [x, y] = location(picture.at(1)?);
    if let Some(key) = preview {
        c.image(key, x + 31., y + 61., 332., 186.75);
    }
    rows(
        c,
        &items[..split],
        selected,
        [x + 31., y + 253., 332., 112.],
        3,
        false,
    );
    for (i, depth) in [27, 15, 6, 6].into_iter().enumerate() {
        let slider = world.at(depth)?;
        let [x, y] = location(slider);
        let y = y + if i == 3 { 76. } else { 0. };
        let active = selected == i + split;
        let row = &items[split + i];
        let h = if i == 3 {
            16.
        } else {
            world.at([37, 25, 13][i])?.matrix.a * 20.
        };
        c.text(
            &row.text,
            x + 21.,
            y - h - 3.,
            h,
            251.,
            if active { GOLD } else { WHITE },
        );
        if active {
            let depths = if i < 2 { [7, 9] } else { [4, 6] };
            for d in depths {
                let mut arrow = slider.at(d)?;
                if i == 3 {
                    arrow.matrix.ty += 76.;
                }
                arrow.art(c);
            }
        }
        c.rect(x + 19., y + 2., 199., 30., if active { GOLD } else { INK });
        c.text(
            &row.value,
            x + 31.,
            y + 7.,
            17.,
            172.,
            if active { INK } else { WHITE },
        );
    }
    let help = if switch_skater {
        "X   Switch skater"
    } else {
        "Left / Right   Change"
    };
    hubs::outlined(c, help, 239., 570., 16., 752., WHITE);
    menu.carry(c, first);
    let buttons = [("B", "Back"), ("A", "Start")];
    if hubs::letterbox(c, "Free Skate", &buttons).is_none() {
        footer(c, [220., 603., 765., 40.], &buttons);
    }
    Some(())
}

// The reference picker shows six 36-unit rows on a 302 by 334 card.
// Scroll extra chapters without moving the card or reindexing actions.
fn chapter_window(len: usize, selected: usize) -> std::ops::Range<usize> {
    let count = len.min(6);
    let first = (selected + 1).saturating_sub(count).min(len - count);
    first..first + count
}

#[test]
fn chapter_window_keeps_the_focused_action_on_the_card() {
    for len in [2, 4, 5, 6, 8, 16, 20] {
        for selected in 0..len {
            let visible = chapter_window(len, selected);
            assert!(visible.contains(&selected));
            assert!(visible.end <= len);
            assert_eq!(visible.len(), len.min(6));
        }
    }
    assert_eq!(chapter_window(8, 5), 0..6);
    assert_eq!(chapter_window(8, 7), 2..8);
    assert_eq!(chapter_window(8, 0), 0..6);
}

fn chapters3(
    c: &mut Canvas<'_>, title: &str, items: &[Line], selected: usize,
    buttons: &[(&str, &str)],
) -> Option<()> {
    let paper = [0.88, 0.83, 0.72, 1.];
    let pitch = 36.;
    let visible = chapter_window(items.len(), selected);
    let count = visible.len();
    let first = visible.start;
    classic::face(c, "studio-futuraheavy");
    let labels: Vec<_> = buttons
        .iter()
        .map(|&(_, key)| localized(c.assets, key))
        .collect();
    let prompt_width = labels
        .iter()
        .map(|s| c.measure(s, 15.).min(108.) + 43.)
        .sum::<f32>();
    let width = items
        .iter()
        .map(|v| c.measure(&v.text, 18.) + 42.)
        .fold(
            302_f32
                .max(c.measure(title, 29.) + 42.)
                .max(prompt_width + 20.),
            f32::max,
        )
        .min(780.);
    let height = 118. + pitch * count as f32;
    let x = (1280. - width) * 0.5;
    let y = (720. - height) * 0.5;
    c.rect(x - 4., y - 2., width + 8., height + 7., [0., 0., 0., 0.5]);
    c.rect(x, y, width, height, paper);
    panel_frame3(c, [x, y + 7., width, height - 48.])?;
    c.text(title, x + 18., y + 13., 29., width - 36., paper);
    for (i, row) in items.iter().enumerate().skip(first).take(count) {
        let top = y + 61. + pitch * (i - first) as f32;
        if !row.disabled { c.hit(x, top, width, pitch, i, 0x1000); }
        let active = selected == i;
        if active {
            let len = (c.measure(&row.text, 18.) + 34.).min(width - 12.);
            glow(c, [x + 6., top, len, pitch])?;
        }
        let ink = if row.disabled {
            [0.36, 0.4, 0.44, 1.]
        } else if active {
            [112. / 255., 187. / 255., 1., 1.]
        } else {
            [56. / 255., 85. / 255., 112. / 255., 1.]
        };
        c.menu_row(&row.text, x + 18., top + 7., 18., width - 36., ink, active);
    }
    let mut bx = x + width - prompt_width - 4.;
    for (&(key, _), label) in buttons.iter().zip(labels) {
        let by = y + height - 30.;
        c.prompt(key, bx, by, WHITE);
        bx += c.text(&label, bx + 31., by, 15., 108., INK) + 43.;
    }
    Some(())
}

// GameSettings CreateOptions (options 0x1047..0x13fb) stacks controls
// by GetHeight. Keep a sliding window for longer Unlimited-only pages.
fn settings3(
    c: &mut Canvas<'_>,
    title: &str,
    items: &[Line],
    selected: usize,
    help: &str,
    buttons: &[(&str, &str)],
) -> Option<()> {
    let scene = Entrance::new(c.assets, "s3-settings", "intro")?.at(1)?;
    if !items.is_empty() && items.iter().all(|line| line.value.is_empty()) && buttons.len() <= 4 {
        let start = begin(c);
        chapters3(c, title, items, selected, buttons)?;
        scene.carry(c, start);
        return Some(());
    }
    classic::face(c, "studio-futuraheavy");
    let [x, y] = location(scene.rest.at(1)?);
    let [left, top] = location(scene.rest.path(&[88, 1])?);
    let option = stage(c.assets, "s3-option")?.at(1)?;
    let selector = stage(c.assets, "s3-selector")?.at(1)?;
    let slider = stage(c.assets, "s3-slider")?.at(1)?;
    let width = 1280. - x * 2.;
    let height = 720. - y * 2.;
    let start = begin(c);
    panel3(c, [x, y, width, height], title)?;
    let controls: Vec<_> = items
        .iter()
        .map(|item| {
            let fraction = item
                .value
                .trim_end()
                .strip_suffix('%')
                .and_then(|n| n.trim().parse::<f32>().ok())
                .filter(|v| (0.0..=100.0).contains(v));
            let (component, pitch) = if item.child || item.value.is_empty() {
                (option, 36.)
            } else if fraction.is_some() {
                (slider, 72.)
            } else {
                (selector, 58.)
            };
            (component, pitch, fraction)
        })
        .collect();
    let bottom = y + height - 82.;
    let mut first = selected;
    let mut available = bottom - top - controls.get(selected)?.1;
    while first > 0 && available >= controls[first - 1].1 {
        first -= 1;
        available -= controls[first].1;
    }
    let mut pos = top;
    for (i, &(mut instance, pitch, fraction)) in controls.iter().enumerate().skip(first) {
        if pos + pitch > bottom {
            break;
        }
        let active = i == selected;
        let item = &items[i];
        instance.matrix = Matrix {
            tx: left,
            ty: pos,
            ..IDENTITY
        };
        let text = instance.at(if pitch == 36. { 1 } else { 3 })?;
        let tx = text.matrix.tx;
        let right = x + width - 36.;
        if !item.disabled { c.hit(left, pos, right-left, pitch, i, 0x1000); }
        if active {
            glow(c, [left - 13., pos, right - left + 17., pitch])?;
        }
        let color = if item.disabled {
            DIM
        } else if active {
            WHITE
        } else {
            [0.77, 0.85, 0.91, 1.]
        };
        c.row_text(
            &item.text,
            tx,
            text.matrix.ty + 6.,
            18.,
            right - tx,
            color,
            active,
        );
        if pitch > 36. {
            let line = instance.at(if fraction.is_some() { 1 } else { 4 })?;
            let [vx, vy] = location(line);
            if let Some(percent) = fraction {
                slider_bars(c, instance, i, active, percent / 10.)?;
                c.text(
                    &item.value,
                    vx + 227.,
                    vy - 12.,
                    16.,
                    right - vx - 227.,
                    color,
                );
            } else {
                // Keep the two selector end caps at native size.
                let len = (c.measure(&item.value, 15.) + 28.).clamp(94., right - vx - 16.);
                let rail = line.at(1)?;
                rail.at(1)?.art(c);
                rail.shift(len - 16., 0.).at(5)?.art(c);
                rail.at(3)?.scale((len - 16.) / 8., 1.).art(c);
                c.text(
                    &item.value,
                    vx + 10.,
                    vy - 11.,
                    15.,
                    len - 20.,
                    if active { BLUE } else { color },
                );
            }
        }
        pos += pitch;
    }
    if first > 0 || pos < top + controls.iter().map(|v| v.1).sum::<f32>() {
        let tick = (bottom - top) / items.len() as f32;
        c.rect(
            x + width - 15.,
            top + selected as f32 * tick,
            3.,
            tick,
            BLUE,
        );
    }
    if !help.is_empty() {
        let helper = scene.rest.path(&[88, 69, 3])?;
        c.text(
            help,
            helper.matrix.tx,
            bottom + 9.,
            14.,
            x + width - helper.matrix.tx - 25.,
            WHITE,
        );
    }
    prompts(c, left, bottom + 43., width - 92., buttons);
    scene.carry(c, start);
    Some(())
}

pub(in crate::marker_ui::studio::menus) fn list(
    c: &mut Canvas<'_>,
    tag: &str,
    title: &str,
    items: &[Line],
    selected: usize,
    help: &str,
    buttons: Option<&[(&str, &str)]>,
) -> Option<()> {
    list_with_browser(c,tag,title,items,selected,help,buttons,None)
}

pub(in crate::marker_ui::studio::menus) fn list_with_browser(
    c: &mut Canvas<'_>,
    tag: &str,
    title: &str,
    items: &[Line],
    selected: usize,
    help: &str,
    buttons: Option<&[(&str, &str)]>,
    browser: Option<&skate2_core::ui::lobby_browser::Snapshot>,
) -> Option<()> {
    c.assets.package_motion.focus("picker", selected);
    if matches!(
        (tag, title),
        ("SKATE 2", "Unlimited") | ("UNLIMITED", "Paused")
    ) {
        return hubs::hub(c, title, items, selected, help, buttons);
    }
    let film = game() == 1;
    if film && tag == "UNLIMITED" && title == "Online Options" {
        return hubs::pause(c, title, items, selected, help, buttons);
    }
    if film && tag == "PAUSE SETTINGS" {
        return hubs::pause(c, title, items, selected, help, buttons);
    }
    let key =
        match (film, tag, title) {
            (true, "AUDIO" | "MUSIC PLAYER" | "CONTACTS", _) => "s1-phone",
            (true, "SKATE PROFILE", _) => "s1-book",
            (true, "UNLIMITED", "Mods" | "Installed Content" | "Downloadable Content") => "s1-phone",
            (true, "REPLAY EDITOR" | "HALL OF MEAT" | "SLAPPY'S BLOG", _) => "s1-settings",
            (true, "SETTINGS" | "MODS", _) => "s1-settings",
            (true, "UNLIMITED", "Play" | "Options") => "s1-settings",
            (true, "UNLIMITED", "Extras") => "s1-extras",
            (true, "UNLIMITED", "Free Skate") => "s1-free",
            (true, "UNLIMITED", "Skate.Reel" | "Online" | "Lobby Browser")
            | (true, "ONLINE" | "SESSION", _) => "s1-phone",
            (false, "AUDIO" | "MUSIC PLAYER", _) => "s3-audio",
            (false, "SKATE PROFILE", _) => "s3-profile",
            (
                false,
                "CONTACTS" | "REPLAY EDITOR" | "HALL OF MEAT" | "SLAPPY'S BLOG" | "SETTINGS",
                _,
            ) => "s3-settings",
            (false, "MODS", _) | (false, "UNLIMITED", "Options") => "s3-settings",
            (false, "UNLIMITED", "Extras") => "s3-extras",
            (false, "UNLIMITED", "Free Skate") | (false, "PARTY PLAY", _) => "s3-free",
            (false, "UNLIMITED", "Mods" | "Installed Content" | "Downloadable Content") => "s3-dlc",
            (false, "UNLIMITED", "Skate.Reel" | "Online" | "Lobby Browser")
            | (false, "ONLINE", _) => "s3-reel",
            _ => return None,
        };
    // options intro frame 2 calls ScreenManager.EnableDimmer(true).
    if key == "s3-settings"
        && tag == "SETTINGS"
        && let Some(dimmer) = Entrance::new(c.assets, "s3-dimmer", "intro").and_then(|n| n.at(1))
    {
        dimmer.art(c);
    }
    if tag == "SETTINGS" || tag == "PARTY PLAY" || key == "s3-dlc" {
        // Set the initial section before the first layer is saved.
        if c.assets.panel_motion.contains_key(key) {
            c.assets
                .package_motion
                .open(c.assets, key, if film { "from_other" } else { "intro" });
            c.assets.package_motion.section(key, title);
            c.assets.package_motion.focus("picker", selected);
        }
    }
    let action = if title == "Free Skate" {
        "Start"
    } else if items.get(selected).is_some_and(|r| !r.child) {
        "Change"
    } else {
        "Select"
    };
    let default = [("A", action), ("B", "Back")];
    let buttons = buttons.unwrap_or(&default);
    if key == "s3-settings" && matches!(tag,"SETTINGS"|"MODS"|"UNLIMITED") {
        return settings3(c, title, items, selected, help, buttons);
    }
    if key == "s3-dlc" {
        // mMainDLC contains two external controls. Bind the list and offer
        // description independently. Never play the console storefront.
        let stage = Entrance::new(c.assets, key, "intro")?.at(1)?;
        let [x, y] = location(stage.rest.at(1)?);
        let dlc = stage.rest.at(52)?;
        let [left, top] = location(dlc.at(20)?);
        let [right, desc] = location(dlc.at(39)?);
        let first = begin(c);
        panel3(c, [x, y, 790., 526.], title)?;
        rows(c, items, selected, [left, top, 382., 380.], 10, false);
        c.text(
            &items.get(selected)?.text,
            right,
            top + 22.,
            20.,
            289.,
            BLUE,
        );
        let lines = super::super::wrap(help, 34);
        body(c, &lines, [right, desc, 286., 255.], WHITE);
        footer(c, [x + 20., y + 473., 750., 38.], buttons);
        stage.carry(c, first);
        return Some(());
    }
    if key == "s1-book" {
        let page = book(c)?;
        let start = begin(c);
        classic::face(c, "studio-newcourierblot");
        c.text(tag, 254., 155., 17., 312., WHITE);
        c.text(title, 658., 118., 16., 345., WHITE);
        classic::face(c, "studio-tradebld");
        let n = items.len().min(20);
        let first = selected.saturating_sub(10).min(items.len() - n);
        for (i, x) in [247., 656.].into_iter().enumerate() {
            let begin = first + i * 10;
            if begin < first + n {
                rows(
                    c,
                    &items[begin..(begin + 10).min(first + n)],
                    selected.checked_sub(begin).unwrap_or(usize::MAX),
                    [x, 199. - i as f32 * 40., 342., 342.],
                    10,
                    true,
                );
            }
        }
        c.text(help, 652., 542., 14., 368., INK);
        footer(c, [224., 625., 824., 44.], buttons);
        page.carry(c, start);
        return Some(());
    }
    let (track, [x, y, w, h], top, count) = if key == "s1-phone" {
        let case = phone(c, match (tag, title) {
            (_, "Skate.Reel") => 5,
            ("CONTACTS", _) => 7,
            ("MUSIC PLAYER" | "AUDIO", _) => 1,
            _ => 3,
        })?;
        (case, [302., 144., 760., 457.], 78., 9)
    } else if film {
        let (label, depth, rect) = match key {
            "s1-free" => ("from_other", 19, [115., 131., 514., 452.]),
            "s1-extras" => ("from_mainmenu", 17, [570., 93., 490., 524.]),
            _ => ("from_other", 53, [458., 74., 614., 572.]),
        };
        let scene = Entrance::new(c.assets, key, label)?;
        if key == "s1-extras" || key == "s1-settings" && matches!(tag,"SETTINGS"|"MODS"|"UNLIMITED") {
            hubs::backdrop(c);
        }
        for e in scene
            .now
            .entries()?
            .iter()
            .filter(|e| e.depth < depth && e.depth != 17)
        {
            let first = begin(c);
            scene.now.place(e).art(c);
            c.assets.package_motion.save(key, e.depth, &c.out[first..]);
        }
        (
            scene.at(depth)?,
            rect,
            68.,
            if key == "s1-free" { 7 } else { 10 },
        )
    } else {
        let stage = Entrance::new(c.assets, key, "intro")?.at(1)?;
        let p = stage.rest.at(1)?;
        let [x, y] = location(p);
        let (w, h, top, n) = match key {
            "s3-audio" if title == "Music Player" => (688., 282., 91., 3),
            "s3-audio" if matches!(title, "Ambient" | "Custom") => (688., 244., 91., 1),
            "s3-audio" => (824., 580., 91., 12),
            "s3-free" => (476., 506., 74., 7),
            "s3-profile" => (826., 550., 119., 10),
            "s3-reel" => (826., 576., 107., 10),
            _ => (568., 542., 69., 10),
        };
        (stage, [x, y, w, h], top, n)
    };
    let x = if matches!(tag, "SLAPPY'S BLOG" | "HALL OF MEAT")
        || key == "s3-settings" && tag == "CONTACTS"
    {
        66.
    } else {
        x
    };
    let w = if matches!(tag, "SLAPPY'S BLOG" | "HALL OF MEAT")
        || key == "s3-settings" && tag == "CONTACTS"
    {
        520.
    } else {
        w
    };
    let start = begin(c);
    if key == "s1-extras" || key == "s1-settings" && matches!(tag,"SETTINGS"|"MODS"|"UNLIMITED") {
        let [px, py] = location(track.rest);
        classic::face(c, "studio-newcourierblotstroke");
        let shared = c.assets.panel_motion.contains_key("s1-letterbox");
        if !shared {
            c.text(title, px, py - 50., 26., w - 62., INK);
        }
        hubs::picker(c, items, selected, [px, py, w - 64., 40.], 10, false)?;
        c.text(help, px, py + 405., 14., w - 64., INK);
        if !shared {
            footer(c, [px - 32., py + 430., w, 40.], buttons);
        }
        track.carry(c, start);
        if shared {
            classic::face(c, "studio-tradebld");
            hubs::letterbox(c, title, buttons);
        }
        return Some(());
    }
    if key == "s1-phone" && (matches!(title, "Online" | "Lobby Browser" | "Skate.Reel") || matches!(tag, "ONLINE" | "SESSION")) {
        // Keep the Sidekick chrome, the paper list and the note in the
        // same lid space, including while the handset is opening.
        classic::face(c, "studio-tradebld");
        let navy = [0.075, 0.11, 0.205, 1.];
        let session = tag == "SESSION";
        let split = x + 310.;
        let (screen, highlight) = if !session {
            ("s1-directory", 18)
        } else if title.contains("Location") {
            ("s1-location", 41)
        } else if items.iter().any(|line| !line.value.is_empty()) {
            ("s1-event-picker", 41)
        } else {
            ("s1-session", 33)
        };
        let movie = stage(c.assets, screen)?;
        // Both screens are registered at the bottom of the 84-unit
        // header. Remove the exported handset tilt here. The moving lid
        // reapplies it to the whole screen once, including the UVs.
        let register = |c: &mut Canvas<'_>, mut layer: Node<'_>| {
            layer.matrix = Matrix { tx: x, ty: y + 80., ..IDENTITY };
            layer.art(c);
        };
        register(c, movie.at(1)?);
        if !session {
            let mut home = movie.at(39)?;
            home.matrix = Matrix { tx: x, ty: y + 80., ..IDENTITY };
            // mcInactive owns the mounted paper and note. The other
            // children are service thumbnails we do not have locally.
            home.at(33)?.art(c);
            register(c, movie.at(79)?);
        }
        let account = if title == "Online" { items.get(4).map(|line| line.value.as_str()) } else { None };
        c.text(account.filter(|s| !s.is_empty()).unwrap_or("skate.   /   Unlimited"), x + 18., y + 12., 15., w - 170., GOLD);
        classic::face(c, "studio-newcourierblot");
        c.text(title, x + 18., y + 43., 20., w - 155., WHITE);
        classic::face(c, "studio-tradebld");
        // Show occupancy of the highlighted room. No simulated friends or
        // service counts. The account badge comes from the handset itself.
        let room = browser.and_then(|page| page.lobbies.get(selected));
        if let Some(room) = room && let Some(mut badge) = stage(c.assets, "s1-phone")?.path(&[18,20,2]) {
            badge.matrix = Matrix { tx: x + w - 153., ty: y + 21., ..IDENTITY };
            badge.at(1)?.art(c);
            c.text(&room.seats(), x + w - 93., y + 26., 16., 80., WHITE);
        }
        for (i, &(button, action)) in buttons.iter().enumerate() {
            let step = (422. / buttons.len() as f32).min(145.);
            let bx = x + w - (buttons.len() - i) as f32 * step;
            c.prompt(button, bx, y + 92., WHITE);
            c.text(&localized(c.assets, action).to_uppercase(), bx + 30., y + 92., 15., step - 35., WHITE);
        }
        let (top, pitch, count, inset, right) = if session {
            for (i, line) in c.lines(help, 16., w - 44.).iter().take(4).enumerate() {
                c.text(line, x + 22., y + 115. + i as f32 * 22., 16., w - 44., WHITE);
            }
            (y + 230., 27., 8, 28., x + w - 15.)
        } else {
            (y + 93., 30., 10, 28., split - 10.)
        };
        let first = selected.saturating_sub(count / 2).min(items.len().saturating_sub(count));
        for (i, item) in items.iter().enumerate().skip(first).take(count) {
            let row = top + pitch * (i - first) as f32;
            let active = i == selected;
            let text_x = x + inset;
            if active {
                let mut bar = movie.at(highlight)?.anim("highlight")?.at(1)?;
                bar.matrix = Matrix {
                    a: if session { 1. } else { 0.41 },
                    d: pitch / 33.,
                    tx: x + if session { 31. } else { 9. },
                    ty: row + 5.,
                    ..IDENTITY
                };
                bar.art(c);
            }
            if !item.disabled { c.hit(x, row, right - x, pitch, i, 0x1000); }
            let ink = if item.disabled { [0.37, 0.4, 0.46, 1.] }
                else if active { navy } else { [0.25, 0.31, 0.46, 1.] };
            let limit = if session && !item.value.is_empty() { 325. } else { right - text_x };
            c.menu_row(&item.text, text_x, row + 5., 18., limit, ink, active);
            if session {
                c.menu_row(&item.value, x + 365., row + 5., 18., w - 390., ink, active);
            }
        }
        if !session {
            // Use the same already-uploaded location still as the original
            // browser. Imported spots without an image keep the paper note.
            if let Some(room) = room {
                let key = format!(r"fe\source\images\locations\{}", room.image).to_ascii_lowercase();
                if c.assets.textures.contains_key(&key) {
                    c.rect(x + 365., y + 321., 132., 84., WHITE);
                    c.image(&key, x + 370., y + 326., 122., 68.);
                }
            }
            let note = items.get(selected).filter(|entry| title != "Online" && !entry.value.is_empty())
                .map_or(help, |entry| entry.value.as_str());
            let lines = c.lines(note, 17., 174.);
            let top = y + 208. + 11. * (5 - lines.len().min(5)) as f32;
            for (i, line) in lines.iter().take(5).enumerate() {
                c.text(line, x + 454., top + i as f32 * 22., 17., 174., navy);
            }
        }
        track.carry(c, start);
        return Some(());
    }
    if key == "s1-phone" {
        c.rect(x, y, w, h, [0.02, 0.055, 0.09, 0.89]);
        c.rect(x, y, w, 51., [0.1, 0.31, 0.5, 1.]);
        c.text(title, x + 25., y + 15., 21., w - 160., WHITE);
    } else if film {
        c.rect(x, y, w, h, [0.028, 0.024, 0.016, 0.73]);
        classic::face(c, "studio-newcourierblotstroke");
        c.text(title, x + 26., y + 17., 27., w - 65., GOLD);
        classic::face(c, "studio-tradebld");
    } else {
        panel3(c, [x, y, w, h], title)?;
        if top > 80. {
            let (labels, index): (&[&str], usize) = match key {
                "s3-profile" => (
                    &["Statistics", "Personal bests"],
                    usize::from(title == "Personal bests"),
                ),
                "s3-audio" => (
                    &["Ambient", "Playlist", "Custom"],
                    match title {
                        "Playlist" | "Edit Playlist" => 1,
                        "Custom" => 2,
                        "Music Player" => selected,
                        _ => 0,
                    },
                ),
                _ => (
                    &["Skate.Reel", "Online"],
                    usize::from(title != "Skate.Reel"),
                ),
            };
            tabs(c, labels, index, x + 15., y + 55., w - 30.);
        }
    }
    if title == "Music Player" && tag == "AUDIO" {
        // Source is a single selection. The Sidekick uses a vertical list,
        // while the three tabs above are the selector on the later player.
        let row = items.get(selected)?;
        if film {
            rows(
                c,
                items,
                selected,
                [x + 23., y + top, w - 46., 147.],
                3,
                false,
            );
        }
        let detail = if row.disabled {
            "Turn off Custom to return to in-game music."
        } else {
            match selected {
                0 => "Adjust the volume of music playing around the city.",
                1 => "Play tracks from the soundtrack and edit your playlist.",
                _ => "Show and control music playing through Windows.",
            }
        };
        let at = if film { y + 273. } else { y + 122. };
        c.rect(x + 25., at - 17., w - 50., 1., [0.57, 0.78, 0.92, 0.36]);
        c.text(detail, x + 25., at, 16., w - 50., WHITE);
    } else if key == "s1-phone" && matches!(title, "Playlist" | "Edit Playlist") {
        phone_songs(c, items, selected, title == "Edit Playlist", x, y)?;
    } else if key == "s3-audio" && matches!(title, "Playlist" | "Edit Playlist") {
        songs(c, track, items, selected, title == "Edit Playlist")?;
    } else {
        rows(
            c,
            items,
            selected,
            [x + 23., y + top, w - 46., h - top - 87.],
            count,
            false,
        );
    }
    c.text(
        help,
        x + 24.,
        y + h - 73.,
        12. * ((w - 48.) / c.measure(help, 12.).max(1.)).min(1.),
        w - 48.,
        DIM,
    );
    footer(c, [x, y + h - 46., w, 46.], buttons);
    track.carry(c, start);
    Some(())
}

pub(in super::super) fn guide(
    c: &mut Canvas<'_>,
    items: &[Line],
    selected: usize,
    desc: &str,
    goofy: bool,
    buttons: &[(&str, &str)],
    movie: &ui::trick_guide_movie::TrickGuideMovie,
) -> Option<()> {
    c.assets.package_motion.focus("picker", selected);
    let name = items.get(selected)?.text.as_str();
    let stance = if goofy { "Goofy" } else { "Regular" };
    let (track, start, gx, gy, draw_host) = match game() {
        1 => {
            let stage = Entrance::new(c.assets, "s1-guide", "from_game")?;
            layers(c, stage.now, &[1, 3, 5, 7])?;
            let list = stage.at(23)?;
            list.at(1)?.art(c);
            list.at(15)?.art(c);
            let first = begin(c);
            let [x, y] = location(list.rest.at(25)?);
            c.rect(x - 40., y - 103., 396., 58., INK);
            c.text("TRICK GUIDE", x - 22., y - 86., 23., 255., GOLD);
            c.text(stance, x + 248., y - 80., 14., 88., WHITE);
            c.rect(x - 40., y - 43., 396., 273., [0.98, 0.95, 0.84, 0.94]);
            rows(c, items, selected, [x - 27., y - 32., 366., 252.], 7, true);
            list.carry(c, first);
            let card = stage.at(67)?;
            card.at(1)?.art(c);
            let first = begin(c);
            let [x, y] = location(card.rest.at(65)?);
            c.rect(x - 13., y - 41., 420., 143., [0.045, 0.039, 0.03, 0.91]);
            c.text(name, x, y - 27., 16., 350., GOLD);
            body(c, &wrap(desc, 48), [x, y + 4., 389., 89.], WHITE);
            let mut key = name
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .collect::<String>()
                .to_ascii_lowercase();
            if key == "nollie" {
                key = "Nollie".into();
            } else if let Some(n) = key.strip_prefix("nollie") {
                key = format!("n_{n}");
            }
            let gesture = card.rest.at(25)?.anim(&key);
            if let Some(mut arrow) = gesture {
                arrow.matrix.tx = 461.;
                arrow.matrix.ty = 375.;
                if goofy {
                    arrow.matrix.a *= -1.;
                }
                arrow.scale(2.4, 2.4).art(c);
            }
            footer(c, [590., 622., 461., 46.], buttons);
            (card, first, 170., 361., gesture.is_none())
        }
        3 => {
            let track = Entrance::new(c.assets, "s3-guide", "intro")?.at(1)?;
            let [x, y] = location(track.rest.at(1)?);
            let content = track.rest.at(88)?;
            let [lx, ly] = location(content.path(&[55, 1])?);
            let [_, gy] = location(content.path(&[3, 1])?);
            let start = begin(c);
            panel3(c, [x, y, 377., 590.], "Trick Guide")?;
            rows(
                c,
                items,
                selected,
                [lx - 14., ly + 4., 333., 240.],
                7,
                false,
            );
            content.at(1)?.art(c);
            c.text(stance, x + 18., gy + 4., 12., 160., BLUE);
            c.text(name, x + 18., gy + 99., 17., 339., WHITE);
            body(c, &wrap(desc, 40), [x + 18., gy + 128., 339., 88.], DIM);
            footer(c, [x, y + 542., 377., 48.], buttons);
            (track, start, x + 18., gy + 57., true)
        }
        _ => return None,
    };
    if draw_host
        && let Some(snapshot) = &movie.shown
        && let Some(group) = part(
            &movie.root,
            &["mBottomPanel", "mBottomInner", "mcGestureButtonGroup"],
        )
    {
        let s = if game() == 3 { 0.63 } else { 0.77 };
        let m = Matrix {
            tx: gx + 65. * s * (4 - snapshot.slots.len().min(4)) as f32,
            ty: gy,
            a: s,
            d: s,
            ..IDENTITY
        };
        ui::flatten_projected(
            c.assets,
            group,
            m,
            ui::Colour::default(),
            c.size,
            c.out,
            true,
            None,
        )
        .ok()?;
    }
    track.carry(c, start);
    Some(())
}

// Keep world, cursor and pin coordinates together. The registration point
// for mMapImage is separate from the animated list on both stages.
pub(in super::super) struct Atlas<'a> {
    track: Entrance<'a>,
    pub(in super::super) bounds: Rect,
    x: f32,
    top: f32,
    height: f32,
}
impl<'a> Atlas<'a> {
    pub(in super::super) fn open(a: &'a Assets) -> Option<Self> {
        match game() {
            1 => {
                let track = Entrance::new(a, "s1-map", "from_other")?;
                let [x, y] = location(track.rest.at(32)?);
                Some(Self {
                    track,
                    bounds: [x + 285., 76., 1110., 610.],
                    x,
                    top: y - 81.,
                    height: 421.,
                })
            }
            3 => {
                let track = Entrance::new(a, "s3-map", "intro")?;
                let [x, y] = location(track.rest.path(&[17, 14])?);
                Some(Self {
                    track,
                    bounds: [x + 401., y, 1172., y + 529.],
                    x,
                    top: y,
                    height: 529.,
                })
            }
            _ => None,
        }
    }
    pub(in super::super) fn background(&self, c: &mut Canvas<'_>) {
        if game() == 1 {
            let _ = layers(c, self.track.now, &[3, 7, 9, 19, 21]);
        }
    }
    pub(in super::super) fn map(&self, c: &mut Canvas<'_>, start: usize) {
        if let Some(n) = self.track.at(if game() == 1 { 1 } else { 3 }) {
            n.carry(c, start);
        }
    }
    pub(in super::super) fn picker(
        &self,
        c: &mut Canvas<'_>,
        map: &ui::map_movie::MapMovie,
        buttons: &[(&str, &str)],
    ) -> Option<()> {
        let film = game() == 1;
        let track = self.track.at(if film { 32 } else { 17 })?;
        let x = self.x;
        let y = self.top;
        let w = if film { 272. } else { 400. };
        let start = begin(c);
        let details = map.previous_info.is_some() || map.previous_hom.is_some();
        if film {
            track.rest.art(c);
            c.rect(x, y, w, 81., INK);
        } else {
            panel3(c, [x, y, w, self.height], "Challenge Map")?;
            let frame = track.rest.at(14)?;
            if details {
                frame.at(3)?.art(c);
            } else {
                frame.anim("menu")?.art(c);
            }
        }
        let title = map.previous_info.as_ref().map_or_else(
            || {
                if map.previous_hom.is_some() {
                    "Hall of Meat"
                } else {
                    &map.title
                }
            },
            |i| &i.title,
        );
        let all = &map.previous_rows;
        let selected = map.previous_selected.unwrap_or(0);
        c.assets.package_motion.focus("picker", selected);
        if film {
            c.text("CHALLENGE MAP", x + 16., y + 13., 11., 180., GOLD);
        }
        c.text(
            title,
            x + 16.,
            y + if film { 38. } else { 62. },
            19.,
            w - 100.,
            WHITE,
        );
        if let Some(info) = &map.previous_info {
            c.rect(
                x + 6.,
                y + 85.,
                w - 12.,
                self.height - 91.,
                [0.03, 0.045, 0.05, 0.93],
            );
            if let Some(p) = &info.property {
                let mut at = y + 100.;
                if let Some(key) = &p.image {
                    let ph = (self.height * 0.29).min((w - 40.) * 0.55);
                    c.image(key, x + 0.5 * (w - ph * 1.82), at, ph * 1.82, ph);
                    at += ph + 12.;
                }
                let mut text = wrap(&p.description, if film { 30 } else { 43 });
                text.push(p.price.clone());
                if let Some(cash) = &p.cash {
                    text.push(format!("Cash    {cash}"));
                }
                body(
                    c,
                    &text,
                    [x + 17., at, w - 34., y + self.height - at - 65.],
                    WHITE,
                );
            }
            strip(
                c,
                [x + 15., y + self.height - 49., w - 30., 35.],
                film,
                false,
            );
            c.text(
                &localized(c.assets, info.option),
                x + 28.,
                y + self.height - 40.,
                15.,
                w - 56.,
                if film { INK } else { WHITE },
            );
        } else if let Some(paths) = &map.previous_hom {
            c.rect(
                x + 6.,
                y + 85.,
                w - 12.,
                self.height - 91.,
                [0.03, 0.045, 0.05, 0.93],
            );
            let pitch = (self.height - 110.) / paths.len().max(1) as f32;
            for (i, p) in paths.iter().enumerate() {
                let at = y + 97. + pitch * i as f32;
                c.text(
                    &format!("{:02}   /   {} of {}", i + 1, p.reached, p.total),
                    x + 18.,
                    at,
                    13.,
                    w - 36.,
                    accent(),
                );
                body(
                    c,
                    &wrap(&p.objective, if film { 32 } else { 46 }),
                    [x + 18., at + 20., w - 36., pitch - 23.],
                    WHITE,
                );
            }
        } else {
            c.text(
                &format!("{}/{}", (selected + 1).min(all.len()), all.len()),
                x + w - 77.,
                y + if film { 44. } else { 65. },
                12.,
                67.,
                DIM,
            );
            let lines = all
                .iter()
                .map(|(name, enabled)| Line {
                    disabled: !*enabled,
                    ..Line::link(name.clone())
                })
                .collect::<Vec<_>>();
            if film {
                c.rect(x + 7., y + 81., w - 14., 328., [0.98, 0.95, 0.87, 0.91]);
            }
            rows(
                c,
                &lines,
                selected,
                [
                    x + 14.,
                    y + 92.,
                    w - 28.,
                    if film { self.height - 113. } else { 303. },
                ],
                9,
                film,
            );
        }
        // The Skate 3 menu frame has a separate 109px compartment
        // below its scrolling region. The details frame is continuous.
        if !film && !details {
            let columns = buttons.len().div_ceil(2).max(2);
            for (i, pair) in buttons.chunks(columns).enumerate() {
                prompts(c, x + 18., y + 448. + i as f32 * 39., w - 36., pair);
            }
            track.carry(c, start);
            return Some(());
        }
        track.carry(c, start);
        let start = begin(c);
        footer(c, [x, 635., self.bounds[2] - x, 49.], buttons);
        self.track.at(if film { 23 } else { 17 })?.carry(c, start);
        Some(())
    }
}

// Journal entries, team results and paired details have independently
// updated body content. Keep the page behind it in the same column.
pub(in super::super) fn inset(
    c: &mut Canvas<'_>,
    rect: Rect,
    tag: &str,
    title: &str,
) -> Option<()> {
    let [x, y, w, h] = rect;
    if game() == 3 {
        panel3(c, rect, tag)?;
        c.text(title, x + 20., y + 61., 17., w - 40., BLUE);
    } else {
        let mut page = stage(c.assets, "s1-book")?.path(&[19, 1, 3])?;
        page.matrix = Matrix {
            a: w / 512.,
            d: h / 608.,
            tx: x + w / 2.,
            ty: y + h / 2.,
            ..IDENTITY
        };
        page.art(c);
        c.rect(x, y, w, h, [0.035, 0.025, 0.02, 0.88]);
        c.rect(x, y, w, 35., INK);
        c.text(tag, x + 21., y + 12., 12., w - 42., GOLD);
        c.text(title, x + 21., y + 48., 21., w - 42., WHITE);
    }
    Some(())
}

pub(in super::super) fn report(
    c: &mut Canvas<'_>,
    column: &Column,
    tag: &str,
    title: &str,
    lines: &[String],
    buttons: &[(&str, &str)],
) -> Option<()> {
    let film = game() == 1;
    if film && tag.starts_with("ANNALS") {
        let page = book(c)?;
        let start = begin(c);
        classic::face(c, "studio-newcourierblot");
        c.text(tag, 248., 154., 14., 328., WHITE);
        c.text(title, 655., 117., 15., 347., WHITE);
        classic::face(c, "studio-tradebld");
        let half = lines.len().div_ceil(2);
        body(c, &lines[..half], [247., 201., 337., 340.], INK);
        body(c, &lines[half..], [656., 161., 355., 371.], INK);
        footer(c, [226., 618., 840., 44.], buttons);
        page.carry(c, start);
        return Some(());
    }
    if film
        && matches!(column, Column::Single)
        && matches!(tag, "CHALLENGE" | "SKATE 101" | "CAREER")
    {
        let reward = tag == "CAREER";
        let (key, header) = match tag {
            "CHALLENGE" => ("s1-offer", 7),
            "SKATE 101" => ("s1-lesson", 10),
            _ => ("s1-rewards", 49),
        };
        let scene = Entrance::new(c.assets, key, "intro")?;
        let card = scene.at(3)?;
        let head = scene.at(header)?;
        scene.at(1)?.art(c);
        if reward {
            layers(c, card.now, &[1, 3, 10])?;
        } else {
            layers(
                c,
                card.now,
                if tag == "CHALLENGE" { &[1, 3] } else { &[1, 2] },
            )?;
        }
        head.art(c);
        let start = begin(c);
        let y = if reward { 163. } else { 128. };
        c.rect(411., y, 460., 76., [0.035, 0.03, 0.02, 0.93]);
        c.text(tag, 426., y + 12., 12., 416., GOLD);
        c.text(title, 426., y + 35., 21., 425., WHITE);
        head.carry(c, start);
        let start = begin(c);
        let top = y + 76.;
        c.rect(411., top, 460., 271., [0.975, 0.96, 0.89, 0.67]);
        body(c, lines, [431., top + 19., 417., 231.], INK);
        footer(c, [411., top + 271., 460., 50.], buttons);
        card.carry(c, start);
        return Some(());
    }
    if !film && tag == "SKATE 101" {
        let lesson = Entrance::new(c.assets, "s3-lesson", "intro")?;
        let holder = lesson.at(1)?;
        let [x, y] = location(holder.rest.at(1)?);
        let start = begin(c);
        panel3(c, [x, y, 622., 423.], "")?;
        holder.rest.path(&[86, 10])?.art(c);
        c.text(title, x + 192., y + 14., 18., 411., WHITE);
        body(c, lines, [x + 196., y + 74., 403., 273.], WHITE);
        footer(c, [x + 172., y + 370., 450., 53.], buttons);
        holder.carry(c, start);
        lesson.at(88)?.art(c);
        return Some(());
    }
    if !film && tag == "CAREER" {
        let reward = Entrance::new(c.assets, "s3-rewards", "intro")?
            .at(1)?
            .at(1)?;
        let [x, y] = location(reward.rest.at(15)?);
        let start = begin(c);
        panel3(c, [x, y, 724., 482.], title)?;

        let grid = reward.now.at(195)?.anim("list_intro")?;
        if lines.len() <= 6 {
            for (i, line) in lines.iter().enumerate() {
                let cell = grid.at(101 - 20 * i as i32)?;
                let [l, t] = location(cell);
                c.rect(l, t, 321., 65., [0.015, 0.052, 0.079, 0.92]);
                if let Some(tile) = cell.anim("intro").and_then(|n| n.at(9)) {
                    tile.art(c);
                }
                body(c, &wrap(line, 33), [l + 12., t + 9., 297., 49.], WHITE);
            }
        } else {
            body(c, lines, [x + 30., y + 84., 665., 308.], WHITE);
        }
        footer(c, [x, y + 429., 724., 53.], buttons);
        reward.carry(c, start);
        return Some(());
    }
    let primary = matches!(column, Column::Primary);
    let other = matches!(column, Column::Secondary);
    let (track, [x, y, w, h]) = if film {
        let (key, label, depth) = if tag == "SPONSOR" {
            ("s1-sponsor", "from_game", 31)
        } else if tag.starts_with("REPLAY") {
            ("s1-replay", "intro", 5)
        } else {
            ("s1-offer", "intro", 3)
        };
        let root = Entrance::new(c.assets, key, label)?;
        if tag == "SPONSOR" {
            layers(c, root.now, &[1, 4, 8, 12, 42])?;
        }
        (
            root.at(depth)?,
            [
                if other {
                    667.
                } else if primary {
                    86.
                } else {
                    302.
                },
                104.,
                if other || primary { 526. } else { 676. },
                506.,
            ],
        )
    } else {
        let key = if tag.starts_with("ANNALS") || tag == "RESULTS" {
            "s3-profile"
        } else if tag.starts_with("REPLAY") {
            "s3-replay"
        } else {
            "s3-offer"
        };
        let root =
            Entrance::new(c.assets, key, "intro")?.at(if key == "s3-replay" { 3 } else { 1 })?;
        let rect = if key == "s3-replay" {
            [280., 114., 720., 486.]
        } else if other {
            [660., 102., 535., 510.]
        } else if key == "s3-profile" {
            [227., 92., 826., 541.]
        } else {
            let [x, y] = location(root.rest.at(1)?);
            [x, y, if primary { 518. } else { 430. }, 570.]
        };
        (root, rect)
    };
    let start = begin(c);
    if film {
        c.rect(x, y, w, h, INK);
        c.rect(x + 6., y + 78., w - 12., h - 136., [0.97, 0.95, 0.87, 1.]);
        c.text(tag, x + 23., y + 12., 12., w - 46., GOLD);
        c.text(title, x + 23., y + 37., 21., w - 46., WHITE);
    } else {
        panel3(c, [x, y, w, h], tag)?;
        if tag == "CHALLENGE" {
            let header = stage(c.assets, "s3-info")?.path(&[1, 104])?;
            header
                .shift(x + 16. - header.matrix.tx, y + 83. - header.matrix.ty)
                .at(1)?
                .art(c);
        }
        c.text(title, x + 25., y + 68., 18., w - 50., BLUE);
    }
    body(
        c,
        lines,
        [x + 25., y + 109., w - 50., h - 180.],
        if film { INK } else { WHITE },
    );
    if !buttons.is_empty() {
        footer(c, [x, y + h - 49., w, 49.], buttons);
    }
    track.carry(c, start);
    Some(())
}

pub(in crate::marker_ui::studio::menus) fn library(
    c: &mut Canvas<'_>,
    f: &skate2_core::ui::replay_editor::Footage,
) -> Option<()> {
    let film = game() == 1;
    let track = if film {
        phone(c, 5)?
    } else {
        Entrance::new(c.assets, "s3-reel", "intro")?.at(1)?
    };
    let start = begin(c);
    let (x, y, w, h) = if film {
        (302., 144., 760., 457.)
    } else {
        let [x, y] = location(track.rest.at(1)?);
        (x, y, 826., 576.)
    };
    let kind = if !f.replay { "Photos" } else if film { "Videos" } else { "Replays" };
    let mut title = format!("Skate.Reel    /    {kind}");
    if !f.items.is_empty() {
        title.push_str(&format!("      {} / {}", f.selected + 1, f.items.len()));
    }
    if film {
        c.rect(x, y, w, h, [0.025, 0.075, 0.13, 0.96]);
        c.text(&title, x + 24., y + 20., 19., w - 48., WHITE);
    } else {
        panel3(c, [x, y, w, h], &title)?;
    }
    let pitch = (w - 32.) / 3.;
    for (i, item) in f.items.iter().skip(f.first).take(6).enumerate() {
        let l = x + 20. + (i % 3) as f32 * pitch;
        let t =
            y + if film { 59. } else { 97. } + (i / 3) as f32 * (if film { 170. } else { 199. });
        let width = pitch - 9.;
        let height = width * 9. / 16.;
        let active = i + f.first == f.selected;
        c.rect(
            l - 3.,
            t - 3.,
            width + 6.,
            height + 30.,
            if active { accent() } else { INK },
        );
        c.image(
            &crate::replay_media::texture_key(f.replay, item.slot),
            l,
            t,
            width,
            height,
        );
        c.text(
            &localized(c.assets, &item.location),
            l + 5.,
            t + height + 6.,
            12.,
            width - 10.,
            if active { INK } else { WHITE },
        );
    }
    let switch = ("X", if f.replay { "Photos" } else { "Replays" });
    let bar = [x, y + h - 46., w, 46.];
    if f.items.is_empty() {
        let empty = if f.replay { "No saved replays" } else { "No saved photos" };
        c.text(empty, x + (w - c.measure(empty, 20.)) * 0.5, y + h * 0.5 - 10., 20., w, WHITE);
        footer(c, bar, &[switch, ("B", "Back")]);
    } else {
        footer(c, bar, &[("A", "View"), switch, ("B", "Back")]);
    }
    track.carry(c, start);
    Some(())
}

pub(in super::super) fn photo(c: &mut Canvas<'_>, v: &skate2_core::PhotoSelectView) -> Option<()> {
    let film = game() == 1;
    let track = if film {
        Entrance::new(c.assets, "s1-replay", "intro")?.at(134)?
    } else {
        Entrance::new(c.assets, "s3-photo", "intro")?.at(1)?
    };
    let start = begin(c);
    let y = if film {
        586.
    } else {
        track.rest.at(21)?.matrix.ty
    };
    let label = if v.requested {
        "Saving photo"
    } else {
        "Challenge photo"
    };
    if film {
        track.rest.at(15)?.art(c);
        c.rect(268., y, 744., 54., INK);
        c.text(label, 290., y + 16., 20., 399., GOLD);
    } else {
        track.rest.at(17)?.art(c);
        panel3(c, [268., y, 744., 105.], label)?;
    }
    if v.enable_picking {
        c.text(
            &format!("<  {}  /  {}  >", v.selected + 1, v.num_photos),
            838.,
            y + 16.,
            17.,
            161.,
            WHITE,
        );
        let step = 700. / v.num_photos.max(1) as f32;
        for i in 0..v.num_photos {
            c.rect(
                290. + step * i as f32,
                y + 49.,
                (step - 3.).max(1.),
                4.,
                if i == v.selected { accent() } else { DIM },
            );
        }
    }
    if !v.requested {
        footer(
            c,
            [268., y + 55., 744., 45.],
            &[(
                "A",
                if v.enable_picking {
                    "Select photo"
                } else {
                    "Continue"
                },
            )],
        );
    }
    track.carry(c, start);
    Some(())
}

pub(in crate::marker_ui::studio) struct Skater<'a> {
    track: Entrance<'a>,
    first: usize,
    pub(in crate::marker_ui::studio) offset: f32,
}
impl<'a> Skater<'a> {
    pub(in crate::marker_ui::studio) fn open(c: &mut Canvas<'a>, title: &str) -> Option<Self> {
        let film = game() == 1;
        let key = match game() {
            1 => "s1-create",
            3 => "s3-create",
            _ => return None,
        };
        let root = Entrance::new(c.assets, key, "intro")?;
        let track = root.at(if film { 13 } else { 1 })?;
        let first = begin(c);
        let x = if film {
            // Rotate the landscape CAC Sidekick into the edit column. Keep
            // the housing outside the 384px live viewport, including the
            // long fourth row of Unlimited thumbnails and the wallet.
            let mut page = track.rest;
            page.matrix = Matrix {
                a: 0.,
                b: -1.,
                c: 1.09,
                d: 0.,
                tx: 44.,
                ty: 810.,
            };
            page.art(c);
            c.rect(112., 42., 384., 585., [0.028, 0.022, 0.013, 0.87]);
            c.rect(112., 42., 384., 53., [0.95, 0.91, 0.76, 1.]);
            c.text(title, 132., 60., 21., 258., INK);
            112.
        } else {
            let [x, y] = location(track.rest.at(1)?);
            panel3(c, [x, y, 384., 579.], title)?;
            x
        };
        Some(Self {
            track,
            first,
            offset: x - 34.,
        })
    }
    pub(in crate::marker_ui::studio) fn tile(
        &self,
        c: &mut Canvas<'_>,
        x: f32,
        y: f32,
        active: bool,
    ) -> Option<()> {
        if game() != 3 {
            return None;
        }
        let mut tile = self.track.rest.at(70)?.anim("thumbs")?.at(455)?.at(1)?;
        if active {
            tile.time = c.assets.package_motion.age("picker", None);
        }
        let mut frame = tile
            .anim(if active { "selected" } else { "unselected" })?
            .at(1)?;
        frame.matrix = Matrix {
            tx: x + self.offset + 1.,
            ty: y + 1.,
            a: 84. / 128.,
            d: 84. / 128.,
            ..IDENTITY
        };
        frame.art(c);
        Some(())
    }
    pub(in crate::marker_ui::studio) fn finish(&self, c: &mut Canvas<'_>) {
        self.track.carry(c, self.first);
    }
}

pub(in super::super) struct Replay<'a> {
    track: Entrance<'a>,
    first: usize,
    pub(in super::super) x: f32,
    pub(in super::super) y: f32,
    pub(in super::super) width: f32,
}
impl<'a> Replay<'a> {
    pub(in super::super) fn open(c: &mut Canvas<'a>, mode: u32) -> Option<Self> {
        let (track, x, y, width) = match game() {
            1 => (
                Entrance::new(c.assets, "s1-replay", "intro")?.at(134)?,
                94.,
                579.,
                1092.,
            ),
            3 => (
                Entrance::new(c.assets, "s3-replay", "intro")?.at(3)?,
                229.,
                57.,
                814.,
            ),
            _ => return None,
        };
        let mut track = track;
        if game() == 3 {
            track.rest.at(4)?;
            track.rest.at(306)?;
        } else {
            track.rest.at(15)?;
        }
        let first = begin(c);
        if game() == 3 {
            let mode = match mode {
                0 => "instant",
                1 => "follow",
                2 => "tripod",
                10 => "freecam",
                _ => "main",
            };
            track.rest = track
                .rest
                .anim(mode)
                .filter(|r| r.at(4).is_some() && r.at(306).is_some())
                .unwrap_or(track.rest);
            track.rest.at(4)?.art(c);
            track.rest.at(306)?.art(c);
            c.rect(x, 36., width, 43., [0.01, 0.03, 0.05, 0.78]);
        } else {
            c.rect(0., 528., 1280., 130., [0.019, 0.015, 0.01, 0.86]);
            track.rest.at(15)?.art(c);
        }
        Some(Self {
            track,
            first,
            x,
            y,
            width,
        })
    }
    pub(in super::super) fn caption(
        &self,
        c: &mut Canvas<'_>,
        title: &str,
        status: &str,
        frame: &str,
        label: &str,
        export: &str,
        range: &str,
    ) {
        let (x, y, w) = (self.x, if game() == 3 { 637. } else { 546. }, self.width);
        c.text(title, x + 8., y, 16., w * 0.29, WHITE);
        c.text(status, x + w * 0.31, y, 15., w * 0.14, accent());
        c.text(frame, x + w * 0.46, y, 14., w * 0.21, WHITE);
        c.text(label, x + w * 0.68, y, 14., w * 0.11, DIM);
        c.text(range, x + w * 0.8, y, 13., w * 0.19, WHITE);
        let y = if game() == 3 { 85. } else { 608. };
        c.rect(x + w - 221., y, 221., 28., INK);
        c.text(export, x + w - 211., y + 7., 12., 202., WHITE);
    }
    pub(in super::super) fn finish(
        self,
        c: &mut Canvas<'_>,
        lo: f32,
        hi: f32,
        head: Option<f32>,
        buttons: &[(&str, &str)],
    ) {
        let film = game() == 1;
        for (pos, depth) in [
            (Some(lo), if film { 55 } else { 311 }),
            (Some(hi), if film { 57 } else { 309 }),
            (head, if film { 63 } else { 313 }),
        ] {
            if let Some(x) = pos
                && let Some(mut marker) = self.track.rest.at(depth)
            {
                marker.matrix.tx = x - if depth == 313 { 13. } else { 0. };
                marker.art(c);
            }
        }
        footer(
            c,
            [self.x, if film { 646. } else { 580. }, self.width, 42.],
            buttons,
        );
        self.track.carry(c, self.first);
    }
}

#[test]
#[ignore = "run in a scratch Skate 1 or 3 menu profile with all three games mounted"]
fn mounted_specialized_layouts() {
    use skate2_formats::mount::{MountedBig, SKATE2_ARCHIVES};
    assert!(
        matches!(game(), 1 | 3),
        "select a package in the scratch profile"
    );
    let root = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").unwrap());
    let mut mounts = ui::MountSet::new();
    for spec in SKATE2_ARCHIVES.iter() {
        mounts.push(MountedBig::open(spec.path_under(&root), spec.use_external_header).unwrap());
    }
    let a = Assets::load(&mounts).unwrap();
    let mut map = ui::map_movie::MapMovie::new(&a).unwrap();
    map.title = "Locations".into();
    map.previous_rows = (0..20)
        .map(|i| (format!("Campus Entrance {i}"), i != 1))
        .collect();
    map.previous_selected = Some(9);
    let guide_movie = ui::trick_guide_movie::TrickGuideMovie::new(&a).unwrap();
    let items = [
        "Ollie",
        "Kickflip",
        "Heelflip",
        "Pop Shuvit",
        "360 Flip",
        "Varial Heelflip",
        "Inward Heelflip",
        "Nollie",
        "Nollie Kickflip",
    ]
    .map(|s| Line::link(s.into()));
    // Step the same player used by the renderer with a deterministic clock.
    // Cover held pages, a focus change, interrupted exit, and full release.
    let player = &a.package_motion;
    let t = Instant::now();
    let mut vertices = Vec::new();
    for (ms, index) in [
        (0, Some(0)),
        (2500, Some(0)),
        (2510, Some(3)),
        (2580, Some(3)),
        (2600, None),
        (2640, None),
        (2660, Some(2)),
        (5000, Some(2)),
        (5020, None),
        (9000, None),
    ] {
        vertices.clear();
        player.begin_at(
            game(),
            (1920, 1080),
            t + std::time::Duration::from_millis(ms),
        );
        if let Some(index) = index {
            let mut c = canvas(&a, (1920, 1080), &mut vertices).unwrap();
            list(&mut c, "SKATE 2", "Unlimited", &items, index, "", None).expect("main bindings");
            if ms == 2510 {
                assert_eq!(player.age("picker", Some(0)), 0.);
                assert_eq!(player.age("picker", Some(3)), 0.);
                assert_eq!(player.age("picker", Some(2)), f32::MAX);
            }
            if ms == 2500 {
                if game() == 1 {
                    stage(&a, "s1-backdrop")
                        .unwrap()
                        .at(1)
                        .expect("front background");
                    pointer(&mut c, 340., 210.).expect("menu pointer");
                    picker_arrow(&mut c, 340., 210., "arrow2").expect("pause pointer");
                } else {
                    glow(&mut c, [260., 150., 300., 36.]).expect("menu glow");
                    let label = stage(&a, "s3-hilite").expect("HighlightText");
                    assert_eq!(
                        label.at(1).unwrap().at(2).unwrap().movie.tracks[5]
                            .frames
                            .len(),
                        300
                    );
                    hubs::crossbar_label(&mut c, label, &items[0], true).expect("animated title");
                }
            }
        }
        player.finish(&a, &mut vertices);
        let drawn = vertices.iter().flat_map(|b| &b.vertices).any(|v| v[9] > 0.);
        if ms == 9000 {
            assert!(!drawn);
        } else if ms != 0 && ms != 2660 {
            assert!(drawn, "missing frame at {ms}");
        }
        assert!(
            vertices
                .iter()
                .flat_map(|b| &b.vertices)
                .all(|v| v.iter().all(|f| f.is_finite()))
        );
    }
    if game() == 1 {
        for (ms, request, movie) in [
            (0, 0, "s1-intro"),
            (3300, 0, "s1-intro"),
            (8400, 0, "s1-main"),
            (10000, 0, "s1-skater1"),
            (10100, 1, "s1-main"),
            (11700, 1, "s1-skater2"),
        ] {
            vertices.clear();
            player.begin_at(1, (1280, 720), t + std::time::Duration::from_millis(ms));
            player.focus("skater", request);
            let mut c = canvas(&a, (1280, 720), &mut vertices).unwrap();
            list(&mut c, "SKATE 2", "Unlimited", &items, 0, "", None).unwrap();
            player.finish(&a, &mut vertices);
            if ms != 0 {
                assert!(
                    vertices
                        .iter()
                        .any(|b| b.texture.as_deref().is_some_and(|k| k.starts_with(movie))),
                    "missing {movie} at {ms}"
                );
            }
        }
    }
    let mut out = Vec::new();
    let buttons = [("A", "Select"), ("B", "Back")];
    let mut check = |name: &str, draw: &dyn Fn(&mut Canvas<'_>) -> Option<()>| {
        out.clear();
        let mut c = canvas(&a, (1280, 720), &mut out).unwrap();
        draw(&mut c).unwrap_or_else(|| panic!("missing binding on {name}"));
        assert!(
            out.iter()
                .flat_map(|b| &b.vertices)
                .all(|v| v.iter().all(|f| f.is_finite()))
        );
        assert!(
            out.iter()
                .any(|b| b.texture.is_some() && !b.vertices.is_empty()),
            "{name}"
        );
    };
    for t in [0., 0.5, 1., 4.] {
        super::BOARD_TIME.set(Some(t));
        check("online score and letter results", &super::results::check_mounted);
    }
    super::BOARD_TIME.set(None);
    for n in [2, 4, 5, 8, 16, 20] {
        let members: Vec<_> = (0..n)
            .map(
                |slot| skate2_core::challenge::leaderboard_hud::LobbyMember {
                    name: format!("Player {slot}"),
                    slot,
                    variant: "Freeskate",
                    client: if slot == 0 { "S2R" } else { "S2U" },
                    local: slot == 1,
                    host: slot == 0,
                    watching: slot >= 16,
                },
            )
            .collect();
        check("extended lobby", &|c| {
            super::super::roster::draw(c, game(), "Freeskate", &members);
            Some(())
        });
    }
    // Changing turns must move the single pointer, even when the
    // highlighted local player is still on the other row.
    let mut board = ui::hud_leaderboard_movie::LeaderboardMovie::new(&a).unwrap();
    board.studio_title = "The Kink".into();
    for player in 0..2 {
        board.studio_rows.push(ui::hud_leaderboard_movie::Standing {
            player, rank: player + 1, name: format!("Player {}", player + 1),
            score: "12,345".into(), letters: None, active: false, highlight: player == 0,
        });
    }
    // mcOnlineArrow at depth 129 starts transparent in the intro.
    // Compare all three states on the same settled animation frame.
    super::BOARD_TIME.set(Some(3.));
    let vertices = [-1, 0, 1].map(|active| {
        for row in &mut board.studio_rows { row.active = row.player == active; }
        let mut batches = Vec::new();
        let mut c = canvas(&a, (1280, 720), &mut batches).unwrap();
        super::board(&mut c, &board).unwrap();
        batches.iter().map(|b| b.vertices.len()).sum::<usize>()
    });
    super::BOARD_TIME.set(None);
    assert!(vertices[1] > vertices[0], "no turn marker {vertices:?}");
    assert_eq!(vertices[1], vertices[2], "duplicated turn marker");
    let metadata = ["Artist".to_owned(), "Track".to_owned(), "Album".to_owned()];
    for exit in [None, Some(0.1)] {
        let mut batches = Vec::new();
        assert!(super::now_playing(&a, (1280, 720), &mut batches, &metadata, 3., exit));
        assert!(batches.iter().any(|batch| batch.texture.is_some() && !batch.vertices.is_empty()));
    }
    if game() == 1 {
        for key in ["studio-indytype", "studio-indytype_stroke"] {
            assert!(a.fonts.contains_key(key), "{key}");
        }
        check("online options", &|c| list(c, "UNLIMITED", "Online Options", &items, 2, "", None));
        check("phone directory", &|c| list(c,"UNLIMITED","Online",&items,4,"Edit your name.",Some(&buttons)));
        check("phone locations", &|c| list(c,"SESSION","Location",&items,5,"Choose a location.",Some(&buttons)));
        check("phone event type", &|c| {
            let mut selectors = [Line::link("Game".into())];
            selectors[0].value = "Spot Battle".into();
            list(c,"SESSION","Game",&selectors,0,"",Some(&buttons))
        });
        check("online session", &|c| list(c, "SESSION", "Freeskate", &items, 2, "Choose a location.", None));
        check("pause settings", &|c| list(c, "PAUSE SETTINGS", "Settings", &items, 2, "", None));
        check("player number", &|c| {
            for i in 0..16 { super::player_tile(c, i, 1140., 613.)?; }
            classic::label(c, "Freeskate", [1050., 590., 16., 120.], WHITE);
            Some(())
        });
    }
    if game() == 3 {
        for folder in 0..2 {
            check("reel column", &|c| hubs::core_menu(c, None, &items, 1, "", None, Some(folder)));
        }
    }
    for (tag, title) in [
        ("UNLIMITED", "Paused"),
        ("UNLIMITED", "Mods"),
        ("SETTINGS", "Game Settings"),
        ("UNLIMITED", "Extras"),
        ("UNLIMITED", "Free Skate"),
        ("AUDIO", "Music Player"),
        ("MUSIC PLAYER", "Playlist"),
        ("MUSIC PLAYER", "Edit Playlist"),
        ("SKATE PROFILE", "Personal bests"),
        ("ONLINE", "Lobby Browser"),
    ] {
        check(title, &|c| {
            let sources = ["Ambient", "Playlist", "Custom"].map(|s| Line::link(s.into()));
            let rows: &[Line] = if tag == "AUDIO" { &sources } else { &items };
            if title == "Paused" && game() == 3 {
                use skate2_core::ui::pause_menu::PauseMenuOption as O;
                let actions = [
                    O::Replay,
                    O::Map,
                    O::Profile,
                    O::EditSkater,
                    O::TrickGuide,
                    O::Settings,
                    O::Quit,
                ];
                let rows = actions.map(|o| Line::link(o.localization_key().into()));
                let bindings = actions.map(O::crossbar);
                for i in 0..rows.len() {
                    hubs::core_menu(c, Some(&bindings), &rows, i, "", None, None)?;
                }
                return Some(());
            }
            list(c, tag, title, rows, 2, "Choose a music source.", None)
        });
    }
    for tag in [
        "CHALLENGE",
        "SKATE 101",
        "CAREER",
        "ANNALS OF MEAT",
        "SPONSOR",
        "REPLAY",
    ] {
        check(tag, &|c| {
            report(
                c,
                &Column::Single,
                tag,
                "Mega Compound",
                &[
                    "Beat the high score".into(),
                    "Score 3,000 points in a single line".into(),
                    "Stay in the marked area".into(),
                ],
                &buttons,
            )
        });
    }
    let world = [
        Line::option("Area", "San Vanelona"),
        Line::option("Skater", "Player"),
        Line::option("Location", "Downtown"),
        Line::option("Traffic", "10"),
        Line::option("Pedestrians", "5"),
        Line::option("AI Skaters", "On"),
        Line::option("Security", "Off"),
    ];
    for selected in 0..world.len() {
        check("Free Skate world controls", &|c| {
            free_skate(c, &world, selected, true, None)
        });
    }
    if game() == 3 {
        for count in [8, 14] {
            let chapters = (0..count)
                .map(|_| Line::link("Display Settings".into()))
                .collect::<Vec<_>>();
            for selection in [0, 5, 6, count - 1] {
                check("Settings chapters", &|c| {
                    settings3(c, "Game Settings", &chapters, selection, "", &buttons)
                });
            }
        }
        let mixed = [
            Line::link("Video".into()),
            Line::option("Music", "60%"),
            Line::option("Camera", "High"),
        ];
        for selected in 0..mixed.len() {
            check("Settings controls", &|c| {
                settings3(c, "Options", &mixed, selected, "Adjust", &buttons)
            });
        }
    }
    check("paired", &|c| {
        report(
            c,
            &Column::Secondary,
            "CHALLENGE",
            "Objectives",
            &["Hold the trick".into()],
            &[],
        )
    });
    check("journal", &|c| {
        inset(c, [650., 110., 560., 490.], "JOURNAL", "Coverage")
    });
    check("photo", &|c| {
        photo(
            c,
            &skate2_core::PhotoSelectView {
                selected: 1,
                num_photos: 3,
                enable_picking: true,
                requested: false,
            },
        )
    });
    check("library", &|c| {
        library(
            c,
            &skate2_core::ui::replay_editor::Footage {
                replay: true,
                items: Vec::new(),
                selected: 0,
                first: 0,
                slider_start: 0,
                ready: true,
            },
        )
    });
    check("map", &|c| {
        let p = Atlas::open(&a)?;
        p.background(c);
        p.picker(c, &map, &buttons)
    });
    check("guide", &|c| {
        guide(
            c,
            &items,
            1,
            "Flick the right stick to perform a kickflip.",
            false,
            &buttons,
            &guide_movie,
        )
    });
    check("replay_edit", &|c| {
        let edit = Replay::open(c, 0)?;
        edit.caption(
            c,
            "Instant Replay",
            "Paused",
            "Frame 4 / 56",
            "",
            "1080p / 60 fps",
            "IN 0 OUT 56",
        );
        edit.finish(c, 300., 800., Some(550.), &buttons);
        Some(())
    });
    check("create", &|c| {
        let s = Skater::open(c, "Clothing")?;
        if game() == 3 {
            s.tile(c, 50., 124., true)?;
            s.tile(c, 138., 124., false)?;
        }
        s.finish(c);
        Some(())
    });
}
