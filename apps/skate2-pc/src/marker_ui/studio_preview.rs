//! Theme preview is a separate group so a wide compass or trick never
//! changes the dimensions of its parent menu.
use super::*;
use skate2_core::hud_theme::Setting::*;
include!("studio_workspace.rs");

impl ui::MarkerUi {
    // Drive only the post-process preview. Real travel takes precedence.
    pub(in crate::marker_ui) fn preview_cover(&self) -> [f32; 4] {
        let state = &self.settings.state;
        let prefs = hud_theme::current();
        if state.page.theme()
            && matches!(
                state.rows().get(state.selected),
                Some(Row::Theme(RoundFade))
            )
        {
            let mode = prefs.transition();
            if mode != 4 {
                let phase = self.session_started.elapsed().as_secs_f32() % 2.8;
                let cover = (1. - (phase - 1.4).abs()).max(0.);
                // Mode 5 is the gentle white preview, capped to avoid a flash.
                return [
                    match mode { 0 => 5., 5 => 6., _ => mode as f32 },
                    0.,
                    cover * cover,
                    0.,
                ];
            }
        }
        [0.; 4]
    }

    pub(in crate::marker_ui) fn theme_preview(
        &mut self,
        size: (u32, u32),
        out: &mut Vec<Batch>,
    ) -> RenderResult<()> {
        let state = &self.settings.state;
        if !state.page.theme() || state.workspace.is_some() {
            return Ok(());
        }
        let Some(row) = state.rows().get(state.selected) else {
            return Ok(());
        };
        let setting = match *row {
            Row::Theme(key) => key,
            Row::Hud if state.hud => HudScale,
            Row::MiniMap if state.mini_map => MinimapStyle,
            _ => return Ok(()),
        };
        self.theme_sample(size,out,setting,None)
    }

    fn theme_sample(&mut self,size:(u32,u32),out:&mut Vec<Batch>,setting:Setting,editor:Option<Editor>)->RenderResult<()>{
        let prefs=hud_theme::current();
        let mut sample = Vec::new();
        let t = self.session_started.elapsed().as_secs_f32();
        let a = &self.assets;
        let mut target = None;
        let mut meat_split = None;
        let mut scale = 1.;
        match setting {
            MenuLayout if prefs.studio_layout() != 0 => {
                let rows = main_menu::visible_labels(false, false).into_iter()
                    .map(|key| Line::link(localized(a, key))).collect::<Vec<_>>();
                let sel = if prefs.index(Animation)==4 { 0 } else { (t/1.6) as usize % rows.len() };
                let mut preview = canvas(a, size, &mut sample)?;
                layouts::draw(&mut preview, "SKATE 2", "Unlimited", &rows, sel, "", false, false, false, None);
                crate::desktop::discard(&mut sample);
            }
            TrailStyle => {
                let style = prefs.index(TrailStyle);
                let mut c = canvas(a, size, &mut sample)?;
                c.rect(0., 0., 280., 126., [0.027,0.039,0.055,0.93]);
                if style == 4 {
                    c.text("Markers off", 72., 50., 24., 150., WHITE);
                } else {
                    let tint = [[1.,0.32,0.05,1.], [1.,0.86,0.09,1.],
                                [1.,0.49,0.12,1.], [0.73,0.38,1.,1.]][style];
                    let mut vertices = Vec::new();
                    let mut chevron = |x:f32, y:f32, w:f32, h:f32, thickness:f32, color| {
                        for side in [-w,w] {
                            let a = [x,y];
                            let b = [x+side,y+h];
                            let d = [x,y+thickness];
                            let e = [x+side,y+h+thickness];
                            for point in [a,b,d,d,b,e] {
                                vertices.push(ui::vertex(ui::IDENTITY,point,[0.;2],color,size,true));
                            }
                        }
                    };
                    let bob = 3. * (t * 4.).sin();
                    chevron(140., 53.+bob, 25., -21., -10., tint);
                    if style >= 2 { chevron(140., 37.+bob, 25., -21., -6., WHITE); }
                    for i in 0..3 {
                        let mut color = tint;
                        color[3] = 0.7 + 0.3*(t*5. + i as f32).sin();
                        chevron(140., 65.+17.*i as f32, 23.+13.*i as f32, 6., 5., color);
                    }
                    sample.push(Batch { texture: None, wrapped: false, vertices });
                }
            }
            Visibility => {
                let mode=prefs.index(Visibility);
                let alpha=ui::hud_themes::passive_alpha(mode,(t%4.)*2.);
                navigation::clock(&mut canvas(a,size,&mut sample)?,100.,30.);
                for v in sample.iter_mut().flat_map(|b|&mut b.vertices){v[9]*=alpha.max(0.01);}
            }
            OnlineStyle => {
                if prefs.online_style()==2 {
                    let mut movie=ui::hud_voting_movie::VotingMovie::new(a)?;
                    movie.set_state(a,1)?;
                    movie.set_state(a,3+(t as i32%4))?;
                    for _ in 0..20 { movie.tick(a)?; }
                    ui::flatten(a,&movie.root,ui::IDENTITY,ui::Colour::default(),size,&mut sample)?;
                }else{vote_card(&mut canvas(a,size,&mut sample)?,t as usize%4);}
            }
            LobbyStyle => {
                if prefs.lobby_style() == 6 { return Ok(()); }
                roster::preview(a, size, &mut sample)?;
                target = Some(9);
            }
            OwnedStyle | KilledStyle => {
                let killed = setting == KilledStyle;
                let elapsed = (t % 3.1).min(2.2);
                if !movies::celebration(a, size, &mut sample, killed, 0, elapsed) {
                    if killed {
                        let mut movie = ui::killedit_movie::KilledItMovie::new(a)?;
                        movie.set_state(a, 4)?;
                        for _ in 0..60 { movie.tick(a)?; }
                        ui::flatten(a, &movie.root, ui::IDENTITY, ui::Colour::default(), size, &mut sample)?;
                    } else {
                        let mut movie = ui::ownthespot_movie::OwnTheSpotMovie::new(a)?;
                        movie.set_state(a, 0)?;
                        for _ in 0..48 { movie.tick(a)?; }
                        ui::flatten(a, &movie.root, ui::IDENTITY, ui::Colour::default(), size, &mut sample)?;
                    }
                }
            }
            MinimapStyle | MapMotion | MapHeading | CompassStyle | Location | RadarPosition => {
                target = Some(if prefs.index(MinimapStyle) == 1 { 2 } else { 3 });
                match prefs.index(MinimapStyle) {
                    0 | 3 | 4 if self.studio_radar || prefs.index(MinimapStyle)==4 => radar(
                        a,
                        size,
                        &mut sample,
                        &self.minimap_frame,
                        if self.district_sheet.is_some() {
                            &[]
                        } else {
                            &self.minimap_icons
                        },
                        self.district_sheet,
                        self.minimap_heading,
                        self.studio_radar,
                        prefs.studio_sidekick(), if t%4.<3.8 {(true,t%4.)}else{(false,t%4.-3.8)},
                    )?,
                    s @ (0 | 3) if s == 3 || self.textures.contains_key(ui::overhead::IMAGE) => {
                        let frame = skate2_core::ui::minimap::Frame {
                            position: [915.84, 19.41],
                            look: [0.63, -0.777],
                            district_name: Some("Dueling Snakes".into()),
                            ..Default::default()
                        };
                        radar(
                            a,
                            size,
                            &mut sample,
                            &frame,
                            &[],
                            None,
                            -0.68,
                            self.textures.contains_key(ui::overhead::IMAGE),
                            prefs.studio_sidekick(), if t%4.<3.8 {(true,t%4.)}else{(false,t%4.-3.8)},
                        )?;
                    }
                    1 => compass(
                        a,
                        size,
                        &mut sample,
                        &self.minimap_frame,
                        &self.minimap_icons,
                        self.studio_bearing,
                        false,
                    )?,
                    2 => {
                        // Give the original movie its own settled timeline. Never
                        // change visibility or fire HUD sounds in the live session.
                        let mut map = ui::minimap_movie::MiniMapMovie::new(a)?;
                        map.show(a, true)?;
                        for _ in 0..24 {
                            map.tick(a)?;
                        }
                        std::mem::swap(&mut self.minimap, &mut map);
                        let result = self.draw_minimap(size, ui::IDENTITY, &mut sample);
                        std::mem::swap(&mut self.minimap, &mut map);
                        result?;
                    }
                    _ => {}
                }
            }
            Menus | Preset | TrickStyle | TrickAccent | TrickPosition | Windows | WindowWidth | HudScale | Scale | ScreenEdges if prefs.index(TrickStyle)==7 => {
                target=Some(7);
                let movie=ui::score_movie::ScoreMovie::preview(a,t)?;
                gameplay::score(a,size,&mut sample,&movie,ui::IDENTITY)?;
            }
            Menus | Preset | TrickStyle | TrickAccent | TrickPosition | Windows | WindowWidth | HudScale | Scale | ScreenEdges => {
                target = Some(7);
                gameplay::trick(
                    a,
                    size,
                    &mut sample,
                    true,
                    false,
                    "Varial Kickflip",
                    ["Manual", "Ollie"],
                    &ui::classic_motion::Clock::preview(t),
                    if matches!(prefs.index(TrickStyle),5|6) {t%2.}else{t%3.},
                    1.,
                    200,
                    if matches!(prefs.index(TrickStyle),5|6) {
                        [1.5,2.,3.][((t%6.)/2.) as usize]
                    } else {1.5},
                    1424,
                    1. - t % 5. / 5.,
                    true,
                )?;
            }
            MeatStyle | PulsePosition | BailScorePosition => {
                let split = if prefs.index(MeatStyle)==2 {
                    ui::native_hud::preview_meat(a,size,&mut sample,t)?
                } else {
                    gameplay::monitor(a, size, &mut sample, 18630, 0., t)?
                };
                if setting == MeatStyle {
                    meat_split = Some(split);
                } else if setting != BailScorePosition {
                    sample.drain(..split);
                    target = Some(9);
                } else {
                    sample.truncate(split);
                    target = Some(7);
                }
            }
            PanelPalette => {
                let mut c=canvas(a,size,&mut sample)?;
                let style=panels::panel(&mut c,PanelPalette,[0.,0.,280.,70.]);
                c.text("SESSION",20.,27.,15.,105.,panels::highlight(style));
                c.text("00:19:24",141.,25.,18.,112.,WHITE);
            }
            EventsStyle | EventsPosition if prefs.index(EventsStyle)==2 => {
                ui::native_hud::preview_log(a,size,&mut sample,t)?;
                target=Some(1);
            }
            ChallengeStyle | GoalPosition if prefs.index(ChallengeStyle)==2 => {
                ui::native_hud::preview_goal(a,size,&mut sample,t)?;
                target=Some(9);
            }
            TimerStyle | TimerPosition if prefs.index(TimerStyle)==2 => {
                ui::native_hud::preview_timer(a,size,&mut sample,t)?;
                target=Some(8);
            }
            EventsStyle | EventsPosition => {
                let mut c=canvas(a,size,&mut sample)?;
                let example=["Player joined the session".into(),"Challenge started".into()];
                if !gameplay::event_panel(&mut c,&example){
                    let style=panels::panel(&mut c,EventsStyle,[0.,0.,280.,72.]);
                    c.text(&example[0],14.,11.,15.,252.,panels::highlight(style));
                    c.text(&example[1],14.,43.,15.,252.,WHITE);
                }
                target=Some(1);
            }
            ChallengeStyle | GoalPosition => {
                let mut c = canvas(a, size, &mut sample)?;
                if !gameplay::objective_panel(&mut c,&["Target".into(),"0 / 7,261".into()]){
                let style=panels::panel(&mut c,ChallengeStyle,[0.,0.,234.,71.]);
                panels::heading(&mut c,style,[0.,0.,234.,32.]);
                c.text("Target",117.-c.measure("Target",14.)*0.5,10.,14.,90.,panels::highlight(style));
                c.text("0 / 7,261",117.-c.measure("0 / 7,261",19.)*0.5,41.,19.,140.,WHITE);
                }
                target = Some(9);
            }
            TimerStyle | TimerPosition => {
                gameplay::timer(&mut canvas(a, size, &mut sample)?, "00:28");
                target = Some(if prefs.index(TimerStyle)==0 {2} else {8});
            }
            HelperStyle | HelperPosition | RevertPop if setting!=RevertPop || prefs.revert_pop() => {
                gameplay::pop(a, size, &mut sample, "Revert", t.fract());
                target = Some(8);
            }
            ClockStyle | ClockFormat | ClockPosition => {
                navigation::clock(&mut canvas(a, size, &mut sample)?, 100., 30.);
                target = Some(3);
            }
            PhoneStyle | PhonePosition | Sidekick if prefs.index(PhoneStyle)!=2 && (prefs.studio_sidekick() || setting != Sidekick) => {
                let split = sidekick(a, size, &mut sample, &self.previous, true)?;
                sample.truncate(split);
                target = Some(1);
            }
            BarStyle | BarLayout | BarPosition | SongOrder => {
                let track = if prefs.index(SongOrder) == 0 {
                    "Artist - Song"
                } else {
                    "Song - Artist"
                };
                session_bar(
                    a,
                    size,
                    &mut sample,
                    track,
                    Some((60, None)),
                    self.session_started.elapsed(),
                    None,
                )?;
                target = Some(8);
            }
            PhoneStyle | PhonePosition | Sidekick => {
                let mut original = self.root.clone();
                let quick = original.named(&["mcQuickMenu"])?;
                quick.goto(a, "maximized")?;
                quick.named(&["mQuickOpen"])?.goto(a, "main")?;
                std::mem::swap(&mut self.root, &mut original);
                let result = self.refresh(self.previous.permissions.unwrap_or_default(), None);
                std::mem::swap(&mut self.root, &mut original);
                result?;
                let a = &self.assets;
                for _ in 0..18 {
                    original.tick(a)?;
                }
                if prefs.studio_sidekick() {
                    ui::native_hud::phone(a,&original,ui::IDENTITY,size,&mut sample,true,true,None)?;
                } else {
                ui::flatten_hud(
                    a,
                    &original,
                    ui::IDENTITY,
                    ui::Colour::default(),
                    size,
                    &mut sample,
                )?;
                }
                target = Some(1);
            }
            Symbols => {
                let mut c = canvas(a, size, &mut sample)?;
                c.rect(0.,0.,326.,134.,paper());
                for (i,button) in ["A","B","X","Y","BACK","START","LB","RB","LT","RT","LS","RS",
                    "LEFT","RIGHT","UP","DOWN","L3","R3"].iter().enumerate() {
                    c.prompt(button,16.+(i%6) as f32*51.,20.+(i/6) as f32*40.,accent());
                }
            }
            MapIcons => {
                let mut c = canvas(a, size, &mut sample)?;
                c.rect(0., 0., 254., 60., paper());
                let sample_icons = if prefs.index(MapIcons) == 5 {
                    [
                        "mini_pro",
                        "mini_icon_trainstation",
                        "mini_spotfound",
                        "mini_gate",
                        "mini_casowned",
                    ]
                } else {
                    [
                        "mini_hom",
                        "mini_spotfound",
                        "mini_spotphoto",
                        "mini_deathrace",
                        "mini_casowned",
                    ]
                };
                for (i, key) in sample_icons.iter().enumerate() {
                    let x = 28. + i as f32 * 49.;
                    if ui::studio_pins::enabled() {
                        ui::studio_pins::draw(a, c.out, size, key, [x, 30.], false, None, 1., 1.);
                    } else if let Some(icon) = self
                        .minimap_icons
                        .iter()
                        .filter(|v| a.texture(&v.texture).is_ok())
                        .nth(i)
                    {
                        c.image(&icon.texture, x - 16., 14., 32., 32.);
                    } else {
                        c.image(&a.local_player_icon, x - 16., 14., 32., 32.);
                    }
                }
            }
            _ => {}
        }
        let mut c = canvas(&self.assets, size, &mut sample)?;
        if sample_empty(c.out) {
            let label = match setting {
                EventsStyle | EventsPosition => {
                    target = Some(1);
                    "Player joined the session"
                }
                Sidekick => "Original Sidekick",
                MinimapStyle | Location | RadarPosition => "Map available during gameplay",
                Backdrop => "Main menu scenery",
                _ => setting.title(),
            };
            if matches!(setting,EventsPosition|EventsStyle) {
                panels::panel(&mut c,EventsStyle,[0.,0.,314.,100.]);
            }else{c.rect(0., 0., 314., 100., paper());}
            let example = match setting {
                Case | Type if prefs.index(Case) == 1 => "Dueling snakes   360",
                Case | Type => "DUELING SNAKES   360",
                _ => label,
            };
            c.text(example, 16., 13., 17., 280., WHITE);
            c.rect(16., 42., 282., 1., DIM);
            c.prompt("A", 16., 65., accent());
            c.text(prefs.label(setting), 46., 65., 14., 250., accent());
        }
        if let Some(edit)=editor {
            let focused=KEYS[edit.index]==setting;
            let position=edit.draft.get(setting).unwrap_or_else(||hud_theme::layout::Placement::anchored(hud_theme::layout::slot(prefs,setting)));
            crate::gpu_renderer::marker_ui::scale_by(&mut sample,prefs.scale()*prefs.hud_scale());
            ui::hud_themes::place(&mut sample,position,if prefs.screen_edges(){0.}else{0.055},0.);
            if !focused {
                for v in sample.iter_mut().flat_map(|b|&mut b.vertices){v[9]*=0.3;}
            }
            out.extend(sample);
            return Ok(());
        }
        let center = prefs.menu_slot() % 3 == 1;
        let mid = if center {
            1088.
        } else if prefs.right() {
            350.
        } else {
            930.
        };
        if target.is_some() {
            scale = prefs.hud_scale();
        }
        if let Some(split) = meat_split {
            // Preview both independent docks without scaling the gap between them.
            let (score, pulse) = sample.split_at_mut(split);
            let width = if center {336.} else {540.};
            fit(score, size, [mid, 281.], width, scale);
            fit(pulse, size, [mid, 421.], width, scale);
            out.extend(sample);
            return Ok(());
        }
        fit(
            &mut sample,
            size,
            [mid, 340.],
            if center { 336. } else { 540. },
            scale,
        );
        if setting == Animation || setting == MotionSpeed {
            motion(&mut sample, t % 1.6, false);
        }
        out.extend(sample);
        Ok(())
    }
}

fn sample_empty(batches: &[Batch]) -> bool {
    batches.iter().all(|b| b.vertices.is_empty())
}

fn fit(batches: &mut [Batch], size: (u32, u32), center: [f32; 2], width: f32, scale: f32) {
    let project = |p| ui::vertex(ui::IDENTITY, p, [0.; 2], WHITE, size, true);
    let at = project(center);
    let limit = project([640. + width / 2., 240.]);
    let mut lo = [f32::INFINITY; 2];
    let mut hi = [f32::NEG_INFINITY; 2];
    for v in ui::hud_themes::bounds(batches)
        .iter()
        .flat_map(|b| &b.vertices)
        .filter(|v| v[3] > 0.)
    {
        for i in 0..2 {
            lo[i] = lo[i].min(v[i] / v[3]);
            hi[i] = hi[i].max(v[i] / v[3]);
        }
    }
    let factor = scale
        .min(2. * limit[0] / (hi[0] - lo[0]).max(0.001))
        .min(2. * limit[1] / (hi[1] - lo[1]).max(0.001));
    for v in batches.iter_mut().flat_map(|b| &mut b.vertices) {
        for i in 0..2 {
            v[i] = (v[i] - (lo[i] + hi[i]) * 0.5 * v[3]) * factor + at[i] * v[3];
        }
    }
}
