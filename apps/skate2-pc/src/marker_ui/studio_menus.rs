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

fn sentence(s:&str)->String {
    let mut chars=s.chars();
    chars.next().map_or_else(String::new,|first|first.to_uppercase().collect::<String>()+&chars.as_str().to_lowercase())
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
    if hud_theme::current().menu_game() == 1 {
        assets.package_motion.focus("skater", frame.skater_request as usize);
    }
    let lines = main_menu::visible_labels(frame.new_profile, frame.play).into_iter().map(|key| {
        Line::link(if key == "ID_SCREEN_GAME_MODE_ONLINE" {
            main_movie::ONLINE_TITLE.to_owned()
        } else {
            localized(assets, key)
        })
    }).collect::<Vec<_>>();
    if let Some(folder) = frame.reel_folder && hud_theme::current().menu_game() == 3 {
        use screens::movies::{attempt, specialized::hubs};
        if let Some(font) = font(assets) {
            let mut c = Canvas { assets, font, size, out, offset: 0. };
            if attempt(&mut c, |c| hubs::core_menu(c, None, &lines, frame.selected, "", None, Some(folder))) {
                return Ok(());
            }
        }
        return panel(assets, size, out, "UNLIMITED", "Skate.Reel", &hubs::reel_choices(), folder, "", true, false);
    }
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
    let mut pause_tip = "";
    let rows = hub
        .rows
        .iter()
        .map(|r| {
            let mut label = localized(assets, r.label);
            if let Some(count) = r.count {
                label = label.replace("%d", &count.to_string());
            }
            use skate2_core::ui::pause_menu::PauseMenuOption as Action;
            let description = match r.option {
                Action::Map => "Review challenges and locations",
                Action::EditSkater => "Change your appearance and gear",
                Action::Replay => "Watch and edit your last run",
                Action::SaveReplay => "Save footage from this session",
                Action::PartyPlay => "Pass the controller and play locally",
                Action::Profile => "Review your career stats",
                Action::Blog => "Read the latest news from Slappy",
                Action::Settings => "Adjust game settings",
                Action::TrickGuide => "View tricks and stick movements",
                Action::Quit => "Return to the main menu",
                Action::RestartChallenge => "Try this challenge again",
                Action::QuitChallenge => "Return to free skate",
                Action::EnterChallenge => "Rejoin the current challenge",
                Action::JoinCity => "Switch from watching to skating",
                Action::LeaveChallenge => "Stop playing this challenge",
                Action::EndChallenge => "End the challenge for everyone",
                Action::CreateASpotSpotInfo => "View spot details",
                Action::QuitCreateASpot => "Leave the spot editor",
            };
            if hub.rows.get(hub.target).is_some_and(|selected| selected.option == r.option) {
                pause_tip = description;
            }
            Line {
                disabled: !r.enabled,
                value: if hud_theme::current().menu_game() == 3 { description.into() } else { String::new() },
                ..Line::link(label)
            }
        })
        .collect::<Vec<_>>();
    if let Some(info) = &hub.layout.challenge {
        let mut details = Vec::new();
        if info.description_enabled {
            details.push(String::from_utf16_lossy(&info.description));
        }
        for line in info.objectives.iter().flatten() {
            details.push(String::from_utf16_lossy(line));
        }
        detail(assets, size, out, "CHALLENGE", &details)?;
    }
    let wallet = hub
        .layout
        .cash
        .as_deref()
        .map(String::from_utf16_lossy)
        .unwrap_or_default();
    if hud_theme::current().menu_game() == 3 && let Some(font) = font(assets) {
        use screens::movies;
        let mut c = Canvas { offset: 0., assets, font, size, out };
        let bindings = hub.rows.iter().map(|row| row.option.crossbar()).collect::<Vec<_>>();
        if movies::attempt(&mut c, |c| movies::specialized::hubs::core_menu(
            c, Some(&bindings), &rows, hub.target, &wallet, None, None,
        )) {
            return Ok(());
        }
    }
    sheet(
        assets,
        size,
        out,
        "UNLIMITED",
        if hub.layout.online && hud_theme::current().menu_game() == 1 { "Online Options" } else { "Paused" },
        &rows,
        hub.target,
        if hud_theme::current().menu_game() == 1 { pause_tip } else { &wallet },
        true,
        false,
        hub.layout.challenge.is_some(),
        None,
    )
}

pub(in crate::marker_ui) fn settings(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    state: &Snapshot,
    axes: Option<[i16; 4]>,
) -> RenderResult<()> {
    if state.page == Page::Hidden || state.music_player || state.workspace.is_some() {
        return Ok(());
    }
    if state.stick_page() {
        use super::super::{Colour, stick_preview};
        let x = if hud_theme::current().right() {
            225.
        } else {
            875.
        };
        for (i, stick) in [state.sticks.left, state.sticks.right]
            .into_iter()
            .enumerate()
        {
            let m = skate2_formats::apt::Matrix {
                tx: x,
                ty: 180. + 180. * i as f32,
                ..super::IDENTITY
            };
            let value = stick_preview::value(stick, axes.map(|v| [v[i * 2], v[i * 2 + 1]]));
            stick_preview::draw_value(&value, m, Colour::default(), size, out, true)?;
            if let Some(font) = font(assets) {
                let mut c = Canvas {
                    assets,
                    font,
                    size,
                    out,
                    offset: 0.,
                };
                c.text(["LEFT", "RIGHT"][i], x + 9., m.ty + 7., 10., 90., WHITE);
            }
        }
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
            value: match state.mod_enabled(key) {
                Some(true) => "On".into(),
                Some(false) => "Off".into(),
                None => reason.map_or(row.subtitle, str::to_owned),
            },
            disabled: reason.is_some(),
            child: row.kind == "option" && reason.is_none(),
        });
    }
    let selected = state.rows().get(state.selected);
    let help = match selected {
        Some(Row::Theme(Setting::MenuLayout)) => match hud_theme::current().studio_layout() {
            1 => "Use left and right on the main and pause menus.",
            2 => "Flip through the tickets with left and right.",
            3 => "Move across the rooftops to raise a sign.",
            4 => "Turn the dial with left and right.",
            5 => "Move across or between rows on the cover.",
            _ => "Studio's original list and window controls.",
        },
        Some(Row::Mods) => "Open Mods to change switches and settings.",
        Some(Row::ThemeSettings) => "Menu styles, HUD editor, custom presets and interface options.",
        Some(Row::CameraSettings) => "Stick controls, idle behavior and linked camera options.",
        Some(Row::AdvancedOffboard) => "Use LT and RT to drop, throw or change hands.",
        Some(Row::Theme(Setting::AdvancedOffboard)) => {
            "Tap to drop. Hold to throw. Pull both to switch hands. X resets."
        }
        Some(Row::Theme(Setting::TapHold)) => {
            "Lower values throw sooner. Higher values give more time to drop. X resets."
        }
        Some(Row::TravelStyle) => "Configure map trips, time travel and loading effects.",
        Some(Row::GoreSettings) => "Injuries, recovery and Hall of Meat effects.",
        Some(Row::CityMapSettings) => "Traffic, pedestrians, rosters and gates.",
        Some(Row::ModGroup(group)) => {
            use skate2_core::ui::options::ModGroup;
            match group {
                ModGroup::Startup => "Choose the start screen, hub spawn and pause behavior.",
                ModGroup::Skater => "Artwork, clothing motion, deck wear, breakage and pants drops.",
                ModGroup::Clothing => "Fit, layers and hats. Rebuild your outfit in Edit Skater to apply.",
                ModGroup::Sidekick => "Handset, swivel sounds and zoom.",
                ModGroup::Sound => "Linked soundtracks and Reda's voice.",
                ModGroup::Nodes => "Choose online events and show or hide world arrows.",
                ModGroup::Graphics => "Remastered graphics, lighting and time of day.",
            }
        }
        Some(Row::Component(c)) => c.hint(),
        Some(Row::InstalledContent) => "Check linked games and optional files.",
        Some(Row::Travel(0)) => "Location changes from the map.",
        Some(Row::Travel(1)) => "Switching worlds with Time Travel.",
        Some(Row::Travel(2)) => "Cover shown during animated travel.",
        Some(Row::GraphicsPreset) => "Press A to apply this preset.",
        Some(Row::DayCycle) => "Remastered replaces Vanilla lighting and PostFX.",
        Some(Row::Theme(Setting::Menus)) => "Mix HUD modules in Studio or pick a full set.",
        Some(Row::Theme(Setting::PanelPalette)) => "Choose the finish for Studio and Broadcast panels.",
        Some(Row::Theme(Setting::Preset)) => "Try a preset. Cycle back to Custom to restore your last mix.",
        Some(Row::HudEditor) => "Move and resize individual modules on screen.",
        Some(Row::HudProfiles) => "Name, load or export a complete Studio layout.",
        Some(Row::Theme(Setting::Visibility)) => match state.hud_theme.index(Setting::Visibility) {
            1=>"Dim radar, clock and roster after 6 seconds. LB reveals them.",
            2=>"Hide passive panels after 2.5 seconds. LB reveals them.",
            _=>"Keep passive panels visible. Match controls are always protected.",
        },
        Some(Row::Theme(Setting::OnlineStyle)) => "Style online prompts, voting and player actions.",
        Some(Row::Theme(Setting::LobbyStyle)) => "Change the online player list without changing match standings.",
        Some(Row::ThemeSection(group)) => match group {
            skate2_core::ui::options::ThemeSection::Menus => "Fonts, buttons, palette, windows, motion and menu sounds.",
            skate2_core::ui::options::ThemeSection::Gameplay => "Tricks, timers, spot celebrations and Hall of Meat.",
            skate2_core::ui::options::ThemeSection::Navigation => "Challenge map, minimap, compass and arrows in the world.",
            skate2_core::ui::options::ThemeSection::Session => "Online roster, event feed, phone, music and clock.",
            skate2_core::ui::options::ThemeSection::Layout => "Size, panel palette, screen edges and individual positions.",
        },
        Some(Row::Theme(Setting::Windows)) => "Off locks widths. Fit content follows the text.",
        Some(Row::Theme(Setting::WindowWidth)) => "Change panel width without resizing text.",
        Some(Row::Theme(Setting::HudScale)) => "Adjust gameplay widgets independently of menus.",
        Some(Row::Theme(Setting::NewMap)) => "Studio map with game tabs. LB and RB switch games.",
        Some(Row::Theme(Setting::SpotReplay)) => "Off keeps you skating while the spot award appears.",
        Some(Row::Theme(Setting::VanillaMenus)) => "Restore Career, Freeskate, Party Play, Extras and the original pause menus. Saved progress stays as it is.",
        Some(Row::Theme(Setting::LiveMenus)) => "Keep skating physics, traffic and challenge timers running while browsing menus.",
        Some(Row::Theme(Setting::Skate1Sky)) => "Choose the sky over Skate 1. Both keep your time of day and city lighting.",
        Some(Row::Theme(Setting::CityLife)) => "Local Hours varies passing traffic and pedestrians by city and time of day.",
        Some(Row::Theme(Setting::TrailStyle)) => "Change the arrows and paths drawn in the world.",
        Some(Row::Theme(Setting::RoundFade)) => "Challenges, player changes, cutscenes and session markers.",
        Some(Row::Theme(Setting::OwnedStyle | Setting::KilledStyle)) => "Uses the linked game movie when available. Falls back to Skate 2.",
        Some(Row::Theme(Setting::ClockFormat)) => "Show the Sidekick clock in 24-hour or 12-hour time.",
        Some(Row::Theme(Setting::Sidekick)) => "Hold LB to see quick controls and the clock.",
        Some(Row::Theme(Setting::SongOrder)) => "Choose which name comes first on the LB session bar.",
        Some(Row::Theme(Setting::CompassStyle)) => "Thin puts nearby activities beside the compass directions.",
        Some(Row::Theme(Setting::MinimapStyle)) => "Choose the local map, compass or original minimap.",
        Some(Row::Theme(Setting::MapIcons)) => "Choose the activity symbols on Studio maps and the compass.",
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
    sheet(
        assets,
        size,
        out,
        if state.in_game && !state.stick_page() && hud_theme::current().menu_game() == 1 { "PAUSE SETTINGS" } else { "SETTINGS" },
        &localized(assets, state.title()),
        &rows,
        state.selected,
        help,
        true,
        true,
        state.stick_page(),
        None,
    )
}

pub(in crate::marker_ui) fn accent() -> Color {
    let prefs = hud_theme::current();
    let accent: Color = [
        [0.78, 0.98, 0.28, 1.],
        [0.39, 0.89, 1., 1.],
        [1., 0.52, 0.33, 1.],
        [0.96, 0.97, 0.98, 1.],
        [1.,0.48,0.64,1.],[0.38,0.96,0.76,1.],[0.76,0.65,1.,1.],[1.,0.79,0.27,1.],
    ][prefs.index(Setting::Palette)];
    accent
}
pub(super) fn font(assets: &Assets) -> Option<&super::Font> {
    let family=match hud_theme::current().index(Setting::Type) {
        1=>"helvetica_bold",2=>"helvetica_monospace",3=>"markerstreak",4=>"tradebld",5=>"futuraheavy",_=>"helvetica_presto"
    };
    assets
        .fonts
        .values()
        .find(|f| {
            f.file.eq_ignore_ascii_case(family)
                && b"AaH0".iter().all(|&v|f.metrics.mapped_glyph(u16::from(v)).is_some())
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
}

#[path = "studio_layouts.rs"]
pub(super) mod layouts;

#[path = "menu_packages.rs"]
pub(super) mod packages;

#[path = "studio_screens.rs"]
pub(in crate::marker_ui) mod screens;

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
    sheet(assets,size,out,tag,title,rows,selected,help,back,wide,tag=="HALL OF MEAT",None)
}

fn sheet(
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
    paired: bool,
    prompts: Option<&[(&str,&str)]>,
) -> RenderResult<()> {
    let prefs = hud_theme::current();
    let accent = accent();
    let bold = prefs.index(Setting::Type) == 1;
    let font = font(assets).ok_or("menu font missing")?;
    let mut c = Canvas {
        offset: 0.,
        assets,
        font,
        size,
        out,
    };
    if prefs.menu_game() != 0 {
        if !paired || matches!(tag, "SLAPPY'S BLOG"|"HALL OF MEAT"|"PARTY PLAY") || title=="Free Skate" {
            crate::desktop::page(tag,title,selected,1);
            use screens::movies;
            if movies::attempt(&mut c, |c| movies::specialized::list(c,tag,title,rows,selected,help,prompts)) {
                return Ok(());
            }
        }
        crate::desktop::page(tag,title,selected,1);
        packages::list(&mut c, tag, title, rows, selected, help, back, wide, paired, prompts);
        return Ok(());
    }
    if prefs.studio_layout() != 0 && (selected < rows.len() || rows.is_empty()) {
        let hub = tag == "SKATE 2" || (matches!(title, "Paused" | "Online") && tag == "UNLIMITED");
        let page=if tag=="SKATE 2" && rows.len()==2 {"Play"}else{title};
        crate::desktop::page(tag, page, selected, if hub {0} else {1});
        c.out.push(Batch { texture: None, wrapped: false, vertices: Vec::new() });
        let first = c.out.len();
        layouts::draw(&mut c, tag, title, rows, selected, help, back, wide, paired, prompts);
        enter(assets, tag, page, &mut c.out[first..]);
        return Ok(());
    }
    let n = rows.len().min(10);
    crate::desktop::page(tag, title, selected, 1);
    let start = selected.saturating_sub(5).min(rows.len() - n);
    let first=c.out.len();
    let limit=if wide {530.}else{414.};
    let row_height=15.*prefs.menu_text();
    let needed=rows.iter().map(|r|c.measure(&r.text, row_height)+if r.value.is_empty(){76.}else{112.+c.measure(&r.value, row_height)})
        .fold(c.measure(title,26.)+118.,f32::max);
    let width=needed.max(c.measure(help,12.)+50.).max(prompts.map_or(310.,|p|140.*p.len() as f32+48.)).min(limit);
    let width=if wide {prefs.window(width,350.,438.,limit)} else {prefs.window(width,310.,344.,limit)};
    let slot=prefs.menu_slot();
    let phone=tag=="CONTACTS";
    // Leave the other column free for the photograph or detail sheet.
    let middle=if paired { (620.-width)*0.5 } else {640.-width*0.5};
    let x=if phone {32.} else { [54.,middle,1226.-width][slot%3] };
    let pitch = if prefs.index(Setting::Menus)==5 {38.}else{41.};
    let height = 148. + pitch * n as f32 + if help.is_empty() && tag!="SETTINGS" { 0. } else { 29. };
    let y=if phone {16.}else{[34.,(720.-height)*0.5,686.-height][slot/3]};
    let left = x + 24.;
    let right = x + width - 24.;
    let package=prefs.index(Setting::Menus);
    let title_h=26.*((width-117.)/c.measure(title,26.).max(1.)).clamp(0.68,1.);
    let count=format!("{:02} / {:02}", selected + 1, rows.len());
    match package {
        4 => {
            // Warm proof sheet with a registration strip and a floating legend.
            c.rect(x,y,width,80.,[0.95,0.92,0.82,0.98]);
            c.rect(x,y+85.,width,height-130.,[0.068,0.052,0.048,0.94]);
            c.rect(x,y+height-41.,width,41.,[0.06,0.04,0.035,0.90]);
            c.rect(x,y,7.,80.,accent);
            c.text(&format!("BETA    /    {tag}"),left,y+12.,11.,width-120.,[0.42,0.15,0.06,1.]);
            c.text(title,left,y+65.-title_h,title_h,width-116.,DARK);
            c.text(&count,right-60.,y+48.,12.,64.,DARK);
            for i in 0..5 {c.rect(right-46.+i as f32*10.,y+12.,6.,11.,if i%2==0{DARK}else{accent});}
        }
        5 => {
            c.rect(x,y,width,height,[0.014,0.044,0.052,0.97]);
            c.rect(x,y,width,28.,accent);
            c.text(&format!("DEV KIT    /    {tag}"),left,y+8.,11.,width-123.,DARK);
            c.text(&count,right-60.,y+8.,11.,64.,DARK);
            c.text(title,left,y+68.-title_h,title_h,width-48.,WHITE);
            c.rect(left,y+82.,width-48.,1.,accent);
            for i in 0..n {c.rect(x,y+96.+pitch*i as f32,4.,37.,if start+i==selected{accent}else{[0.28,0.55,0.55,0.4]});}
        }
        _ => {
            c.rect(x, y, width, height, [0.022, 0.034, 0.055, prefs.opacity()]);
            c.rect(x, y, 5., 37., accent);
            c.text(tag, left, y + 19., 10., 210., accent);
            c.text(title,left,y+70.-title_h,title_h,width-116.,WHITE);
            c.text(&count,right-60.,y+51.,12.,64.,DIM);
            c.rect(left, y + 85., width - 48., 1., [0.72, 0.82, 0.91, 0.22]);
        }
    }
    for (i, row) in rows.iter().skip(start).take(n).enumerate() {
        let active = i + start == selected;
        let line_y = y + 96. + i as f32 * pitch;
        if !row.disabled { c.hit(x+10.,line_y,width-20.,37.,i+start,0x1000); }
        if !active {
            match prefs.index(Setting::RowStyle) {
                0 if i>0=>c.rect(left,line_y-2.,width-48.,1.,[0.77,0.87,1.,0.14]),
                1 if i%2==1=>c.rect(x+10.,line_y,width-20.,37.,[0.73,0.84,1.,0.075]),
                _=>{}
            }
        }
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
        let label = if package==5 { format!("{:02}  {}",start+i+1,row.text.to_uppercase()) } else if prefs.index(Setting::Case)==1 {
            sentence(&row.text)
        } else if bold {
            row.text.to_uppercase()
        } else {
            row.text.clone()
        };
        // A short name such as Location leaves more room for a long value.
        // Scroll only the column with overflow so the two clocks never compete.
        let available = width - 66.;
        let label_width = c.measure(&label, row_height);
        let w = if row.value.is_empty() {
            0.
        } else {
            let desired = c.measure(&row.value, row_height) + c.measure("<  >", row_height) + 10.;
            desired.max(92.).min((available - label_width - 3.).max(available * 0.48))
        };
        let scroll_value = active && w > 0. && label_width <= available - w;
        c.menu_row(&label, left, line_y + 11., 15., available - w, color, active && !scroll_value);
        if w > 0. {
            let value = if active && row.child {
                format!("{}  >", row.value)
            } else if active && !row.disabled {
                format!("< {} >", row.value)
            } else {
                row.value.clone()
            };
            c.menu_row(
                &value,
                right - w + 6.,
                line_y + 11.,
                15.,
                w - 6.,
                if active || row.disabled { color } else { DIM },
                scroll_value,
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
        c.menu_row(help, left, base - 31., 12., width - 48., DIM, false);
    }
    if let Some(buttons) = prompts {
        screens::prompts(&mut c, left, base, width-48., buttons);
        enter(assets,tag,title,&mut c.out[first..]);
        return Ok(());
    }
    let action = match rows.get(selected) {
        Some(r) if r.disabled => "Unavailable",
        Some(r) if !r.child && !r.value.is_empty() => "Change",
        _ => "Select",
    };
    for (i, (button, label)) in [("A", action), ("B", "Back")]
        .into_iter()
        .take(if back { 2 } else { 1 })
        .enumerate()
    {
        let bx = left + 132. * i as f32;
        c.hit(bx,base-9.,122.,32.,usize::MAX,if i==0 {4096}else{8192});
        let fill = if i == 0 { accent } else { DIM };
        c.prompt(button, bx, base, fill);
        c.text(label, bx + 25., base, 11., 96., WHITE);
    }
    enter(assets,tag,title,&mut c.out[first..]);
    Ok(())
}

// Re-enter on navigation, never as a selection moves or a label changes.
pub(super) fn enter(assets:&Assets,tag:&str,title:&str,out:&mut [Batch]){
    use std::time::Instant;
    type Transition=(String,String,Instant,Instant,usize);
    thread_local! {static LAST:std::cell::RefCell<[Transition;3]>=
        std::cell::RefCell::new(std::array::from_fn(|_|(String::new(),String::new(),Instant::now(),Instant::now(),0)));}
    LAST.with(|slot|{
        let layout=hud_theme::current().studio_layout();
        // A popup and its underlying menu can both draw in one frame.
        let lane=match tag {"DIALOG"=>1,"NAME COLOR"=>2,_=>0};
        let mut slots=slot.borrow_mut();
        let last=&mut slots[lane];
        if last.0!=tag || last.1!=title || last.4!=layout || last.3.elapsed().as_secs_f32()>0.6 {
            last.4=layout;
            last.0=tag.into();last.1=title.into();last.2=Instant::now();
        }
        last.3=Instant::now();
        let elapsed=last.2.elapsed().as_secs_f32();
        if packages::animate_list(assets,out,elapsed).is_none() {
            screens::motion(out,elapsed,false);
        }
    });
}

impl Line {
    fn option(key: &str, value: impl Into<String>) -> Self {
        Self {
            text: key.into(),
            value: value.into(),
            disabled: false,
            child: false,
        }
    }
}

fn toggle(value: bool) -> &'static str {
    if value { "On" } else { "Off" }
}

// Use the controller snapshots, including live pack availability. Movies
// continue to handle their own intro/outro signals and confirmation dialogs.
pub(in crate::marker_ui) fn front(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    frame: &main_menu::Frame,
    step: u32,
    preview: Option<&str>,
) -> RenderResult<()> {
    use skate2_core::ui::{extras, party_play::screen_state as party, skate_reel};
    let loc = |key: &str| localized(assets, key);
    let mut rows = Vec::new();
    let mut help = String::new();
    let mut image = None;
    let (title, selected) = if let Some(d) = &frame.dlc {
        for name in d.labels() {
            let mut row = Line::link(loc(name));
            row.disabled = d.mods && name.starts_with("[ ]");
            rows.push(row);
        }
        if rows.is_empty() {
            rows.push(Line {
                disabled: true,
                ..Line::link("No mods installed".into())
            });
        }
        if let Some(i) = d.selected_pack() {
            let pack = &d.packs[i];
            help = loc(&pack.description);
            if let Some(required) = pack.requires {
                help = format!("Requires {required}   /   {help}");
            }
        }
        (
            if d.mods {
                "Installed Content"
            } else {
                "Downloadable Content"
            }
            .to_owned(),
            d.selected,
        )
    } else if let Some(e) = &frame.extras {
        if matches!(e.page, extras::Page::Movie | extras::Page::Credits) {
            return Ok(());
        }
        rows.extend(
            extras::labels(e.count)
                .into_iter()
                .map(|x| Line::link(loc(x))),
        );
        ("Extras".into(), e.selected)
    } else if let Some(s) = &frame.freeskate {
        if let Some(area) = &s.area {
            rows.push(Line::option("Area", loc(area)));
        }
        let selected = if s.area_selected {
            0
        } else {
            rows.len() + [0, 1, 2, 3, 5, 4][s.selection as usize]
        };
        rows.extend([
            Line::option("Skater", loc(&s.character)),
            Line::option("Location", loc(&s.location)),
            Line::option("Traffic", s.traffic.to_string()),
            Line::option("Pedestrians", s.pedestrians.to_string()),
            Line::option("AI Skaters", toggle(s.ai_skaters)),
            Line::option("Security", toggle(s.security)),
        ]);
        help = if s.can_switch_character && selected == usize::from(s.area.is_some()) {
            "X   Switch skater     A   Start Free Skate"
        } else {
            "Left / Right   Change     A   Start Free Skate"
        }
        .into();
        image = preview;
        ("Free Skate".into(), selected)
    } else if let Some(s) = &frame.party_play {
        use skate2_core::ui::party_play::Game;
        rows.push(Line::option("Players", s.players.to_string()));
        let i = match step {
            party::CONTROLLER_SELECT | party::PLAYER_JOIN | party::PLAYER_SELECT_CHARACTER => {
                help = format!(
                    "Player {}   /   Press A to join or confirm skater",
                    s.active + 1
                );
                for i in 0..s.players {
                    let value = if i == s.active {
                        loc(&s.character)
                    } else if s.controllers[i] < 0 {
                        "Join".into()
                    } else {
                        "Ready".into()
                    };
                    rows.push(Line::option(&format!("Player {}", i + 1), value));
                }
                s.active + 1
            }
            party::SETUP_GAME | party::SETUP_SELECT_LOCATION => {
                if step == party::SETUP_SELECT_LOCATION { image = preview; }
                rows.push(Line::option(
                    "Game",
                    match s.game {
                        Game::SpotBattle => "Spot Battle",
                        Game::Skate => "S.K.A.T.E.",
                        Game::Hom => "Hall of Meat",
                        Game::OneUp => "1-Up",
                    },
                ));
                if step == party::SETUP_GAME {
                    1
                } else {
                    if let Some(area) = s.map_game {
                        rows.push(Line::option("Map Source", loc(area.label())));
                    }
                    rows.push(Line::option("Location", loc(&s.location)));
                    rows.len() - 1 - usize::from(s.map_game_selected)
                }
            }
            _ => 0,
        };
        ("Party Play".into(), i)
    } else if let Some(s) = &frame.lobby_browser {
        for entry in &s.lobbies {
            let host = super::super::lobby_browser_movie::host_client(entry);
            let mode = if entry.missing { "Missing".to_owned() } else if entry.watch_only() { "Watch".into() } else { loc(entry.mode) };
            rows.push(Line::link(format!(
                "{host}   {mode}   {}   {}", entry.seats(), loc(&entry.title)
            )));
        }
        use skate2_core::ui::lobby_browser::State;
        help = match s.state {
            State::Loading => "Finding games".into(),
            State::Joining => "Joining game".into(),
            State::List => s.lobbies.get(s.selected.saturating_sub(s.first)).map_or_else(
                || if hud_theme::current().studio_layout()==0 {"No rooms found    X  Refresh".into()} else {"No rooms found".into()},
                |room| {
                    use skate2_core::ui::lobby_browser::LobbyPhase;
                    let phase = match room.phase {Some(LobbyPhase::PreGame) => "Lobby", Some(_) => "In game", None => "Freeskate"};
                    let filters = if room.filters { "Filters on" } else { "Legacy server" };
                    let state = if room.missing { "Check DLC" } else { phase };
                    format!("{}    {state}    {filters}    Mounted {}", room.source, room.mounts)
                }),
        };
        ("Lobby Browser".into(), s.selected.saturating_sub(s.first))
    } else if let Some(s) = &frame.online_match {
        return matchmaking(assets, size, out, s);
    } else if let Some(s) = &frame.skate_reel {
        if frame.lobby_browser.is_some() {
            return Ok(());
        }
        match s.page {
            skate_reel::Page::Online => {
                rows.extend(skate_reel::ONLINE_LABELS.iter().enumerate().map(|(i,x)| Line {
                    disabled: !s.enabled[i],
                    value: if i == 4 && hud_theme::current().menu_game() == 1 { frame.online_nickname.clone() } else { String::new() },
                    ..Line::link(loc(x))
                }));
                help = match s.selected {
                    0 => "Find a room and check its players and host.".into(),
                    1 => "Enter a lobby code from the host.".into(),
                    2 => "Join a freeskate or create a public or private room.".into(),
                    3 => "Quick Match or Custom Match. Choose Custom to host.".into(),
                    4 if hud_theme::current().menu_game() == 1 => "Change the name other skaters see online.".into(),
                    5 if hud_theme::current().menu_game() == 1 => "Browse saved photos and replays.".into(),
                    6 if hud_theme::current().menu_game() == 1 => "Browse spots created by other skaters.".into(),
                    7 => "Choose the color of your name and map arrow.".into(),
                    _ => frame.online_nickname.clone()
                };
                if hud_theme::current().studio_layout()!=0 && hud_theme::current().menu_game()==0 {
                    help.clear();
                }
                ("Online".into(), s.selected)
            }
            skate_reel::Page::General => {
                rows.extend(super::super::skate_reel_movie::TITLES.map(|x| Line::link(loc(x))));
                help = loc(skate_reel::DESCRIPTIONS[s.selected]);
                ("Skate.Reel".into(), s.selected)
            }
            skate_reel::Page::Footage => {
                let Some(f) = &s.footage else { return Ok(()) };
                return library(assets, size, out, f);
            }
            _ => return Ok(()),
        }
    } else {
        return Ok(());
    };
    if let Some(free) = &frame.freeskate && hud_theme::current().menu_game()!=0 && let Some(font)=font(assets) {
        let mut c=Canvas{assets,font,size,out,offset:0.};
        if screens::movies::attempt(&mut c,|c|screens::movies::specialized::free_skate(c,&rows,selected,free.can_switch_character,image)) {
            return Ok(());
        }
    }
    let browser_buttons = frame.lobby_browser.as_ref().map(|s| {
            let room = s.lobbies.get(s.selected.saturating_sub(s.first));
            if room.is_some_and(|r| r.missing) {
                &[("A","Details"), ("X","Refresh"), ("B","Back")][..]
            } else if room.is_some_and(|r| r.watch_only()) {
                &[("A","Watch"), ("Y","Details"), ("X","Refresh"), ("B","Back")][..]
            } else if room.is_some() {
                &[("A","Join"), ("Y","Details"), ("X","Refresh"), ("B","Back")][..]
            } else {
                &[("X","Refresh"), ("B","Back")][..]
            }
        });
    if let Some(browser) = &frame.lobby_browser
        && hud_theme::current().menu_game() == 1
        && let Some(font) = font(assets)
    {
        crate::desktop::page("UNLIMITED",&title,selected,1);
        let mut c = Canvas {assets,font,size,out,offset:0.};
        if screens::movies::attempt(&mut c, |c| screens::movies::specialized::list_with_browser(
            c, "UNLIMITED", &title, &rows, selected, &help, browser_buttons, Some(browser)
        )) { return Ok(()); }
    }
    sheet(
        assets,
        size,
        out,
        if frame.party_play.is_some() && hud_theme::current().menu_game() != 0 { "PARTY PLAY" } else { "UNLIMITED" },
        &title,
        &rows,
        selected,
        &help,
        true,
        true,
        image.is_some(),
        browser_buttons,
    )?;
    if let Some(key) = image
        && let Some(font) = font(assets)
    {
        let mut c = Canvas {
            assets,
            font,
            size,
            out,
            offset: 0.,
        };
        let x = if hud_theme::current().right() {
            80.
        } else {
            688.
        };
        c.image(key, x, 216., 512., 288.);
    }
    Ok(())
}

pub(in crate::marker_ui) fn music(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    s: &skate2_core::ui::music_player::Snapshot,
) -> RenderResult<()> {
    use skate2_core::ui::music_player::AptState;
    if !s.visible {
        return Ok(());
    }
    if let Some(source)=s.source {
        let active=skate2_core::phone_music::custom();
        let (title,rows,selected,help)=if s.custom_page {
            ("Custom",vec![Line::option("Windows Media", toggle(active))],0,"Use the current Windows media session. Off restores game music.")
        } else {
            let mut rows = Vec::new();
            let mut selection = 0;
            for (i,label) in ["Ambient","Playlists","Custom","Skate 1","Skate 2","Skate 3","All Songs"].into_iter().enumerate() {
                if i>=3 && !s.discs[i-3] { continue; }
                if i==source { selection=rows.len(); }
                rows.push(Line {disabled:active && i!=2,..Line::link(label.into())});
            }
            ("Music Player",rows,selection,if active {"Turn Custom off to use game music."}else{""})
        };
        return panel(assets,size,out,"AUDIO",title,&rows,selected,help,true,true);
    }
    let track = |song| {
        let (artist, title) = super::super::music_player_movie::track(assets, song);
        format!(
            "{}  /  {}",
            title.trim_start_matches('#'),
            artist.trim_start_matches('#')
        )
    };
    let mut rows = Vec::new();
    let help;
    if s.state == AptState::Edit {
        for &(song, on) in s.edit_items.iter().flatten() {
            rows.push(Line::option(&track(song), toggle(on)));
        }
        help = format!(
            "Track {}    A  Play    X  On / Off{}",
            s.first_index + s.selected + 1,
            if s.selected_custom {
                "    Y  Remove"
            } else {
                ""
            }
        );
    } else {
        if s.state == AptState::Player {
            rows.push(Line::option("Playlist", s.playlist_label()));
            rows.push(Line::option("Shuffle", toggle(s.shuffle)));
            help = if s.playlist_number > 5 { "A  Edit playlist" } else { "A  Edit playlist    X  Add song" }.into();
        } else {
            if let Some(source)=s.ambient {
                rows.push(Line::option("Ambient music",["Skate 2","Skate 1","Skate 3"][source]));
            }
            help=String::new();
        }
        rows.push(Line::option("Volume", format!("{}%", s.volume * 10)));
        if s.state == AptState::Player {
            for (i, &song) in s.play_items.iter().enumerate() {
                if let Some(id) = song {
                    rows.push(Line {
                        disabled: Some(i) != s.speaker,
                        ..Line::option(
                            &track(id),
                            if Some(i) == s.speaker { "Playing" } else { "" },
                        )
                    });
                }
            }
        }
    }
    panel(
        assets,
        size,
        out,
        "MUSIC PLAYER",
        match s.state { AptState::Edit=>"Edit Playlist", AptState::Player=>"Playlist",_=>"Ambient" },
        &rows,
        s.selected,
        &help,
        true,
        true,
    )
}

fn detail(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    title: &str,
    lines: &[String],
) -> RenderResult<()> {
    if lines.is_empty() {
        return Ok(());
    }
    let font = font(assets).ok_or("menu font missing")?;
    let mut c = Canvas {
        assets,
        font,
        size,
        out,
        offset: 0.,
    };
    let prefs = hud_theme::current();
    let x = if prefs.right() { 54. } else { 666. };
    let mut wrapped = Vec::new();
    for line in lines {
        let mut text = String::new();
        for word in line.split_whitespace() {
            if text.len() + word.len() > 54 && !text.is_empty() {
                wrapped.push(std::mem::take(&mut text));
            }
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(word);
        }
        wrapped.push(text);
    }
    let pitch = (520. / wrapped.len() as f32).min(25.);
    if prefs.menu_game()!=0 {
        screens::summary(&mut c, screens::Column::Secondary, title, "Objectives", &wrapped, &[]);
        return Ok(());
    }
    c.rect(
        x,
        80.,
        560.,
        pitch * wrapped.len() as f32 + 66.,
        [0.022, 0.034, 0.055, prefs.opacity()],
    );
    c.text(title, x + 24., 99., 12., 510., accent());
    for (i, line) in wrapped.iter().enumerate() {
        c.text(
            line,
            x + 24.,
            128. + pitch * i as f32,
            14f32.min(pitch * 0.65),
            510.,
            WHITE,
        );
    }
    Ok(())
}

pub(in crate::marker_ui) fn library(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    f: &skate2_core::ui::replay_editor::Footage,
) -> RenderResult<()> {
    let prefs = hud_theme::current();
    let font = font(assets).ok_or("menu font missing")?;
    let mut c = Canvas {
        assets,
        font,
        size,
        out,
        offset: if prefs.right() { 274. } else { 0. },
    };
    if prefs.menu_game()!=0 && screens::movies::attempt(&mut c, |c| screens::movies::specialized::library(c,f)) {
        return Ok(());
    }
    c.rect(54., 66., 952., 588., [0.022, 0.034, 0.055, prefs.opacity()]);
    c.text("SKATE.REEL", 80., 89., 12., 320., accent());
    c.text(
        if f.replay { "Videos" } else { "Photos" },
        80.,
        117.,
        24.,
        420.,
        WHITE,
    );
    c.text(
        &format!(
            "{} / {}",
            (f.selected + 1).min(f.items.len()),
            f.items.len()
        ),
        880.,
        123.,
        14.,
        100.,
        DIM,
    );
    for (i, item) in f.items.iter().skip(f.first).take(6).enumerate() {
        let x = 80. + (i % 3) as f32 * 304.;
        let y = 170. + (i / 3) as f32 * 212.;
        let active = i + f.first == f.selected;
        c.rect(
            x - 4.,
            y - 4.,
            294.,
            198.,
            if active { accent() } else { super::PANEL },
        );
        c.image(
            &crate::replay_media::texture_key(f.replay, item.slot),
            x,
            y,
            286.,
            161.,
        );
        c.text(
            &localized(assets, &item.location),
            x + 5.,
            y + 170.,
            12.,
            274.,
            if active { DARK } else { WHITE },
        );
    }
    c.prompt("A", 80., 616., accent());
    c.text("View", 106., 616., 12., 110., WHITE);
    c.prompt("B", 216., 616., DIM);
    c.text("Back", 242., 616., 12., 110., WHITE);
    Ok(())
}

pub(in crate::marker_ui) fn matchmaking(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    s: &skate2_core::ui::online_match::Snapshot,
) -> RenderResult<()> {
    let rows = s
        .selectors
        .iter()
        .map(|r| Line::option(&localized(assets, &r.title), localized(assets, &r.subtitle)))
        .collect::<Vec<_>>();
    let help = s
        .matchmaking
        .or(s.description)
        .map(|key| localized(assets, key))
        .unwrap_or_default();
    let accept=localized(assets,s.accept);
    let actions=[("A",accept.as_str()),("B","Back")];
    let waiting=[("B","Cancel")];
    let tag = if hud_theme::current().menu_game() == 1 { "SESSION" }
        else if s.freeskate { "FREESKATE" } else { "ONLINE" };
    sheet(assets,size,out,tag,
        &localized(assets,s.title),&rows,
        s.selectors.iter().position(|r|r.selected).unwrap_or(0),&help,true,true,false,
        Some(if s.matchmaking.is_some(){&waiting[..]}else{&actions[..]}))
}

pub(in crate::marker_ui) fn services(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    s: &skate2_core::challenge::contacts::View,
) -> RenderResult<()> {
    use super::super::contacts_movie::text;
    let mut rows = Vec::new();
    for name in &s.options {
        rows.push(Line {
            disabled: !s.select_enabled,
            ..Line::link(text(assets, name)?)
        });
    }
    let help = if s.page == 3 {
        text(assets, &s.description)?
    } else if s.page == 1 {
        format!("$ {}", s.cash)
    } else {
        String::new()
    };
    panel(
        assets,
        size,
        out,
        "CONTACTS",
        &localized(assets, s.title),
        &rows,
        s.selected,
        &help,
        true,
        true,
    )
}

pub(in crate::marker_ui) fn client_preview(
    assets: &Assets, size: (u32, u32), out: &mut Vec<Batch>,
    view: &skate2_core::custom_graphics::outfit_preview::View, status: &str,
) {
    let Some(font) = font(assets) else { return };
    let mut c = Canvas { assets, font, size, out, offset: 0. };
    let lime = super::LIME;
    let n = view.rows().len();
    let first = view.selected.saturating_sub(5).min(n.saturating_sub(10));
    c.rect(24., 36., 472., 638., [0.014,0.021,0.032,0.91]);
    c.rect(24., 36., 5., 91., lime);
    c.text("ONLINE PREVIEW", 48., 55., 15., 245., lime);
    c.text(&format!("{} / 4",view.target+1), 423., 55., 15., 62., DIM);
    c.text(&format!("<  {}  >",view.client), 46., 83., 26., 436., WHITE);
    c.text("ITEM",48.,142.,13.,172.,DIM);
    c.text("EXPECTED RESULT",251.,142.,13.,219.,DIM);
    for (i,(name,result)) in view.rows().enumerate().skip(first).take(10) {
        let y=177.+(i-first) as f32*36.;
        let selected=i==view.selected;
        if selected {c.rect(39.,y-6.,442.,33.,WHITE);}
        c.text(name,48.,y,17.,193.,if selected {DARK} else {WHITE});
        c.text(result,251.,y,16.,223.,if selected {DARK} else {lime});
    }
    c.rect(46.,540.,426.,1.,DIM);
    c.text(status,47.,554.,15.,429.,WHITE);
    c.text("Local estimate   /   Lighting and fit may differ",47.,580.,14.,421.,DIM);
    c.text("Left / Right   Client       Up / Down   Items",47.,617.,16.,429.,lime);
    c.text("LT / RT   Rotate             B   Back",47.,642.,16.,429.,WHITE);
}

pub(in crate::marker_ui) fn outfit(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    view: &skate2_core::custom_graphics::outfit_preview::View,
) -> RenderResult<()> {
    let Some(font) = font(assets) else { return Ok(()) };
    let mut c = Canvas { assets, font, size, out, offset: 0. };
    let accent = super::LIME;
    let count = view.rows().len();
    c.rect(114., 61., 1052., 599., [0.018,0.028,0.041,0.97]);
    c.rect(114., 61., 6., 98., accent);
    c.text("MY OUTFIT", 150., 83., 17., 270., accent);
    c.text(&view.peer, 150., 116., 28., 416., WHITE);
    c.text(&format!("<  {}  >",view.client), 660., 96., 27., 461., WHITE);
    c.rect(150., 162., 978., 2., super::PANEL);
    c.text("ITEM", 160., 183., 14., 225., DIM);
    c.text("EXPECTED RESULT", 398., 183., 14., 244., DIM);
    if count == 0 {
        c.text("Waiting for a custom outfit", 160., 246., 21., 462., WHITE);
    }
    let start = view.selected.saturating_sub(4).min(count.saturating_sub(8));
    for (n,(label,result)) in view.rows().enumerate().skip(start).take(8) {
        let y = 215. + (n-start) as f32 * 43.;
        let selected = n == view.selected;
        if selected { c.rect(149., y-8., 510., 39., WHITE); }
        c.text(label,160.,y,19.,222.,if selected {DARK} else {WHITE});
        c.text(result,398.,y,17.,246.,if selected {DARK} else {DIM});
    }
    c.rect(690., 183., 438., 368., super::PANEL);
    if let Some(texture) = assets.textures.get("peer_outfit") {
        let scale = (402. / texture.width as f32).min(296. / texture.height as f32);
        let (w,h) = (texture.width as f32 * scale,texture.height as f32 * scale);
        c.image("peer_outfit",909.-w/2.,349.-h/2.,w,h);
        c.text("WORN REFERENCE",716.,514.,15.,280.,DIM);
    } else {
        c.text("No preview available",716.,349.,18.,370.,DIM);
    }
    if count > 0 { c.text(&format!("{} / {count}",view.selected+1),1024.,514.,15.,93.,WHITE); }
    c.text("Based on your last upload. Installed content and downloads can change the result.",150.,568.,16.,970.,DIM);
    c.rect(150., 604., 978., 2., super::PANEL);
    c.text("Up / Down   Item           Left / Right   Client           B   Back",150.,620.,18.,956.,accent);
    Ok(())
}

pub(in crate::marker_ui) fn hub(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    s: &skate2_core::ui::online_hub::MenuView,
) -> RenderResult<()> {
    use super::super::online_hub_movie::title_text;
    let mut rows = Vec::new();
    for (name, on) in &s.items {
        rows.push(Line {
            disabled: !*on,
            ..Line::link(title_text(assets, name)?)
        });
    }
    panel(
        assets,
        size,
        out,
        if hud_theme::current().menu_game() == 1 { "SESSION" } else { "ONLINE" },
        &title_text(assets, &s.title)?,
        &rows,
        s.selected,
        "",
        true,
        true,
    )
}

pub(in crate::marker_ui) fn party_change(
    assets: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    s: &skate2_core::ui::party_play::ChangeSnapshot,
    selection: u32,
) -> RenderResult<()> {
    use skate2_core::ui::party_play::{Game, change_state};
    let mut rows = vec![Line::option(
        "Game",
        match s.game {
            Game::SpotBattle => "Spot Battle",
            Game::Skate => "S.K.A.T.E.",
            Game::Hom => "Hall of Meat",
            Game::OneUp => "1-Up",
        },
    )];
    if let Some(map) = s.map_game {
        rows.push(Line::option("Map Source", localized(assets, map.label())));
    }
    rows.push(Line::option("Location", localized(assets, &s.location)));
    let index = match selection {
        change_state::SELECT_LOCATION => rows.len() - 1,
        change_state::SELECT_MAP_GAME => 1,
        _ => 0,
    };
    panel(
        assets,
        size,
        out,
        "PARTY PLAY",
        "Change Game",
        &rows,
        index,
        "",
        true,
        true,
    )
}
