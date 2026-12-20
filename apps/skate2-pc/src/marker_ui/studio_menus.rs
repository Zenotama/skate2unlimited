//! Screen-space panels share the editor's 1280x720 canvas. Navigation belongs
//! to the original controllers, including disabled rows, holds and confirmations.
use super::super::{main_movie, pause_movie, settings_movie};
use super::{Assets, Batch, Canvas, Color, DARK, DIM, WHITE};
use crate::gpu_renderer::RenderResult;
use skate2_core::{
    hud_theme::{self, Setting},
    ui::{
        main_menu,
        options::{Page, Row, Snapshot},
    },
};

struct Line {
    text: String,
    value: String,
    disabled: bool,
    child: bool,
}
impl Line {
    fn link(text: String) -> Self {
        Self {
            text,
            value: String::new(),
            disabled: false,
            child: true,
        }
    }
}

fn localized(assets: &Assets, key: &str) -> String {
    if key.starts_with("ID_") || key.starts_with('#') {
        assets.localize(key).unwrap_or_else(|_| key.to_owned())
    } else {
        key.to_owned()
    }
}

pub(in crate::marker_ui) fn main(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    frame: &main_menu::Frame,
) -> RenderResult<()> {
    let lines = main_menu::labels(frame.new_profile).map(|key| {
        Line::link(if key == "ID_SCREEN_GAME_MODE_ONLINE" {
            main_movie::ONLINE_TITLE.to_owned()
        } else {
            localized(assets, key)
        })
    });
    panel(
        assets,
        size,
        out,
        "SKATE 2",
        "Unlimited",
        &lines,
        frame.selected,
        "",
        false,
        false,
    )
}

pub(in crate::marker_ui) fn pause(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    hub: &pause_movie::PauseMovie,
) -> RenderResult<()> {
    if !hub.requested_visible {
        return Ok(());
    }
    let rows = hub
        .rows
        .iter()
        .map(|r| {
            let mut label = localized(assets, r.label);
            if let Some(count) = r.count {
                label = label.replace("%d", &count.to_string());
            }
            Line {
                disabled: !r.enabled,
                ..Line::link(label)
            }
        })
        .collect::<Vec<_>>();
    let wallet = hub
        .layout
        .cash
        .as_deref()
        .map(String::from_utf16_lossy)
        .unwrap_or_default();
    panel(
        assets,
        size,
        out,
        "UNLIMITED",
        "Paused",
        &rows,
        hub.target,
        &wallet,
        true,
        false,
    )
}

pub(in crate::marker_ui) fn settings(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    state: &Snapshot,
) -> RenderResult<()> {
    if state.page == Page::Hidden || state.music_player {
        return Ok(());
    }
    let mut rows = Vec::new();
    for &key in state.rows() {
        let row = settings_movie::options_row(assets, state, key)?;
        let reason = state.disabled_reason(key);
        let name = if reason.is_some() {
            localized(assets, key.title())
        } else {
            row.title
        };
        rows.push(Line {
            text: name,
            value: reason.map_or(row.subtitle, str::to_owned),
            disabled: reason.is_some(),
            child: row.kind == "option" && reason.is_none(),
        });
    }
    let selected = state.rows().get(state.selected);
    let help = match selected {
        Some(Row::Travel(0)) => "Location changes from the map.",
        Some(Row::Travel(1)) => "Switching worlds with Time Travel.",
        Some(Row::Travel(2)) => "Cover shown during animated travel.",
        Some(Row::GraphicsPreset) => "Press A to apply this preset.",
        Some(Row::DayCycle) => "Remastered replaces Vanilla lighting and PostFX.",
        Some(Row::Theme(Setting::Backdrop)) => "Live scene behind the main menu.",
        Some(Row::PostFx) => "Off also disables the custom lighting pages.",
        Some(Row::FieldOfView | Row::Brightness | Row::TriggerThreshold | Row::InputDelay) => {
            "X   Reset value"
        }
        _ if matches!(
            state.page,
            Page::Lighting(_) | Page::GraphicsGroup(_) | Page::Hdr
        ) =>
        {
            "X   Reset page"
        }
        _ => "",
    };
    panel(
        assets,
        size,
        out,
        "SETTINGS",
        &localized(assets, state.title()),
        &rows,
        state.selected,
        help,
        true,
        true,
    )
}

fn panel(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    tag: &str,
    title: &str,
    rows: &[Line],
    selected: usize,
    help: &str,
    back: bool,
    wide: bool,
) -> RenderResult<()> {
    let prefs = hud_theme::current();
    let accent: Color = [
        [0.78, 0.98, 0.28, 1.],
        [0.39, 0.89, 1., 1.],
        [1., 0.52, 0.33, 1.],
        [0.96, 0.97, 0.98, 1.],
    ][prefs.index(Setting::Palette)];
    let bold = prefs.index(Setting::Type) == 1;
    let font = assets
        .fonts
        .values()
        .find(|f| {
            bold && f.file.to_ascii_lowercase().contains("bold")
                && f.metrics.mapped_glyph(72).is_some()
        })
        .or_else(|| {
            assets
                .fonts
                .values()
                .find(|f| f.file.eq_ignore_ascii_case("helvetica_presto"))
        })
        .or_else(|| {
            assets
                .fonts
                .values()
                .find(|f| f.metrics.mapped_glyph(72).is_some())
        })
        .ok_or("menu font missing")?;
    let mut c = Canvas {
        assets,
        font,
        size,
        out,
    };
    let n = rows.len().min(10);
    let start = selected.saturating_sub(5).min(rows.len() - n);
    let width = if wide { 490. } else { 370. };
    let x = 54.;
    let pitch = 41.;
    let height = 148. + pitch * n as f32 + if help.is_empty() { 0. } else { 29. };
    let y = (720. - height) * 0.5;
    let left = x + 24.;
    let right = x + width - 24.;
    c.rect(x, y, width, height, [0.022, 0.034, 0.055, 0.84]);
    c.rect(x, y, 5., 37., accent);
    c.text(tag, left, y + 19., 10., 210., accent);
    c.text(title, left, y + 44., 26., width - 117., WHITE);
    c.text(
        &format!("{:02} / {:02}", selected + 1, rows.len()),
        right - 60.,
        y + 51.,
        12.,
        64.,
        DIM,
    );
    c.rect(left, y + 85., width - 48., 1., [0.72, 0.82, 0.91, 0.22]);
    for (i, row) in rows.iter().skip(start).take(n).enumerate() {
        let active = i + start == selected;
        let line_y = y + 96. + i as f32 * pitch;
        let mut color = if row.disabled {
            [0.55, 0.61, 0.65, 1.]
        } else {
            WHITE
        };
        if active {
            c.rect(
                x + 10.,
                line_y,
                width - 20.,
                37.,
                if row.disabled {
                    [0.22, 0.27, 0.31, 0.93]
                } else {
                    accent
                },
            );
            if !row.disabled {
                color = DARK;
            }
        }
        let w = if row.value.is_empty() {
            0.
        } else {
            (row.value.len() as f32 * 10. + 30.).clamp(92., 205.)
        };
        let label = if bold {
            row.text.to_uppercase()
        } else {
            row.text.clone()
        };
        c.text(&label, left, line_y + 11., 15., width - 66. - w, color);
        if w > 0. {
            let value = if active && !row.disabled {
                format!("< {} >", row.value)
            } else {
                row.value.clone()
            };
            c.text(
                &value,
                right - w + 6.,
                line_y + 12.,
                13.,
                w - 6.,
                if active || row.disabled { color } else { DIM },
            );
        } else if row.child && active {
            c.text(">", right - 14., line_y + 12., 13., 14., color);
        }
    }
    if n < rows.len() {
        let track = n as f32 * pitch - 4.;
        let step = track / rows.len() as f32;
        c.rect(x + width - 5., y + 96., 3., track, [0.6, 0.7, 0.8, 0.28]);
        c.rect(
            x + width - 5.,
            y + 96. + step * start as f32,
            3.,
            step * n as f32,
            accent,
        );
    }
    let base = y + height - 31.;
    if !help.is_empty() {
        c.text(help, left, base - 31., 12., width - 48., DIM);
    }
    let action = match rows.get(selected) {
        Some(r) if r.disabled => "Unavailable",
        Some(r) if !r.value.is_empty() => "Change",
        _ => "Select",
    };
    for (i, (button, label)) in [("A", action), ("B", "Back")]
        .into_iter()
        .take(if back { 2 } else { 1 })
        .enumerate()
    {
        let bx = left + 132. * i as f32;
        let fill = if i == 0 { accent } else { DIM };
        if prefs.index(Setting::Symbols) == 0 {
            for slice in 0..9 {
                let dy = (slice as f32 - 4.) * 2.;
                let span = (81. - dy * dy).sqrt();
                c.rect(bx + 9. - span, base + dy + 5., span * 2., 2., fill);
            }
        } else {
            c.rect(bx, base - 3., 18., 18., fill);
        }
        c.text(button, bx + 5., base + 1., 10., 9., DARK);
        c.text(label, bx + 25., base, 11., 96., WHITE);
    }
    Ok(())
}
