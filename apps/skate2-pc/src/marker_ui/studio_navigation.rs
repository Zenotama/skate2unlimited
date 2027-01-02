//! Navigation overlays share the challenge map's texture, symbols and world axes.
use super::*;
use skate2_core::ui::minimap::{Frame, Icon};

pub(super) fn marker(
    c: &mut Canvas<'_>,
    a: &Assets,
    size: (u32, u32),
    pin: &Icon,
    point: [f32; 2],
    scale: f32,
    alpha: f32,
) {
    if ui::studio_pins::enabled() {
        ui::studio_pins::draw(a, c.out, size, &pin.texture, point, false, None, scale, alpha);
    } else if let Ok(tex) = a.texture(&pin.texture) {
        let [x, y] = point;
        let r = 15. * scale;
        c.paint(
            [x - r, y - r, x + r, y + r],
            [0., 0., 1., 1.],
            [1., 1., 1., alpha],
            Some(&tex.name),
        );
    }
}

pub(super) fn other(pin: &Icon, a: &Assets) -> bool {
    pin.visible && !pin.texture.eq_ignore_ascii_case(&a.local_player_icon)
}

pub(in crate::marker_ui) fn radar(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    frame: &Frame,
    icons: &[Icon], layout:Option<ui::overhead::Layout>,heading:f32,atlas_ready:bool,show_clock:bool,phase:(bool,f32),
) -> RenderResult<()> {
    let mut c = canvas(a, size, out)?;
    let style=hud_theme::current().index(Setting::MinimapStyle);
    if matches!(style,3|4) {
        classic_radar::draw(&mut c,frame,icons,layout,heading,atlas_ready,show_clock,style==3,phase);
        return Ok(());
    }
    let [x, y] = [1124., 141.];
    let bounds = [x - 82., y - 82., x + 82., y + 82.];
    let rotation=if hud_theme::current().index(Setting::MapMotion)==2 {heading} else {0.};
    let view = SurveyView::local([x, y], bounds, frame.position);
    let (rect, uv) = layout.map_or_else(||view.crop(),|l|view.crop_sheet(l.center,l.span));
    c.rect(
        x - 85.,
        y - 85.,
        170.,
        170.,
        if frame.no_skate_zone {
            [0.92, 0.25, 0.1, 1.]
        } else {
            paper()
        },
    );
    c.rect(
        x - 82.,
        y - 82.,
        164.,
        164.,
        [22. / 255., 34. / 255., 38. / 255., 1.],
    );
    if rotation == 0. {
        c.paint(rect,uv,WHITE,Some(if layout.is_some(){ui::overhead::LOCAL}else{ui::overhead::IMAGE}));
    } else {
        let (origin,span,key)=layout.map_or(([0.;2],4096.,ui::overhead::IMAGE),|l|(l.center,l.span,ui::overhead::LOCAL));
        let (s,co)=rotation.sin_cos();
        let vertices=[[-82.,-82.],[82.,-82.],[82.,82.],[-82.,-82.],[82.,82.],[-82.,82.]]
            .map(|[dx,dy]| {
                let local=[dx*co+dy*s,dy*co-dx*s];
                let uv=std::array::from_fn(|i|2048.5/4096.+(frame.position[i]+local[i]-origin[i])/span);
                ui::vertex(ui::IDENTITY,[x+dx,y+dy],uv,WHITE,size,true)
            });
        c.out.push(Batch{texture:Some(key.into()),wrapped:false,vertices:vertices.to_vec()});
    }
    for pin in icons
        .iter()
        .chain(&frame.dynamic_icons)
        .filter(|p| other(p, a))
    {
        let Some(([dx, dy], alpha)) = skate2_core::ui::minimap::placement(pin, frame.position, rotation)
        else {
            continue;
        };
        if dx.hypot(dy) < 2. {
            continue;
        }
        marker(&mut c, a, size, pin, [x + dx, y + dy], 0.65, alpha);
    }
    ui::online_names::radar(c.out,size,ui::IDENTITY,[x,y],frame,rotation,1.,71.);
    let heading=heading-rotation+std::f32::consts::PI;
    ui::studio_pins::draw(a,
        c.out,
        size,
        &a.local_player_icon,
        [x, y],
        false,
        Some(heading),
        0.43,
        1.,
    );
    if show_clock {clock(&mut c,x,y-82.);}
    if hud_theme::current().index(Setting::Location)==0 && let Some(key)=&frame.district_name {
        let label=localized(a,key);
        let limit = 222_f32.min((x.min(1280.-x)-10.)*2.).max(150.);
        let size = (11.*limit/c.measure(&label,11.).max(1.)).clamp(9.,11.);
        let label = super::super::super::text_layout::shorten(&label,limit,|s|c.measure(s,size));
        let w = c.measure(&label,size);
        let plate = w.max(150.) + 14.;
        c.rect(x-plate*0.5,y+59.,plate,23.,paper());
        c.text(&label,x-w*0.5,y+70.5-size*0.5,size,w+1.,WHITE);
    }
    Ok(())
}

pub(in crate::marker_ui) fn compass(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    frame: &Frame,
    icons: &[Icon],
    bearing: Bearing,
    sidekick_open: bool,
) -> RenderResult<()> {
    let mut c = canvas(a, size, out)?;
    let ink = if frame.no_skate_zone {
        [0.96, 0.28, 0.12, 1.]
    } else {
        accent()
    };
    // Keep the same forward arc but clear the raised phone's antenna on LB.
    let pitch = if sidekick_open { 0.95 } else { 3. };
    let half = 13. + 79. * pitch;
    let thin = hud_theme::current().index(hud_theme::Setting::CompassStyle) == 1;
    c.rect(
        640. - half,
        16.,
        half * 2.,
        if thin { 38. } else { 68. },
        paper(),
    );
    c.rect(
        647. - half,
        47.,
        half * 2. - 14.,
        1.,
        [0.73, 0.81, 0.85, 0.48],
    );
    // Nearer destinations take priority when several share one direction.
    let mut candidates: Vec<_> = icons
        .iter()
        .chain(&frame.dynamic_icons)
        .filter(|p| other(p, a))
        .filter_map(|pin| {
            let delta = [
                pin.position[0] - frame.position[0],
                pin.position[1] - frame.position[1],
            ];
            let (degrees, distance, alpha) = bearing.marker(delta, pin.maximum_range)?;
            Some((distance, 640. + degrees * pitch, alpha, pin))
        })
        .collect();
    candidates.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut used = Vec::<f32>::new();
    for (_, x, alpha, pin) in candidates {
        if used.iter().any(|at| (x - at).abs() < 25.) {
            continue;
        }
        used.push(x);
        let (y, scale) = if thin { (29., 0.68) } else { (66., 0.78) };
        marker(&mut c, a, size, pin, [x, y], scale, alpha);
    }
    for peer in &frame.peers {
        let delta = [peer.position[0]-frame.position[0], peer.position[1]-frame.position[1]];
        if let Some((degrees,_,_)) = bearing.marker(delta,0.) {
            let x = 640. + degrees * pitch;
            used.push(x);
            ui::online_names::arrow(c.out,size,ui::IDENTITY,[x,if thin {31.} else {65.}],
                peer,peer.heading - std::f32::consts::PI,5.,true);
        }
    }
    for tick in 0..24 {
        let deg = bearing.offset((tick as f32 * 15.).to_radians());
        if deg.abs() > 79. {
            continue;
        }
        let x = 640. + deg * pitch;
        if tick % 3 == 0 {
            let name = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][tick / 3];
            let radius = 5. * name.len() as f32;
            // Leave the tick at the true bearing. Move its label just enough
            // to clear a spot on that bearing, or leave only the tick in crowds.
            let center = if thin {
                super::survey_view::label_center(x, radius, half, &used)
            } else {
                Some(x)
            };
            if let Some(at) = center {
                c.text(
                    name,
                    at - radius,
                    if thin { 21. } else { 23. },
                    13.,
                    26.,
                    if tick == 0 { ink } else { WHITE },
                );
            }
        }
        let h = if tick % 3 == 0 {
            if thin { 7. } else { 9. }
        } else {
            4.
        };
        c.rect(x - 0.75, 47. - h, 1.5, h, DIM);
    }
    let (key, uv) = ui::studio_pins::direction(true);
    c.paint([632., 42., 648., 53.], uv, ink, Some(key));
    Ok(())
}

/// Station list shared by the original and replacement menu styles.
pub(in crate::marker_ui) fn interaction(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    label: &str,
    opacity: f32,
) -> RenderResult<()> {
    let start = out.len();
    let mut c = canvas(a, size, out)?;
    let x = 32.;
    let y = 146. + (1. - opacity) * 8.;
    let width = (c.measure(label, 17.) + 78.).max(190.);
    panels::panel(&mut c, Setting::PhoneStyle, [x, y, width, 44.]);
    action_button(&mut c, "UP", x, y + 22., accent());
    c.text(label, x + 51., y + 13., 17., width - 64., WHITE);
    for v in c.out[start..].iter_mut().flat_map(|b| &mut b.vertices) {
        v[9] *= opacity;
    }
    ui::hud_themes::edge(&mut c.out[start..], size, -1.);
    Ok(())
}

pub(in crate::marker_ui) fn public_spot(
    assets: &Assets, size: (u32, u32), out: &mut Vec<Batch>,
    spot: &skate2_core::ui::phonelist::PublicSpotPrompt,
) -> RenderResult<()> {
    let mut c = canvas(assets, size, out)?;
    let (x, y, w) = (38., 142., 366.);
    // Use the active theme's actual glyph widths, including for long DLC titles.
    let fit = |c: &mut Canvas<'_>, text: &str, x: f32, y: f32, h: f32, width: f32, color: [f32; 4]| {
        let size = h * ((width - 3.) / c.measure(text, h).max(1.)).min(1.);
        c.text(text, x, y + (h - size) * 0.5, size, width, color);
    };
    let ink = [0.022, 0.033, 0.046, 0.92];
    let style=panels::panel(&mut c,Setting::OnlineStyle,[x,y,w,57.]);
    let highlight=panels::highlight(style);
    c.rect(x, y, 3., 57., highlight);
    fit(&mut c, &format!("PUBLIC  /  {}", spot.mode.to_uppercase()), x + 15., y + 8., 12., w - 97., highlight);
    if spot.count > 1 {
        let page = format!("{} / {}", spot.number, spot.count);
        fit(&mut c, &page, x + w - 57., y + 8., 12., 50., WHITE);
    }
    fit(&mut c, &spot.title, x + 15., y + 25., 21., w - 28., WHITE);
    let mut top = y + 59.;
    if let Some(activity) = &spot.activity {
        c.rect(x,top,w,29.,ink);
        fit(&mut c,activity,x+15.,top+7.,14.,w-93.,highlight);
        if let Some(m)=spot.distance_m {
            fit(&mut c,&format!("{m} m"),x+w-65.,top+7.,14.,56.,WHITE);
            return Ok(())
        }
        top+=31.;
    }
    if spot.expanded {
        c.rect(x, top, w, 65., ink);
        let tip = if spot.missing_name { "Set a nickname in Online to play." }
            else if spot.leaving_city { "This leaves city freeskate." }
            else { "Join a lobby or create one if needed." };
        fit(&mut c, tip, x + 15., top + 8., 12., w - 29., WHITE);
        for (button, label, dx, width) in [("A","Join / create",15.,111.),("X","Host new",157.,88.),("B","Back",276.,56.)] {
            c.prompt(button, x + dx, top + 35., highlight);
            fit(&mut c, label, x + dx + 24., top + 35., 13., width, WHITE);
        }
        if spot.count > 1 {
            c.rect(x, top + 67., w, 27., ink);
            fit(&mut c, "D-pad left / right    Change event", x + 15., top + 73., 12., w - 30., highlight);
        }
    } else {
        c.rect(x, top, w, 32., ink);
        fit(&mut c, "Press right stick", x + 15., top + 8., 13., 146., highlight);
        fit(&mut c, "Join or host", x + 178., top + 8., 13., 159., WHITE);
    }
    Ok(())
}

pub(in crate::marker_ui) fn subway(
    assets: &Assets, size: (u32, u32), out: &mut Vec<Batch>, from: usize, to: usize,
) -> RenderResult<()> {
    use skate2_core::skate1_city::subway_stops;
    const INK: [f32; 4] = [0.025, 0.038, 0.054, 0.90];
    let Some((_, origin)) = subway_stops().find(|s| s.0 == from) else { return Ok(()) };
    let mut c = canvas(assets, size, out)?;
    let (x, y, w) = (36., 90., 264.);
    let gold = [1., 0.85, 0.16, 1.];
    c.rect(x, y, w, 55., INK);
    c.text("SUBWAY", x + 16., y + 8., 12., w - 32., gold);
    c.text(origin, x + 16., y + 24., 21., w - 32., WHITE);
    let mut top = y + 58.;
    for (stop, name) in subway_stops().filter(|s| s.0 != from) {
        let active = stop == to;
        let color = if active { DARK } else { WHITE };
        c.rect(x, top, w, 31., if active { gold } else { INK });
        c.rect(x + 19., top, 2., 31., if active { DARK } else { gold });
        c.rect(x + 16., top + 12., 8., 8., color);
        c.text(name, x + 37., top + 7., 16., w - 47., color);
        top += 32.;
    }
    c.rect(x, top + 2., w, 36., INK);
    for (button, label, dx) in [("A", "Travel", 14.), ("B", "Close", 140.)] {
        c.prompt(button, x + dx, top + 12., WHITE);
        c.text(label, x + dx + 30., top + 12., 14., 80., WHITE);
    }
    Ok(())
}

fn action_button(c: &mut Canvas<'_>, button: &str, x: f32, mid: f32, color: [f32;4]) {
    if matches!(button, "LEFT" | "RIGHT" | "UP" | "DOWN") && !matches!(hud_theme::current().index(Setting::Symbols),2|5|6) {
        let cx = x + 26.;
        let (key, uv) = ui::studio_pins::direction(button == "DOWN");
        c.paint([cx - 12., mid - 12., cx + 12., mid + 12.], uv, color, Some(key));
        if matches!(button, "LEFT" | "RIGHT") {
            // Rotate only this quad inside the same antialiased arrow cell.
            let [u0, v0, u1, v1] = uv;
            for v in c.out.last_mut().unwrap().vertices.iter_mut().rev().take(6) {
                let (x, y) = ((v[4] - u0) / (u1 - u0), (v[5] - v0) / (v1 - v0));
                let (u, w) = if button == "RIGHT" { (y, 1. - x) } else { (1. - y, x) };
                v[4] = u0 + u * (u1 - u0);
                v[5] = v0 + w * (v1 - v0);
            }
        }
    } else {
        c.prompt(button, x + 17., mid - 6., color);
    }
}

pub(in crate::marker_ui) fn move_objects(a: &Assets, size: (u32,u32), out: &mut Vec<Batch>,
    [upright, reset, marker, member, full]: [bool; 5]) -> RenderResult<()> {
    let start = out.len();
    let mut c = canvas(a, size, out)?;
    let x = 32.;
    let y = 16.;
    let w = 270.;
    let label = if marker && member { "ID_ACTIONOVERLAY_REMOVE" }
        else if marker && full { "ID_ACTIONOVERLAY_MAX_OBJS" } else { "ID_ACTIONOVERLAY_ADD" };
    let rows = [("UP", "Upright Object".to_owned(), !upright),
                ("DOWN", "Reset Objects".to_owned(), !reset),
                (if marker && member { "LEFT" } else { "RIGHT" }, localized(a,label), marker && (member || !full))];
    panels::panel(&mut c, Setting::PhoneStyle, [x,y,w,154.]);
    c.prompt("RB", x+14., y+14., accent());
    c.text("Move Objects", x+56., y+12., 16., w-68., WHITE);
    c.rect(x+14., y+40., w-28., 1., [0.68,0.77,0.84,0.35]);
    for (i,(button,text,enabled)) in rows.into_iter().enumerate() {
        let mid = y+61.+34.*i as f32;
        let muted = [0.61,0.68,0.74,0.78];
        action_button(&mut c,button,x,mid,if enabled { accent() } else { muted });
        c.text(&text,x+56.,mid-6.5,13.,w-70.,if enabled { WHITE } else { muted });
    }
    ui::hud_themes::edge(&mut c.out[start..], size, -1.);
    Ok(())
}

/// Replace only the raised phone. The minimized service icons and notification
/// owner stay on the original movie and the controller still routes every input.
pub(in crate::marker_ui) fn sidekick(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    facts: &skate2_core::ui::phonelist::MarkerHudSnapshot,
    contacts: bool,
) -> RenderResult<usize> {
    let start = out.len();
    let mut c = canvas(a, size, out)?;
    let p = facts.permissions.unwrap_or_default();
    let mut rows = vec![
        ("UP", "ID_PHONELIST_GOTO_MARKER", p.use_allowed),
        ("DOWN", "ID_PHONELIST_PLACE_MARKER", p.set_allowed),
    ];
    if contacts {
        rows.push(("Y", "ID_PHONELIST_OPTIONS_TITLE", true));
    }
    if let Some(action) = ui::quick_menu_b_row(facts) {
        rows.push(("B", action, true));
    }
    if facts.subway.is_some() {
        rows = vec![("LEFT", "Previous stop", true), ("RIGHT", "Next stop", true),
            ("B", facts.subway.unwrap_or("Subway"), true)];
    }
    let music=skate2_core::phone_music::open();
    if hud_theme::current().menus(){
        if music {
            rows=vec![("LEFT","Previous song",true),("RIGHT","Next song",true),("DOWN","Pause / Play",true),
                ("UP",if skate2_core::phone_music::art(){"Hide cover art"}else{"View cover art"},true),("X","Back",true)];
        } else {rows.push(("X","Music",true));}
    }
    if panels::broadcast(Setting::PhoneStyle){
        panels::broadcast_phone(&mut c,&rows);
    }else if !movies::attempt(&mut c,|c|movies::phone(c,&rows)) && !movies::attempt(&mut c,|c|movies::action(c,&rows)){
    let x = 32.;
    let y = 16.;
    let width = 246.;
    let style=panels::panel(&mut c,Setting::PhoneStyle,[x,y,width,50.+rows.len() as f32*34.]);
    if style==0 {c.rect(x,y,4.,40.,accent());}
    else {panels::heading(&mut c,style,[x,y,width,40.]);}
    c.prompt("LB", x + 17., y + 15., accent());
    c.text(
        &if music {"Music".to_string()}else{localized(a, "ID_PHONELIST_TITLE")},
        x + 57.,
        y + 12.,
        16.,
        width - 70.,
        WHITE,
    );
    c.rect(x + 14., y + 40., width - 28., 1., [0.68, 0.77, 0.84, 0.35]);
    for (i, (button, label, active)) in rows.iter().enumerate() {
        let mid = y + 61. + 34. * i as f32;
        let muted = [0.61, 0.68, 0.74, 0.78];
        let color = if *active { accent() } else { muted };
        action_button(&mut c, button, x, mid, color);
        c.text(
            &localized(a, label),
            x + 57.,
            mid - 6.5,
            13.,
            width - 71.,
            if *active { WHITE } else { muted },
        );
    }
    }
    ui::hud_themes::edge(&mut c.out[start..], size, -1.);

    Ok(c.out.len())
}

pub(in crate::marker_ui) fn phone_clock(a:&Assets,size:(u32,u32),out:&mut Vec<Batch>,opened:Option<std::time::Instant>)->RenderResult<()> {
    let first=out.len();
    if hud_theme::current().index(Setting::ClockStyle)==2 {
        ui::native_hud::clock(a,size,out,&clock_text(),1160.,16.,ui::native_hud::phase(opened))?;
    } else {
        clock(&mut canvas(a,size,out)?,1160.,16.);
    }
    ui::hud_themes::edge(&mut out[first..],size,1.);
    Ok(())
}

fn clock_text()->String {
    let (hour,minute)=if let Some(h)=crate::weather::hour(){
        let m=(h.rem_euclid(24.)*60.) as u16;
        (m/60,m%60)
    } else {
        let [_,_,_,hour,minute,_]=crate::local_calendar::now();
        (hour,minute)
    };
    let (h,period)=hud_theme::current().clock_hour(hour);
    period.map_or_else(||format!("{h:02}:{minute:02}"),|suffix|format!("{h}:{minute:02} {suffix}"))
}

pub(super) fn clock(c:&mut Canvas<'_>,mid:f32,y:f32) {
    let time=clock_text();
    if hud_theme::current().index(Setting::ClockStyle)==2 &&
        ui::native_hud::clock(c.assets,c.size,c.out,&time,mid,y,24).is_ok() {return;}
    if panels::timepiece(c,mid,y,&time){return;}
    panels::face(c,Setting::ClockStyle);
    let w=c.measure(&time,14.);
    panels::panel(c,Setting::ClockStyle,[mid-w*0.5-9.,y,w+18.,26.]);
    c.text(&time,mid-w*0.5,y+6.,14.,w+1.,WHITE);
}
