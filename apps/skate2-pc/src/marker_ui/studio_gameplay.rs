//! Live Studio HUD. Keep movie timelines and scoring authoritative.
use super::*;
use crate::marker_ui::studio::PANEL;

pub(in crate::marker_ui) fn score(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::score_movie::ScoreMovie,
    matrix: ui::Matrix,
) -> RenderResult<()> {
    if hud_theme::current().index(Setting::TrickStyle)==7 {
        let first=out.len();
        ui::flatten_hud(a, &movie.root, matrix, ui::Colour::default(),size,out)?;
        if out[first..].iter().any(|b|b.vertices.iter().any(|v|v[9]>0.)) {
            // Keep the authored left-camera tilt and a stable pivot across name
            // lengths, stance switches and the native ink/glow animations.
            out.insert(first,Batch {texture:None,wrapped:false,vertices:ui::quad(
                ui::IDENTITY,[96.,365.,500.,680.],[0.,0.,1.,1.],[0.;4],size,false)});
        } else {out.truncate(first);}
        return Ok(());
    }
    let Some((data, switch, fakie, trick, age, fade, points)) = movie.studio(
        super::classic::motion(a, hud_theme::current().index(Setting::TrickStyle))
    ) else {
        return Ok(());
    };
    self::trick(
        a,
        size,
        out,
        switch,
        fakie,
        trick,
        movie.previous_names(),
        &movie.motion,
        age,
        fade,
        points,
        data.multiplier,
        data.line_score as u32,
        if hud_theme::current().index(Setting::TrickStyle)==6 {
            // trickdisplay2.UpdateLineDisplay seeks on a 500-frame timebase.
            ((data.line_seconds*60.).floor()-30.).clamp(0.,500.)/500.
        } else if data.line_max_points > 0 {
            data.line_points as f32 / data.line_max_points as f32
        } else {
            data.line_seconds / 5.
        },
        data.line_score > 0 || data.line_seconds > 0.,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn trick(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    switch: bool,
    fakie: bool,
    trick: &str,
    previous: [&str;2],
    motion:&ui::classic_motion::Clock,
    age: f32,
    fade: f32,
    points: u32,
    multiplier: f32,
    total: u32,
    left: f32,
    has_line: bool,
) -> RenderResult<()> {
    let prefs = hud_theme::current();
    let style = prefs.index(Setting::TrickStyle);
    if style == 4 {
        return Ok(());
    }
    let mut c = canvas(a, size, out)?;
    let stance = if fakie {
        "Fakie"
    } else if switch {
        "Switch"
    } else {
        ""
    };
    let tint = |mut color: [f32; 4]| {
        color[3] *= fade;
        color
    };
    let grow = 1. - (1. - age / 0.18).clamp(0., 1.).powi(3);
    let ink = match prefs.index(Setting::TrickAccent) {
        2 if multiplier>=3. => [1.,0.31,0.18,1.],
        2 if multiplier>=2. => [1.,0.71,0.08,1.],
        2 => [0.27,0.92,0.81,1.],
        0 if style==5 => [0.82,0.96,0.15,1.],
        0 if style==6 => [0.26,0.72,1.,1.],
        _ => accent(),
    };
    if matches!(style,5|6) {
        let hud = super::classic::Trick {
            stance, trick, previous, motion, age, fade, points, multiplier, total,
            left:if style==5 {motion.film_fill} else {left.clamp(0.,1.)},has_line,ink,
        };
        return hud.draw(&mut c,style==5);
    }
    let (x, y) = (30., 615.);
    let w = prefs.window(c.measure(trick, 24.) + 34., 196., 288., 450.);
    if style == 3 {
        if fade > 0. {
            c.rect(x, y, w, 40., tint(paper()));
            let h = (15. + 5. * grow).min(20. * (w - 24.) / c.measure(trick, 20.).max(1.));
            c.text(trick, x + 12., y + 29. - h, h, w - 23., tint(WHITE));
        }
        return Ok(());
    }
    // Keep the same projected footprint when the stance tag is absent.
    if !stance.is_empty() || fade > 0. || has_line {
        c.rect(x, y, 30., 74., if stance.is_empty() { [0.; 4] } else { paper() });
    }
    if !stance.is_empty() {
        let first = c.out.len();
        let width = c.measure(stance, 13.);
        c.text(stance, x, y, 13., 68., WHITE);
        // Rotate the glyphs together in screen pixels, preserving their aspect.
        let origin = ui::vertex(ui::IDENTITY, [x, y], [0.; 2], WHITE, size, true);
        let dest = ui::vertex(
            ui::IDENTITY,
            [x + 8., y + 37. + width * 0.5],
            [0.; 2],
            WHITE,
            size,
            true,
        );
        let aspect = size.0 as f32 / size.1.max(1) as f32;
        for v in c.out[first..]
            .iter_mut()
            .flat_map(|batch| &mut batch.vertices)
        {
            let dx = v[0] - origin[0];
            v[0] = dest[0] - (v[1] - origin[1]) / aspect;
            v[1] = dest[1] + dx * aspect;
        }
    }
    let x = x + 34.;

    if fade > 0. {
        let mult = format!("x{}", multiplier.max(1.));
        let h = (16. + 8. * grow).min(24. * (w - 32.) / c.measure(trick, 24.).max(1.));
        let mw = prefs.window(c.measure(&mult, 24.) + 32., 78., 90., 108.);
        if style == 1 {
            // Ticket: points lead, with the trick printed on a contrasting stub.
            c.rect(x, y, w, 43., tint(paper()));
            c.text(
                &points.to_string(),
                x + 12.,
                y + 8.,
                25.,
                w - 24.,
                tint(WHITE),
            );
            c.rect(x, y + 43., w, 28., tint(ink));
            c.text(
                trick,
                x + 12.,
                y + 49.,
                h.min(15. + grow),
                w - 23.,
                tint(DARK),
            );
        } else {
            c.rect(x, y, w, 74., tint(paper()));
            c.text(trick, x + 14., y + 33. - h, h, w - 26., tint(WHITE));
            c.text(
                &points.to_string(),
                x + 14.,
                y + 44.,
                19.,
                w - 26.,
                tint(WHITE),
            );
        }
        let mx = x + w + 3.;
        let mid = mx+mw*0.5;
        c.rect(mx,y,mw,74.,tint(if style==2 {ink} else {paper()}));
        let mh = 24. * ((mw - 12.) / c.measure(&mult, 24.).max(1.)).min(1.);
        c.text(&mult,mid-c.measure(&mult,mh)*0.5,y+37.-mh/2.,mh,mw-10.,tint(if style==2 {DARK} else {ink}));
    }
    if has_line {
        let line = format!("Line   {total}");
        let top = if fade > 0. { y - 40. } else { y + 34. };
        let width = if style == 2 {
            w + 3.
                + prefs.window(
                    c.measure(&format!("x{}", multiplier.max(1.)), 24.) + 32.,
                    78.,
                    90.,
                    108.,
                )
        } else {
            prefs.window(c.measure(&line, 16.) + 30., 174., 190., 228.)
        };
        c.rect(x, top, width, 36., paper());
        c.text(&line, x + 14., top + 9., 16., width - 25., WHITE);
        if style == 2 {
            let seg = (width - 162.) / 12.;
            for i in 0..12 {
                c.rect(
                    x + 148. + seg * i as f32,
                    top + 10.,
                    seg - 2.,
                    16.,
                    if (i as f32) < left * 12. {
                        ink
                    } else {
                        PANEL
                    },
                );
            }
            return Ok(());
        }
        let track = if fade > 0. { w } else { width };
        c.rect(x, y + 71., track, 3., PANEL);
        c.rect(x, y + 71., track * left.clamp(0., 1.), 3., ink);
    }
    Ok(())
}

fn merge_targets(rows: &mut Vec<String>, paired: bool) {
    let mut i = 1;
    while i + 1 < rows.len() {
        if rows[i] == "/" {
            let value = format!("{}/{}", rows[i - 1], rows[i + 1]);
            rows.splice(i - 1..=i + 1, [value]);
        } else {
            i += 1;
        }
    }
    // A fresh Spot Battle has no best score yet. Keep the current zero
    // under its heading so the card does not resize on the first score.
    let only_score = paired && rows.len() == 2;
    rows.retain_mut(|row| {
        if row.replace(' ', "") == "0/0pts" {
            *row = "0 pts".into();
        }
        if matches!(row.replace(' ', "").as_str(), "0/0" | "0/0.0") {
            if !only_score { return false; }
            *row = "0".into();
        }
        true
    });
}

#[test]
fn fresh_spot_shows_the_turn_value_without_an_empty_target() {
    let mut rows = ["Score", "0", "/", "0"].map(String::from).to_vec();
    merge_targets(&mut rows, true);
    assert_eq!(rows, ["Score", "0"]);
}

#[test]
fn challenge_target_is_one_row() {
    let mut rows = ["0/0", "Target", "0", "/", "7,261"]
        .map(String::from)
        .to_vec();
    merge_targets(&mut rows, false);
    assert_eq!(rows, ["Target", "0/7,261"]);
}

// Read the same live localized captions as the original movies. Never
// traverse a hidden parent, including inactive leaderboard variants.
fn collect(root: &ui::Clip, lines: &mut Vec<String>) {
    if !root.visible {
        return;
    }
    if let Some(value) = &root.text {
        let text = String::from_utf16_lossy(value);
        let text = text.trim();
        if !text.is_empty() && !text.starts_with("ID_") && lines.last().is_none_or(|v| v != text) {
            lines.push(text.to_owned());
        }
    }
    for child in root.children.values() {
        if !child
            .entry
            .name
            .as_deref()
            .is_some_and(|s| s.to_ascii_lowercase().contains("glow"))
        {
            collect(&child.clip, lines)
        }
    }
}
pub(in crate::marker_ui) enum Anchor<'a> {
    Events(&'a [(String, usize)]),
    Center(&'a ui::Clip),
    Objectives { standings: bool },
    Timer,
}

pub(in crate::marker_ui) fn captions(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movies: &[&ui::Clip],
    anchor: Anchor<'_>,
) -> RenderResult<()> {
    let mut rows = Vec::new();
    for clip in movies {
        if matches!(anchor,Anchor::Objectives{standings:true}) && clip.visible
            && clip.asset==ui::hud_dpo_movie::ASSET
            && matches!(hud_theme::current().index(Setting::ChallengeStyle),1|3)
            && let Some(holder)=visible_child(clip,&["mDPO","mPosHolder"])
        {
            let field=|path:&[&str]|visible_child(holder,path)?.text.as_deref().map(String::from_utf16_lossy);
            if let (Some(title),Some(now),Some(best))=(field(&["mTitle","title_txt"]),
                field(&["mParams","numerator","labeltext"]),field(&["mParams","denominator","labeltext"]))
                && movies::attempt(&mut canvas(a,size,out)?,|c|movies::turn_score(c,&title,&now,&best)) {
                continue;
            }
        }
        collect(clip, &mut rows);
    }
    // Turn changes also post the current instruction to the central
    // message movie. Keep announcements that aren't already on the left.
    if let Anchor::Center(root) = anchor
        && root.visible
        && let Some(text) =
            visible_child(root, &["mcTitle", "label"]).and_then(|c| c.text.as_deref())
    {
        let title = String::from_utf16_lossy(text);
        rows.retain(|row| !row.eq_ignore_ascii_case(title.trim()));
    }
    if matches!(anchor, Anchor::Timer) {
        if let Some(time) = rows.first() {
            timer(&mut canvas(a, size, out)?, time);
        }
        return Ok(());
    }
    let objective = matches!(anchor, Anchor::Objectives { .. });
    let paired = matches!(anchor, Anchor::Objectives { standings: true });
    if objective {
        merge_targets(&mut rows, paired);
    }
    if rows.is_empty() {
        return Ok(());
    }
    let mut c = canvas(a, size, out)?;
    let prefs = hud_theme::current();
    let setting=if matches!(anchor,Anchor::Events(_)){Setting::EventsStyle}else{Setting::ChallengeStyle};
    if matches!(anchor, Anchor::Center(_)) && super::movies::attempt(&mut c, |c| super::movies::message(c, &rows)) {return Ok(());}
    if objective && objective_panel(&mut c,&rows){return Ok(());}
    if setting==Setting::EventsStyle && event_panel(&mut c,&rows){return Ok(());}
    let style=panels::face(&mut c,setting);
    let max_width = if paired { standings_width() } else { prefs.window(392., 256., 330., 392.) } - 34.;
    let mut lines = Vec::new();
    let mut first_notice = 0;
    for row in rows {
        let split = if let Anchor::Events(locations) = anchor {
            locations.iter().find(|(text, _)| text == &row).map(|(_, at)| *at)
        } else { None };
        let wrapped = super::super::super::text_layout::notice(&row, split, max_width, |s| c.measure(s,16.));
        if lines.is_empty() { first_notice = wrapped.len(); }
        lines.extend(wrapped);
    }
    let events = matches!(anchor, Anchor::Events(_));
    let w = lines
        .iter()
        .map(|s| c.measure(s, 16.))
        .fold(72., f32::max)
        .min(358.)
        + 34.;
    let w = if paired { standings_width() } else { prefs.window(w, 256., 330., 392.) };
    let h = lines.len().min(16) as f32 * 22. + 22.;
    let (x, y) = match anchor {
        Anchor::Events(_) => (28., 230.),
        Anchor::Center(_) => (640. - w * 0.5, 180.),
        Anchor::Timer => unreachable!(),
        Anchor::Objectives { .. } => (1252. - w, 692. - h),
    };
    panels::panel(&mut c,setting,[x,y,w,h]);
    if !events && lines.len()>1 {panels::heading(&mut c,style,[x,y,w,31.]);}
    for (i, row) in lines.iter().take(16).enumerate() {
        c.text(
            row,
            if objective {
                x + (w - c.measure(row, 16.).min(w - 30.)) * 0.5
            } else {
                x + 16.
            },
            // Center the heading above the divider and the body below it.
            y + if events { 14. + i as f32 * 22. }
                else if lines.len() == 1 { (h - 16.) * 0.5 }
                else if i == 0 { 8. }
                else { 41. + (i - 1) as f32 * 22. },
            16.,
            w - 30.,
            if i == 0 || (events && i < first_notice) { panels::highlight(style) } else { WHITE },
        );
    }
    Ok(())
}

pub(super) fn objective_panel(c:&mut Canvas<'_>,rows:&[String])->bool{
    if panels::broadcast(Setting::ChallengeStyle) && rows.len()>1 {
        panels::broadcast_goal(c,rows);
        true
    }else{movies::attempt(c,|c|movies::objective(c,rows))}
}
pub(super) fn event_panel(c:&mut Canvas<'_>,rows:&[String])->bool{
    if panels::broadcast(Setting::EventsStyle){
        panels::ticker(c,rows);
        true
    }else{movies::attempt(c,|c|movies::events(c,rows))}
}

// Feather both edges and move the tip continuously in stage space.
fn cue_meter(c:&mut Canvas<'_>,layout:usize,x:f32,w:f32,ink:Color,progress:f32) {
    let mut vertices=Vec::new();
    for (amount,color) in [(1.,[0.015,0.024,0.037,0.78]),(progress,ink)] {
        if amount<=0. {continue;}
        let steps=if layout==3 {(amount*96.).ceil() as usize}else{1};
        let point=|f:f32,off:f32,alpha:f32| {
            let pos=match layout {
                1=>[x-4.+(w+10.)*f,636.-4.*f+off*(1.5+f)],
                3=>{let (sin,cos)=(f*std::f32::consts::TAU).sin_cos();
                    [x-22.+sin*(12.+off*1.8),617.-cos*(12.+off*1.8)]}
                _=>[x+w+16.+off*2.3,632.-29.*f],
            };
            ui::vertex(ui::IDENTITY,pos,[0.;2],[color[0],color[1],color[2],color[3]*alpha],c.size,true)
        };
        for i in 0..steps {
            let p=i as f32*amount/steps as f32;
            let q=(i+1) as f32*amount/steps as f32;
            for (a,b,lo,hi) in [(-1.38,-0.78,0.,1.),(-0.78,0.78,1.,1.),(0.78,1.38,1.,0.)] {
                let (v0,v1,v2,v3)=(point(p,a,lo),point(p,b,hi),point(q,b,hi),point(q,a,lo));
                vertices.extend([v0,v1,v2,v0,v2,v3]);
            }
        }
    }
    c.out.push(Batch{texture:None,wrapped:false,vertices});
}

pub(in crate::marker_ui) fn pop(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    label: &str,
    progress: f32,
) {
    let Ok(mut c) = canvas(a, size, out) else {
        return;
    };
    let style=panels::face(&mut c,Setting::HelperStyle);
    let layout=hud_theme::current().index(Setting::HelperStyle);
    if layout==2 && ui::native_hud::helper(a,size,c.out,label,progress).is_ok(){return;}
    if matches!(layout,1|3|4){
        let ink=panels::highlight(style);
        let w=c.measure(label,18.).min(248.);
        let x=640.-w*0.5;
        // The ink of TradeBldStroke and Futura extends beyond the advance.
        // Reserve the outline on both sides, including for short prompts.
        classic::label(&mut c,label,[x,608.,18.,w+12.],WHITE);
        cue_meter(&mut c,layout,x,w,ink,progress.clamp(0.,1.));
        return;
    }
    let text = c.measure(label, 16.);
    let w = (text + 42.).max(164.);
    panels::panel(&mut c,Setting::HelperStyle,[640.-w*0.5,598.,w,44.]);
    c.text(label, 640. - text * 0.5, 610., 16., w, WHITE);
    c.rect(640. - w * 0.5, 639., w, 3., PANEL);
    c.rect(
        640. - w * 0.5,
        639.,
        w * progress.clamp(0., 1.),
        3.,
        accent(),
    );
}

fn pulse(phase: f32) -> f32 {
    let bump = |center: f32, spread: f32| (1. - (phase - center).abs() / spread).max(0.);
    -2. * bump(0.16, 0.06) + 4. * bump(0.32, 0.03) - 15. * bump(0.38, 0.04) + 7. * bump(0.44, 0.04)
        - 4. * bump(0.7, 0.11)
}
pub(in crate::marker_ui) fn monitor(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    score: u32,
    flat: f32,
    t: f32,
) -> RenderResult<usize> {
    let mut c = canvas(a, size, out)?;
    panels::face(&mut c,Setting::MeatStyle);
    let value = score.to_string();
    let width = hud_theme::current().window(c.measure(&value, 25.) + 32., 106., 164., 220.);
    let style=panels::face(&mut c,Setting::MeatStyle);
    let layout=hud_theme::current().index(Setting::MeatStyle);
    if movies::attempt(&mut c,|c|movies::meat(c,&value)){
        // The score movie ends here. The independent pulse has its own dock.
    }else if layout==1 || layout==4 {
        let ink=panels::highlight(style);
        if layout==1{
            c.image("s1-event-1",12.,597.,168.,110.);
            classic::face(&mut c,"studio-skatemonospaced");
        }else{
            c.rect(24.,610.,142.,64.,paper());
            c.text("HALL OF MEAT",34.,618.,10.,118.,ink);
        }
        classic::label(&mut c,&value,[34.,636.,29.,124.],ink);
    }else{
    panels::panel(&mut c,Setting::MeatStyle,[28.,636.,width,56.]);
    c.text(
        &value,
        28. + (width - c.measure(&value, 25.).min(width - 10.)) / 2.,
        651.,
        25.,
        width,
        WHITE,
    );
    }
    let split = c.out.len();
    monitor_trace(&mut c,flat,t,style,layout);
    Ok(split)
}

pub(in crate::marker_ui) fn native_trace(a:&Assets,size:(u32,u32),out:&mut Vec<Batch>,flat:f32,t:f32)->RenderResult<()> {
    let mut c=canvas(a,size,out)?;
    monitor_trace(&mut c,flat,t,2,2);
    Ok(())
}

fn monitor_trace(c:&mut Canvas<'_>,flat:f32,t:f32,style:usize,layout:usize) {
    let (x, y) = (982., 636.);
    if layout==0 {
        panels::panel(c,Setting::MeatStyle,[x,y,270.,56.]);
    }
    let mut prev = 0.;
    for i in 0..242 {
        let f = (flat * 1.6 - (241 - i) as f32 / 241. * 0.6).clamp(0., 1.);
        let f = f * f * (3. - 2. * f);
        let base=if style==0 {[0.51,0.88,0.79,1.]}else{panels::highlight(style)};
        let ink=std::array::from_fn(|k|base[k]*(1.-f)+[0.93,0.18,0.22,1.][k]*f);
        let value = pulse((i as f32 / 89. + t * 1.3).fract()) * (1. - f);
        if layout==4 && i%3!=0{continue;}
        if layout!=0{
            let glow=if layout==3 {1.5} else {1.};
            c.rect(x+14.+i as f32-glow,y+29.+value.min(prev)-glow,1.+2.*glow,(value-prev).abs()+2.*glow+1.,[0.,0.,0.,0.25]);
        }
        c.rect(
            x + 14. + i as f32,
            y + 29. + value.min(prev),
            1.,
            (value - prev).abs() + 1.5,
            ink,
        );
        prev = value;
    }
}

pub(super) fn timer(c: &mut Canvas<'_>, time: &str) {
    if panels::timer(c,time) {return;}
    let w = 148.;
    c.rect(566., 40., w, 46., paper());
    c.rect(566., 84., w, 2., accent());
    c.text(
        time,
        640. - c.measure(time, 22.).min(124.) * 0.5,
        52.,
        22.,
        126.,
        WHITE,
    );
}

fn standings_width() -> f32 {
    hud_theme::current().window(320., 272., 320., 380.)
}

pub(in crate::marker_ui) fn board(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::hud_leaderboard_movie::LeaderboardMovie,
) -> RenderResult<()> {
    if !movie.root.visible || movie.studio_rows.is_empty() {
        return Ok(());
    }
    let mut c = canvas(a, size, out)?;
    let one_up = movie.shows_skate3_letters();
    if movie.lobby() {
        let style = hud_theme::current().lobby_style();
        if style == 3 && movie.members.len() <= 8
            && movies::attempt(&mut c, |c| movies::board(c, movie)) {
            return Ok(());
        }
        roster::draw(&mut c, style, &movie.studio_title, &movie.members);
        return Ok(());
    } else if !one_up && movies::attempt(&mut c,|c|movies::board(c,movie)){return Ok(());}
    let rows = &movie.studio_rows;
    let w = standings_width();
    let x = 1240. - w;
    let y = 680. - 40. - rows.len() as f32 * 34.;
    let broadcast=panels::broadcast(Setting::ChallengeStyle);
    if let Some(variant) = movie.studio_variant.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        let accent = panels::panel(&mut c,Setting::ChallengeStyle,[x,y-29.,w,27.]);
        c.text(variant,x+14.,y-22.,13.,w-28.,panels::highlight(accent));
    }
    let style=panels::panel(&mut c,Setting::ChallengeStyle,[x,y,w,38.]);
    c.text(
        &movie.studio_title,
        x + 14.,
        y + 11.,
        16.,
        w - 28.,
        panels::highlight(style),
    );
    for (i, row) in rows.iter().enumerate() {
        let top = y + 40. + 34. * i as f32;
        let focus = row.active || row.highlight;
        let fg = if focus && !broadcast { DARK } else { WHITE };
        if broadcast{
            c.rect(x,top,29.,32.,if focus{panels::highlight(style)}else{PANEL});
            c.rect(x+31.,top,w-159.,32.,paper());
            c.rect(x+w-126.,top,126.,32.,if focus{[0.10,0.32,0.47,0.95]}else{PANEL});
        }else if focus {
            if style==1 && a.textures.contains_key("s1-board-131") {
                c.image("s1-board-131",x,top,w,32.);
            }else{
                c.rect(x,top,w,32.,panels::highlight(style));
            }
        }else{
            panels::panel(&mut c,Setting::ChallengeStyle,[x,top,w,32.]);
        }
        if row.letters.is_none() {
            c.text(&row.rank.to_string(), x + 10., top + 9., 14., 26., fg);
        } else if row.active {
            if style==3 && a.textures.contains_key("s3-board-128") {
                c.image("s3-board-128",x+2.,top+1.,30.,30.);
            }else{c.text(">", x + 9., top + 7., 17., 19., fg);}
        }
        c.text(&row.name, x + 34., top + 9., 14., w - 166., fg);
        if let Some(n) = row.letters {
            let key=format!("s3-board-{}",[140,143,146,148,150,152][n.min(5)]);
            if !one_up && style==3 && a.textures.contains_key(&key) {
                c.image(&key,x+w-99.,top-6.,88.,44.);
                continue;
            }
            let letters: &[&str] = if one_up { &["1", "U", "P"] } else { &["S", "K", "A", "T", "E"] };
            for (idx, letter) in letters.iter().enumerate() {
                let lx = x + w - 8. - 23. * (letters.len() - idx) as f32;
                c.rect(lx, top + 4., 21., 24., if idx < n { WHITE } else { DARK });
                c.text(
                    letter,
                    lx + 10.5 - c.measure(letter, 14.) / 2.,
                    top + 9.,
                    14.,
                    20.,
                    if idx < n {
                        DARK
                    } else {
                        [0.49, 0.55, 0.61, 1.]
                    },
                );
            }
        } else {
            c.text(
                &row.score,
                x + w - 12. - c.measure(&row.score, 14.).min(118.),
                top + 9.,
                14.,
                119.,
                fg,
            );
        }
    }
    Ok(())
}

fn visible_child<'a>(mut clip: &'a ui::Clip, path: &[&str]) -> Option<&'a ui::Clip> {
    for key in path {
        clip = &clip
            .children
            .values()
            .find(|child| {
                child
                    .entry
                    .name
                    .as_deref()
                    .is_some_and(|n| n.eq_ignore_ascii_case(key))
            })?
            .clip;
        if !clip.visible {
            return None;
        }
    }
    Some(clip)
}

// Reuse the running gesture item. Its child carries the current stance and timeline.
pub(super) fn flick(c: &mut Canvas<'_>, gesture: &ui::Clip, matrix: ui::Matrix, colour: ui::Colour) -> RenderResult<()> {
    ui::flatten_projected(c.assets, gesture, matrix, colour, c.size, c.out, true, None)
}

pub(in crate::marker_ui) fn history(
    a: &Assets,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    movie: &ui::hud_abd_movie::AbdMovie,
) -> RenderResult<()> {
    let root = &movie.root;
    if !root.visible {
        return Ok(());
    }
    let mut c = canvas(a, size, out)?;
    let w = hud_theme::current().window(320., 260., 320., 384.);
    let mut y = 674.;
    let label = |path: &[&str]| {
        visible_child(root, path)
            .and_then(|v| v.text.as_deref())
            .map(String::from_utf16_lossy)
            .filter(|s| !s.is_empty() && s != "RS" && !s.starts_with("ID_"))
    };
    let mut tricks = Vec::new();
    for i in 0..movie.num_active_tricks {
        if let Some(name) = label(&[
            "mcABD",
            "mPositionHolder",
            &format!("mcTrickName{i}"),
            "mcAbdtext",
            "labelText",
        ]) {
            tricks.push(name);
        }
    }
    let phase=label(&["mcTitle","label"]);
    let target=label(&["mcTrick_set","mcTrick","labeltext"]);
    let attempt=label(&["mcTrick_copy","mcTrick","labeltext"]);
    let mut headings=Vec::new();
    if let Some(panel)=visible_child(root,&["mcABD","mPositionHolder"]){collect(panel,&mut headings);}
    let heading=headings.iter().find(|v|!tricks.contains(v) && v.as_str()!="RS").map_or("Already been done",String::as_str);
    let gestures = [
        visible_child(root, &["mcTrick_set", "mGestureComp"]),
        visible_child(root, &["mcTrick_copy", "mGestureCompX"]),
    ].map(|item| item.filter(|clip| visible_child(clip, &["gestureitem"]).is_some()));
    if movies::attempt(&mut c, |c| movies::history(c, phase.as_deref(), target.as_deref(),
        attempt.as_deref(), heading, &tricks, gestures)) {
        return Ok(());
    }
    let rows = [("SET", target, gestures[0]), ("TRY", attempt, gestures[1])];
    let mut h = if phase.is_some() { 36. } else { 0. };
    for (_, text, gesture) in &rows {
        h += if gesture.is_some() { 70. } else if text.is_some() { 26. } else { 0. };
    }
    if h > 0. {
        y -= h + 4.;
        panels::panel(&mut c, Setting::ChallengeStyle, [30., y, w, h + 4.]);
        let mut line = y;
        if let Some(title) = phase {
            c.text(&title, 44., line + 10., 16., w - 28., accent());
            line += 36.;
        }
        for (tag, text, gesture) in rows {
            if let Some(item) = gesture {
                let matrix = ui::Matrix { a: 0.8, d: 0.8, tx: 71., ty: line + 35., ..ui::IDENTITY };
                flick(&mut c, item, matrix, ui::Colour::default())?;
                c.text(tag, 115., line + 13., 11., 39., DIM);
                c.text(text.as_deref().unwrap_or_default(), 115., line + 30., 16., w - 98., WHITE);
                line += 70.;
            } else if let Some(text) = text {
                c.text(tag, 44., line + 1., 11., 39., DIM);
                c.text(&text, 89., line, 14., w - 70., WHITE);
                line += 26.;
            }
        }
        y -= 12.;
    }
    if !tricks.is_empty() {
        let count = tricks.len().min(10);
        y -= 36. + count as f32 * 25.;
        panels::panel(&mut c,Setting::ChallengeStyle,[30.,y,w,33.]);
        c.text(heading, 44., y + 9., 14., w - 26., accent());
        for (i, row) in tricks.iter().take(count).enumerate() {
            let top = y + 35. + 25. * i as f32;
            panels::panel(&mut c,Setting::ChallengeStyle,[30.,top,w,24.]);
            c.text(row, 44., top + 5., 14., w - 26., WHITE);
        }
    }
    Ok(())
}
