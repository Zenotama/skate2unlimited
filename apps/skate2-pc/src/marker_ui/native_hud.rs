//! Studio's Skate 2 choices draw the same display lists as the original HUD.
//! Extra PC data only goes into private instances of the game's controls.
use super::{Assets, Batch, Clip, Colour, IDENTITY, Matrix, RenderResult, flatten_hud, quad};

type Size = (u32, u32);

// A transparent reference rectangle reserves the settled stage while the
// display list animates. Otherwise docking would undo translations and zoom.
fn stage(out: &mut Vec<Batch>, first: usize, size: Size, rect: [f32; 4], flat: bool) {
    if out[first..]
        .iter()
        .any(|b| b.vertices.iter().any(|v| v[9] > 0.))
    {
        out.insert(
            first,
            Batch {
                texture: None,
                wrapped: false,
                vertices: quad(IDENTITY, rect, [0., 0., 1., 1.], [0.; 4], size, flat),
            },
        );
    } else {
        out.truncate(first);
    }
}

// The meter parks its unused wedges beyond the movie frame. Measuring
// their changing vertices would drag them back into view and move the text.
pub(super) fn score_stage(out: &mut Vec<Batch>, first: usize, size: Size) {
    stage(out, first, size, [96., 365., 500., 680.], false);
}

pub(super) fn timer_stage(out: &mut Vec<Batch>, first: usize, size: Size) {
    // hudtimer.mcTextTimer rests at (650.25,633.65). Leave room for "big".
    stage(out, first, size, [533., 591., 767., 676.], true);
}

/// hudabd (ABDHUD 0x82fdb878) parks unused text below the stage.
/// Never let the position picker bring that hidden content back on screen.
pub(super) fn history(
    a: &Assets,
    movie: &super::hud_abd_movie::AbdMovie,
    m: Matrix,
    size: Size,
    out: &mut Vec<Batch>,
) -> RenderResult<()> {
    if !movie.root.visible {
        return Ok(());
    }
    let mut copy = movie.root.clone();
    let holder = copy.named(&["mcABD", "mPositionHolder"])?;
    if movie.num_active_tricks == 0 {
        holder.visible = false;
    } else {
        for child in holder.children.values_mut() {
            if let Some(i) = child
                .entry
                .name
                .as_deref()
                .and_then(|s| s.strip_prefix("mcTrickName"))
                .and_then(|s| s.parse::<i32>().ok())
            {
                child.clip.visible &= i < movie.num_active_tricks;
            }
        }
    }
    flatten_hud(a, &copy, m, Colour::default(), size, out)
}

pub(super) fn meat(
    a: &Assets,
    size: Size,
    out: &mut Vec<Batch>,
    root: &Clip,
    flat: f32,
    t: f32,
) -> RenderResult<usize> {
    let start = out.len();
    // The mBonus stickers are stage-space effects, independent of mScore
    // and mMetric0..4. Keep them out of the movable score range.
    for child in root.children.values().filter(|child| child.clip.visible) {
        let entry = &child.entry;
        if entry
            .name
            .as_deref()
            .is_some_and(|name| name.starts_with("mBonus"))
        {
            continue;
        }
        flatten_hud(
            a,
            &child.clip,
            entry.matrix,
            Colour::default().append(entry.colour_scale, entry.colour_bias),
            size,
            out,
        )?;
    }
    stage(out, start, size, [40., 336., 430., 697.], true);
    let split = out.len();
    super::studio_screens::gameplay::native_trace(a, size, out, flat, t)?;
    Ok(split)
}

pub(super) fn stickers(
    a: &Assets,
    size: Size,
    out: &mut Vec<Batch>,
    root: &Clip,
) -> RenderResult<()> {
    for child in root.children.values().filter(|child| child.clip.visible) {
        let entry = &child.entry;
        if entry
            .name
            .as_deref()
            .is_some_and(|name| name.starts_with("mBonus"))
        {
            flatten_hud(
                a,
                &child.clip,
                entry.matrix,
                Colour::default().append(entry.colour_scale, entry.colour_bias),
                size,
                out,
            )?;
        }
    }
    Ok(())
}

// Keep the animated mcQuickMenu, including marker permission pulses. Extend
// mQuickOpen with copies of its own options control for Unlimited actions.
pub(super) fn phone(
    a: &Assets,
    root: &Clip,
    m: Matrix,
    size: Size,
    out: &mut Vec<Batch>,
    open: bool,
    contacts: bool,
    command: Option<&str>,
) -> RenderResult<()> {
    let first = out.len();
    if !open {
        flatten_hud(a, root, m, Colour::default(), size, out)?;
        return Ok(());
    }
    let mut copy = root.clone();
    let menu = copy.named(&["mcQuickMenu", "mQuickOpen"])?;
    let music = skate2_core::phone_music::open();
    // 'main2' suppresses the third row. The music command needs it too.
    if !contacts && command.is_none() {
        menu.goto_and_stop(a, "main")?;
    }
    // Replace the legacy time-travel extension with a regular row.
    menu.children.remove(&(i32::MAX - 1));
    menu.children.remove(&i32::MAX);
    let mut rows = Vec::new();
    if music {
        for name in ["labelText", "labelText_glow"] {
            menu.named(&["mcTextHeader", name])?.text = Some("Music".encode_utf16().collect());
        }
        for (row, button, key, label) in [
            ("mTextHelp0", "mButton0", "DPad_Left", "Previous song"),
            ("mTextHelp1", "mButton1", "DPad_Right", "Next song"),
        ] {
            let text = menu.named(&[row, "mText"])?;
            text.goto(a, "enabled")?;
            text.named(&["labelText"])?.text = Some(label.encode_utf16().collect());
            menu.named(&[button, "mButtonRender"])?
                .properties
                .insert("_test".into(), key.into());
        }
        rows.push(("DPad_Down", "Pause / Play".to_owned()));
        rows.push((
            "DPad_Up",
            if skate2_core::phone_music::art() {
                "Hide cover art"
            } else {
                "View cover art"
            }
            .to_owned(),
        ));
        rows.push(("X", "Back".to_owned()));
    } else {
        if contacts {
            rows.push(("Y", a.localize("ID_PHONELIST_OPTIONS_TITLE")?));
        }
        if let Some(text) = command {
            rows.push(("B", text.to_owned()));
        }
        rows.push(("X", "Music".to_owned()));
    }
    // hudphonelist symbol 75, options text and button at depths 14 and 28.
    let text = menu.children.remove(&14).ok_or("missing options text")?;
    let button = menu.children.remove(&28).ok_or("missing options button")?;
    let extra = (rows.len() - 1) as f32 * 35.;
    if let Some(bg) = menu.children.get_mut(&4) {
        bg.entry.matrix.d += extra / 64.;
        bg.entry.matrix.ty -= 90. * extra / 64.;
    }
    if let Some(foot) = menu.children.get_mut(&38) {
        foot.entry.matrix.ty += extra;
    }
    for (index, (key, label)) in rows.into_iter().enumerate() {
        let (mut text, mut button) = (text.clone(), button.clone());
        if key.starts_with("DPad_") {
            // Opposing arrows otherwise touch between the two 35px rows.
            button.entry.matrix.a *= 0.77;
            button.entry.matrix.d *= 0.77;
        }
        text.clip.named(&["mText", "labelText"])?.text = Some(label.encode_utf16().collect());
        button
            .clip
            .named(&["mButtonRender"])?
            .properties
            .insert("_test".into(), key.into());
        for (offset, mut child) in [text, button].into_iter().enumerate() {
            child.entry.matrix.ty += index as f32 * 35.;
            menu.children
                .insert(50 + (index * 2 + offset) as i32, child);
        }
    }
    flatten_hud(a, &copy, m, Colour::default(), size, out)?;
    stage(out, first, size, [100., 34., 475., 264. + extra], false);
    Ok(())
}

// The game has no session diagnostics, wall clock or revert assistant.
// Reuse chyron's three fields, hudtimer's paired glow and central's modified
// message. These instances never send actions to live screen controllers.
pub(super) fn phase(opened: Option<std::time::Instant>) -> usize {
    opened.map_or(24, |start| {
        (start.elapsed().as_millis() / 16).min(24) as usize
    })
}

pub(super) fn session(
    a: &Assets,
    size: Size,
    out: &mut Vec<Batch>,
    track: &str,
    fields: &[(&str, String)],
    frame: usize,
) -> RenderResult<()> {
    let mut movie = super::chyron_movie::ChyronMovie::new(a)?;
    let root = &mut movie.root;
    root.goto_number_and_stop(a, 2 + frame.min(9))?;
    root.visible = true;
    let card = root.named(&["mcChyron"])?;
    let (artist, song) = track.split_once(" - ").unwrap_or((track, ""));
    let stats = stats_line(fields);
    for (name, value) in [("artist", artist), ("song", song)] {
        let text = super::chyron_movie::fix_up_string(card, a, value)?;
        card.named(&[name])?.text = Some(text.encode_utf16().collect());
    }
    let album = super::pause_movie::child(card, "album")?;
    let width = super::edit_skater_movie::autosize_text(&mut album.clip, a, &stats)?;
    album.entry.matrix.a *= (205. / width.max(1.)).min(1.);
    album.clip.text = Some(stats.encode_utf16().collect());
    card.named(&["testlength"])?.visible = false;
    super::flatten_projected(a, root, IDENTITY, Colour::default(), size, out, true, None)
}

pub(super) fn stats_line(fields: &[(&str, String)]) -> String {
    fields
        .iter()
        .map(|(key, value)| {
            if matches!(*key, "SESSION" | "MEM") {
                value.clone()
            } else {
                format!("{value} {key}")
            }
        })
        .collect::<Vec<_>>()
        .join("  ")
}

pub(super) fn clock(
    a: &Assets,
    size: Size,
    out: &mut Vec<Batch>,
    time: &str,
    mid: f32,
    y: f32,
    frame: usize,
) -> RenderResult<()> {
    let mut movie = super::hud_timer_movie::TimerMovie::new(a)?;
    let root = &mut movie.root;
    root.goto_number_and_stop(a, 10 + frame.min(10))?;
    root.visible = true;
    let strings = root.named(&["mcTextTimer", "mcTimer", "mTimeStrs"])?;
    for name in ["labelText", "labelTextGlow"] {
        strings.named(&[name])?.text = Some(time.encode_utf16().collect());
    }
    let scale = 0.58;
    let m = Matrix {
        a: scale,
        d: scale,
        tx: mid - 650.25 * scale,
        ty: y + 14. - 633.65 * scale,
        ..IDENTITY
    };
    flatten_hud(a, root, m, Colour::default(), size, out)
}

pub(super) fn helper(
    a: &Assets,
    size: Size,
    out: &mut Vec<Batch>,
    label: &str,
    progress: f32,
) -> RenderResult<()> {
    let mut movie = super::central_movie::CentralMovie::new(a)?;
    let colour = match label {
        "High Pop" | "Pop Now" => 2,
        "Wait" | "Medium Pop" => 0,
        _ => 1,
    };
    movie.show_message(
        a,
        "mcModifiedMessage",
        label.encode_utf16().collect(),
        colour,
    )?;
    let root = &mut movie.root;
    let line = root.named(&["mcModifiedMessage"])?;
    // Keep the cue legible from the start of the rotation.
    line.goto_number_and_stop(a, 20 + (2. * progress.clamp(0., 1.)) as usize)?;
    line.visible = true;
    flatten_hud(a, root, IDENTITY, Colour::default(), size, out)
}

// Construct silent examples. The game can be paused mid-challenge while
// these run. Never advance the live HUD, audio queue or random stream.
fn ticks(t: f32) -> usize {
    (((t % 3.5) / 0.016) as usize).min(54)
}

pub(super) fn preview_goal(
    a: &Assets,
    size: Size,
    out: &mut Vec<Batch>,
    t: f32,
) -> RenderResult<()> {
    use skate2_core::challenge::objective_hud::{ObjectiveHudView, objective_state};
    let mut movie = super::objective_movie::ObjectiveMovie::new(a)?;
    let mut view = ObjectiveHudView {
        title: "#Mega Compound".into(),
        num_objectives: 1,
        variant_name: "#".into(),
        show_activity_name: true,
        ..Default::default()
    };
    let row = &mut view.rows[0];
    row.state = objective_state::ACTIVE;
    row.result_style = 0;
    row.title.0 = "#Score".into();
    // The sample uses one right-aligned objective value. Fractions belong
    // to the separate DPO controls and would overrun this short field.
    row.value = "#4,844".into();
    movie.set_state(a, 3, &view)?;
    movie.set_state(a, 1, &view)?;
    for _ in 0..ticks(t).min(18) {
        movie.tick(a)?;
    }
    movie.set_state(a, 3, &view)?;
    super::flatten_projected(
        a,
        &movie.root,
        IDENTITY,
        Colour::default(),
        (1280, 720),
        out,
        true,
        None,
    )?;
    super::project_gameplay_hud_right(size, out);
    Ok(())
}
pub(super) fn preview_timer(
    a: &Assets,
    size: Size,
    out: &mut Vec<Batch>,
    t: f32,
) -> RenderResult<()> {
    use skate2_core::challenge::turn_hud::{TimerText, TurnHudView};
    let mut movie = super::hud_timer_movie::TimerMovie::new(a)?;
    let seconds = 6 - (t % 3.5) as i32;
    let data = TurnHudView::Timer(TimerText {
        minutes: 0,
        seconds,
        white: seconds > 5,
    });
    movie.set_state(a, 1, &data)?;
    movie.set_state(a, 3, &data)?;
    if seconds <= 5 {
        movie.set_state(a, 4, &data)?;
    }
    let frames = if seconds <= 5 {
        (t.fract() * 26.) as usize
    } else {
        ticks(t).min(18)
    };
    for _ in 0..frames {
        movie.tick(a)?;
    }
    movie.set_state(a, 3, &data)?;
    flatten_hud(a, &movie.root, IDENTITY, Colour::default(), size, out)?;
    timer_stage(out, 0, size);
    Ok(())
}
pub(super) fn preview_log(
    a: &Assets,
    size: Size,
    out: &mut Vec<Batch>,
    t: f32,
) -> RenderResult<()> {
    use skate2_core::online::event_log::{EventLogSnapshot, EventText, LineState};
    let mut movie = super::online_eventlog_movie::OnlineEventLogMovie::new(a)?;
    movie.refresh(
        a,
        &EventLogSnapshot {
            lines: ["Player joined the session", "Challenge started"]
                .map(|s| (EventText::literal(s.into()), LineState::Intro))
                .into(),
        },
    )?;
    for _ in 0..ticks(t).min(30) {
        movie.tick(a)?;
    }
    flatten_hud(a, &movie.root, IDENTITY, Colour::default(), size, out)
}
pub(super) fn preview_meat(
    a: &Assets,
    size: Size,
    out: &mut Vec<Batch>,
    t: f32,
) -> RenderResult<usize> {
    use skate2_core::ui::hom_scoring::{HomFrame, HomHudData, ScreenState};
    let mut movie = super::hom_movie::HomMovie::new(a)?;
    let frame = HomFrame {
        visible: true,
        commands: vec![ScreenState::Show, ScreenState::Refresh],
        data: HomHudData {
            score: 18630,
            ..Default::default()
        },
    };
    movie.update(a, &[frame], &mut super::apt_random::AptRandom::new())?;
    for _ in 0..ticks(t) {
        movie.tick(a)?;
    }
    meat(a, size, out, &movie.root, 0., t)
}
