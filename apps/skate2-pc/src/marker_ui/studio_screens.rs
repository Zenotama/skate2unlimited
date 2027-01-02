//! Studio presentations fed by the live front-end models. Native movies still
//! tick for controller acknowledgements, input, audio and scripted transitions.
use super::*;
#[path = "classic_hud.rs"]
mod classic;
#[path="classic_panels.rs"]
mod panels;
#[path="panel_movies.rs"]
pub(in crate::marker_ui) mod movies;
use movies::specialized;
#[path = "studio_roster.rs"]
mod roster;
#[path = "studio_gameplay.rs"]
pub(in crate::marker_ui) mod gameplay;
use crate::marker_ui::{self as ui, localizer as loc, replay_editor_movie as replay, results_list};
use skate2_core::ui::replay_editor::Mode;

#[derive(Default)]
pub(in crate::marker_ui) struct Screens {
    pub result: Option<(skate2_core::EndOptionsView, String)>,
    entered: Option<(PageKey, std::time::Instant)>,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub(in crate::marker_ui) enum PageKey {
    Map,
    Info,
    Replay(u32),
    Help,
    Results,
    SignUp,
    Trick,
    Annals,
    Library,
    Photo,
    Rewards,
}

impl Screens {
    // Only shift the newly produced menu batches. A screen change never delays input.
    pub(in crate::marker_ui) fn animate(&mut self, page: PageKey, batches: &mut [Batch]) {
        let (last, start) = self
            .entered
            .get_or_insert_with(|| (page, std::time::Instant::now()));
        if *last != page {
            *last = page;
            *start = std::time::Instant::now();
        }
        // Package movies supply their own entrances, including the replay transport.
        if hud_theme::current().menu_game()==0 {
            motion(batches,start.elapsed().as_secs_f32(),matches!(page,PageKey::Replay(_)));
        }
    }
    pub(in crate::marker_ui) fn reset(&mut self) {
        self.entered = None;
    }
}

pub(in crate::marker_ui) fn motion(batches:&mut [Batch], elapsed:f32, replay:bool) {
    let prefs=hud_theme::current();
    if prefs.menu_game() != 0 && !replay {
        super::packages::motion(batches, elapsed, prefs.menu_game());
        return;
    }
    let speed=[0.19,0.1,0.36][prefs.index(Setting::MotionSpeed)];
    let phase=(1.-elapsed/speed).max(0.).powi(3);
    let style=prefs.index(Setting::Animation);
    if phase==0. || style==4 {return;}
    if style==0 && !replay && prefs.studio_layout()!=0 {
        return layouts::sections::entrance(batches,phase,prefs.studio_layout());
    }
    let dx=if prefs.right() {0.04} else {-0.04};
    for v in batches.iter_mut().flat_map(|b| &mut b.vertices) {
        match style {
            0 if !replay=>v[0]+=dx*phase*v[3],
            0|2=>v[1]-=0.055*phase*v[3],
            3=>{v[0]*=1.-0.06*phase;v[1]*=1.-0.06*phase;}
            _=>{}
        }
        v[9]*=1.-0.85*phase;
    }
}

fn canvas<'a>(
    assets: &'a Assets,
    size: (u32, u32),
    out: &'a mut Vec<Batch>,
) -> RenderResult<Canvas<'a>> {
    Ok(Canvas {
        offset: 0.,
        assets,
        size,
        out,
        font: font(assets).ok_or("menu font missing")?,
    })
}
fn paper() -> Color {
    [0.022, 0.034, 0.055, hud_theme::current().opacity()]
}
fn side(width: f32, other: bool) -> f32 {
    if hud_theme::current().right() != other {
        1226. - width
    } else {
        54.
    }
}
pub(super) fn prompts(c: &mut Canvas<'_>, x: f32, y: f32, width: f32, items: &[(&str, &str)]) {
    let pitch = (width / items.len().max(1) as f32).min(205.);
    for (i, (button, label)) in items.iter().enumerate() {
        let at = x + pitch * i as f32;
        let action = match *button {
            "A"=>4096,"B"=>8192,"X"=>16384,"Y"=>32768,"LB"=>256,"RB"=>512,"START"|"Start"=>16,_=>0
        };
        if action!=0 { c.hit(at,y-8.,pitch,34.,usize::MAX,action); }
        let dx = if *button=="LT / RT" {
            c.prompt("LT",at,y,accent());
            c.prompt("RT",at+34.,y,accent());
            70.
        } else {
            c.prompt(button, at, y, if *button == "B" { DIM } else { accent() });
            if button.len() > 1 { 45. } else { 25. }
        };
        c.text(
            &localized(c.assets, label),
            at + dx,
            y,
            12.,
            pitch - dx - 7.,
            WHITE,
        );
    }
}
fn wrap(text: &str, limit: usize) -> Vec<String> {
    let mut lines = vec![];
    for p in text.lines() {
        let mut row = String::new();
        for word in p.split_whitespace() {
            if !row.is_empty() && row.chars().count() + 1 + word.chars().count() > limit {
                lines.push(std::mem::take(&mut row));
            }
            if !row.is_empty() {
                row.push(' ');
            }
            row.push_str(word);
        }
        if !row.is_empty() {
            lines.push(row);
        }
    }
    lines
}
fn heading(c: &mut Canvas<'_>, x: f32, y: f32, w: f32, h: f32, tag: &str, title: &str) {
    if hud_theme::current().menu_game() != 0
        && movies::attempt(c, |c| specialized::inset(c, [x, y, w, h], tag, title))
    {
        return;
    }
    if hud_theme::current().studio_layout()!=0 {
        return layouts::sections::heading(c,[x,y,w,h],tag,title);
    }
    if super::packages::surface(c, [x,y,w,h]) {
        c.text(tag,x+24.,y+16.,11.,w-48.,accent());
        let size = 26.*((w-48.)/c.measure(title,26.).max(1.)).clamp(0.6,1.);
        c.text(title,x+24.,y+68.-size,size,w-48.,WHITE);
        return;
    }
    c.rect(x, y, w, h, paper());
    c.rect(x, y, 5., 36., accent());
    c.text(tag, x + 24., y + 18., 11., w - 48., accent());
    let title_h=25.*((w-48.)/c.measure(title,25.).max(1.)).clamp(0.68,1.);
    c.text(title,x+24.,y+68.-title_h,title_h,w-47.,WHITE);
    c.rect(x + 24., y + 81., w - 48., 1., [0.72, 0.82, 0.91, 0.24]);
}
pub(super) enum Column { Single, Primary, Secondary }
pub(super) fn summary(
    c: &mut Canvas<'_>,
    column: Column,
    tag: &str,
    title: &str,
    lines: &[String],
    buttons: &[(&str, &str)],
) {
    if hud_theme::current().menu_game()!=0 &&
        movies::attempt(c, |c| specialized::report(c,&column,tag,title,lines,buttons)) {return;}
    let other=matches!(column,Column::Secondary);
    let width=lines.iter().map(|s|c.measure(s,15.)+54.).fold(c.measure(title,26.)+54.,f32::max)
        .max(c.measure(tag,10.)+54.).max(buttons.len() as f32*145.).clamp(320.,if other {604.}else{656.});
    let width=hud_theme::current().window(width,330.,440.,if other {604.} else {656.});
    let slot=hud_theme::current().menu_slot();
    let x=if slot%3!=1 {side(width,other)} else {
        match column {
            Column::Single=>640.-width*0.5,
            Column::Primary=>352.-width*0.5,
            Column::Secondary=>side(width,true),
        }
    };
    let pitch = (490. / lines.len().max(1) as f32).min(26.);
    let h = 116. + lines.len() as f32 * pitch + if buttons.is_empty() { 0. } else { 36. };
    let y = [34.,360.-h/2.,686.-h][slot/3];
    heading(c, x, y, width, h, tag, title);
    for (i, t) in lines.iter().enumerate() {
        c.text(
            t,
            x + 24.,
            y + 100. + pitch * i as f32,
            (pitch * 0.72).min(15.),
            width - 48.,
            if i == 0 { WHITE } else { DIM },
        );
    }
    prompts(c, x + 24., y + h - 32., width - 48., buttons);
}

pub(in crate::marker_ui) fn editor(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &replay::ReplayEditorMovie,
) -> RenderResult<PageKey> {
    let page = PageKey::Replay(movie.mode);
    let Some(s) = &movie.shown else {
        return Ok(page);
    };
    if s.mode == Mode::Help {
        let (base, pages) = movie.help_key()?;
        let prefix = format!("ID_REPLAYEDITOR_HELP_TEXT_{base}");
        let body = if pages == 2 {
            format!("{prefix}{}", movie.page + 1)
        } else {
            prefix.clone()
        };
        let mut c = canvas(a, size, out)?;
        let buttons = [("B", "Back"), ("A", "Next")];
        summary(
            &mut c,
            Column::Single,
            &format!("REPLAY   /   HELP    {} / {pages}", movie.page + 1),
            &localized(a, &format!("{prefix}_TITLE")),
            &wrap(&localized(a, &body), 64),
            &buttons[..pages as usize],
        );
        return Ok(PageKey::Help);
    }
    if s.mode == Mode::Effects {
        let values = replay::ReplayEditorMovie::effect_values(a, s)?;
        let rows = replay::ROWS
            .iter()
            .enumerate()
            .filter(|(i, _)| s.film_pack || *i < 3 || *i == 7)
            .map(|(i, (_, key))| {
                if i < 7 {
                    Line::link(localized(a, key))
                } else {
                    Line::option(&localized(a, key), values[i - 7].clone())
                }
            })
            .collect::<Vec<_>>();
        let select = rows.get(s.edit_selection).is_some_and(|r| r.child);
        let buttons = [("B", "Back"), ("Start", "Help"), ("A", "Select")];
        sheet(
            a,
            size,
            out,
            "REPLAY EDITOR",
            "Edit clip",
            &rows,
            s.edit_selection,
            if select {
                ""
            } else {
                "Left / Right    Adjust value"
            },
            true,
            true,
            false,
            Some(&buttons[..if select { 3 } else { 2 }]),
        )?;
        return Ok(page);
    }
    if !s.visible || !s.ready {
        return Ok(page);
    }
    let mut c = canvas(a, size, out)?;
    let row = match movie.mode {
        1 => Some(0),
        2 => Some(1),
        10 => Some(2),
        7 => Some(3),
        12 => Some(4),
        13 => Some(5),
        14 => Some(6),
        _ => None,
    };
    let title = localized(
        a,
        row.map_or(
            if movie.mode == 0 {
                "ID_REPLAYEDITOR_INSTANT_REPLAY"
            } else {
                "ID_REPLAYEDITOR_EDIT_TIMELINE"
            },
            |i| replay::ROWS[i].1,
        ),
    );
    let status = if s.saving {
        "SAVING"
    } else if s.stalled {
        "BUFFERING"
    } else if movie.playing {
        "PLAYING"
    } else if s.mode == Mode::FrameStep {
        "FRAME STEP"
    } else {
        "PAUSED"
    };
    let label = if row.is_some() {
        format!("Zoom {:.0}", s.zoom)
    } else {
        format!("{:?}", s.marker)
    };
    let editor = specialized::Replay::open(&mut c,movie.mode);
    let (timeline_x,timeline_y,timeline_w)=if let Some(e)=&editor {
        e.caption(&mut c,&title,status,&format!("Frame {} / {}",s.cursor,s.frames),
            if label=="None"{""}else{&label},&format!("{}p   /   {} fps    /    {} s",s.video.height,s.video.fps,s.encoded_seconds),
            &format!("IN {}   OUT {}",s.start,s.end));
        (e.x,e.y,e.width)
    } else {
        c.rect(72., 531., 1136., 152., paper());
        c.rect(72., 531., 5., 38., accent());
        c.text("REPLAY EDITOR", 96., 548., 11., 160., accent());
        c.text(&title, 96., 568., 20., 315., WHITE);
        c.text(status, 456., 550., 11., 118., accent());
        c.text(
            &format!("Frame {} / {}", s.cursor, s.frames),
            456.,
            570.,
            15.,
            206.,
            WHITE,
        );
        if label != "None" {
            c.text(&label, 707., 569., 15., 134., DIM);
        }
        c.text(
            &format!(
                "{}p   /   {} fps    /    {} s",
                s.video.height, s.video.fps, s.encoded_seconds
            ),
            922.,
            548.,
            11.,
            256.,
            DIM,
        );
        c.text(
            &format!("IN   {}       OUT   {}", s.start, s.end),
            922.,
            570.,
            14.,
            256.,
            WHITE,
        );
        (96.,608.,1088.)
    };
    let pos = |p: f32| timeline_x + timeline_w * p.clamp(0., 1.);
    let (lo, hi) = (pos(s.start_head), pos(s.end_head));
    c.rect(timeline_x, timeline_y, timeline_w, 12., [0.38, 0.47, 0.54, 0.32]);
    c.rect(lo, timeline_y, (hi - lo).max(0.), 12., [0.25, 0.43, 0.52, 1.]);
    if s.render_timeline {
        for (i, k) in s.intervals.iter().enumerate() {
            let (x, end) = (pos(k.start).max(lo), pos(k.end).min(hi));
            if end <= x {
                continue;
            }
            let active = movie.mode != 0
                && s.marker_index.is_none()
                && k.start >= s.selected_clip[0]
                && k.end <= s.selected_clip[1];
            let colors = [
                [0.22, 0.50, 0.61, 1.],
                [0.40, 0.54, 0.79, 1.],
                [0.34, 0.61, 0.47, 1.],
                [0.55, 0.48, 0.65, 1.],
            ];
            c.rect(
                x,
                timeline_y,
                end - x,
                12.,
                if active {
                    accent()
                } else {
                    colors[k.camera as usize % 4]
                },
            );
            if i != 0 && k.start >= s.start_head {
                let (w, h) = if k.hard { (4., 20.) } else { (2., 14.) };
                c.rect(
                    x - w / 2.,
                    timeline_y+6. - h / 2.,
                    w,
                    h,
                    if s.marker_index == Some(i) {
                        accent()
                    } else {
                        DIM
                    },
                );
            }
        }
    }
    for x in [lo, hi] {
        c.rect(x - 2., timeline_y-6., 4., 24., accent());
    }
    if s.cursor_visible && editor.is_none() {
        let x = pos(s.parameter);
        c.rect(x - 1., timeline_y-10., 2., 32., WHITE);
        c.rect(x - 4., timeline_y-10., 8., 4., WHITE);
    }
    let mut buttons = vec![("Start", "Help")];
    if !movie.playing {
        if row.is_some() {
            buttons.push(("A", "Commit"));
        } else {
            buttons.push(("B", "Finished"));
            if s.signed_in {
                buttons.push(("X", "Take photo"));
            }
            buttons.push((
                "A",
                if movie.mode == 0 {
                    "Edit timeline"
                } else {
                    "Edit clip"
                },
            ));
        }
    }
    if let Some(e)=editor {
        e.finish(&mut c,lo,hi,s.cursor_visible.then(||pos(s.parameter)),&buttons);
    } else {
        prompts(&mut c, 96., 649., 1088., &buttons);
    }
    Ok(page)
}

// Three native category browsers share the Studio frame. Only All uses
// the multi-world projection, because its sheets have different scales.
fn map_tabs(c: &mut Canvas<'_>, atlas: &skate2_core::ui::region::Atlas, left: f32, right: f32) {
    c.rect(left, 24., right - left, 44., paper());
    c.prompt("LB", left + 16., 40., WHITE);
    c.prompt("RB", right - 46., 40., WHITE);
    c.hit(left,24.,60.,44.,usize::MAX,256);
    c.hit(right-60.,24.,60.,44.,usize::MAX,512);
    let available = [1, 2, 3].into_iter().filter(|&game| atlas.available(game));
    let pitch = (right - left - 124.) / available.clone().count() as f32;
    for (index, game) in available.enumerate() {
        let x = left + 62. + index as f32 * pitch;
        let text = ["Skate 1", "Skate 2", "Skate 3"][game as usize - 1];
        let active = atlas.tab == game;
        if !active { c.hit(x,24.,pitch,44.,usize::MAX,if (game+3-atlas.tab)%3==1 {512} else {256}); }
        if active {
            c.rect(x + 2., 29., pitch - 4., 34., accent());
        }
        let w = c.measure(text, 15.);
        c.text(text, x + (pitch - w) * 0.5, 38., 15., pitch - 6.,
            if active { DARK } else { WHITE });
    }
}

pub(in crate::marker_ui) fn regional_overview(
    a: &Assets, size: (u32, u32), out: &mut Vec<Batch>,
    atlas: &skate2_core::ui::region::Atlas, tiles: &ui::overhead::Tiles, textures: &ui::Textures,
) -> RenderResult<()> {
    let mut c = canvas(a, size, out)?;
    super::super::regional::draw(&mut c, atlas, tiles, textures);
    map_tabs(&mut c, atlas, 54., 1226.);
    c.rect(54., 648., 1172., 48., paper());
    prompts(&mut c, 76., 667., 1128., &[
        ("A", "Select"), ("LS", "Move"), ("LT", "Zoom out"), ("RT", "Zoom in"),
        ("X", "Filter"), ("Y", "Fit"), ("B", "Back"),
    ]);
    Ok(())
}

pub(in crate::marker_ui) fn atlas(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    map: &ui::map_movie::MapMovie,
    facts: &ui::MapRenderFacts,
    ready: bool,
    preview:&ui::overhead::Preview,
) -> RenderResult<PageKey> {
    use ui::overhead::IMAGE;
    crate::desktop::page("CHALLENGE MAP", &map.title, map.previous_selected.unwrap_or(0), 1);
    let mut c = canvas(a, size, out)?;
    let right = hud_theme::current().right();
    use survey_view::CompactMap;
    let design = layouts::sections::atlas::MapPanel::current();
    let x = design.map_or_else(||side(CompactMap::PICKER, false), |page|page.detail());
    let full = facts.snapshot.expanded;
    let frame = CompactMap::beside(x, right);
    let package = specialized::Atlas::open(a);
    let tabs = facts.snapshot.atlas.as_ref();
    let mut compact = package.as_ref().map_or(frame.bounds, |p|p.bounds);
    if let Some(page)=design {
        compact=page.bounds;
    } else if tabs.is_some() {
        compact[1] = 84.;
    }
    let mid = (compact[0] + compact[2]) * 0.5;
    let center = [
        if full {
            design.map_or(if right { 456. } else { 824. }, |page| page.center())
        } else {
            mid
        },
        if full && tabs.is_none() {332.}else{(compact[1]+compact[3])*0.5},
    ];
    let bounds = if full {
        if tabs.is_some() { [0., 84., 1280., 632.] } else { [0., 0., 1280., 720.] }
    } else {
        compact
    };
    let [l, t, r, b] = bounds;
    if full {
        c.rect(-1500., -550., 4280., 1850., [0.052, 0.067, 0.081, 1.]);
    }
    let rim = CompactMap::BORDER;
    let panel = |height: f32| if full {
        (center[1] - height / 2., height)
    } else {
        (t - rim, b - t + rim * 2.)
    };
    if let Some(p)=&package && !full { p.background(&mut c); }
    let start=c.out.len();
    if let Some(page)=design && !full {
        page.rim(&mut c);
    } else {
        c.rect(l-rim, t-rim, r-l+2.*rim, b-t+2.*rim, paper());
    }
    c.rect(l, t, r - l, b - t, [22. / 255., 34. / 255., 38. / 255., 1.]);
    let main=preview.world=="BAM";
    let here=preview.world==preview.active;
    if main && ready || preview.layout.is_some() {
        let selected = if let Some(career) = facts.snapshot.career.as_deref() {
            career
                .icons
                .iter()
                .find(|i| i.highlighted)
                .map(|i| i.position)
        } else {
            let rows = facts.snapshot.rows(&facts.locations);
            facts
                .snapshot
                .info_location
                .or_else(|| rows.get(facts.snapshot.selected)?.location_key)
                .and_then(|key| facts.locations.iter().find(|l| l.key == key))
                .map(|l| l.world_position)
        };
        let career = facts.snapshot.career.as_ref();
        let district_keys = career.and_then(|view| view.district_challenges.as_ref());
        let spots = tabs.filter(|atlas| (atlas.tab == 3 && district_keys.is_some()) ||
            (atlas.tab == 1 && career.is_some_and(|view|
                view.preview_category == skate2_core::challenge::stuff_menu::category::SKATE1_SPOTS)))
            .and_then(|atlas| atlas.sheets.iter().find(|s| s.world == preview.world).map(|sheet| {
                atlas.pins.iter().filter(|p| p.game == atlas.tab && p.world == preview.world
                    && p.kind != skate2_core::ui::region::Kind::Travel && district_keys.is_none_or(|keys| keys.contains(&p.key)))
                    .map(|p| (p.key, sheet.unproject(p.point))).collect::<Vec<_>>()
            }));
        let use_stations = hud_theme::current().index(Setting::MapIcons) == 5
            && skate2_core::skate1_city::is_city(&preview.world);
        let station = |key| {
            if use_stations {
                skate2_core::challenge::map_icons::skate1_station_position(key)
            } else {
                None
            }
        };
        let target = if let Some(spots) = &spots {
            spots.iter().find(|(key, _)| Some(*key) == preview.key).map(|(_, pos)| *pos)
        } else {
            preview
                .points
                .iter()
                .find(|p| Some(p.key) == preview.key)
                .map(|p| station(p.key).unwrap_or(p.world_position))
        };
        let view = if let Some(sheet)=preview.layout {
            SurveyView::sheet(center,bounds,sheet.center,sheet.span,if full {target}else{None})
        }else{SurveyView::new(center,bounds,full,selected)};
        let (rect,uv) = preview.layout.map_or_else(||view.crop(),|sheet|view.crop_sheet(sheet.center,sheet.span));
        c.paint(rect,uv,WHITE,Some(if main{IMAGE}else{ui::overhead::LOCAL}));
        if main {
            if here {ui::draw_map_icons(a,facts,center,1.,size,c.out,true,Some(view))?;}
            else {
                let mut other=facts.clone();
                other.player=None;
                other.snapshot.peers.clear();
                ui::draw_map_icons(a,&other,center,1.,size,c.out,true,Some(view))?;
            }
        } else {
            for highlight in [false,true] {
                if let Some(spots) = &spots {
                    for &(key, pos) in spots {
                        if (Some(key) == preview.key) == highlight && let Some(point) = view.pin(pos) {
                            use skate2_core::challenge::stuff_menu::category as cat;
                            let icon = match career.map(|view| view.preview_category) {
                                Some(cat::S3_PHOTO) => "mini_spotphoto.Texture",
                                Some(cat::S3_FILM) => "mini_spotfilm.Texture",
                                _ => "mini_spotfound.Texture",
                            };
                            ui::studio_pins::draw(a, c.out, size, icon, point, highlight, None, 0.85, 1.);
                        }
                    }
                    continue;
                }
                for spot in &preview.points {
                    if (Some(spot.key) == preview.key) != highlight {
                        continue;
                    }
                    let (pos, icon) = match station(spot.key) {
                        Some(pin) => (pin, "mini_icon_trainstation.Texture"),
                        None => (spot.world_position, "mini_landmark.Texture"),
                    };
                    if let Some(point) = view.pin(pos) {
                        ui::studio_pins::draw(
                            a, c.out, size, icon, point, highlight, None, 0.85, 1.,
                        );
                    }
                }
            }
            if here {
                ui::online_names::map_arrows(c.out, size, true, &facts.snapshot.peers,
                    facts.player.map(|p| p.0), |world| view.pin(world), |p| view.contains_pin(p));
            }
            if here && let Some((pos,angle))=facts.player && let Some(point)=view.pin(pos){
                ui::studio_pins::draw(a, c.out,size,&a.local_player_icon,point,false,Some(angle),0.8,1.);
            }
        }
        // Sheets are north-up. The needle shows the skater relative to north.
        let nx=if right {l+32.} else {r-32.};
        let north=if full && tabs.is_none(){45.}else{t+10.};
        c.rect(nx-21.,north,42.,61.,paper());
        c.text("N",nx-5.,north+6.,12.,16.,WHITE);
        if here && let Some((_,angle))=facts.player {
            ui::studio_pins::draw(a, c.out,size,&a.local_player_icon,[nx,north+39.],false,Some(angle),0.63,1.);
        } else {
            for i in 0..10 {let d=i as f32;c.rect(nx-d,north+28.+d,1.+2.*d,1.,accent());}
            c.rect(nx-1.,north+37.,3.,13.,accent());
        }
        let meters=[1.,2.,5.,10.,20.,50.,100.,200.,500.,1000.,2000.].into_iter()
            .rev().find(|m|m*view.scale<=108.).unwrap_or(1.);
        let len = meters * view.scale;
        let sx = if right { l + 22. } else { r - len - 22. };
        let sy = if full { 620. } else { b-13. };
        c.rect(sx - 8., sy - 27., len + 16., 35., paper());
        c.text(&format!("{meters} m"), sx, sy - 19., 10., len, WHITE);
        c.rect(sx, sy, len, 2., accent());
        for at in [sx,sx+len-2.] { c.rect(at,sy-5.,2.,7.,accent()); }
    } else if !main || ui::overhead::pending() {
        let status = if !main && preview.unavailable { "Map unavailable" } else { "Loading map" };
        let world = if main { "Skate 2".into() }
            else if skate2_core::skate1_city::is_city(&preview.world) { "Skate 1".into() }
            else if let Some(spec) = skate2_core::skate3::district_spec(&preview.world) { spec.title.to_owned() }
            else { preview.world.trim_start_matches("DLC_").replace('_', " ") };
        let title = format!("{status}   {world}");
        c.text(&title,center[0]-c.measure(&title,15.)/2.,center[1],15.,390.,DIM);
    } else {
        let info = a.map(facts.snapshot.map.as_ref());
        let [w, h] = info.pixels.map(|v| v.max(1) as f32);
        let scale =
            ((if full { 836. } else { r-l }) / w).min((if full { 628. } else { b-t }) / h);
        c.image(
            &info.texture,
            center[0] - w * scale / 2.,
            center[1] - h * scale / 2.,
            w * scale,
            h * scale,
        );
        ui::draw_map_icons(a, facts, center, scale, size, c.out, true, None)?;
    }
    let mut buttons = map.buttons.clone();
    buttons.reverse();
    buttons.push(("Y", if full { "Compact" } else { "Full map" }));
    if let Some(p)=&package {
        if !full {p.map(&mut c,start);}
        if movies::attempt(&mut c,|c|p.picker(c,map,&buttons)) {
            return Ok(if map.previous_info.is_some()||map.previous_hom.is_some(){PageKey::Info}else{PageKey::Map});
        }
    }
    let [bar, top, end, height] = if full { [54., 651., 1226., 48.] } else { frame.footer };
    if let Some(page)=design {
        page.navigation(&mut c,tabs,&buttons,map,full);
        if map.previous_info.is_none() && map.previous_hom.is_none() {
            return Ok(PageKey::Map);
        }
    } else {
        if let Some(atlas) = tabs {
            map_tabs(&mut c, atlas, bar, end);
        }
        c.rect(bar, top, end - bar, height, paper());
        prompts(&mut c, bar + 22., top + 19., end - bar - 44., &buttons);
    }
    if let Some(info) = &map.previous_info {
        let mut lines = vec![];
        let mut image = None;
        if let Some(p) = &info.property {
            lines.extend(c.lines(&p.description, 13., 264.));
            lines.push(p.price.clone());
            if let Some(cash) = &p.cash {
                lines.push(format!("Cash   {cash}"));
            }
            image = p.image.as_ref();
        }
        let photo = if image.is_some() { 155. } else { 0. };
        let pitch = ((460. - photo) / lines.len().max(1) as f32).min(21.);
        let (y, height) = panel(154. + photo + pitch * lines.len() as f32);
        heading(&mut c, x, y, 312., height, "DESTINATION", &info.title);
        if let Some(image) = image {
            c.image(image, x + 24., y + 94., 264., 144.);
        }
        for (i, line) in lines.iter().enumerate() {
            c.text(
                line,
                x + 24.,
                y + 98. + photo + pitch * i as f32,
                13f32.min(pitch * 0.8),
                264.,
                DIM,
            );
        }
        c.rect(x + 12., y + height - 52., 288., 40., accent());
        c.text(
            &localized(a, info.option),
            x + 24.,
            y + height - 39.,
            15.,
            265.,
            DARK,
        );
        return Ok(PageKey::Info);
    }
    if let Some(paths) = &map.previous_hom {
        let (top, height) = panel(458.);
        heading(&mut c, x, top, 312., height, "CHALLENGE MAP", "Hall of Meat");
        for (i, p) in paths.iter().enumerate() {
            let y = top + 100. + 86. * i as f32;
            c.text(
                &format!("{:02}   /   {} of {}", i + 1, p.reached, p.total),
                x + 24.,
                y,
                12.,
                264.,
                accent(),
            );
            let mut size = 13. * hud_theme::current().menu_text();
            let mut lines = c.lines(&p.objective,size,264.);
            while lines.len() > 3 && size > 10. {
                size -= 0.5;
                lines = c.lines(&p.objective,size,264.);
            }
            if lines.len() > 3 {
                lines[2] = super::super::text_layout::shorten(&lines[2..].join(" "),264.,|s| c.measure(s,size));
            }
            for (j, line) in lines.iter().take(3).enumerate() {
                c.text(line, x + 24., y + 20. + j as f32 * 18., size, 264., WHITE);
            }
        }
        return Ok(PageKey::Info);
    }
    let rows = &map.previous_rows;
    let selected = map.previous_selected.unwrap_or(0);
    let n = rows.len().min(if tabs.is_some() { 12 } else { 13 });
    let start = selected.saturating_sub(n / 2).min(rows.len() - n);
    let (y, height) = panel(116. + 37. * n as f32);
    heading(&mut c, x, y, 312., height, "CHALLENGE MAP", &map.title);
    if n > 0 {
        c.text(
            &format!("{:02} / {:02}", selected + 1, rows.len()),
            x + 225.,
            y + 18.,
            11.,
            68.,
            DIM,
        );
    }
    for (i, (title, enabled)) in rows.iter().skip(start).take(n).enumerate() {
        let top = y + 97. + 37. * i as f32;
        if *enabled { c.hit(x+10.,top,292.,34.,i+start,0x1000); }
        let focus = start + i == selected;
        if focus {
            super::packages::select(&mut c, [x+10.,top,292.,34.]);
        }
        c.menu_row(
            title,
            x + 24.,
            top + 10.,
            14.,
            264.,
            if focus {
                DARK
            } else if *enabled {
                WHITE
            } else {
                DIM
            },
            focus,
        );
    }
    if n < rows.len() {
        let step = n as f32 * 37. / rows.len() as f32;
        c.rect(
            x + 307.,
            y + 97. + step * start as f32,
            3.,
            step * n as f32,
            accent(),
        );
    }
    Ok(PageKey::Map)
}

pub(in crate::marker_ui) fn dialog(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    title: &str,
    description: &str,
    options: &[impl AsRef<str>],
    selected: usize,
    cancel: bool,
) -> RenderResult<()> {
    let mut c = canvas(a, size, out)?;
    let buttons = [("A", "Select"), ("B", "Back")];
    crate::desktop::page("DIALOG",title,selected,1);
    let begin = usize::from(options.is_empty());
    let end = 1 + usize::from(cancel);
    let message = localized(a, description).replace('^', "\n");
    let body_size = 14. * hud_theme::current().menu_text();
    let lines = if hud_theme::current().menu_game() == 0 {
        c.lines(&message, body_size, 548.)
    } else { wrap(&message, 62) };
    if movies::attempt(&mut c, |c| movies::modal(c, &localized(a, title), &lines, options, selected, &buttons[begin..end])) {
        return Ok(());
    }
    c.rect(-1500., -550., 4280., 1850., [0.01, 0.02, 0.035, 0.7]);
    let count = options.len().min(7);
    let start = selected.saturating_sub(3).min(options.len() - count);
    let pitch = ((448. - count as f32 * 38.) / lines.len().max(1) as f32).min(22.);
    let h = 157. + pitch * lines.len() as f32 + 38. * count as f32;
    let layout=hud_theme::current().studio_layout();
    let y = match layout {1=>62.,2=>654.-h,3=>682.-h,5=>86.,_=>360.-h/2.};
    let x=match layout {1=>94.,2=>183.,3=>592.,4=>568.,5=>123.,_=>342.};
    let first=c.out.len();
    if layout!=0 { c.out.push(Batch{texture:None,wrapped:false,vertices:Vec::new()}); }
    heading(&mut c, x, y, 596., h, "UNLIMITED", &localized(a, title));
    let mut top = y + 98.;
    for line in lines {
        c.text(&line, x+24., top, (pitch * 0.8).min(body_size), 548., DIM);
        top += pitch;
    }
    for (i, opt) in options.iter().skip(start).take(count).enumerate() {
        let active = start + i == selected;
        c.hit(x+12.,top,572.,35.,start+i,0x1000);
        if active {
            super::packages::select(&mut c, [x+12.,top,572.,35.]);
        }
        c.menu_row(
            &localized(a, opt.as_ref()),
            x+24.,
            top + 10.,
            15.,
            548.,
            if active { DARK } else { WHITE }, active,
        );
        top += 38.;
    }
    prompts(&mut c, x+24., y + h - 31., 548., &buttons[begin..end]);
    if layout!=0 {super::enter(a,"DIALOG",title,&mut c.out[first..]);}
    Ok(())
}
pub(in crate::marker_ui) fn popup(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    popup: &ui::progression_popup::ProgressionPopup,
) -> RenderResult<()> {
    if hud_theme::current().menus() && popup.first.is_none() {
        if let Some((title, body, options, selected, cancel)) = &popup.shown {
            dialog(a, size, out, title, body, options, *selected, *cancel)?;
        }
    } else if let Some(root) = &popup.popup {
        ui::flatten_projected(
            a,
            root,
            ui::IDENTITY,
            ui::Colour::default(),
            size,
            out,
            true,
            None,
        )?;
    }
    Ok(())
}
fn part<'a>(mut clip: &'a ui::Clip, path: &[&str]) -> Option<&'a ui::Clip> {
    for name in path {
        clip = &clip
            .children
            .values()
            .find(|v| {
                v.entry
                    .name
                    .as_deref()
                    .is_some_and(|n| n.eq_ignore_ascii_case(name))
            })?
            .clip;
    }
    Some(clip)
}
pub(in crate::marker_ui) fn tricks(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::trick_guide_movie::TrickGuideMovie,
) -> RenderResult<()> {
    let Some(s) = &movie.shown else { return Ok(()) };
    let rows = s
        .labels
        .iter()
        .map(|l| Line::link(localized(a, l)))
        .collect::<Vec<_>>();
    let buttons = [("B", "Back"), ("A", "Select")];
    let actions = &buttons[..if s.has_submenu { 2 } else { 1 }];
    if hud_theme::current().menu_game()!=0 && movies::attempt(&mut canvas(a,size,out)?, |c|
        specialized::guide(c,&rows,s.selected,&localized(a,&s.description),s.goofy,actions,movie)) {
        return Ok(());
    }
    sheet(
        a,
        size,
        out,
        "REFERENCE",
        "Trick Guide",
        &rows,
        s.selected,
        "",
        true,
        true,
        true,
        Some(actions),
    )?;
    let x = side(604., true);
    let mut c = canvas(a, size, out)?;
    let lines = wrap(&localized(a, &s.description), 63);
    let pitch = (350. / lines.len().max(1) as f32).min(22.);
    let h = 236. + pitch * lines.len() as f32;
    let y = 360. - h / 2.;
    heading(
        &mut c,
        x,
        y,
        604.,
        h,
        if s.goofy { "GOOFY" } else { "REGULAR" },
        rows.get(s.selected).map_or("", |r| r.text.as_str()),
    );
    for (i, l) in lines.iter().enumerate() {
        c.text(
            l,
            x + 24.,
            y + 100. + pitch * i as f32,
            15f32.min(pitch * 0.8),
            556.,
            DIM,
        );
    }
    // Keep the movie's stance-aware stick paths, button swaps and connector kerning.
    if let Some(group) = part(
        &movie.root,
        &["mBottomPanel", "mBottomInner", "mcGestureButtonGroup"],
    ) {
        let mut matrix = ui::IDENTITY;
        matrix.tx = x + 42. + 65. * (4 - s.slots.len().min(4)) as f32;
        matrix.ty = y + h - 69.;
        ui::flatten_projected(
            a,
            group,
            matrix,
            ui::Colour::default(),
            size,
            out,
            true,
            None,
        )?;
    }
    Ok(())
}

pub(in crate::marker_ui) fn results(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    v: &skate2_core::EndOptionsView,
    title: &str,
) -> RenderResult<()> {
    use results_list::{ResultsList, ResultsView, Value, layout};
    let b = &v.leaderboard;
    let mut c = canvas(a, size, out)?;
    let mut buttons = vec![];
    let mut tag = if v.options.win {
        "CHALLENGE COMPLETE"
    } else {
        "CHALLENGE FAILED"
    }
    .to_string();
    if let Some(net) = &v.online {
        if net.quit_enabled {
            buttons.push(("B", "ID_ONLINE_HUB_EXIT_ONLINE"));
        }
        tag = format!(
            "ONLINE   /   {}     {} s",
            localized(a, &net.type_name),
            if net.round {
                net.round_timer
            } else {
                net.timer
            }
        );
    } else {
        for (slot, key) in ["A", "B", "X"]
            .into_iter()
            .take(b.num_options())
            .enumerate()
        {
            buttons.push((key, ui::end_challenge_movie::option_text(v, slot)));
        }
    }
    if let Some(net) = &v.online
        && movies::attempt(&mut c, |c| movies::results::draw(c, v, net, &buttons))
    {
        return Ok(());
    }
    let mut heads = Vec::new();
    let mut data = vec![];
    if b.num_players > 0 {
        let model = ResultsView {
            current: b,
            second: &v.second,
            stance_regular: v.stance_regular,
        };
        if v.online.as_ref().is_some_and(|net| net.skate) {
            let mut players = b.players.iter().take(b.num_players as usize).collect::<Vec<_>>();
            players.sort_by_key(|p| p.position);
            for p in players {
                data.push(vec![
                    p.position.to_string(),
                    localized(a, &p.name),
                    movies::results::penalties(p.score).into(),
                ]);
            }
        } else if let Ok((ranked, _)) = ResultsList::standings(a, &model) {
            for row in ranked {
                data.push(
                    row.into_iter()
                        .map(|value| match value {
                            Value::Text(t) if t == "#NOSTATUS" => String::new(),
                            Value::Text(t) => localized(a, &t),
                            Value::Int(i) => loc::format_int(a, i),
                            Value::Float(f) => loc::format_float(a, f, 2),
                        })
                        .collect::<Vec<_>>(),
                );
            }
        } else {
            // Throwdown and online boards can supply their own, non-list layouts.
            let mut players = b
                .players
                .iter()
                .take(b.num_players as usize)
                .collect::<Vec<_>>();
            players.sort_by_key(|p| p.position);
            for p in players {
                data.push(vec![
                    p.position.to_string(),
                    localized(a, &p.name),
                    loc::format_int(a, p.score),
                ]);
            }
        }
        for i in 0..data.first().map_or(0, Vec::len) {
            let key = if b.results_type > layout::TEAM_LEADER_BOARDS_START && i >= 2 {
                &v.second.col_titles[i - 2]
            } else {
                &b.col_titles[i]
            };
            heads.push(if i == 2 && v.online.as_ref().is_some_and(|net| net.skate) {
                "S.K.A.T.E.".into()
            } else if key.is_empty() || key.starts_with("#COL") {
                ["Rank", "Skater", "Score", "Status"][i].to_string()
            } else {
                localized(a, key)
            });
        }
    }
    let total = if b.results_type == layout::GOOFY_VS_REGULAR_INT {
        format!(
            "Goofy   {}      Regular   {}",
            v.team_totals[0], v.team_totals[1]
        )
    } else if b.main_title != "ID_COMMON_UNKNOWN" {
        localized(a, &b.main_title)
    } else {
        String::new()
    };
    let total = if total == title { String::new() } else { total };
    let width = if data.is_empty() { 590. } else { 776. };
    let x = side(width, false);
    let pitch = (408. / data.len().max(1) as f32).min(39.);
    let h = 155.
        + pitch * data.len() as f32
        + if heads.is_empty() { 0. } else { 34. }
        + if total.is_empty() { 0. } else { 32. };
    let y = 360. - h / 2.;
    let heading_text = if let Some(net) = &v.online {
        localized(a, &net.title)
    } else {
        title.to_string()
    };
    if v.online.is_none() && b.results_type < layout::TEAM_LEADER_BOARDS_START
        && movies::attempt(&mut c, |c| movies::standings(c, &tag, &heading_text, &heads, &data, b.player_to_highlight, &buttons)) {
        return Ok(());
    }
    heading(&mut c, x, y, width, h, &tag, &heading_text);
    let mut top = y + 101.;
    if !total.is_empty() {
        c.text(&total, x + 24., top, 15., width - 48., WHITE);
        top += 32.;
    }
    let offsets = if b.results_type > layout::TEAM_LEADER_BOARDS_START {
        [24., 253., 390., 618.]
    } else {
        [24., 108., 400., 583.]
    };
    if !heads.is_empty() {
        for (j, label) in heads.iter().enumerate() {
            c.text(
                label,
                x + offsets[j],
                top,
                12.,
                offsets.get(j + 1).copied().unwrap_or(width - 12.) - offsets[j] - 14.,
                DIM,
            );
        }
        top += 25.;
    }
    for (i, row) in data.iter().enumerate() {
        let active = v
            .online
            .as_ref()
            .map_or(b.player_to_highlight == i as i32, |n| n.selected == i);
        if active || i % 2 == 0 {
            c.rect(
                x + 10.,
                top,
                width - 20.,
                pitch - 2.,
                if active {
                    accent()
                } else {
                    [0.5, 0.7, 0.8, 0.10]
                },
            );
        }
        for (j, value) in row.iter().enumerate() {
            c.text(
                value,
                x + offsets[j],
                top + (pitch - 16.) * 0.5,
                15.,
                offsets.get(j + 1).copied().unwrap_or(width - 12.) - offsets[j] - 14.,
                if active { DARK } else { WHITE },
            );
        }
        top += pitch;
    }
    prompts(&mut c, x + 24., y + h - 34., width - 48., &buttons);
    Ok(())
}

fn custom(a: &Assets, pair: &(String, String)) -> RenderResult<String> {
    Ok(String::from_utf16_lossy(&loc::format_custom(
        a, &pair.0, &pair.1,
    )?))
}
pub(in crate::marker_ui) fn signup(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    v: &skate2_core::challenge::signup_poster::PosterView,
) -> RenderResult<()> {
    use ui::signup_poster_movie::poster_text;
    let title = String::from_utf16_lossy(&poster_text(a, &v.title)?);
    let mut lines = vec![];
    if v.description_enabled {
        lines.extend(wrap(
            &String::from_utf16_lossy(&poster_text(a, &v.description)?),
            66,
        ));
    }
    if v.objectives_enabled {
        for (i, o) in v.objectives.iter().enumerate() {
            lines.extend(wrap(&format!("{:02}     {}", i + 1, custom(a, o)?), 66));
        }
    }
    if v.entry_fee > 0 {
        lines.push(if v.entry_fee_paid {
            localized(a, "ID_CHALLENGEINFO_ENTRY_FEE_PAID")
        } else {
            format!(
                "Entry fee    {}     Wallet    {}",
                loc::format_currency(a, v.entry_fee as f32),
                loc::format_currency(a, v.cash as f32)
            )
        });
    }
    if v.betting {
        lines.push(format!(
            "Bet    < {} >      Pot    {}      Wallet    {}",
            v.bet.bet, v.bet.pot, v.cash
        ));
        if !v.enough_for_min_bet {
            lines.push("Insufficient funds".into());
        }
    }
    if let Some(t) = &v.tutorial_nis {
        lines.push(localized(a, t));
    }
    let mut buttons = vec![];
    if !v.betting || v.enough_for_min_bet {
        buttons.push(("A", "ID_COMMON_ACCEPT"));
    }
    buttons.push(("B", "ID_COMMON_DECLINE"));
    summary(
        &mut canvas(a, size, out)?,
        Column::Single,
        "CHALLENGE",
        &title,
        &lines,
        &buttons,
    );
    Ok(())
}
pub(in crate::marker_ui) fn vote(a:&Assets,size:(u32,u32),out:&mut Vec<Batch>,rating:usize)->RenderResult<()> {
    let mut c=canvas(a,size,out)?;
    vote_card(&mut c,rating);
    Ok(())
}

pub(super) fn vote_card(c:&mut Canvas<'_>,rating:usize) {
    let style=hud_theme::current().online_style();
    let (x,y,w)=match style {1=>(816.,206.,400.),3=>(842.,190.,382.),_=>(820.,218.,395.)};
    panels::panel(c,Setting::OnlineStyle,[x,y,w,85.]);
    let ink=panels::highlight(style);
    c.text("RATE THE RUN",x+16.,y+12.,12.,w-32.,ink);
    let pitch=(w-28.)/4.;
    for (i,label) in ["Weak","OK","Sweet","Gnarly"].iter().enumerate(){
        let left=x+14.+i as f32*pitch;
        let active=i==rating;
        if active {c.rect(left,y+36.,pitch-2.,34.,ink);}
        // online_vote_press maps X/A/B/Y to BAD/OK/GOOD/SICK, respectively.
        c.prompt(["X","A","B","Y"][i],left+5.,y+46.,WHITE);
        c.text(label,left+30.,y+46.,13.,pitch-34.,if active {DARK}else{WHITE});
    }
}

pub(in crate::marker_ui) fn activity(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::activity_signup_movie::ActivitySignUpMovie,
) -> RenderResult<()> {
    let Some(v) = &movie.shown else { return Ok(()) };
    let mut c = canvas(a, size, out)?;
    let mut lines = wrap(&localized(a, &v.description), 64);
    if v.accepting {
        lines.push(format!("{}     {} s", v.gamer_tag, v.seconds));
    }
    if hud_theme::current().menu_game()!=0 {
        let title=localized(a,&v.title);
        let kind=localized(a,v.type_description);
        let rows=lines.into_iter().map(Line::link).collect::<Vec<_>>();
        packages::list(&mut c,&kind,&title,&rows,0,"",true,true,true,
            Some(&[("A",if v.accepting {"Accept"}else{"Propose"}),("B","Cancel")]));
    } else {
    summary(
        &mut c,
        Column::Primary,
        &localized(a, v.type_description),
        &localized(a, &v.title),
        &lines,
        &[
            ("A", if v.accepting { "Accept" } else { "Propose" }),
            ("B", "Cancel"),
        ],
    );
    }
    if let Some(t) = movie
        .root
        .as_ref()
        .and_then(|r| part(r, &["mPanel", "mcChallengeInfo", "mRenderImage0"]))
        .and_then(|p| p.properties.get("cac_texture"))
    {
        c.image(t, side(460., true), 231., 460., 258.);
    }
    Ok(())
}

fn breakdown(
    a: &Assets,
    b: &skate2_core::challenge::mission::HomBail,
) -> RenderResult<Vec<String>> {
    let mut lines = vec![format!(
        "{} points      {} injury points",
        b.score, b.bone_score
    )];
    for (i, key) in ["Break", "Dislocation", "Sprain", "Bruise", "Scrape"]
        .iter()
        .enumerate()
    {
        let score = if i == 0 {
            b.bone_scores[4].wrapping_add(b.bone_scores[5])
        } else {
            b.bone_scores[4 - i]
        };
        lines.push(format!("{key}     {score}"));
    }
    let values = ui::hom_results_movie::measures(a, b)?;
    for (i, key) in [
        "Time",
        "Drop",
        "Air time",
        "Rotation",
        "Speed",
        "Tweaks",
        "Pedestrians",
        "Traffic",
        "Objects",
    ]
    .iter()
    .enumerate()
    {
        lines.push(format!(
            "{key}    {}       +{}",
            values[i].trim_start_matches('#'),
            b.bonus_scores[i]
        ));
    }
    Ok(lines)
}
pub(in crate::marker_ui) fn meat(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    v: &skate2_core::challenge::hom_results::HomResultsView,
) -> RenderResult<()> {
    let rows = [
        "ID_COMMON_CONTINUE",
        "ID_HOM_ANNALS_OF_MEAT",
        "ID_PAUSEMENU_REPLAY",
    ]
    .map(|k| Line::link(localized(a, k)));
    panel(
        a,
        size,
        out,
        "HALL OF MEAT",
        if v.top_bail {
            "New top bail"
        } else {
            "Bail results"
        },
        &rows,
        v.selection,
        &format!(
            "Earned   {}      Wallet   {}",
            loc::format_currency(a, v.total_cash as f32),
            loc::format_currency(a, v.player_cash as f32)
        ),
        false,
        true,
    )?;
    let mut lines = vec![];
    if v.points_page || v.challenges.is_empty() {
        if let Some(b) = &v.bail {
            lines = breakdown(a, b)?;
        }
    } else {
        for ch in &v.challenges {
            lines.extend(wrap(&custom(a, &ch.title)?, 56));
            lines.push(format!(
                "{} / {}        +{}",
                ch.progress[0],
                ch.progress[1],
                loc::format_currency(a, ch.cash as f32)
            ));
        }
    }
    summary(
        &mut canvas(a, size, out)?,
        Column::Secondary,
        "RESULTS",
        if v.points_page || v.challenges.is_empty() {
            "Score breakdown"
        } else {
            "Challenges"
        },
        &lines,
        &[],
    );
    Ok(())
}
pub(in crate::marker_ui) fn annals(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    v: &skate2_core::challenge::hom_annals::AnnalsView,
) -> RenderResult<()> {
    let s = &v.stats;
    let mut lines = vec![];
    let title = match v.tab {
        0 => {
            if let Some(b) = s.top.get(v.bail_index) {
                lines = breakdown(a, b)?;
                format!("Top bails    < {} / {} >", v.bail_index + 1, s.top.len())
            } else {
                "No bails recorded".into()
            }
        }
        1 => {
            for (i, k) in ["Scrapes", "Bruises", "Sprains", "Dislocations", "Breaks"]
                .iter()
                .enumerate()
            {
                lines.push(format!("{k}    {}", s.injuries[i]));
            }
            lines.extend([
                format!("Tweaks    {}", s.tweaks),
                format!("Cars hit    {}", s.entity_hits[1]),
                format!("Pedestrians hit    {}", s.entity_hits[0]),
                format!("Time bailing    {:.1} s", s.time_bailing),
                format!("Total bails    {}", s.total_bails),
            ]);
            "Bail stats".into()
        }
        _ => {
            let p = &v.paths[v.path_index];
            lines.push(format!(
                "{} completed    /    {}",
                p.completed,
                loc::format_currency(a, p.cash)
            ));
            for (i, r) in p.rows.iter().enumerate() {
                lines.push(format!(
                    "{:02}    {}    {}    {}",
                    i + 1,
                    custom(a, &r.description)?,
                    r.state,
                    r.cash
                        .map_or(String::new(), |v| loc::format_currency(a, v as f32))
                ));
            }
            format!(
                "Challenges    < {} >",
                ["Points", "Damage", "Style", "Grab bag"][v.path_index]
            )
        }
    };
    summary(
        &mut canvas(a, size, out)?,
        Column::Single,
        &format!("ANNALS OF MEAT   /   {} OF 3", v.tab + 1),
        &title,
        &lines,
        &[("B", "Back")],
    );
    Ok(())
}

pub(in crate::marker_ui) fn profile(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    v: &skate2_core::ui::skate_profile::View,
) -> RenderResult<()> {
    use ui::skate_profile_movie::value_text;
    let mut rows = vec![];
    for row in v.rows() {
        rows.push(Line::option(
            &localized(a, row.title),
            localized(a, &value_text(a, row.value)?),
        ));
    }
    let cash = localized(a, &value_text(a, v.lists.total_cash)?);
    sheet(
        a,
        size,
        out,
        "SKATE PROFILE",
        if v.tab == 0 {
            "Statistics"
        } else {
            "Personal bests"
        },
        &rows,
        v.selected,
        &format!("Total cash earned     {}", cash.trim_start_matches('#')),
        true,
        true,
        false,
        Some(&[("LB", "Previous tab"), ("RB", "Next tab"), ("B", "Back")]),
    )
}

pub(in crate::marker_ui) fn photo(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    v: &skate2_core::PhotoSelectView,
) -> RenderResult<()> {
    let mut c = canvas(a, size, out)?;
    if hud_theme::current().menu_game()!=0 && movies::attempt(&mut c,|c|specialized::photo(c,v)){return Ok(());}
    let x = side(354., false);
    c.rect(x, 568., 354., 104., paper());
    c.text(
        if v.requested {
            "SAVING PHOTO"
        } else {
            "CHALLENGE PHOTO"
        },
        x + 20.,
        586.,
        11.,
        212.,
        accent(),
    );
    if v.enable_picking {
        c.text(
            &format!("< {} / {} >", v.selected + 1, v.num_photos),
            x + 246.,
            586.,
            13.,
            88.,
            WHITE,
        );
        let step = 314. / v.num_photos.max(1) as f32;
        for i in 0..v.num_photos {
            c.rect(
                x + 20. + step * i as f32,
                615.,
                (step - 2.).max(1.),
                4.,
                if i == v.selected { accent() } else { DIM },
            );
        }
    }
    if !v.requested {
        prompts(
            &mut c,
            x + 20.,
            640.,
            314.,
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
    Ok(())
}

pub(in crate::marker_ui) fn party(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    v: &skate2_core::PressADialog,
) -> RenderResult<()> {
    if movies::attempt(&mut canvas(a, size, out)?, |c| movies::handoff(c, v)) {
        return Ok(());
    }
    summary(
        &mut canvas(a, size, out)?,
        Column::Single,
        &format!("PARTY PLAY   /   ROUND {}", v.round),
        &v.name,
        &[format!(
            "Player {}     Controller {}",
            v.player_turn, v.controller + 1
        )],
        &[("A", "Accept")],
    );
    Ok(())
}

pub(in crate::marker_ui) fn unlock(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    screen: &ui::unlock_overlay_movie::Screen,
) -> RenderResult<()> {
    let v = &screen.view;
    let mut lines = vec![];
    for (label, value) in [
        ("Prize", v.prize),
        ("Purse", v.purse),
        ("Objective bonus", v.objective_bonus),
        ("Wager", v.wager),
        ("Sponsor bonus", v.sponsor_bonus),
        ("Trick callout", v.trick_callout),
    ] {
        if value != 0 {
            lines.push(format!(
                "{label}     {}",
                loc::format_currency(a, value as f32)
            ));
        }
    }
    lines.push(format!(
        "Wallet     {}",
        loc::format_currency(a, v.cash as f32)
    ));
    for (show, label) in [
        (v.location_unlocked, v.location_icon_text.as_str()),
        (v.sponsors_to_cycle > 0, &v.sponsor_unlock_text),
        (v.sponsor_tape, "Sponsor tape"),
        (v.throwdown, "Throwdown"),
        (
            v.coverage_unlocked,
            if v.thrasher_coverage {
                "Thrasher"
            } else {
                "Skateboard Mag"
            },
        ),
        (v.property, "Property"),
        (v.rob, "Rob"),
        (v.dway, "Danny Way"),
        (v.mag_minute, "Magazine minute"),
        (v.board, "Board"),
        (v.truck, "Trucks"),
        (v.wheel, "Wheels"),
        (v.clothing, "Clothing"),
        (v.shoe, "Shoes"),
    ] {
        if show && !label.is_empty() {
            lines.push(localized(a, label));
        }
    }
    if v.paths > 0 {
        lines.push(format!("Paths    {}", v.paths));
    }
    if v.numbers_unlocked {
        lines.extend(v.phone_numbers.iter().map(|t| localized(a, t)));
    }
    if v.character_unlocked {
        lines.extend(v.characters.iter().map(|t| localized(a, t)));
    }
    summary(
        &mut canvas(a, size, out)?,
        Column::Single,
        "CAREER",
        "Rewards",
        &lines,
        &[(
            "A",
            if v.coverage_unlocked {
                "ID_PROCEED_FROM_UNLOCK_TO_BLOG"
            } else {
                "ID_COMMON_PROCEED"
            },
        )],
    );
    Ok(())
}

pub(in crate::marker_ui) fn sponsor(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::sponsor_overlay_movie::SponsorOverlayMovie,
) -> RenderResult<()> {
    let (Some(root), Some(b)) = (&movie.root, &movie.shown) else {
        return Ok(());
    };
    let mut c = canvas(a, size, out)?;
    let text = |path: &[&str]| {
        part(root, path)
            .and_then(|p| p.text.as_deref())
            .map(String::from_utf16_lossy)
            .unwrap_or_default()
    };
    let title = text(&["mHolder", "mTitle", "title_txt"]);
    let mut lines = wrap(&text(&["mHolder", "mDescription", "labeltext"]), 63);
    if b.items > 0 {
        lines.push(format!("{} / {}", b.current + 1, b.items));
    }
    summary(
        &mut c,
        Column::Primary,
        "SPONSOR",
        &title,
        &lines,
        &[("A", if b.items > 0 { "Select" } else { "Continue" })],
    );
    let x = side(424., true);
    for i in 0..10 {
        if i != 9 && b.min_window_index + i as i32 >= b.items {
            continue;
        }
        let path = ui::sponsor_overlay_movie::image_path(i);
        let names = path.iter().map(String::as_str).collect::<Vec<_>>();
        if let Some(key) = part(root, &names).and_then(|p| p.properties.get("cac_texture")) {
            if i == 9 {
                c.image(key, x + 36., 184., 352., 352.);
                continue;
            }
            let left = x + (i % 3) as f32 * 140.;
            let y = 154. + (i / 3) as f32 * 140.;
            c.rect(
                left,
                y,
                132.,
                132.,
                if b.window_index == i as i32 {
                    accent()
                } else {
                    paper()
                },
            );
            c.image(key, left + 6., y + 6., 120., 120.);
        }
    }
    Ok(())
}

const NOTE: &str = "studio_note.texture";
pub(super) const COVER: &str = "studio_cover.texture";
pub(super) const CHROME: &str = "studio_chrome.texture";
pub(in crate::marker_ui) fn register_artwork(assets: &mut Assets) -> RenderResult<()> {
    for (key, bytes) in [
        (NOTE, include_bytes!("music_note.png").as_slice()),
        (COVER, include_bytes!("studio_cover.jpg").as_slice()),
        (CHROME, include_bytes!("studio_chrome.jpg").as_slice()),
    ] {
        let mut art = image::load_from_memory(bytes)?.into_rgba8();
        let (width, height) = art.dimensions();
        // The native texture upload expects BGRA. The note is monochrome.
        for pixel in art.pixels_mut() {
            pixel.0.swap(0, 2);
        }
        let level = skate2_formats::material::LinearTextureLevel {
            level: 0,
            face: 0,
            width,
            height,
            width_in_blocks: width,
            height_in_blocks: height,
            bytes_per_block: 4,
            row_pitch: width * 4,
            data: art.into_raw(),
        };
        let texture = skate2_core::texture::NativeTexture {
            dictionary_index: 0,
            guid: 0,
            name: key.into(),
            texture_type: skate2_formats::material::TextureType::TwoDimensional,
            endian: skate2_formats::material::TextureEndian::None,
            width: level.width,
            height: level.height,
            depth: 1,
            mip_levels: 1,
            pixel_format: skate2_formats::material::PIXEL_FORMAT_A8R8G8B8,
            packed_mips: false,
            mip_data_offset: 0,
            encoded_data: Vec::new(),
            linear_levels: vec![level],
        };
        assets.textures.insert(key.into(), texture);
    }
    Ok(())
}
pub(in crate::marker_ui) fn session_bar(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    track: &str,
    metrics: Option<(u32, Option<u64>)>,
    elapsed: std::time::Duration,
    opened: Option<std::time::Instant>,
) -> RenderResult<()> {
    let mut c = canvas(a, size, out)?;
    panels::face(&mut c,Setting::BarStyle);
    let font = c.font;
    let Some(cap) = font.metrics.mapped_glyph(u16::from(b'H')) else {
        return Ok(());
    };
    let measure = |s: &str, h: f32| {
        s.encode_utf16()
            .filter_map(|u| font.metrics.mapped_glyph(u))
            .map(|g| g.advance)
            .sum::<f32>()
            * h
            / cap.height
            * font.scale[0]
            / font.scale[1] * super::super::type_width()
    };
    let secs = elapsed.as_secs();
    let mut fields = vec![];
    if let Some((fps, memory)) = metrics {
        fields.push(("FPS", fps.to_string()));
        if let Some(mib) = memory {
            fields.push(("MEM", format!("{mib} MiB")));
        }
    }
    fields.push((
        "SESSION",
        format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60),
    ));
    let single = hud_theme::current().index(Setting::BarLayout)==1;
    if !single && hud_theme::current().index(Setting::BarStyle)==2 {
        return ui::native_hud::session(a,size,out,track,&fields,ui::native_hud::phase(opened));
    }
    if !single && panels::stats(&mut c,track,&fields){return Ok(());}
    let stats = fields
        .iter()
        .map(|(key, value)| measure(key, 14.) + 8. + measure(value, 14.) + 32.)
        .sum::<f32>();
    let music = if track.is_empty() {
        0.
    } else {
        measure(track, 14.).min((1060. - stats).max(160.)) + 90.
    };
    let width = music + stats;
    let y = 661.;
    let mut x = 640. - width / 2.;
    panels::panel(&mut c,Setting::BarStyle,[x,y-20.,width,40.]);
    if music > 0. {
        for at in [x + 13., x + music - 33.] {
            c.paint(
                [at, y - 10., at + 20., y + 10.],
                [0., 0., 1., 1.],
                accent(),
                Some(NOTE),
            );
        }
        c.text(track, x + 45., y - 7., 14., music - 90., WHITE);
        x += music;
    }
    for (i, (label, value)) in fields.iter().enumerate() {
        if i > 0 || music > 0. {
            c.rect(x, y - 8., 1., 16., [0.76, 0.82, 0.9, 0.4]);
        }
        x += 16.;
        c.text(label, x, y - 7., 14., 200., accent());
        x += measure(label, 14.) + 8.;
        c.text(value, x, y - 7., 14., 300., WHITE);
        x += measure(value, 14.) + 16.;
    }
    Ok(())
}

pub(in crate::marker_ui) fn tutorial(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    (title, text): &(String, String),
) -> RenderResult<()> {
    let mut c = canvas(a, size, out)?;
    let title = String::from_utf16_lossy(&loc::format_custom(a, title, "x")?);
    let lines = wrap(&String::from_utf16_lossy(&a.initial_text(text)), 62);
    summary(
        &mut c,
        Column::Single,
        "SKATE 101",
        &title,
        &lines,
        &[("A", "Proceed")],
    );
    Ok(())
}

#[path = "survey_view.rs"]
mod survey_view;
pub(in crate::marker_ui) use survey_view::{Bearing, SurveyView};

pub(in crate::marker_ui) fn blog(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::slappys_movie::SlappysMovie,
) -> RenderResult<()> {
    use skate2_core::challenge::slappys_blog::SlappysHud;
    let Some(hud) = movie.shown.as_ref() else {
        return Ok(());
    };
    match hud {
        SlappysHud::Blog { view } => {
            let blog = movie.state;
            let entry=|text:&str|localized(a,text).replace("{0:PLAYER}",if a.profile_name.is_empty() {"Player"}else{a.profile_name.trim_start_matches('#')});
            let selected = blog.current.max(0) as usize;
            let nav = blog.state == 0 && blog.blog_state == 0;
            let buttons = [("B", "Back"), ("A", "Select")];
            let accept = nav || view.rows.get(selected).is_some_and(|r| r.accept);
            let rows: Vec<Line> = if nav {
                ["Thrasher", "The Skateboard Mag", "Annals of Meat"]
                    .map(|l| Line::link(l.into()))
                    .into_iter()
                    .collect()
            } else {
                view.rows
                    .iter()
                    .map(|r| Line {
                        text: entry(&r.text),
                        child: r.accept,
                        disabled: false,
                        value: String::new(),
                    })
                    .collect()
            };
            let name = localized(a, view.title);
            sheet(
                a,
                size,
                out,
                "SLAPPY'S BLOG",
                if nav { "Coverage" } else { &name },
                &rows,
                selected,
                if blog.state != 0 {
                    ""
                } else if nav {
                    "Right    Read entries"
                } else {
                    "Left    Browse coverage"
                },
                true,
                true,
                true,
                Some(&buttons[..if accept { 2 } else { 1 }]),
            )?;
            if let Some(item) = view.rows.get(if nav { 0 } else { selected }) {
                let text = entry(&item.text);
                let mut c = canvas(a, size, out)?;
                let x = side(604., true);
                let photo = item.photo_slot.and_then(|slot| movie.photo(slot, false).or_else(||movie.photo(slot, true)));
                let image_h = if photo.is_some() { 163. } else { 0. };
                let lines = wrap(&text, 60);
                let pitch = ((490. - image_h) / lines.len().max(1) as f32).min(21.);
                let h = 120. + pitch * lines.len() as f32 + image_h;
                let y = 360. - h * 0.5;
                heading(&mut c, x, y, 604., h, "JOURNAL", &name);
                if let Some(key) = photo {
                    c.image(key, x + 174., y + 97., 256., 145.);
                }
                for (i, row) in lines.iter().enumerate() {
                    c.text(
                        row,
                        x + 24.,
                        y + 99. + image_h + pitch * i as f32,
                        (pitch * 0.8).min(14.),
                        556.,
                        DIM,
                    );
                }
            }
        }
        SlappysHud::Article { view, screen } => {
            let mut c = canvas(a, size, out)?;
            let index = screen.current.max(0) as usize;
            let text = localized(a, &view.text);
            let title = localized(a, &view.title);
            summary(
                &mut c,
                Column::Primary,
                &format!("ARTICLE   /   {} OF {}", index + 1, view.photo_slots.len()),
                &title,
                &wrap(&text, 66),
                &[("A", "Select"), ("B", "Back")],
            );
            let x = side(490., true);
            if let Some(key) = view
                .photo_slots
                .get(index)
                .and_then(|slot| movie.photo(*slot, false))
            {
                c.image(key, x, 150., 490., 296.);
            }
            for (i, slot) in view.photo_slots.iter().enumerate() {
                let xp = x + i as f32 * 98.;
                if i == index {
                    c.rect(xp, 456., 94., 68., accent());
                }
                if let Some(key) = movie.photo(*slot, false) {
                    c.image(key, xp + 3., 459., 88., 62.);
                }
            }
        }
        // Covers are the actual magazine artwork, with its authored crop and typography.
        SlappysHud::Cover { .. } => {
            for root in movie.roots() {
                ui::flatten(a, root, ui::IDENTITY, ui::Colour::default(), size, out)?;
            }
        }
    }
    Ok(())
}

/// Keep diagnostics independent of panel size, scrolling and animation.
#[path = "classic_radar.rs"]
mod classic_radar;
#[path = "studio_navigation.rs"]
mod navigation;
#[path="studio_preview.rs"]
mod preview;
pub(in crate::marker_ui) use navigation::{
    compass, interaction, move_objects, phone_clock, public_spot, radar, sidekick, subway,
};
