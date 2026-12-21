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
        1 => pause(c, items, selected, help, buttons),
        3 if main => core_menu(c, None, items, selected, help, buttons),
        _ => None,
    }
}

fn outlined(c: &mut Canvas<'_>, label: &str, x: f32, y: f32, h: f32, width: f32, fg: Color) {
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

fn street(c: &mut Canvas<'_>, items: &[Line], selected: usize) -> Option<()> {
    let scene = Entrance::new(c.assets, "s1-main", "from_mainintro")?;
    c.assets.package_motion.destination(
        "s1-main",
        match selected {
            1 => Some("s1-phone"),
            2 => Some("s1-free"),
            3 => Some("s1-party"),
            6 => Some("s1-settings"),
            7 => Some("s1-extras"),
            _ => None,
        },
    );
    backdrop(c);
    // The city, fence and stairway pan at different rates, including on
    // the shorter return paths. Their child loops keep running at rest.
    for d in [27, 42, 50] {
        if let Some(n) = scene.now.at(d) {
            let start = begin(c);
            n.cycle().art(c);
            c.assets
                .package_motion
                .save(scene.now.key, d, &c.out[start..]);
        }
    }
    let holder = scene.at(54)?;
    let [x, y] = location(holder.rest);
    let start = begin(c);
    picker(c, items, selected, [x, y, 485., 42.], 8, false)?;
    holder.carry(c, start);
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
        let h = pitch * (0.5 + 0.3 * amount);
        let cy = y + pitch * ((i - top) as f32 + 0.4);
        let value_width = if line.value.is_empty() {
            0.
        } else {
            width * 0.38
        };
        for (label, left, w) in [
            (&line.text, x, width - value_width - 8.),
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

fn pause(
    c: &mut Canvas<'_>,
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
    classic::face(c, "studio-tradebldstroke");
    outlined(c, "PAUSED", x + 43., y + 33., 31., 305., WHITE);
    heading.carry(c, start);
    let card = scene.at(9)?;
    let [px, py] = location(scene.rest.at(21)?);
    let start = begin(c);
    picker(c, items, selected, [px - 14., py - 8., 308., 40.], 8, true)?;
    outlined(c, help, px - 14., py + 312., 14., 304., WHITE);
    footer(
        c,
        [px - 34., py + 343., 334., 36.],
        buttons.unwrap_or(&[("A", "Select"), ("B", "Back")]),
    );
    card.carry(c, start);
    Some(())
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
        let edge = if state == "selected" {
            [0.015, 0.07, 0.13, 0.93]
        } else {
            [0.9, 0.96, 1., 0.92]
        };
        for (dx, dy) in [(-1.5, -1.), (1.5, 1.), (-1.5, 1.), (1.5, -1.)] {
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

// Bind mCat and mSubcat by action, independent of translated display text.
pub(in crate::marker_ui::studio::menus) fn core_menu(
    c: &mut Canvas<'_>,
    pause: Option<&[(usize, usize, &'static str)]>,
    items: &[Line],
    selected: usize,
    help: &str,
    buttons: Option<&[(&str, &str)]>,
) -> Option<()> {
    if let Some(dimmer) = Entrance::new(c.assets, "s3-dimmer", "intro").and_then(|n| n.at(1)) {
        dimmer.art(c);
    }
    let scene = Entrance::new(c.assets, "s3-menu", "animatein")?;
    let player = &c.assets.package_motion;
    let main = pause.is_none();
    let front = [
        "start",
        "skatereel",
        "freeskate",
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
        for (column, group) in columns.iter_mut().zip(CORE_CATEGORIES) {
            column.extend_from_slice(group);
        }
    }
    let section = columns.iter().position(|group| group.contains(&selected))?;
    player.focus("picker", selected);
    player.focus("category", section);
    let title = scene.at(43)?;
    let [x, y] = location(title.rest);
    let start = begin(c);
    breadcrumb(
        c,
        if main { "Unlimited" } else { "Paused" },
        CATEGORIES[section].1,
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
    anchor.matrix.tx = selected_x;
    let start = begin(c);
    let depths = [31, 21, 11, 1, 51, 41, 61, 71];
    for (&index, d) in columns[section].iter().zip(depths) {
        let item = items.get(index)?;
        let icon = match pause {
            Some(bindings) => bindings[index].2,
            None => *front.get(index)?,
        };
        let mut row = anchor.at(d)?;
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
        let label = row.at(9)?;
        let saved = begin(c);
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
            let hint = row.at(7)?;
            c.text(
                &item.value,
                hint.matrix.tx + 30.,
                hint.matrix.ty,
                13.,
                310.,
                hint.colour.apply(WHITE),
            );
        }
    }
    if !help.is_empty() {
        c.text(help, x + 390., y, 16., 356., WHITE);
    }
    prompts(
        c,
        x,
        660.,
        740.,
        buttons.unwrap_or(if main {
            &[("A", "Select"), ("LB", "Previous"), ("RB", "Next")]
        } else {
            &[
                ("A", "Select"),
                ("B", "Back"),
                ("LT", "Previous"),
                ("RT", "Next"),
            ]
        }),
    );
    column.carry(c, start);
    Some(())
}
