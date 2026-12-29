//! Bind live actions to the main and pause movies. Coordinates in this
//! module are registration points within the published 1280x720 stage.
use super::*;
use skate2_core::ui::main_menu::CORE_CATEGORIES;

pub(super) fn hub(
    c: &mut Canvas<'_>,
    title: &str,
    items: &[Line],
    selected: usize,
    help: &str,
    buttons: Option<&[(&str, &str)]>,
) -> Option<()> {
    let main = title == "Unlimited";
    match game() {
        1 if main => street(c, items, selected),
        1 => pause(c, "Pause", items, selected, help, buttons),
        3 if main => core_menu(c, None, items, selected, help, buttons, None),
        _ => None,
    }
}

pub(super) fn outlined(
    c: &mut Canvas<'_>,
    label: &str,
    x: f32,
    y: f32,
    h: f32,
    width: f32,
    fg: Color,
) {
    for (dx, dy) in [(-1., -1.), (2., 2.), (-1., 2.), (2., -1.)] {
        c.text(label, x + dx, y + dy, h, width, INK);
    }
    c.text(label, x, y, h, width, fg);
}

// screens/main loads FE_root into gBackground at depth 12. The front
// screens enable it independently of the moving foreground and pause.
pub(super) fn backdrop(c: &mut Canvas<'_>) {
    if let Some(root) = stage(c.assets, "s1-backdrop").and_then(|n| n.at(1)) {
        root.cycle().art(c);
    }
}

// mainmenu.Update 0xd1bf4, GetNextSkater 0xd1d54. Frame actions in
// skater1..5 send "twitch" to all three scenery clips on the same tick.
const CUTS: [(&str, usize); 5] = [
    ("s1-skater1", 140),
    ("s1-skater2", 150),
    ("s1-skater3", 144),
    ("s1-skater4", 144),
    ("s1-skater5", 136),
];

fn reel_frame(tick: usize, first: usize, lengths: [usize; 5]) -> (usize, usize) {
    let mut offset = tick % (lengths.iter().sum::<usize>() + 5 * (60 + 120));
    let mut index = first % 5;
    while offset >= lengths[index] + 180 {
        offset -= lengths[index] + 180;
        index = (index + 1) % 5;
    }
    (index, offset)
}

#[test]
fn reel_frame_waits_for_load_and_completion() {
    let spans = [158, 165, 154, 159, 151];
    assert_eq!(reel_frame(60, 0, spans), (0, 60));
    assert_eq!(reel_frame(337, 0, spans), (0, 337));
    assert_eq!(reel_frame(338, 0, spans), (1, 0));
    assert_eq!(reel_frame(331, 4, spans), (0, 0));
    assert_eq!(reel_frame(1687, 3, spans), (3, 0));
}

fn skater<'a>(a: &'a Assets, scene: Node<'a>) -> Option<(i32, Node<'a>, Option<usize>)> {
    let mut lengths = [0; 5];
    for (length, (key, _)) in lengths.iter_mut().zip(CUTS) {
        *length = a
            .panel_motion
            .get(key)?
            .tracks
            .first()?
            .span("active")?
            .len();
    }
    let player = &a.package_motion;
    let request = player.selection("skater").unwrap_or_default();
    let elapsed = player.age("skater", None).min(scene.time);
    // B also advances an automatically rotated reel, without resetting
    // the picker, the camera or the shared letterbox.
    let mut first = player.selection("first-cut").unwrap_or_default();
    if player
        .selection("last-request")
        .is_some_and(|n| n != request)
    {
        first = (player.selection("current-cut").unwrap_or(first) + 1) % 5;
    }
    player.focus("last-request", request);
    player.focus("first-cut", first);
    let tick = (elapsed * scene.movie.fps) as usize;
    let (i, offset) = reel_frame(tick, first, lengths);
    player.focus("current-cut", i);
    let (key, impact) = CUTS[i];
    let mut clip = stage(a, key)?;
    let track = &clip.movie.tracks[0];
    let active = track.start("active")?;
    // The loader and completion waits are empty movie frames. With a
    // mounted reel we can keep the photograph on stage during both waits.
    // The moving frames and the landing cue retain their original timing.
    clip.frame = match offset.checked_sub(60) {
        Some(frame) if frame < lengths[i] => active + frame,
        _ => active + lengths[i] / 2,
    };
    Some((
        if matches!(i, 2 | 3) { 48 } else { 52 },
        clip,
        offset.checked_sub(60 + impact - 2),
    ))
}

// LetterBox is shared across the front end. Contents follow the two
// moving bands independently, including when returning from a child.
pub(super) fn letterbox(c: &mut Canvas<'_>, title: &str, buttons: &[(&str, &str)]) -> Option<()> {
    let mut clip = stage(c.assets, "s1-letterbox")?.at(1)?;
    if let Some((_, time)) = c.assets.package_motion.open(c.assets, clip.key, "intro") {
        clip.time = time;
    }
    let stage = Entrance {
        now: clip.anim("intro")?,
        rest: Node {
            time: f32::MAX,
            ..clip
        }
        .anim("intro")?,
        depth: None,
    };
    let top = stage.at(4)?;
    let bottom = stage.at(1)?;
    top.art(c);
    bottom.art(c);
    let [x, y] = location(stage.rest.at(7)?);
    let start = begin(c);
    classic::face(c, "studio-newcourierblot");
    let title = title.to_uppercase();
    let width = c.measure(&title, 23.).min(865.);
    let left = (x - 13.).max(48.);
    c.rect(left - 12., y - 9., width + 26., 43., [0.19, 0.16, 0.09, 0.24]);
    c.rect(left - 14., y - 11., width + 26., 43., [1., 0.99, 0.94, 0.89]);
    c.text(&title, left, y, 23., 865., [0.22, 0.24, 0.1, 1.]);
    classic::face(c, "studio-tradebld");
    top.carry(c, start);
    let start = begin(c);
    let [right, y] = location(stage.rest.path(&[21, 1])?);
    let w = 203. * buttons.len() as f32;
    for (i, &(button, label)) in buttons.iter().enumerate() {
        let bx = right + 80. - w + i as f32 * 203.;
        c.prompt(button, bx, y + 9., WHITE);
        let gap = if button.len() > 1 { 46. } else { 27. };
        c.text(
            &localized(c.assets, label).to_uppercase(),
            bx + gap,
            y + 7.,
            15.,
            198. - gap,
            INK,
        );
    }
    bottom.carry(c, start);
    Some(())
}

fn street(c: &mut Canvas<'_>, items: &[Line], selected: usize) -> Option<()> {
    // ScreenManager receives IntroComplete on frame 241 (0x31c08).
    // The PC controller remains live. Any move, action or B skips the pan.
    let player = &c.assets.package_motion;
    if player.opening()
        && selected == 0
        && player.selection("skater") == Some(0)
        && let Some(mut pan) = stage(c.assets, "s1-intro")
        && let Some((_, time)) = player.open(c.assets, "s1-intro", "from_other")
    {
        let track = &pan.movie.tracks[0];
        let cue = 240 - track.start("from_other")?;
        let tick = (time * pan.movie.fps) as usize;
        let outro = track.span("to_mainmenu")?.len();
        if tick < cue + outro {
            pan.frame = if tick < cue {
                track.start("from_other")? + tick
            } else {
                track.start("to_mainmenu")? + tick - cue
            };
            backdrop(c);
            pan.art(c);
            return Some(());
        }
    }
    let scene = Entrance::new(c.assets, "s1-main", "from_mainintro")?;
    c.assets.package_motion.destination(
        "s1-main",
        match (items.len(), selected) {
            (2, 0) => Some("s1-phone"),
            (5, 3) => Some("s1-settings"),
            (9, 1) => Some("s1-phone"),
            (9, 2) => Some("s1-free"),
            (9, 3) => Some("s1-party"),
            (9, 6) => Some("s1-settings"),
            (9, 7) => Some("s1-extras"),
            _ => None,
        },
    );
    backdrop(c);
    // The city, fence and stairway pan at different rates, including on
    // the shorter return paths. Their child loops keep running at rest.
    let cut = skater(c.assets, scene.now);
    for d in [1, 6, 8, 10, 12, 14, 16, 18, 20, 27, 42, 48, 50, 52] {
        if let Some(mut n) = scene.now.at(d) {
            let start = begin(c);
            if d < 27 {
                n.cycle().art(c);
            } else if matches!(d, 48 | 52) {
                if let Some((_, mut clip, _)) = cut.filter(|(depth, ..)| *depth == d) {
                    clip.matrix = n.matrix;
                    clip.colour = n.colour;
                    clip.art(c);
                }
            } else {
                let track = &n.movie.tracks[n.id];
                let cycle = track.start("twitch").unwrap_or(track.frames.len()).max(1);
                n.frame = match cut.and_then(|(_, _, landing)| landing) {
                    Some(t) if cycle + t < track.frames.len() => cycle + t,
                    Some(t) => (cycle + t - track.frames.len()) % cycle,
                    None => (n.time * n.movie.fps) as usize % cycle,
                };
                n.art(c);
            }
            c.assets
                .package_motion
                .save(scene.now.key, d, &c.out[start..]);
        }
    }
    let holder = scene.at(54)?;
    let [x, y] = location(holder.rest);
    let start = begin(c);
    picker(c, items, selected, [x, y, 485., 32.], 8, false)?;
    holder.carry(c, start);
    if items.len() == 2 {
        letterbox(c, "Play", &[("A", "Proceed"), ("B", "Back")]);
    } else {
        letterbox(c, "Main Menu", &[("B", "Change Skater"), ("A", "Continue")]);
    }
    Some(())
}

// menupicker's target scales are 50 and mHighlightSize (80). Each screen
// sets its own mNumVisibleItems, mMenuColour and arrow type. Use the
// ScreenManager colours with a contrast edge over the live PC backdrop.
pub(super) fn picker(
    c: &mut Canvas<'_>,
    items: &[Line],
    selected: usize,
    [x, y, width, pitch]: Rect,
    count: usize,
    light: bool,
) -> Option<()> {
    let motion = &c.assets.package_motion;
    let root = stage(c.assets, "s1-picker")?;
    let t = (motion.age("picker", None) * root.movie.fps / 10.).min(1.);
    let previous = motion
        .previous("picker")
        .filter(|&i| i < items.len())
        .unwrap_or(selected);
    let first = |i: usize| {
        i.saturating_sub(count / 2)
            .min(items.len().saturating_sub(count))
    };
    let top = first(selected);
    let cursor = |i: usize| y + (i - first(i)) as f32 * pitch + pitch * 0.4;
    let arrow_y = cursor(previous) + (cursor(selected) - cursor(previous)) * t;
    let (base, highlight, edge) = if light {
        (0xc3bca6, 0xfff991, INK)
    } else {
        (0x78864a, 0x36420d, [1., 0.99, 0.9, 0.89])
    };
    let rgb = |v: u32| {
        [
            ((v >> 16) & 255) as f32 / 255.,
            ((v >> 8) & 255) as f32 / 255.,
            (v & 255) as f32 / 255.,
            1.,
        ]
    };
    classic::face(c, "studio-tradebld");
    for (i, line) in items.iter().enumerate().skip(top).take(count) {
        let amount = if i == selected {
            if previous == i { 1. } else { t }
        } else if previous == i {
            1. - t
        } else {
            0.
        };
        let color = if line.disabled {
            [0.52, 0.52, 0.52, 1.]
        } else if i == selected {
            rgb(highlight)
        } else {
            rgb(base)
        };
        let h = pitch * (0.53 + 0.29 * amount);
        let caption = line.text.to_uppercase();
        let cy = y + pitch * ((i - top) as f32 + 0.4);
        if !line.disabled { c.hit(x-12., cy-pitch*0.5, width+12., pitch, i, 0x1000); }
        let value_width = if line.value.is_empty() {
            0.
        } else {
            width * 0.38
        };
        for (label, left, w) in [
            (&caption, x, width - value_width - 8.),
            (&line.value, x + width - value_width, value_width),
        ] {
            if label.is_empty() {
                continue;
            }
            let size = h * (w / c.measure(label, h).max(1.)).min(1.);
            let top = cy - size / 2.;
            for (dx, dy) in [(-1., -1.), (1., 1.), (-1., 1.), (1., -1.)] {
                c.text(label, left + dx, top + dy, size, w, edge);
            }
            c.text(label, left, top, size, w, color);
        }
    }
    if picker_arrow(c, x, arrow_y, if light { "arrow2" } else { "arrow1" }).is_none() {
        super::super::super::super::packages::arrow(c, x, arrow_y);
    }
    Some(())
}

pub(super) fn pause(
    c: &mut Canvas<'_>,
    title: &str,
    items: &[Line],
    selected: usize,
    help: &str,
    buttons: Option<&[(&str, &str)]>,
) -> Option<()> {
    let scene = Entrance::new(c.assets, "s1-menu", "intro")?;
    layers(c, scene.now, &[1, 3, 5, 7, 9])?;
    let heading = scene.at(11)?;
    let [x, y] = location(heading.rest);
    let start = begin(c);
    classic::face(c, "studio-newcourierblotstroke");
    outlined(c, &title.to_uppercase(), x + 43., y + 33., 23., 360., WHITE);
    heading.carry(c, start);
    let card = scene.at(9)?;
    let [px, py] = location(scene.rest.at(21)?);
    let start = begin(c);
    let audio = (3..=4).contains(&items.len()) && items[..3].iter().all(|item| percent(&item.value).is_some());
    let top = py - 27.;
    if audio {
        classic::face(c, "studio-tradebld");
        for (i, row) in items.iter().enumerate() {
            let y = top + 65. * i as f32;
            let fg = if i == selected { [1., 0.98, 0.57, 1.] } else { WHITE };
            outlined(c, &row.text.to_uppercase(), px + 8., y, if i == selected { 25. } else { 17. }, 230., fg);
            if !row.disabled { c.hit(px, y, 250., 60., i, 0x1000); }
            let Some(fraction) = percent(&row.value) else {
                outlined(c, &row.value, px + 8., y + 29., 13., 240., fg);
                continue;
            };
            // The volume wedge grows toward its loud end.
            for step in 0..48 {
                let h = 2. + step as f32 * 0.32;
                let color = if (step as f32) < 48. * fraction { fg } else { [0.33, 0.32, 0.26, 0.9] };
                c.rect(px + 8. + 4. * step as f32, y + 39. - h * 0.5, 4., h, color);
            }

        }
    } else {
        picker(c, items, selected, [px - 20., top, 341., 29.], 8, true)?;
    }
    let default = [("A", "Select"), ("B", "Back")];
    let buttons = buttons.unwrap_or(if audio { &default[1..] } else { &default });
    for (i, &(button, label)) in buttons.iter().enumerate() {
        let y = top + 245. + i as f32 * 28.;
        c.prompt(button, px - 18., y, WHITE);
        outlined(c, &localized(c.assets, label).to_uppercase(), px + 10., y, 16., 230., WHITE);
    }
    let width = c.measure(help, 16.).min(860.);
    outlined(c, help, (1280. - width) * 0.5, 611., 16., 860., WHITE);
    card.carry(c, start);
    Some(())
}

fn percent(value: &str) -> Option<f32> {
    let v = value.trim().strip_suffix('%')?.trim().parse::<f32>().ok()?;
    (0.0..=100.0).contains(&v).then_some(v / 100.)
}

const CATEGORIES: [(&str, &str); 5] = [
    ("singleplayer", "Single Player"),
    ("multiplayer", "Multiplayer"),
    ("create", "Create"),
    ("learn", "Learn"),
    ("options", "Options"),
];

// core_menu imports HighlightText at mSubcat.mText. Ignore the component
// preview location and register the live instance on the row's own timeline.
pub(super) fn crossbar_label(
    c: &mut Canvas<'_>,
    slot: Node<'_>,
    item: &Line,
    active: bool,
) -> Option<()> {
    let mut text = stage(c.assets, "s3-hilite")?.at(1)?;
    text.matrix = slot.matrix;
    text.colour = slot.colour;
    text.time = slot.time;
    let state = if item.disabled {
        "disabled"
    } else if active {
        "selected"
    } else {
        "unselected"
    };
    let text = text.anim(state)?;
    let title = text.path(&[4, 1])?;
    let fg = match state {
        "selected" => [112. / 255., 187. / 255., 1., 1.],
        "disabled" => [1. / 3., 1. / 3., 1. / 3., 1.],
        _ => [56. / 255., 85. / 255., 112. / 255., 1.],
    };
    let saved = c.font;
    classic::face(c, "studio-futuraheavy");
    let result = (|| {
        if state == "selected" {
            let pos = text.at(1)?.matrix;
            let w = c.measure(&item.text, 22. * 0.76).min(382.) * pos.a;
            let h = 32. * pos.d;
            glow(c, [pos.tx, pos.ty - h / 2., w + 4., h])?;
            let outer = text.at(2)?.cycle().path(&[1, 1])?;
            classic::face(c, "studio-futuraglow");
            outer.text_run(c, &item.text, 382., None, true)?;
            let inner = text.at(6)?.cycle().path(&[1, 1])?;
            inner.text_run(c, &item.text, 382., None, true)?;
            classic::face(c, "studio-futuraheavy");
        }
        // The host glow face includes filled glyphs. Composite the moving
        // light behind the sharp title so it cannot erase strokes over sky
        // while the 83 ms/frame dimmer is still entering.
        let edge = if item.disabled {
            [0.01, 0.02, 0.03, 0.72]
        } else if state == "selected" {
            [0.015, 0.07, 0.13, 0.93]
        } else {
            [0.01, 0.025, 0.045, 0.93]
        };
        // Offsets in stage coordinates otherwise overpower the reduced
        // unselected text as the picker scales down.
        let r = title.matrix.a.abs().clamp(0.3, 1.);
        for (dx, dy) in [(-r,-r), (r,r), (-r,r), (r,-r)] {
            title
                .shift(dx, dy)
                .text_run(c, &item.text, 382., Some(edge), true)?;
        }
        title.text_run(c, &item.text, 382., Some(fg), true)?;
        Some(())
    })();
    c.font = saved;
    result
}

// Disc item table 0x82fcb7a8, SkateReel #9, sub-option kind 3.
// Four consecutive string pointers at 0x82fcbbd8. Local browsing can
// serve the first pair. Do not route community requests to local saves.
pub(in crate::marker_ui::studio::menus) fn reel_choices() -> [Line; 4] {
    let game = skate2_core::skate3::linked();
    [
        ("ID_CROSSBAR_SKATEREEL_MY_REPLAYS", "My Replays"),
        ("ID_CROSSBAR_SKATEREEL_MY_PHOTOS", "My Photos"),
        ("ID_CROSSBAR_SKATEREEL_COMMUNITY_VIDEOS", "Community Videos"),
        ("ID_CROSSBAR_SKATEREEL_COMMUNITY_PHOTOS", "Community Photos"),
    ].map(|(key, fallback)| {
        let mut line = Line::link(game.as_ref().and_then(|data| data.text(key))
            .filter(|text| !text.is_empty()).unwrap_or(fallback).to_owned());
        line.disabled = key.contains("COMMUNITY");
        line
    })
}

// InitializeSubOption, core_menu.apt 0xc923..0xcadc. Register the
// imported picker against the selected icon, keeping its parent visible.
fn reel_column(c: &mut Canvas<'_>, column: Node<'_>, parent: Node<'_>, selected: usize) -> Option<()> {
    let rows = reel_choices();
    let motion = &c.assets.package_motion;
    motion.focus("reel-folder", selected);
    let mut sub = column.at(73)?;
    let top = column.at(1)?.matrix.ty;
    sub.matrix.tx = parent.matrix.tx + 50.;
    sub.matrix.ty = (parent.matrix.ty - (30. * rows.len() as f32 / 2. + 6.)).max(top);
    let picker = stage(c.assets, "s3-picker")?.path(&[1, 1])?;
    crate::desktop::page("REEL","Folders",selected,1);
    for (i, line) in rows.iter().enumerate() {
        let mut slot = picker.at(1 + 2 * i as i32)?;
        slot.matrix = sub.shift(0., i as f32 * 30.).matrix;
        slot.colour = sub.colour;
        slot.time = motion.age("reel-folder", Some(i));
        if !line.disabled { c.hit(slot.matrix.tx,slot.matrix.ty-12.,340.,30.,i,0x1000); }
        crossbar_label(c, slot.at(1)?, line, i == selected)?;
    }
    Some(())
}

// Bind mCat and mSubcat by action, independent of translated display text.
pub(in crate::marker_ui::studio::menus) fn core_menu(
    c: &mut Canvas<'_>,
    pause: Option<&[(usize, usize, &'static str)]>,
    items: &[Line],
    selected: usize,
    help: &str,
    buttons: Option<&[(&str, &str)]>,
    folder: Option<usize>,
) -> Option<()> {
    if let Some(dimmer) = Entrance::new(c.assets, "s3-dimmer", "intro").and_then(|n| n.at(1)) {
        dimmer.art(c);
    }
    let scene = Entrance::new(c.assets, "s3-menu", "animatein")?;
    let player = &c.assets.package_motion;
    let main = pause.is_none();
    let play = main && items.len() == 2;
    // Welcome belongs to the front menu. The in-game header uses the
    // completion panel, with real career cash in place of team board sales.
    if let Some(welcome) = scene.at(1) {
        let first = begin(c);
        let mut panel = welcome.rest;
        panel.time = scene.now.time;
        if main {
            panel.anim("welcome")?.art(c);
        } else {
            let card = panel.anim("finish")?;
            card.at(3)?.art(c);
            if let Some(texture) = card.at(4) { texture.art(c); }
            let [x, y] = location(panel);
            classic::face(c, "studio-futuraheavy");
            let w = c.measure(help, 15.).min(182.);
            c.text(help, x + 492. - w, y + 17., 15., 183., BLUE);
            c.text("Skate 2 Unlimited", x + 23., y + 17., 15., 270., WHITE);
            c.text("Left and right change categories", x + 23., y + 40., 13., 460., [0.72, 0.82, 0.9, 1.]);
        }
        welcome.carry(c, first);
    }
    let front = [
        "start",
        "skatereel",
        "solofreesakte", // Disc item 27 and icon frame 322 share this spelling.
        "players",
        "uploadpark",
        "parkeditor",
        "settings",
        "extras",
        "quit",
    ];
    let mut columns: [Vec<usize>; 5] = Default::default();
    if let Some(actions) = pause {
        if actions.len() != items.len() {
            return None;
        }
        for (i, &(category, _, _)) in actions.iter().enumerate() {
            columns[category].push(i);
        }
        for column in &mut columns {
            column.sort_by_key(|&i| actions[i].1);
            if column.iter().all(|&i| items[i].disabled) {
                column.clear();
            }
        }
    } else {
        let groups: [&[usize]; 5] = match items.len() {
            5 => [&[0], &[], &[1, 2], &[], &[3, 4]],
            2 => [&[0, 1], &[], &[], &[], &[]],
            _ => CORE_CATEGORIES,
        };
        for (column, group) in columns.iter_mut().zip(groups) {
            column.extend_from_slice(group);
        }
    }
    let section = columns.iter().position(|group| group.contains(&selected))?;
    // The visible crossbar column can have a different order to the
    // action table. Navigate by the displayed rank within that column.
    let rank = columns[section].iter().position(|&i| i==selected)?;
    let section_name = match (main, section) {
        (false, 0) => "Main",
        (false, 1) => "Multiplayer",
        (true, _) if play => "Play",
        _ => CATEGORIES[section].1,
    };
    crate::desktop::page(if main {"MAIN"} else {"PAUSE"}, section_name, rank, 1);
    player.focus("picker", selected);
    player.focus("category", section);
    let title = scene.at(43)?;
    let [x, y] = location(title.rest);
    let start = begin(c);
    breadcrumb(
        c,
        if main { "Unlimited" } else { "Career" },
        section_name,
        x,
        y,
    )?;
    title.carry(c, start);
    // mCat0..4 are pairs of differently registered movies. The selected
    // artwork is twice the resolution and moves during the handoff.
    let mut selected_x = 0.;
    for (slot, i) in (0..columns.len())
        .filter(|&i| !columns[i].is_empty())
        .enumerate()
    {
        let label = CATEGORIES[i].0;
        let holder = scene.at(50 + 4 * slot as i32)?;
        if section == i {
            selected_x = holder.rest.matrix.tx;
        }
        let start = begin(c);
        let mut tab = holder.rest;
        tab.time = player.age("category", Some(i));
        let tab = tab.anim(if i == section {
            "selected"
        } else {
            "unselected"
        })?;
        for d in [1, 3] {
            tab.at(d)?.anim(label)?.art(c);
        }
        holder.carry(c, start);
    }
    let column = scene.at(74)?;
    let mut anchor = column.rest.at(1)?;
    if !main {
        anchor.matrix.ty += 17.;
    }
    anchor.matrix.tx = selected_x;
    let start = begin(c);
    let depths = [31, 21, 11, 1, 51, 41, 61, 71];
    for (&index, d) in columns[section].iter().zip(depths) {
        let item = items.get(index)?;
        let icon = match pause {
            Some(bindings) => bindings[index].2,
            None if items.len() == 5 => ["start", "uploadpark", "parkeditor", "settings", "quit"][index],
            None if items.len() == 2 => ["players", "start"][index],
            None => *front.get(index)?,
        };
        let holder = anchor.at(d)?;
        let mut row = holder;
        row.time = player.age("picker", Some(index));
        let active = index == selected;
        let row = row.anim(if item.disabled {
            "disabled"
        } else if active {
            "selected"
        } else {
            "unselected"
        })?;
        row.at(1)?.art(c);
        row.at(3)?.art(c);
        row.at(5)?.anim(icon)?.art(c);
        if let Some(choice) = folder {
            if active {
                reel_column(c, column.rest, holder, choice)?;
            }
            continue;
        }
        let label = row.at(9)?;
        let saved = begin(c);
        if !item.disabled && let Some(pos) = columns[section].iter().position(|&i| i == index) {
            c.hit(label.matrix.tx-46.,label.matrix.ty-10.,428.,46.,pos,0x1000);
        }
        if crossbar_label(c, label, item, active).is_none() {
            c.out.truncate(saved);
            let m = label.matrix;
            let fg = if item.disabled {
                DIM
            } else if active {
                BLUE
            } else {
                WHITE
            };
            outlined(
                c,
                &item.text,
                m.tx,
                m.ty + if active { 11. } else { 7. },
                22. * m.a,
                382.,
                fg,
            );
        }
        if active && !item.value.is_empty() {
            // Register the caption to the animated label. The mHint
            // symbol has no populated text field in the offline movie.
            let m = label.matrix;
            classic::face(c, "studio-futuraheavy");
            outlined(c, &item.value, m.tx, m.ty + 39., 13., 395., BLUE);
        }
    }
    if main {
        if !help.is_empty() {
            c.text(help, x + 390., y, 16., 356., WHITE);
        }
        prompts(
            c,
            x,
            660.,
            740.,
            buttons.unwrap_or(if folder.is_some() || play {
                &[("A", "Select"), ("B", "Back")]
            } else {
                &[("A", "Select"), ("LB", "Previous"), ("RB", "Next")]
            }),
        );
    }
    column.carry(c, start);
    Some(())
}
