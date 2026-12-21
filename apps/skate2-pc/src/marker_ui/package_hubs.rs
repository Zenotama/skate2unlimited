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
        3 => core_menu(c, main, items, selected, help, buttons),
        _ => None,
    }
}

fn outlined(c: &mut Canvas<'_>, label: &str, x: f32, y: f32, h: f32, width: f32, fg: Color) {
    for (dx, dy) in [(-1., -1.), (2., 2.), (-1., 2.), (2., -1.)] {
        c.text(label, x + dx, y + dy, h, width, INK);
    }
    c.text(label, x, y, h, width, fg);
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
    let picker = scene.at(54)?;
    let [x, y] = location(picker.rest);
    let start = begin(c);
    classic::face(c, "studio-tradebldstroke");
    for (i, row) in items.iter().enumerate() {
        let active = i == selected;
        let top = y + i as f32 * 42.;
        if active {
            super::super::super::super::packages::arrow(c, x, top + 15.);
        }
        let size = if active { 32. } else { 27. };
        outlined(
            c,
            &row.text,
            x,
            top,
            size,
            475.,
            if active { GOLD } else { WHITE },
        );
    }
    picker.carry(c, start);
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
    // The mounted pause movie uses a dark, irregular ink silhouette. The
    // transparent edges must also work over sunlit terrain.
    let first = selected
        .saturating_sub(4)
        .min(items.len().saturating_sub(8));
    for (i, item) in items.iter().enumerate().skip(first).take(8) {
        let active = i == selected;
        let y = py - 8. + 40. * (i - first) as f32;
        if active {
            super::super::super::super::packages::arrow(c, px - 16., y + 12.);
        }
        let fg = if item.disabled {
            [0.69, 0.69, 0.69, 1.]
        } else if active {
            GOLD
        } else {
            WHITE
        };
        outlined(
            c,
            &item.text,
            px - 14.,
            y,
            if active { 24. } else { 20. },
            308.,
            fg,
        );
    }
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

fn icon(main: bool, i: usize, label: &str) -> &'static str {
    if main {
        return [
            "start",
            "skatereel",
            "freeskate",
            "players",
            "uploadpark",
            "parkeditor",
            "settings",
            "extras",
            "quit",
        ]
        .get(i)
        .copied()
        .unwrap_or("view");
    }
    match label.to_ascii_lowercase().as_str() {
        "map" | "challenge map" => "map",
        "replay" | "replay editor" => "replay",
        "quit" | "quit game" | "quit session" | "exit to desktop" => "quitsession",
        "settings" | "options" | "game settings" => "settings",
        "trick guide" => "trickguide",
        "edit skater" | "skate profile" | "profile" => "profile",
        label if label.starts_with("skate.profile") => "profile",
        "slappy's blog" => "skatefeed",
        "contacts" => "contacts",
        "restart" | "retry" => "restart",
        "skate.reel" => "skatereel",
        "extras" => "extras",
        _ => "view",
    }
}

fn core_menu(
    c: &mut Canvas<'_>,
    main: bool,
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
    let chosen = items.get(selected)?;
    let section = if main {
        CORE_CATEGORIES
            .iter()
            .position(|group| group.contains(&selected))?
    } else {
        match icon(false, selected, &chosen.text) {
            "contacts" => 1,
            "replay" | "profile" | "skatereel" => 2,
            "trickguide" => 3,
            "settings" | "quitsession" => 4,
            _ => 0,
        }
    };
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
    for (i, &(label, _)) in CATEGORIES.iter().enumerate() {
        let holder = scene.at(50 + 4 * i as i32)?;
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
    anchor.matrix.tx = scene.rest.at(50 + 4 * section as i32)?.matrix.tx;
    let start = begin(c);
    let depths = [31, 21, 11, 1, 51, 41, 61, 71];
    let first = selected
        .saturating_sub(4)
        .min(items.len().saturating_sub(depths.len()));
    let visible = if main { CORE_CATEGORIES[section] } else { &[] };
    for (slot, d) in depths.into_iter().enumerate() {
        let index = if main {
            let Some(&i) = visible.get(slot) else { break };
            i
        } else {
            first + slot
        };
        let Some(item) = items.get(index) else { break };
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
        row.at(5)?.anim(icon(main, index, &item.text))?.art(c);
        let m = row.at(9)?.matrix;
        let h = 22. * m.a;
        let top = m.ty + if active { 11. } else { 7. };
        let fg = if item.disabled {
            [0.75, 0.75, 0.75, 0.75]
        } else if active {
            BLUE
        } else {
            WHITE
        };
        outlined(c, &item.text, m.tx, top, h, 382., fg);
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
    footer(
        c,
        [x, 644., 740., 42.],
        buttons.unwrap_or(if main {
            &[("A", "Select"), ("LB", "Previous"), ("RB", "Next")]
        } else {
            &[("A", "Select"), ("B", "Back")]
        }),
    );
    column.carry(c, start);
    Some(())
}
