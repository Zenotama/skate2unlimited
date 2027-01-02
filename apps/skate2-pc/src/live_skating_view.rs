//! App-only visual consumer of one completed selected frame.
//! The map consumes completed moving visual inventories. Full native
//! processed Presentation registration/PROXY activation remains pending.
use crate::{
    dmo_render::DmoRender,
    gpu_renderer::{
        CameraRelativeClip, GpuObject, GpuRenderer, GpuScene, RenderResult, character::CharacterGhostState,
        character_palette::SelectedCharacterGpuBinding,
    },
    render_inspection::Inspection,
    render_shadows::ShadowCasterInputs,
    render_window::RenderWindowClient,
    selected_character_material,
};
use skate2_core::{
    SelectedVisualSnapshot,
    character::{material_admission::CharacterMaterialAdmission, palette::CharacterPalette},
    presentation_restore::{PresentationRestorer, camera::CameraView},
};
use skate2_formats::mount::MountSet;
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};
// Overlap one independent read/decode with the main thread's work.
// No GPU calls on the worker. Join before publishing either half, even
// on error, and retain the serial path on resource-constrained hosts.
pub(crate) fn load_pair<A, B: Send>(
    primary: impl FnOnce() -> RenderResult<A>,
    other: impl Fn() -> RenderResult<B> + Sync,
) -> RenderResult<(A, B)> {
    std::thread::scope(|scope| {
        let job = std::thread::Builder::new()
            .name("menu-assets".into())
            .spawn_scoped(scope, || other().map_err(|error| error.to_string()));
        let first = primary();
        let second = match job {
            Ok(worker) => worker.join().map_err(|_| "menu asset worker panicked")?,
            Err(_) => other().map_err(|error| error.to_string()),
        };
        Ok((first?, second?))
    })
}

#[path="trick_guide_room.rs"]
mod trick_guide_room;
#[path = "sidekick.rs"]
mod sidekick;
#[path = "travel_camera.rs"]
mod travel_camera;
#[path="city_arrival.rs"]
mod city_arrival;
#[path="studio_camera.rs"]
mod studio_camera;
#[path="pause_scene.rs"]
mod pause_scene;
#[path = "world_interactions.rs"]
mod world_interactions;

struct StudioBackdrop {
    index: usize,
    // Inactive backdrop, or the original park if it was actually visited.
    standby: Option<(Inspection, GpuScene)>,
    start: Instant,
    candidate: studio_camera::Shot,
}

/// Keeps the inspection map in the scene's retained map draw list, the
/// selected character objects in its object list and spawned DMOs/vehicles in
/// the shared dynamic draw list. Vehicles use the existing character palette
/// implementation and shared dynamic material/shadow pipelines.
pub(crate) struct LiveSkatingView {
    graphics_generation: u64,
    map: Inspection,
    lighting: crate::render_irradiance::SkaterLighting,
    /// The Vault the character materials' draw orders come from.
    mounts: Arc<MountSet>,
    bindings: Vec<SelectedCharacterGpuBinding>,
    character_palette: Option<skate2_core::character::palette::CharacterPaletteIdentity>,
    /// The later skaters' objects, after the local skater's in `scene.objects`.
    party: Vec<PartySkaterObjects>,
    /// The NIS scene characters' objects, after the skaters' in `scene.objects`.
    scene_characters: Vec<SceneCharacterObjects>,
    marker_ui: Option<crate::marker_ui::MarkerUi>,
    audio: Option<crate::game_audio::GameAudio>,
    snapped:bool,
    sidekick: sidekick::Sidekick,
    interaction: skate2_core::world_interactions::Snapshot,
    replay_watermarks:Option<[crate::gpu_renderer::GpuTexture;2]>,
    /// `m_pTex_DeckAO`, which `SetTexturePointers` 0x82828728 leaves null when absent.
    chain: ChainMotion,
    pub(crate) outfit: crate::pants_drop::Outfit,
    pub(crate) tug: crate::pants_drop::Pose,
    trousers: trouser_motion::Motion,
    deck_occlusion: Option<crate::gpu_renderer::GpuTexture>,
    dynamic_objects: DmoRender,
    vehicles: crate::vehicle_render::VehicleRender,
    pedestrians: crate::pedestrian_render::PedestrianRender,
    editor: Option<crate::edit_skater_room::EditSkaterRoomView>,
    trick_guide_room:Option<trick_guide_room::Room>,
    retained_trick_guide_scene:Option<GpuScene>,
    retained_world_scene: Option<GpuScene>,
    main_menu: Option<Inspection>,
    studio_scene: Option<StudioBackdrop>,
    preview: pause_scene::Preview,
    studio_active: bool,
    retained_main_scene: Option<GpuScene>,
    /// The FreeSkate viewer's skater in the front end scene's objects, and the last front end
    /// frame's time for its lighting.
    viewer: Option<SceneCharacterObjects>,
    /// The front end's AI skaters' objects, after the viewer's in the front end scene's objects.
    frontend_ai: Vec<PartySkaterObjects>,
    main_menu_previous: Option<Instant>,
    // Guard only the first few presentations after leaving the front end.
    menu_handoff: Option<([f32; 3], u8)>,
    /// The last tick's world inputs, which frames between ticks draw again.
    retained: Option<RetainedFrame>,
    /// The last tick's frame waits for the presentation's restore.
    pending_draw: bool,
    /// PC port: the screen fades show as a black cover, none of them as a bloom to white.
    black_fades: bool,
    flight: Option<travel_camera::Flight>,
    landing: city_arrival::Landing,
    /// `VIPresentation`: the challenge indicators drawn into the scene.
    visual_indicators: crate::visual_indicator_view::VisualIndicatorView,
    /// `ParticlePresentation`: the world's smoke, steam and leaves.
    particles: crate::particle_view::ParticleView,
    /// `CrowdPresentation`'s imposter targets, one pedestrian draw per target slot.
    crowd: Vec<crate::pedestrian_render::PedestrianRender>,
    /// `AptMovieIntegration`'s render side: the front end's movies.
    movie: crate::movie_playback::MovieRenderer,
}

impl LiveSkatingView {
    pub(crate) fn set_trick_guide(&mut self,state:Option<&skate2_core::ui::trick_guide::Snapshot>)->RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.set_trick_guide(state)
    }
    pub(crate) fn set_skate_profile(&mut self, state: Option<&skate2_core::ui::skate_profile::View>) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.set_skate_profile(state)
    }
    pub(crate) fn update_trick_guide(&mut self,renderer:&GpuRenderer,scene:&mut GpuScene,now:Instant,
        frame:&skate2_core::TrickGuideView<'_>,pause:&skate2_core::ui::pause_menu::PauseMenuSnapshot)->RenderResult<()> {
        if self.trick_guide_room.is_none() {
            let mut room=trick_guide_room::Room::load(&self.mounts,now)?;
            let mut new_scene=room.initialize(renderer)?;
            room.update(renderer,&mut new_scene,&self.mounts,now,frame)?;
            self.retained_trick_guide_scene=Some(std::mem::replace(scene,new_scene));self.trick_guide_room=Some(room);
        } else {self.trick_guide_room.as_mut().expect("room").update(renderer,scene,&self.mounts,now,frame)?;}
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.update_trick_guide(renderer,scene,now,pause)
    }
    pub(crate) fn close_trick_guide(&mut self,scene:&mut GpuScene) {
        if let Some(prior)=self.retained_trick_guide_scene.take(){*scene=prior;}
        self.trick_guide_room=None;
    }
    pub(crate) fn record_replay_parts(&mut self, count: usize) {
        if let Some(ui) = &mut self.marker_ui {
            ui.memory.parts(count);
        }
    }
    pub(crate) fn set_replay_editor(&mut self,state:Option<&skate2_core::ui::replay_editor::Snapshot>,states:&[u32],
        reel:Option<&skate2_core::ui::skate_reel::Snapshot>)->RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.set_replay_editor(state,states,reel)
    }
    pub(crate) fn set_music_player(&mut self, state: &skate2_core::ui::music_player::Snapshot) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.set_music_player(state)
    }
    /// What the StartHub's, Options' and the music player's screens told their states since the
    /// last call.
    pub(crate) fn take_screen_events(&mut self) -> crate::marker_ui::ScreenEvents {
        self.marker_ui.as_mut().map_or_else(Default::default, crate::marker_ui::MarkerUi::take_screen_events)
    }
    pub(crate) fn step_flight(&mut self, blocked: impl Fn([f32; 3]) -> bool, lane: impl Fn([f32;3],[f32;3])->bool, road: impl Fn([f32;3])->Option<Vec<[f32;3]>>, target: Option<[f32; 3]>, time_travel: bool, dt: f32, scene: &mut GpuScene) -> bool {
        scene.travel = [0.; 4];
        if !self.draws_between_ticks() || self.retained.as_ref().is_some_and(|r| r.in_replay) {
            self.flight = None;
            return false;
        }
        // A second trip can start before the previous camera has landed.
        // Select its own style instead of replaying the previous midpoint.
        if target.is_some() && self.flight.as_ref().is_some_and(travel_camera::Flight::arriving) {
            self.flight = None;
        }
        if let Some(goal) = target && self.flight.is_none() {
            use skate2_core::ui::travel_style::{self, Style};
            let prefs = travel_style::current();
            let style = prefs.mode(time_travel);
            let frame = self.retained.as_ref().unwrap();
            if style == Style::Fade || !goal.into_iter().chain(frame.local.hips_position).all(f32::is_finite) {
                return false;
            }
            // A covered loading shot keeps the view inside a tunnel or garage.
            let style = if matches!(style, Style::Full | Style::Quick) && blocked(frame.camera.position) { Style::Dust } else { style };
            self.flight = Some(travel_camera::Flight::new(frame.camera, frame.local.hips_position, goal, style, prefs.cover()));
            eprintln!("Map flight departing {:?} for {goal:?} style={style:?} time_travel={time_travel}", frame.local.hips_position);
        }
        if let Some(flight) = &mut self.flight {
            if target.is_none() && !flight.arriving()
                && let Some(frame) = &self.retained && blocked(frame.camera.position) {
                flight.cover_arrival();
            }
            let rising = flight.holding();
            if flight.advance(dt, target) {
                if (flight.holding() || flight.arriving()) && let Some(frame) = &self.retained {
                    flight.try_road(frame.camera, frame.local.hips_position, &road, &lane);
                    flight.pick_lane(frame.camera, frame.local.hips_position, &lane);
                    flight.frame_departure(&lane);
                }
                scene.travel = flight.effect();
                if rising && !flight.holding() { eprintln!("Map flight covered"); }
                return flight.holding();
            }
            self.flight = None;
            eprintln!("Map flight returned to gameplay camera");
        }
        false
    }

    pub(crate) fn party_results(&self) -> bool {
        self.marker_ui.as_ref().is_some_and(|ui| ui.party_results)
    }
    pub(crate) fn set_black_fades(&mut self, black: bool) {
        self.black_fades = black;
    }
    /// The challenge fade's white for frames without PostFX: `VisualFX_Animation` draws the fade
    /// as a bloom only without a tazer or Hall of Meat effect and without challenge success or
    /// failure info, so the cover takes the same branch; none without a fade.
    pub(crate) fn challenge_fade_white(&self) -> f32 {
        self.retained
            .as_ref()
            .filter(|frame| !frame.hom_visual.is_some_and(|bail| bail.tazer || bail.effect_enabled))
            .filter(|frame| frame.result_info.success.is_none() && frame.result_info.failed.is_none())
            .and_then(|frame| frame.challenge_fade)
            .map_or(0., |fade| fade.clamp(0., 1.))
    }
    pub(crate) fn exit_to_front_end(&mut self) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.exit_to_front_end()
    }
    pub(crate) fn end_career(&mut self, last: &skate2_core::CareerHud) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.end_career(last)
    }
    pub(crate) fn take_online_match_intro(&mut self) -> bool {
        self.marker_ui.as_mut().is_some_and(crate::marker_ui::MarkerUi::take_online_match_intro)
    }
    #[expect(clippy::too_many_arguments, reason = "the hub, its screen calls, the screen over it, the popup and its messages")]
    pub(crate) fn update_online_hub(&mut self, renderer: &GpuRenderer, hub: Option<&skate2_core::ui::online_hub::Snapshot>, opened: bool,
        calls: &[skate2_core::ui::online_hub::ScreenCall], screen: Option<&skate2_core::ui::online_match::Snapshot>,
        popup: Option<&skate2_core::ui::online_hub::Popup>, nickname: &str, central: &[skate2_core::challenge::hud::CentralMessage]) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.update_online_hub(renderer, hub, opened, calls, screen, popup, nickname, central)
    }
    pub(crate) fn take_online_hub_intro(&mut self) -> bool {
        self.marker_ui.as_mut().is_some_and(crate::marker_ui::MarkerUi::take_online_hub_intro)
    }
    pub(crate) fn update_online_lobby_hud(&mut self, states: &[(i32, skate2_core::challenge::turn_hud::TurnHudView)],
        title: &skate2_core::challenge::system::MissionTitle,
        members: impl Iterator<Item = skate2_core::challenge::leaderboard_hud::LobbyMember>) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.update_online_lobby_hud(states, title, members)
    }
    pub(crate) fn update_public_spot(&mut self, prompt: Option<skate2_core::ui::phonelist::PublicSpotPrompt>) {
        if let Some(ui) = self.marker_ui.as_mut() {
            ui.public_spot = prompt;
        }
    }
    pub(crate) fn update_online_event_log(&mut self, open: bool, log: Option<skate2_core::online::event_log::EventLogSnapshot>) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.update_online_event_log(open, log.as_ref())
    }
    pub(crate) fn update_online_chat(&mut self, prompt: Option<&skate2_core::online::chat::ChatPrompt>, nickname: Option<&skate2_core::ui::profile_name::Prompt>,
        song: Option<&skate2_core::ui::custom_songs::SongPrompt>) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.update_online_chat(prompt, nickname, song)
    }
    pub(crate) fn update_online_spectator(&mut self, name: Option<&str>, city_viewer: bool) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.update_online_spectator(name, city_viewer)
    }
    pub(crate) fn update_online_activities(
        &mut self,
        renderer: &GpuRenderer,
        overlay: Option<&skate2_core::online::activities::OverlayView>,
        sign_up: Option<&skate2_core::online::activities::SignUpView>,
        log_hidden: bool,
    ) -> RenderResult<bool> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.update_online_activities(renderer, overlay, sign_up, log_hidden)
    }
    pub(crate) fn update_chyron(&mut self, state: i32, songs: &[u32]) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.update_chyron(state, songs)
    }
    pub(crate) fn set_options_menu(&mut self, state: skate2_core::ui::options::Snapshot) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.set_options_menu(state)
    }
    /// The playing controller's sticks as its pad reports them (left x and y, then right), which
    /// the Stick Settings pages show.
    pub(crate) fn set_stick_preview(&mut self, sticks: Option<[i16; 4]>) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.set_stick_preview(sticks);
        Ok(())
    }
    pub(crate) fn set_gameplay_hud_settings(&mut self, settings: Option<(bool, bool)>) {
        if let Some(ui) = self.marker_ui.as_mut() {
            ui.set_gameplay_hud_settings(settings);
        }
    }
    pub(crate) fn set_free_skate_hud(&mut self, hud: Option<skate2_core::FreeSkateHud>) {
        if let Some(ui) = self.marker_ui.as_mut() {
            ui.set_free_skate_hud(hud);
        }
    }
    pub(crate) fn navigation(&self) -> Vec<skate2_core::presentation::PresentationNavigationArena> {
        self.map.navigation()
    }
    pub(crate) fn take_jacked_request(&mut self)->bool{
        self.marker_ui.as_mut().is_some_and(|ui|ui.take_jacked_request())
    }
    pub(crate) fn take_poster_intro_complete(&mut self) -> bool {
        self.marker_ui.as_mut().is_some_and(|ui| ui.take_poster_intro_complete())
    }
    pub(crate) fn take_unlock_intro_complete(&mut self) -> bool {
        self.marker_ui.as_mut().is_some_and(|ui| ui.take_unlock_intro_complete())
    }
    pub(crate) fn take_cash_anim_done(&mut self) -> bool {
        self.marker_ui.as_mut().is_some_and(|ui| ui.take_cash_anim_done())
    }
    pub(crate) fn take_hom_annals_intro_complete(&mut self)->bool {
        self.marker_ui.as_mut().is_some_and(|ui|ui.take_hom_annals_intro_complete())
    }
    pub(crate) fn take_hom_results_intro_complete(&mut self)->bool {
        self.marker_ui.as_mut().is_some_and(|ui|ui.take_hom_results_intro_complete())
    }
    pub(crate) fn take_skate101_intro_complete(&mut self) -> bool {
        self.marker_ui.as_mut().is_some_and(|ui| ui.take_skate101_intro_complete())
    }
    pub(crate) fn take_change_game_intro(&mut self) -> bool {
        self.marker_ui.as_mut().is_some_and(|ui| ui.take_change_game_intro())
    }
    pub(crate) fn take_end_options_screen(&mut self) -> (bool, bool) {
        self.marker_ui.as_mut().map_or((false, false), |ui| ui.take_end_options_screen())
    }
    pub(crate) fn take_sponsor_screen(&mut self) -> (bool, bool) {
        self.marker_ui.as_mut().map_or((false, false), |ui| ui.take_sponsor_screen())
    }
    pub(crate) fn take_slappys_intro_complete(&mut self) -> bool {
        self.marker_ui.as_mut().is_some_and(|ui| ui.take_slappys_intro_complete())
    }
    /// The pausing career screens' frames: front end only.
    pub(crate) fn update_career_frontend(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene,
        now: Instant, career: &skate2_core::CareerHud) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("marker UI not initialized")?.update_career_frontend(renderer, scene, now, career)
    }
    /// FE state 28 on the stack or not, with the movie player's subtitle line.
    pub(crate) fn set_movie_state(&mut self, open: bool, subtitle: skate2_core::ui::movie_player::MovieSubtitle,
        subtitles: bool, screen: Option<skate2_core::ui::movie_player::MovieScreen>) -> RenderResult<Option<u64>> {
        match self.marker_ui.as_mut() {
            Some(ui) => ui.set_movie_state(open, subtitle, subtitles, screen),
            None => Ok(None),
        }
    }
    /// The movie player's frames: front end only, the HUD hidden.
    pub(crate) fn take_extras_events(&mut self) -> (bool, bool, bool) {
        self.marker_ui.as_mut().map_or((false, false, false), |ui| ui.take_extras_events())
    }
    /// The Downloadable Content screen's `IntroComplete` since the last call.
    pub(crate) fn take_dlc_intro(&mut self) -> bool {
        self.marker_ui.as_mut().is_some_and(crate::marker_ui::MarkerUi::take_dlc_intro)
    }
    /// PC: the changelog popup's last starting line, from its layout, while it shows.
    pub(crate) fn changelog_scroll_limit(&self) -> Option<usize> {
        self.marker_ui.as_ref().and_then(crate::marker_ui::MarkerUi::changelog_scroll_limit)
    }
    /// PC: a link mounted downloadable content, whose language databases' strings join the
    /// screens' (`StateDLCFlow::LoadDLCLanguageDB`).
    pub(crate) fn add_dlc_strings(&mut self) {
        if let Some(ui) = self.marker_ui.as_mut() {
            ui.add_dlc_strings(&self.mounts);
        }
    }
    pub(crate) fn update_movie_frontend(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene, now: Instant) -> RenderResult<()> {
        self.marker_ui.as_mut().ok_or("marker UI not initialized")?.update_movie_frontend(renderer, scene, now)
    }
    /// The last career update's NIS line and the line the subtitle layer shows.
    pub(crate) fn subtitle_lines(&self) -> (Option<u32>, Option<u32>) {
        self.marker_ui.as_ref().map_or((None, None), |ui| (ui.nis_subtitle_line(), ui.subtitle_shown()))
    }
    /// The mission hulls' presentation collections the session's hull loaders registered.
    pub(crate) fn set_hull_presentations(&mut self, hulls: Vec<skate2_core::presentation::HullPresentation>) {
        self.map.set_hull_presentations(hulls);
    }
    /// The additional world the session holds loaded, which the city streams with BAM.
    pub(crate) fn set_additional_world(&mut self, world: Option<String>) {
        self.map.set_additional_world(world);
    }
    /// The session's world render location, which the city's environment follows.
    pub(crate) fn set_world_render_location(&mut self, location: Option<u64>) -> RenderResult<()> {
        self.map.set_world_render_location(&self.mounts, location)
    }
    /// The front end's release of an additional world the game left, in the city the main menu
    /// keeps behind its own scene.
    pub(crate) fn release_left_additional_world(&mut self, renderer: &GpuRenderer, xml_enabled: bool) -> RenderResult<()> {
        let Some(scene) = self.retained_main_scene.as_mut() else { return Ok(()) };
        self.map.release_left_additional_world(renderer, scene, xml_enabled)
    }
    /// The additional world the city may still hold collections of.
    pub(crate) fn additional_world_held(&self) -> Option<String> {
        self.map.additional_world_held()
    }
    /// The additional world the city selects from.
    pub(crate) fn additional_world_selected(&self) -> Option<String> {
        self.map.additional_world_selected()
    }
    /// The presentation stream for the session's `IsAreaLoaded`.
    pub(crate) fn presentation_stream_area(&self) -> Option<skate2_core::streaming::area_loaded::PresentationStreamArea> {
        self.map.presentation_stream_area()
    }
    pub(crate) fn replay_stream_focuses(&self)->Option<[skate2_core::streaming::replay_focus::VisualFocus;2]> {
        self.map.replay_stream_focuses()
    }
    pub(crate) fn prepare_map_travel(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene,
        position: [f32; 3], disabled: bool, xml_enabled: bool,
    ) -> RenderResult<bool> {
        self.map.prepare_teleport(renderer, scene, position, disabled, xml_enabled)
    }
    pub(crate) fn new(map: Inspection, mounts: Arc<MountSet>) -> Self {
        if skate2_core::hud_theme::current().menus() {
            crate::marker_ui::overhead::start(Arc::clone(&mounts));
        }
        let dynamic_objects = DmoRender::new(Arc::clone(&mounts), Arc::clone(map.environment()));
        let visual_indicators = crate::visual_indicator_view::VisualIndicatorView::new(Arc::clone(&mounts));
        let vehicles = crate::vehicle_render::VehicleRender::new(
            Arc::clone(&mounts),
            Arc::clone(map.environment()),
        );
        Self {
            graphics_generation: 0,
            lighting: crate::render_irradiance::SkaterLighting::new(map.environment().default_irradiance),
            pedestrians: crate::pedestrian_render::PedestrianRender::new(Arc::clone(&mounts),Arc::clone(map.environment())),
            crowd: (0..CROWD_TARGETS)
                .map(|_| crate::pedestrian_render::PedestrianRender::crowd_target(Arc::clone(&mounts), Arc::clone(map.environment())))
                .collect(),
            map,
            mounts,
            bindings: Vec::new(),
            character_palette: None,
            party: Vec::new(),
            scene_characters: Vec::new(),
            marker_ui: None,
            audio: None,
            snapped:false,
            sidekick: sidekick::Sidekick::default(),
            interaction: Default::default(),
            replay_watermarks:None,
            chain: ChainMotion::default(),
            outfit: Default::default(),
            tug: Default::default(),
            trousers: trouser_motion::Motion::default(),
            deck_occlusion: None,
            dynamic_objects,
            vehicles,
            editor: None,
            trick_guide_room:None,
            retained_trick_guide_scene:None,
            retained_world_scene: None,
            main_menu:None,
            studio_scene:None,
            preview: Default::default(),
            studio_active:false,
            retained_main_scene:None,
            viewer: None,
            frontend_ai: Vec::new(),
            main_menu_previous: None,
            menu_handoff: None,
            retained: None,
            pending_draw: false,
            black_fades: false,
            flight: None,
            landing: city_arrival::Landing::default(),
            visual_indicators,
            particles: crate::particle_view::ParticleView::new(),
            movie: Default::default(),
        }
    }

    /// One game frame of audio: the tick's menu sound requests and the movies' `Audio.PlaySound`
    /// requests, then `AudioSystem::Update`. Requests are drained even without an output device.
    /// One audio frame: the front end's sounds and music player calls, then the update. Returns
    /// the music player's song and playlist index afterwards.
    pub(crate) fn update_audio(&mut self, dt: f32, state: skate2_audio::system::GameAudioState, world: Option<crate::game_audio::AudioWorldInput>,
        menu_sounds: Vec<skate2_core::ui::FeSoundRequest>, playlist: (&[u32], i32),
        music: Vec<skate2_core::ui::music_player::MusicRequest>) -> Option<(u32, i32)> {
        let movie_sounds = self.marker_ui.as_mut().map(|marker| {
            marker.sample_revert_pop(&state, world.as_ref());
            marker.take_sounds()
        }).unwrap_or_default();
        let audio = self.audio.as_mut()?;
        if audio.exporting(){return None;}
        for request in menu_sounds.into_iter().chain(movie_sounds.into_iter()) {
            audio.request(request);
        }
        audio.music_player(playlist, music);
        // Studio shows a district instead of the front-end skate park. Submit an
        // empty roster so the mixer also detaches any previously looping wheels.
        let mut world = world;
        if self.studio_active && let Some(input) = world.as_mut().filter(|w| w.front_end) {
            if let Some(skaters) = &mut input.skaters {
                static TRACED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
                if !skaters.is_empty() && !TRACED.load(std::sync::atomic::Ordering::Relaxed)
                    && std::env::var_os("SKATE2_TRACE_FRONTEND_AUDIO").is_some()
                {
                    TRACED.store(true, std::sync::atomic::Ordering::Relaxed);
                    eprintln!("Studio backdrop: removed {} hidden skaters from audio", skaters.len());
                }
                skaters.clear();
            }
        }
        audio.update(dt, state, world);
        Some(audio.music_player_song())
    }

    /// The song the music system's `UpdateChyron` displayed this update, when audio is running.
    pub(crate) fn take_audio_chyron(&self) -> Option<u32> {
        self.audio.as_ref().and_then(crate::game_audio::GameAudio::take_chyron)
    }
    pub(crate) fn begin_export_audio(&mut self) {if let Some(audio)=&mut self.audio {audio.begin_export();}}
    pub(crate) fn end_export_audio(&mut self) {if let Some(audio)=&mut self.audio {audio.end_export();}}
    pub(crate) fn export_audio_frame(&mut self,state:skate2_audio::system::GameAudioState,world:Option<crate::game_audio::AudioWorldInput>)->Vec<f32> {
        self.audio.as_mut().map_or_else(||vec![0.;crate::media_encoder::AUDIO_FRAMES*2],|audio|audio.export_frame(state,world))
    }

    /// The music system's song catalogue, when audio is running.
    pub(crate) fn music_player_song_ids(&self) -> Option<Vec<u32>> {
        self.audio.as_ref().map(crate::game_audio::GameAudio::music_player_song_ids)
    }

    /// PC port: the music player's custom songs for the music system; false without audio.
    pub(crate) fn set_custom_songs(&self, songs: &[(u32, std::path::PathBuf)]) -> bool {
        let Some(audio) = self.audio.as_ref() else { return false };
        audio.set_custom_songs(songs);
        true
    }

    /// The audio system's `IAudioInterface`, when audio is running.
    pub(crate) fn audio_interface(&self) -> Option<std::sync::Arc<dyn skate2_core::nis::audio::AudioInterface>> {
        self.audio.as_ref().map(crate::game_audio::GameAudio::audio_interface)
    }

    /// `IAudioInterface::PlayNISSfx` for each id the NIS's audio effect channel fired.
    /// `AptMovieIntegration::Render` with the front end's requests; the scene draws its result.
    pub(crate) fn update_movie(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene, requests: Vec<skate2_core::ui::movie_player::MovieRequest>,
        foreground: bool, force_background:bool) -> skate2_core::ui::movie_player::MoviePresentation {
        let (presentation, draw) = self.movie.render(requests, foreground, &self.mounts, self.audio.as_ref(), renderer);
        scene.movie = if force_background { Some(crate::gpu_renderer::movie::MovieDraw {
            foreground:false,background:true,video:draw.and_then(|d|d.video),
        }) } else { draw };
        presentation
    }

    pub(crate) fn play_contest_voice(&self, samples: std::sync::Arc<[f32]>) {
        if let Some(audio) = &self.audio {
            audio.play_contest_voice(samples);
        }
    }

    pub(crate) fn play_nis_sfx(&self, ids: Vec<i32>) {
        let Some(audio) = self.audio.as_ref() else { return };
        for id in ids {
            audio.play_nis_sfx(id);
        }
    }

    /// Characters and moving scenery hold material bindings to the old
    /// shadow atlas. Recreate those bindings from the retained visual state.
    pub(crate) fn follow_graphics(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene) {
        if self.graphics_generation == renderer.graphics_generation {
            return;
        }
        self.graphics_generation = renderer.graphics_generation;
        self.preview.pending_reset();
        self.leave_studio(scene);
        self.studio_scene=None;
        for view in std::iter::once(scene)
            .chain(&mut self.retained_main_scene)
            .chain(&mut self.retained_world_scene)
            .chain(&mut self.retained_trick_guide_scene)
        {
            view.objects.clear();
            view.dynamic_objects.clear();
            view.particles = None;
            view.crowd = Default::default();
            view.held_phone = None;
            view.peer_phones.clear();
            view.interaction_props.clear();
        }
        self.viewer = None;
        self.frontend_ai.clear();
        self.character_palette = None;
        self.bindings.clear();
        self.party.clear();
        self.scene_characters.clear();
        self.sidekick = Default::default();
        self.particles = crate::particle_view::ParticleView::new();
        let mounts = &self.mounts;
        let env = self.map.environment();
        self.dynamic_objects = DmoRender::new(Arc::clone(mounts), Arc::clone(env));
        self.vehicles = crate::vehicle_render::VehicleRender::new(Arc::clone(mounts), Arc::clone(env));
        self.pedestrians = crate::pedestrian_render::PedestrianRender::new(Arc::clone(mounts), Arc::clone(env));
        for target in &mut self.crowd {
            *target = crate::pedestrian_render::PedestrianRender::crowd_target(Arc::clone(mounts), Arc::clone(env));
        }
        self.pending_draw = self.retained.is_some() && self.main_menu.is_none();
    }

    pub(crate) fn initialize(&mut self, renderer: &GpuRenderer) -> RenderResult<GpuScene> {
        self.marker_ui = Some(crate::marker_ui::MarkerUi::load(&self.mounts, renderer)?);
        self.audio = match crate::game_audio::GameAudio::start(&self.mounts) {
            Ok(audio) => Some(audio),
            Err(error) => {
                eprintln!("audio disabled: {error}");
                None
            }
        };
        let parameters=crate::gpu_renderer::final_pass::FisheyeParameters::load(&self.mounts)?;
        skate2_core::ui::options::set_fisheye_edge_scale(parameters.edge_scale());
        let vignette=self.map.vignette_texture(renderer)?;
        let mut scene=self.map.initialize(renderer)?;
        scene.final_blit=Some((parameters,vignette));
        scene.postfx_overlay=Some(self.map.xray_texture(renderer)?);
        // SetWatermarkTexture82828610 retains a global registry pointer. Keep
        // these boot textures while the city worker owns the mutable map/cache.
        self.replay_watermarks=Some([self.map.postfx_texture(renderer,"logo_watermark.Texture")?,
            self.map.postfx_texture(renderer,"logo_watermark_pro.Texture")?]);
        self.deck_occlusion = self.map.postfx_texture(renderer, "board_occlusion.Texture")
            .inspect_err(|error| eprintln!("deck AO boxes off: {error}")).ok();
        Ok(scene)
    }

    pub(crate) fn update_editor(&mut self, renderer:&GpuRenderer,scene:&mut GpuScene,
        now:Instant,character:&mut skate2_core::edit_skater_character::EditSkaterCharacter,
        male:bool,body_key:u64,camera_key:u64,gesture:Option<skate2_core::ui::edit_skater_presentation::GesturePreview>,turn:f32,
        editor_view:&skate2_core::ui::edit_skater::EditSkaterView,near_plane:f32)->RenderResult<()> {
        if self.editor.is_none() {
            let ready = self.preview.take(pause_scene::Target::Editor, renderer, &self.mounts);
            let (mut editor, mut room_scene) = match ready.map(|r| *r) {
                Some(pause_scene::Ready::Editor(mut editor, scene)) => {
                    editor.activate(now);
                    (editor, scene)
                }
                _ => {
                    let mut editor = crate::edit_skater_room::EditSkaterRoomView::load(&self.mounts, male, now)?;
                    let scene = editor.initialize(renderer)?;
                    (editor, scene)
                }
            };
            // Prepare a complete room before replacing the visible scene.
            editor.update(renderer,&mut room_scene,&self.mounts,now,character,male,body_key,camera_key,gesture,turn,editor_view,near_plane)?;
            self.retained_world_scene=Some(std::mem::replace(scene,room_scene));
            self.editor=Some(editor);
            return Ok(());
        }
        self.editor.as_mut().ok_or("CAS room owner missing")?.update(
            renderer,scene,&self.mounts,now,character,male,body_key,camera_key,gesture,turn,editor_view,near_plane)
    }

    pub(crate) fn close_editor(&mut self,scene:&mut GpuScene) {
        if let Some(world)=self.retained_world_scene.take(){*scene=world;}
        self.editor=None;
    }
    fn leave_studio(&mut self, scene:&mut GpuScene) {
        if !std::mem::take(&mut self.studio_active) { return; }
        let backdrop = self.studio_scene.as_mut().expect("active Studio backdrop");
        let shot = self.main_menu.take().expect("visible Studio scene");
        let previous = match backdrop.standby.take() {
            Some((park, previous)) => {
                self.main_menu = Some(park);
                previous
            }
            None => self.retained_main_scene.take().expect("retained world"),
        };
        backdrop.standby = Some((shot, std::mem::replace(scene, previous)));
    }
    pub(crate) fn close_main_menu(&mut self,scene:&mut GpuScene)->RenderResult<()>{
        if let Some(world)=self.retained_main_scene.take(){
            self.preview.pending_reset();
            *scene=world;
        }
        self.main_menu=None;
        self.studio_active=false;
        self.studio_scene=None;
        self.viewer=None;
        self.frontend_ai.clear();
        self.main_menu_previous=None;
        if let Some(ui)=self.marker_ui.as_mut(){ui.close_main_menu()?;}
        Ok(())
    }
    pub(crate) fn update_main_menu(&mut self,renderer:&GpuRenderer,scene:&mut GpuScene,now:Instant,
        focus:[f32;3],choices:impl FnOnce()->Vec<studio_camera::Destination>,frame:&skate2_core::ui::main_menu::Frame,freeskate_states:&[u32],party_play_states:&[u32],
        viewer:&[skate2_core::SelectedSceneCharacterVisual<'_>],
        ai:&[skate2_core::SelectedSkaterVisual<'_>])->RenderResult<(bool,bool,bool)>{
        let style=skate2_core::hud_theme::current();
        let studio_world = style.menus() && !frame.package_camera;
        if self.studio_active && (!studio_world || self.studio_scene.as_ref().is_some_and(|s|s.index!=style.index(skate2_core::hud_theme::Setting::Backdrop))) {self.leave_studio(scene);}
        if studio_world {
            let index=style.index(skate2_core::hud_theme::Setting::Backdrop);
            if self.studio_scene.as_ref().is_none_or(|s|s.index!=index) {
                self.studio_scene=None;
                let ready = self.preview.take(pause_scene::Target::Studio(index), renderer, &self.mounts);
                self.studio_scene = match ready.map(|r| *r) {
                    Some(pause_scene::Ready::Studio(shot)) => Some(shot),
                    _ => pause_scene::studio(&self.mounts, &renderer.resource_builder(), renderer.dimensions(), index, choices()),
                };
                if let Some(backdrop) = &mut self.studio_scene {
                    backdrop.start = now;
                    let candidate = &backdrop.candidate;
                    eprintln!("Studio scene {} {:?}", candidate.world, candidate.focus);
                    if let Some((_, target)) = &backdrop.standby
                        && let Some((parameters, _)) = &target.final_blit
                    {
                        skate2_core::ui::options::set_fisheye_edge_scale(parameters.edge_scale());
                    }
                }
            }
            if let Some(StudioBackdrop { standby, start, candidate, .. }) = self.studio_scene.as_mut() {
                let focus = candidate.focus;
                if !self.studio_active {
                    let (next, target) = standby.take().ok_or("missing Studio scene")?;
                    let previous = std::mem::replace(scene, target);
                    if let Some(park) = self.main_menu.replace(next) {
                        *standby = Some((park, previous));
                    } else {
                        self.retained_main_scene = Some(previous);
                    }
                    self.studio_active = true;
                }
                let shot = self.main_menu.as_mut().ok_or("missing active backdrop")?;
                let (camera,clip)=studio_camera::view(candidate,now.saturating_duration_since(*start).as_secs_f32(),frame);
                let eye=[camera[12],camera[13],camera[14]];
                let dt=self.main_menu_previous.map_or(0.,|last|now.saturating_duration_since(last).as_secs_f32().min(0.05));
                self.main_menu_previous=Some(now);
                let clip=window_clip_from_world(clip,renderer.dimensions());
                shot.set_frontend_world_view(clip,eye,std::array::from_fn(|j|std::array::from_fn(|i|camera[j*4+i])),dt);
                shot.set_frontend_shadow_casters(crate::render_shadows::ShadowCasterInputs{
                    camera_position:eye,camera_forward:[camera[8],camera[9],camera[10]],skater_hips:focus,skater_bounds:[focus;2]});
                shot.frame(renderer,scene,now)?;
                let result=self.marker_ui.as_mut().ok_or("frontend UI absent")?.update_main_menu(renderer,scene,now,frame,freeskate_states,party_play_states)?;
                return Ok(result);
            }
        }
        if self.main_menu.is_none() {
            let ready = self.preview.take(pause_scene::Target::Park(focus), renderer, &self.mounts);
            let (menu, next) = match ready.map(|r| *r) {
                Some(pause_scene::Ready::Park(menu, next)) => (menu, next),
                _ => pause_scene::park(&self.mounts, &renderer.resource_builder(), renderer.dimensions(), focus)?,
            };
            if let Some((parameters, _)) = &next.final_blit {
                skate2_core::ui::options::set_fisheye_edge_scale(parameters.edge_scale());
            }
            self.retained_main_scene=Some(std::mem::replace(scene,next));
            self.main_menu=Some(menu);
        }
        let camera=frame.camera;
        let clip=window_clip_from_world(frame.clip,renderer.dimensions());
        let dt = self.main_menu_previous.map_or(0., |previous| now.saturating_duration_since(previous).as_secs_f32());
        let menu=self.main_menu.as_mut().expect("frontend scene prepared");
        let position=[camera[12],camera[13],camera[14]];
        self.menu_handoff = Some((position, 8));
        if std::env::var_os("SKATE2_TRACE_FRONTEND_CAMERA").is_some() {
            eprintln!("frontend camera {:?} at {position:?} looking {:?}",frame.screen,[camera[8],camera[9],camera[10]]);
        }
        menu.set_frontend_world_view(clip,position,
            std::array::from_fn(|j|std::array::from_fn(|i|camera[j*4+i])),dt);
        let (skater_hips,skater_bounds)=ai.first()
            .map_or((position,[position;2]),|skater|(skater.hips_position,skater.world_bounds));
        menu.set_frontend_shadow_casters(crate::render_shadows::ShadowCasterInputs{
            camera_position:position,camera_forward:[camera[8],camera[9],camera[10]],skater_hips,skater_bounds});
        menu.frame(renderer,scene,now)?;
        let particle_camera = skate2_core::world_particles::ParticleCamera {
            right: [camera[0], camera[1], camera[2]],
            up: [camera[4], camera[5], camera[6]],
            forward: [camera[8], camera[9], camera[10]],
            position,
        };
        let relative = CameraRelativeClip::new(&clip, position);
        let delta = menu.animation_delta();
        scene.particles =
            self.particles.frame(renderer, &self.mounts, particle_camera, &relative, delta, None, menu.emitter_waypoints(), None, Vec::new(), false);
        if let Some((_,postfx)) = scene.postfx.as_mut() {
            // MainMenuOnlineOptions holds the exposure from OnEnter to OnLeave, which the Skate.Reel
            // pages and FE states 68 and 69 run.
            postfx.fe_online_menu = frame.skate_reel.as_ref().is_some_and(|reel| reel.page == skate2_core::ui::skate_reel::Page::Online)
                && frame.online_match.is_none();
            // The frontend scene's take drives the ICE path as a NIS's does.
            ice_postfx(postfx, &frame.ice_postfx, 0., frame.planes);
        }
        // The viewer's objects lead the front end scene's objects; the AI skaters' follow.
        let viewer_count = self.viewer.as_ref().map_or(0, |objects| objects.objects.len());
        let mut ai_prior = std::mem::take(&mut scene.objects);
        scene.objects = ai_prior.drain(..viewer_count.min(ai_prior.len())).collect();
        self.update_viewer(renderer,scene,now,frame,viewer)?;
        self.update_frontend_ai(renderer,scene,frame,dt,ai_prior,ai)?;
        self.marker_ui.as_mut().ok_or("frontend UI absent")?.update_main_menu(renderer,scene,now,frame,freeskate_states,party_play_states)
    }
    /// The front end's AI skaters, the `SkaterPresEntity`s of the skaters the menu's world
    /// simulates: lit at their hips by the front end scene's probes as the viewer's skater is,
    /// faded and ghosted by their own `DoSimRestore`, casting by their hips and `m_BB`. A changed
    /// roster or recipe builds new objects.
    fn update_frontend_ai(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene,
        frame: &skate2_core::ui::main_menu::Frame, dt: f32, prior: Vec<GpuObject>,
        skaters: &[skate2_core::SelectedSkaterVisual<'_>],
    ) -> RenderResult<()> {
        let Self { main_menu, frontend_ai, mounts, .. } = self;
        let menu = main_menu.as_mut().ok_or("frontend scene absent")?;
        let clip = window_clip_from_world(frame.clip, renderer.dimensions());
        let camera = CameraRelativeClip::new(&clip, [frame.camera[12], frame.camera[13], frame.camera[14]]);
        let retained = frontend_ai.len() == skaters.len()
            && frontend_ai.iter().zip(skaters).all(|(objects, skater)| objects.palette == skater.palette.identity());
        if !retained {
            frontend_ai.clear();
        }
        let mut prior = if retained { prior } else { Vec::new() }.into_iter();
        for (index, skater) in skaters.iter().enumerate() {
            let probe = menu.light_probe_at(skater.hips_position);
            let ghost = CharacterGhostState { opacity: skater.opacity, ghosted: skater.ghosted };
            let materials = skater.materials.lock().map_err(|_| "frontend AI skater materials lock poisoned")?;
            if retained {
                let objects = &mut frontend_ai[index];
                objects.lighting.update_frontend(probe, dt);
                for binding in &objects.bindings {
                    let mut object = prior.next().ok_or("frontend AI skater object absent")?;
                    selected_character_material::update_object(
                        renderer, binding, &mut object, skater.palette, &materials, &camera, ghost,
                        menu.environment(), menu.frame_environment(), objects.lighting.coefficients,
                    )?;
                    renderer.set_character_shadow_bounds(&mut object, skater.hips_position, skater.world_bounds)?;
                    scene.objects.push(object);
                }
            } else {
                let mut lighting = crate::render_irradiance::SkaterLighting::new(menu.environment().default_irradiance);
                lighting.update_frontend(probe, dt);
                let created = selected_character_material::create_objects(
                    renderer, mounts, skater.palette, &materials, &camera, ghost,
                    menu.environment(), menu.frame_environment(), lighting.coefficients,
                )?;
                let mut bindings = Vec::new();
                for (binding, mut object) in created {
                    renderer.set_character_shadow_bounds(&mut object, skater.hips_position, skater.world_bounds)?;
                    bindings.push(binding);
                    scene.objects.push(object);
                }
                frontend_ai.push(PartySkaterObjects { palette: skater.palette.identity(), bindings, lighting, sidekick: Default::default(), trousers: Default::default(), cloth: Default::default(), chain: Default::default() });
            }
        }
        Ok(())
    }
    /// The FreeSkate viewer's skater, `MVManager`'s `SkaterPresEntity` (a NIS character's entity
    /// type): lit at its hips by the front end scene's probes as the CAS room's skater is, at full
    /// opacity; another marquee builds new objects.
    fn update_viewer(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene, now: Instant,
        frame: &skate2_core::ui::main_menu::Frame, viewer: &[skate2_core::SelectedSceneCharacterVisual<'_>],
    ) -> RenderResult<()> {
        let dt = self.main_menu_previous.map_or(0., |previous| now.saturating_duration_since(previous).as_secs_f32());
        self.main_menu_previous = Some(now);
        let Some(character) = viewer.first() else {
            self.viewer = None;
            scene.objects.clear();
            return Ok(());
        };
        let materials = character.materials.ok_or("free skate viewer without skater materials")?;
        let menu = self.main_menu.as_mut().ok_or("frontend scene absent")?;
        let clip = window_clip_from_world(frame.clip, renderer.dimensions());
        let camera = CameraRelativeClip::new(&clip, [frame.camera[12], frame.camera[13], frame.camera[14]]);
        let ghost = CharacterGhostState { opacity: 1.0, ghosted: false };
        let identity = character.palette.identity();
        let probe = menu.light_probe_at(character.hips_position);
        match self.viewer.as_mut().filter(|objects| objects.palette == identity) {
            Some(objects) => {
                objects.lighting.update_frontend(probe, dt);
                let SceneObjects::Skater(bindings) = &objects.objects else {
                    return Err("free skate viewer objects changed kind".into());
                };
                if bindings.len() != scene.objects.len() {
                    return Err("free skate viewer object count".into());
                }
                for (binding, object) in bindings.iter().zip(&mut scene.objects) {
                    selected_character_material::update_object(
                        renderer, binding, object, character.palette, materials, &camera, ghost,
                        menu.environment(), menu.frame_environment(), objects.lighting.coefficients,
                    )?;
                }
            }
            None => {
                let mut lighting = crate::render_irradiance::SkaterLighting::new(menu.environment().default_irradiance);
                lighting.update_frontend(probe, dt);
                let created = selected_character_material::create_objects(
                    renderer, &self.mounts, character.palette, materials, &camera, ghost,
                    menu.environment(), menu.frame_environment(), lighting.coefficients,
                )?;
                scene.objects.clear();
                let mut bindings = Vec::new();
                for (binding, object) in created {
                    bindings.push(binding);
                    scene.objects.push(object);
                }
                self.viewer = Some(SceneCharacterObjects { palette: identity, objects: SceneObjects::Skater(bindings), lighting });
            }
        }
        Ok(())
    }
    pub(crate) fn update_editor_ui(&mut self,renderer:&GpuRenderer,scene:&mut GpuScene,
        now:Instant,view:&skate2_core::ui::edit_skater::EditSkaterView)->RenderResult<(bool,bool)> {
        self.marker_ui.as_mut().ok_or("marker UI not initialized")?
            .update_editor(renderer,scene,now,view,&self.mounts)
    }

    /// Frontend-only presentation; retain completed world, palette and camera.
    pub(crate) fn update_pause(
        &mut self,
        renderer: &GpuRenderer,
        scene: &mut GpuScene,
        now: Instant,
        pause: &skate2_core::ui::pause_menu::PauseMenuSnapshot,
        map: &skate2_core::ui::map_menu::MapMenuSnapshot,
        locations: &[skate2_core::ui::map_menu::MapLocation],
        player_pose: Option<([f32; 2], [f32; 2])>,
        career: Option<&skate2_core::CareerHud>,
    ) -> RenderResult<()> {
        self.sidekick = sidekick::Sidekick::default();
        scene.interaction_props.clear();
        self.interaction = Default::default();
        if let Some(ui) = self.marker_ui.as_mut() {
            ui.interaction = Default::default();
        }
        for phone in scene.peer_phones.iter_mut().flatten() { phone.hidden = true; }
        if let Some(phone) = &mut scene.held_phone {
            phone.hidden = true;
        }
        if skate2_core::hud_theme::current().menus() {
            crate::marker_ui::overhead::start(Arc::clone(&self.mounts));
        }
        self.marker_ui.as_mut().ok_or("marker UI not initialized")?
            .update_pause(renderer, scene, now, pause, map, locations, player_pose, career)
    }

    pub(crate) fn prepare_replay_capture(&mut self,renderer:&GpuRenderer,scene:&mut GpuScene,watermark:u8)->RenderResult<()> {
        scene.capture_watermark=None;
        if watermark!=0 {
            let position=scene.postfx.as_ref().ok_or("capture PostFX assets absent")?.0.watermark_position;
            let textures=self.replay_watermarks.as_ref().ok_or("replay watermark textures not initialized")?;
            scene.capture_watermark=renderer.replay_watermark(&textures[usize::from(watermark==2)],position,watermark==2)?;
        }
        Ok(())
    }

    pub(crate) fn media_scene_ready(&self)->bool {self.map.media_scene_ready()}

    /// One completed tick: its streaming, scene characters and front end, and its frame.
    /// Its world inputs are kept for the frames between this tick and the next, which
    /// `update_frame` draws from the presentation's restored camera and skaters.
    #[expect(clippy::too_many_arguments, reason = "one completed tick's front-end inputs")]
    pub(crate) fn update(
        &mut self,
        renderer: &GpuRenderer,
        scene: &mut GpuScene,
        now: Instant,
        visual: &mut SelectedVisualSnapshot<'_>,
        pause: &skate2_core::ui::pause_menu::PauseMenuSnapshot,
        map: &skate2_core::ui::map_menu::MapMenuSnapshot,
        locations: &[skate2_core::ui::map_menu::MapLocation],
        player_pose: Option<([f32; 2], [f32; 2])>,
        career: Option<&skate2_core::CareerHud>,
        restore: Option<&PresentationRestorer>,
        replay: Option<&PresentationRestorer>,
    ) -> RenderResult<()> {
        if skate2_core::hud_theme::current().menus() {
            crate::marker_ui::overhead::start(Arc::clone(&self.mounts));
        }
        scene.out_of_boundary_amount=visual.out_of_boundary_amount;
        let identity=visual.palette.identity();
        if self.character_palette.as_ref().is_some_and(|old|old!=&identity) {
            if scene.objects.len()<self.bindings.len(){return Err("replaced skater object count".into());}
            scene.objects.drain(..self.bindings.len());
            self.bindings.clear();
            self.lighting = crate::render_irradiance::SkaterLighting::new(self.map.environment().default_irradiance);
            self.sidekick = sidekick::Sidekick::default();
        }
        self.character_palette=Some(identity);
        let local = RetainedSkater {
            palette: visual.palette.clone(),
            materials: Arc::clone(&visual.materials),
            hips_position: visual.skater_hips_position,
            bounds: visual.skater_world_bounds,
            ghost: CharacterGhostState { opacity: visual.skater_opacity, ghosted: visual.skater_ghosted },
            entity_type: visual.skater_entity_type,
            players_recipe: true,
            name_tag: None,
            effects: None,
            lobby_ghost: false,
        };
        let party: Vec<RetainedSkater> = visual
            .party_skaters
            .iter()
            .map(|skater| RetainedSkater {
                palette: skater.palette.clone(),
                materials: Arc::clone(&skater.materials),
                hips_position: skater.hips_position,
                bounds: skater.world_bounds,
                ghost: CharacterGhostState { opacity: skater.opacity, ghosted: skater.ghosted },
                entity_type: skater.entity_type,
                players_recipe: skater.players_recipe,
                name_tag: skater.name_tag.clone(),
                effects: skater.effects.clone(),
                lobby_ghost: skater.lobby_ghost,
            })
            .collect();
        let shadow = visual.local_skater_shadow;
        let shadow_skater = if (local.hips_position, local.bounds) == shadow {
            ShadowSkater::Local
        } else {
            party
                .iter()
                .position(|skater| (skater.hips_position, skater.bounds) == shadow)
                .map_or(ShadowSkater::Fixed(shadow), ShadowSkater::Party)
        };
        let active_skater = match shadow_skater {
            ShadowSkater::Local => Some(&local),
            ShadowSkater::Party(_) => None,
            ShadowSkater::Fixed(_) => None,
        };
        self.outfit = crate::pants_drop::Outfit::read(
            local.palette.scene().components.iter().filter(|c| c.name == "Pants" && has_drop_legs(local.palette.scene()))
                .flat_map(|c| c.models.iter().map(|m| m.asset_id)),
            visual.simulation_tick, active_skater.is_some() && !pause.visible && replay.is_none()
                && visual.scene_characters.is_empty() && !visual.sidekick_held && !visual.fatal_bail,
        );
        let interaction = if active_skater.is_some()
            && !pause.visible
            && replay.is_none()
            && visual.scene_characters.is_empty()
            && !visual.fatal_bail
        {
            visual.interaction
        } else {
            Default::default()
        };
        if let Some(ui) = self.marker_ui.as_mut() {
            ui.interaction = interaction;
        }
        let sound = interaction.action.sound();
        if sound > self.interaction.sound()
            && let Some(audio) = &self.audio
        {
            audio.play_gameplay_one_shot(world_interactions::cue(sound));
        }
        self.interaction = interaction.action;
        if let Some(skater) = active_skater
            && !pause.visible && replay.is_none() && visual.scene_characters.is_empty()
        {
            self.sidekick.tick(visual.simulation_tick, skater.palette.identity(),
                visual.sidekick_held, visual.phone_buttons,
                visual.phone_idle && visual.minimap.velocity[0].hypot(visual.minimap.velocity[2])<0.55
                    && !visual.scoring_hud_frames.iter().any(|f|f.aerial || f.begun.is_some() || f.grind_distance>0. || f.manual_length>0.));
        } else {
            self.sidekick = sidekick::Sidekick::default();
        }
        // PC weather: where the rain's splashes and wakes start.
        let weather = crate::weather::current();
        if weather == crate::weather::Mode::Snow {
            crate::weather_snow::publish(
                visual.snow_contacts, visual.simulation_tick, replay.is_some(),
                visual.local_skater_shadow.0, &visual.pedestrians,
            );
        } else if weather != crate::weather::Mode::Vanilla {
            crate::weather_splashes::publish(visual.local_board_deck, visual.simulation_tick, replay.is_some());
            crate::weather_splashes::publish_actor(shadow.0, shadow.1, visual.local_skater_feet, visual.simulation_tick, replay.is_some());
        }
        let black_fades = self.black_fades;
        // Gate archived effects at presentation too. Never mutate the
        // captured samples when the viewer changes their preferences.
        use skate2_core::gore::Setting as G;
        let prefs=skate2_core::gore::current();
        let mut injuries=visual.injuries;
        let mut soft=visual.soft;
        let mut headwear=visual.headwear;
        let mut separated=visual.separated;
        if !prefs.on(G::Blood) {
            let skull=injuries[23];
            injuries=[0;25];
            if skull>=7 {injuries[23]=skull;}
        }
        if !prefs.on(G::Head) {injuries[23]=0;}
        if !prefs.on(G::Hats) {headwear[0]=Default::default();}
        if !prefs.on(G::Glasses) {headwear[1]=Default::default();}
        if !prefs.on(G::Dismember) {separated=Default::default();}
        if !prefs.on(G::Split) {separated[5]=Default::default();}
        if !prefs.on(G::Eyes) {soft[20..].fill([0.;4]);}
        if !prefs.on(G::Tissue) {soft[..20].fill([0.;4]);}
        if !prefs.on(G::Split) {
            soft[..16].fill([0.;4]);
            if soft[16][3]!=3. {soft[16..20].fill([0.;4]);}
        }
        if !prefs.on(G::Head) && soft[16][3]==3. {soft[16..20].fill([0.;4]);}
        self.retained = Some(RetainedFrame {
            simulation_tick: visual.simulation_tick,
            injuries, headwear, separated,
            footwear: if prefs.on(G::Shoes) {visual.footwear} else {Default::default()},
            pelvis_legs:visual.pelvis_legs,
            soft,
            spray: if prefs.on(G::Blood) {visual.spray} else {Default::default()},
            blood: if prefs.on(G::Blood) {visual.blood} else {[[0.;4];384]},
            deck_break: visual.deck_break,
            hom_visual: visual.hom_visual,
            traffic_light_status: visual.traffic_light_status,
            world_painter: visual.world_painter.clone(),
            nis: career.map(|career| {
                let mut nis = career.nis.clone();
                if black_fades {
                    nis.bloom_to_white = 0.;
                }
                nis
            }),
            challenge_fade: career.and_then(|career| career.fade),
            result_info: career.map(|career| career.result_info).unwrap_or_default(),
            camera: CameraView {
                clip_from_world: visual.provisional_clip_from_world,
                position: visual.camera_world_position,
                right: visual.camera_right,
                up: visual.camera_up,
                forward: visual.camera_forward,
                planes: visual.camera_planes,
                update_counter: visual.camera_update_counter,
            },
            local,
            party,
            shadow_skater,
            dynamic_objects: std::mem::take(&mut visual.dynamic_objects),
            vehicles: std::mem::take(&mut visual.vehicles),
            pedestrians: std::mem::take(&mut visual.pedestrians),
            crowd: std::mem::take(&mut visual.crowd),
            chase_arrows: std::mem::take(&mut visual.chase_arrows),
            visual_indicators: visual.visual_indicators.take(),
            in_replay: replay.is_some(),
        });
        use skate2_core::diagnostics::frame_profile as profile;
        // A tick the presentation restores draws once its clock has stepped to this
        // frame's moment (`update_frame`); a NIS's scene characters draw with their tick.
        if restore.is_some_and(PresentationRestorer::is_running)
            && visual.scene_characters.is_empty()
            && self.scene_characters.is_empty()
        {
            let span = profile::span(profile::VIEW_CITY_STREAMING);
            self.map.update_city_streaming(renderer, scene, visual)?;
            drop(span);
            self.pending_draw = true;
        } else {
            // A replay-controlled NIS draws the presentations it restored from the recorded
            // frames, under the scene's camera.
            self.draw(renderer, scene, now, replay, Some(visual))?;
        }
        let _span = profile::span(profile::VIEW_MARKER_UI);
        self.marker_ui
            .as_mut()
            .ok_or("marker UI not initialized")?
            .update(renderer, scene, now, visual.marker_hud,
                &visual.scoring_hud_frames, visual.scoring_hud_tuning, pause, map, locations, player_pose,
                &visual.minimap, visual.minimap_icons, self.map.additional_world_selected(), &self.mounts, visual.fatal_bail,
                &visual.provisional_clip_from_world, career)
    }

    pub(crate) fn begin_ui_geometry_batch(&mut self) {
        if let Some(ui) = &mut self.marker_ui { ui.begin_geometry_batch(); }
    }
    pub(crate) fn finish_ui_geometry_batch(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene) -> RenderResult<()> {
        if let Some(ui) = &mut self.marker_ui { ui.finish_geometry_batch(renderer, scene)?; }
        Ok(())
    }

    /// A frame between ticks: the last tick's world drawn again from the presentation's
    /// restored camera and skaters.
    pub(crate) fn update_frame(
        &mut self,
        renderer: &GpuRenderer,
        scene: &mut GpuScene,
        now: Instant,
        restore: &PresentationRestorer,
    ) -> RenderResult<()> {
        self.draw(renderer, scene, now, Some(restore), None)
    }

    /// Whether frames between ticks can draw the last tick's world: a NIS's scene
    /// characters are drawn only with their tick.
    pub(crate) fn draws_between_ticks(&self) -> bool {
        self.retained.is_some() && self.scene_characters.is_empty()
    }

    /// Whether the last tick left its frame to `update_frame`.
    pub(crate) fn take_pending_draw(&mut self) -> bool {
        std::mem::take(&mut self.pending_draw)
    }

    /// One frame of the world and its moving objects, from the restored camera and
    /// skaters where the presentation has them, else as the last tick left them. `tick`
    /// is the completed tick this frame first shows: its streaming and scene characters.
    fn draw(
        &mut self,
        renderer: &GpuRenderer,
        scene: &mut GpuScene,
        now: Instant,
        restore: Option<&PresentationRestorer>,
        tick: Option<&SelectedVisualSnapshot<'_>>,
    ) -> RenderResult<()> {
        let retained = self.retained.take().ok_or("frame without a completed tick")?;
        let result = self.draw_retained(renderer, scene, now, restore, tick, &retained);
        self.retained = Some(retained);
        result
    }

    #[expect(clippy::too_many_lines, reason = "one frame's ordered map, skater and object passes")]
    fn draw_retained(
        &mut self,
        renderer: &GpuRenderer,
        scene: &mut GpuScene,
        now: Instant,
        restore: Option<&PresentationRestorer>,
        tick: Option<&SelectedVisualSnapshot<'_>>,
        retained: &RetainedFrame,
    ) -> RenderResult<()> {
        let mut local = retained.local.draw(restore);
        // Compare clothing intersections during the normally translucent
        // spawn interval. This only changes the diagnostic render.
        static OPAQUE_FIT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *OPAQUE_FIT.get_or_init(|| std::env::var_os("SKATE2_DIAGNOSTIC_OPAQUE_FIT").is_some()) {
            local.ghost = CharacterGhostState { opacity: 1., ghosted: false };
        }
        // Small camera fades expose full HDR radiance through otherwise solid
        // fabric. Snap only the near-opaque tail, preserving intentional ghosts.
        if local.ghost.ghosted && local.ghost.opacity >= 0.90 && !retained.in_replay {
            local.ghost = CharacterGhostState { opacity: 1., ghosted: false };
        }
        let dust = self.flight.as_ref().map_or(0., travel_camera::Flight::dust);
        if dust > 0. {
            local.ghost = CharacterGhostState {opacity: 1.,ghosted:false};
        }
        let show_breakage = skate2_core::ui::components::Component::DeckBreak.enabled();
        let broken = show_breakage && retained.deck_break.broken;
        if broken && !self.snapped && !retained.in_replay && let Some(audio)=&self.audio {
            audio.play_gameplay_one_shot(deck_crack());
        }
        self.snapped=broken;
        let view = restore.and_then(PresentationRestorer::camera).unwrap_or(retained.camera);
        // Free Skate may publish the new city one tick before CameraMan
        // leaves the menu. Keep streaming, but don't present the city from
        // the old shot or build a reflection history from that viewpoint.
        let mut view = view;
        if let Some((menu, remaining)) = self.menu_handoff.take() {
            let near_menu = |p: [f32; 3]| (0..3).map(|i|
                (p[i]-menu[i]).powi(2)).sum::<f32>() < 128.*128.;
            if remaining > 1 && !retained.in_replay && self.scene_characters.is_empty() {
                self.menu_handoff = Some((menu, remaining - 1));
                if near_menu(view.position) {
                    if near_menu(retained.camera.position) {
                        if let Some(visual) = tick {
                            self.map.update_city_streaming(renderer, scene, visual)?;
                        }
                        scene.unchanged = true;
                        if std::env::var_os("SKATE2_DIAGNOSTIC_CITY_LIGHTS").is_some() {
                            eprintln!("Holding front-end shot for gameplay camera {:?}", view.position);
                        }
                        return Ok(());
                    }
                    view = retained.camera;
                }
            }
        }
        let view = self.sidekick.inspection_view(local.palette, view).unwrap_or(view);
        let view = self.flight.as_mut().map_or(view, |flight| {
            flight.land(local.hips_position);
            if flight.waiting_for_cab() {
                // Keep ticking the session and streaming without presenting
                // a half-loaded street or a taxi popping into the shot.
                scene.unchanged = true;
            }
            flight.camera(view)
        });
        let (travel_shift, mut travel_geometry) = self.flight.as_ref().map_or_else(Default::default, |flight|
            flight.props(view, local.hips_position));
        scene.stereo_planes=Some(view.planes);
        // PC port addition, Skate During Turn Wait: the local skater's own camera for the corner,
        // while the frame shows another player's.
        scene.pip = restore.and_then(PresentationRestorer::pip_camera).map(|pip| crate::gpu_renderer::PipView {
            clip_from_world: window_clip_from_world(pip.clip_from_world, renderer.dimensions()),
            planes: pip.planes,
        });
        let party: Vec<SkaterDraw<'_>> = retained.party.iter().map(|skater| skater.draw(restore)).collect();
        let shadow = match retained.shadow_skater {
            ShadowSkater::Local => (local.hips_position, local.bounds),
            ShadowSkater::Party(index) => party
                .get(index)
                .map_or((local.hips_position, local.bounds), |skater| (skater.hips_position, skater.bounds)),
            ShadowSkater::Fixed(shadow) => shadow,
        };
        let scene_objects: usize = self.scene_characters.iter().map(|c| c.objects.len()).sum();
        let party_objects: usize = self.party.iter().map(|p| p.bindings.len()).sum();
        let skater_objects = self.bindings.len() + party_objects;
        if scene.objects.len()<skater_objects+scene_objects{return Err("live visual character object count".into());}
        let prior_pedestrians=scene.objects.split_off(skater_objects+scene_objects);
        let prior_scene_characters=scene.objects.split_off(skater_objects);
        let prior_party=scene.objects.split_off(self.bindings.len());
        if scene.objects.len() != self.bindings.len() {
            return Err("live visual object count differs from retained bindings".into());
        }
        let clip_from_world = window_clip_from_world(view.clip_from_world, renderer.dimensions());
        // The map rebases the same matrix at the same `g_vViewPos`.
        let camera = CameraRelativeClip::new(&clip_from_world, view.position);
        if scene.travel[0]==9. {
            // Depth of a plane behind the player, independent of the lens.
            let m=camera.clip_from_camera;
            let f=[m[3],m[7],m[11]];
            let d=f.iter().map(|x|x*x).sum::<f32>().sqrt().max(0.0001);
            scene.travel[1]=-((m[2]*f[0]+m[6]*f[1]+m[10]*f[2])*8./d+m[14])/(8.*d+m[15]);
        }
        self.map.set_world_shader_state(retained.traffic_light_status, [view.right, view.up, view.forward]);
        self.map.set_external_view(
            clip_from_world,
            view.position,
            retained.world_painter.clone(),
            ShadowCasterInputs {
                camera_position: view.position,
                camera_forward: view.forward,
                skater_hips: shadow.0,
                skater_bounds: shadow.1,
            },
            restore
                .and_then(PresentationRestorer::shown_tick)
                .unwrap_or((retained.simulation_tick, 0.0)),
        );
        use skate2_core::diagnostics::frame_profile as profile;
        if let Some(visual) = tick {
            let span = profile::span(profile::VIEW_CITY_STREAMING);
            self.map.update_city_streaming(renderer, scene, visual)?;
            drop(span);
        }
        let span = profile::span(profile::VIEW_MAP_FRAME);
        self.map.frame(renderer, scene, now)?;
        // One travel-ground stencil and one traffic prop are available per
        // frame. Prioritize our own trip, then nearby arrivals in this city.
        let arrivals = self.landing.cue.into_iter()
            .chain(party.iter().filter_map(|s| s.effects?.arrival))
            .filter(|a| self.flight.is_none() && !retained.in_replay && a.near(view.position));
        let taxi = self.flight.as_ref().and_then(travel_camera::Flight::taxi)
            .map(|cab| (cab.root, cab.distance))
            .or_else(|| arrivals.clone().find_map(city_arrival::taxi));
        let portal = self.flight.as_ref().map(travel_camera::Flight::portal)
            .or_else(|| arrivals.clone().find_map(city_arrival::portal));
        for cue in arrivals.take(3) {
            if retained.simulation_tick % 20 == 0 && std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
                eprintln!("City arrival draw {cue:?}");
            }
            city_arrival::particles(view, cue, &mut travel_geometry);
        }
        if let Some(map) = scene.map.as_mut() {
            map.blood = retained.blood;
            let sites = party.iter().filter_map(|s| s.effects)
                .flat_map(|fx| &fx.blood).filter(|site| site[0][3] > 0.);
            for (slot, site) in map.blood.chunks_exact_mut(2).filter(|s| s[0][3] == 0.).zip(sites) {
                slot.copy_from_slice(site);
            }
            map.travel_ground = if let Some((m, _)) = taxi {
                [[m[12], m[13], m[14], -1.], [m[8], m[9], m[10], 0.]]
            } else {
                [portal.unwrap_or([0.;4]), [0.; 4]]
            };
        }
        drop(span);
        let party_results = self.party_results();
        if let Some((assets, postfx)) = scene.postfx.as_mut() {
            postfx.camera_planes = Some(view.planes);
            let result = retained.result_info;
            if retained.hom_visual.is_some_and(|bail| bail.tazer) {
                // VDWriter827fc768: TazeIsOn && HoM_BailInProgress;
                // VisualFX_Animation puts this before the HoM/results/fade branches.
                postfx.tazer = true;
                postfx.hom = None;
                postfx.bloom = [postfx.bloom[0], postfx.bloom[1], 0., 1., 1.];
            } else if let Some(bail) = retained.hom_visual.filter(|bail| bail.effect_enabled) {
                assets.apply_hom(postfx, bail, view.planes);
            } else if party_results || result.success.is_some() || result.failed.is_some() {
                challenge_result(postfx);
            } else if let Some(fade) = retained.challenge_fade.filter(|_| !self.black_fades && skate2_core::hud_theme::current().transition()==0) {
                challenge_fade(postfx, fade);
            }
            // A paused highlight retains the cutscene's last white frame.
            // Draw the normal world grades while local results own the screen.
            if party_results {
                postfx.white_fade = 0.;
            } else if let Some(nis) = retained.nis.as_ref() {
                nis_postfx(postfx, nis, view.planes);
            }
        }
        let span = profile::span(profile::VIEW_CHARACTER);
        // SKATE2_TRACE_DRAWN_SKATER: each drawn frame's tick, palette generation, hips and camera.
        static TRACE_DRAWN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *TRACE_DRAWN.get_or_init(|| std::env::var_os("SKATE2_TRACE_DRAWN_SKATER").is_some()) {
            eprintln!(
                "drawn skater: tick={} palette_generation={} hips={:?} camera={:?} restore={} opacity={} ghost={} flight={}",
                retained.simulation_tick, local.palette.generation(), local.hips_position, view.position, restore.is_some(),
                local.ghost.opacity, local.ghost.ghosted, scene.travel[3],
            );
        }
        self.lighting.update_tick(self.map.light_probe_at(local.hips_position), retained.simulation_tick);
        let launch = self.flight.as_ref().filter(|f| f.airborne());
        let loose = if let Some(flight) = launch {
            sidekick::loose_pose(local.palette, flight.loose_motion())?
        } else if self.tug.reach > 0. && matches!(retained.shadow_skater, ShadowSkater::Local) {
            sidekick::tug_pose(local.palette, self.tug)?
        } else {
            None
        };
        if let Some(palette) = &loose {
            local.palette = palette;
        }
        let grounded = launch.is_none();
        let drink = if matches!(retained.shadow_skater, ShadowSkater::Local) && grounded {
            sidekick::drink(local.palette, &self.mounts, self.interaction)?
        } else {
            None
        };
        let active_skater = match retained.shadow_skater {
            ShadowSkater::Local => Some(&mut local),
            ShadowSkater::Party(_) => None,
            ShadowSkater::Fixed(_) => None,
        };
        let mut sidekick = None;
        let mut phone_owner = None;
        if let Some(skater) = active_skater.filter(|_| launch.is_none()) {
            if let Some((palette, _)) = &drink {
                skater.palette = palette;
            } else {
                sidekick = self.sidekick.pose(skater.palette, &self.mounts)?;
            }
            if let Some(frame) = &sidekick {
                skater.palette = &frame.palette;
                phone_owner = Some((skater.entity_type, skater.players_recipe, skater.ghost));
            }
        }
        {
            let materials = local.materials.lock().map_err(|_| "skater materials lock poisoned")?;
            if self.bindings.is_empty() {
                let created = selected_character_material::create_objects(
                    renderer,
                    &self.mounts,
                    local.palette,
                    &materials,
                    &camera,
                    local.ghost,
                    self.map.environment(), self.map.frame_environment(), self.lighting.coefficients,
                )?;
                if created.is_empty() {
                    return Err("selected character material admitted no GPU objects".into());
                }
                for (binding, mut object) in created {
                    renderer.set_character_shadow_bounds(&mut object, local.hips_position, local.bounds)?;
                    self.bindings.push(binding);
                    scene.objects.push(object);
                }
            }
            // The first frame after seeking can also rebuild the whole material list.
            {
                let mut injuries = crate::live_injuries::Frame::new(retained.injuries, retained.footwear, retained.headwear, retained.separated, retained.spray, retained.soft, retained.pelvis_legs);
                if let Some(frame) = &mut injuries {

                    frame.relative_to(camera.camera);
                    // Isolated neck seam visual probe for the severe-impact demo.
                    if frame.separated[3][0][3]>0. && frame.separated[4][0][3]==0.
                        && std::env::var_os("SKATE2_DIAGNOSTIC_HOM_HEAD").is_some()
                        && std::env::var_os("SKATE2_DIAGNOSTIC_HOM_SEVER").is_some()
                        && std::env::args_os().collect::<Vec<_>>().windows(2)
                            .any(|a|a[0]=="--live-controls-demo" && a[1]=="bail-speed") {
                        frame.separated[4]=frame.separated[3];
                        frame.separated[4][0][3]=1.;
                        frame.separated[4][0][1]+=0.47;
                    }
                    for binding in &self.bindings {
                        let (part, mesh) = binding.part_mesh();
                        let view = materials.view(local.palette, part, mesh)?;
                        frame.observe(&view);
                    }
                    static TRACE_RIG: std::sync::Once = std::sync::Once::new();
                    TRACE_RIG.call_once(|| {
                        if std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some() {
                            eprintln!("HoM rig {frame:?}");
                        }
                    });
                }
                for (binding, object) in self.bindings.iter().zip(&mut scene.objects) {
                    let part = &local.palette.skinning().parts[binding.part_mesh().0];
                    let name = &local.palette.scene().components[part.component_index].name;
                    if broken && name=="SkateBoard" {
                        static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                        if *TRACE.get_or_init(||std::env::var_os("SKATE2_DIAGNOSTIC_BOARD_BREAK").is_some()) {
                            static CAPTURE: std::sync::Once = std::sync::Once::new();
                            if broken {
                                CAPTURE.call_once(|| {
                                    eprintln!("Board break at tick {}: {:?}",retained.simulation_tick,retained.deck_break);
                                    crate::render_window::request_diagnostic_capture();
                                });
                            }
                        }
                    }
                    let wounds = if let Some(frame) = &mut injuries
                        && !matches!(name.as_str(), "SkateBoard" | "SkateTruck" | "SkateWheel")
                    {
                        let (part, mesh) = binding.part_mesh();
                        Some(frame.for_mesh(&materials.view(local.palette, part, mesh)?,name))
                    } else { None };
                    static TRACE_GARMENTS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                    let trace = *TRACE_GARMENTS.get_or_init(|| std::env::var_os("SKATE2_TRACE_SOCKS").is_some())
                        && retained.simulation_tick % 60 == 0;
                    if name == "OuterTorso" && trace {
                        let (index,mesh) = binding.part_mesh();
                        let view = materials.view(local.palette, index, mesh)?;
                        let id = local.palette.scene().components[part.component_index].models[part.model_index].asset_id;
                        eprintln!("Top {id:x} {} simulated={}",view.effect,view.cpu_rows.is_some());
                    }
                    if name == "Pants" {
                        let model = local.palette.scene().components[part.component_index].models[part.model_index].asset_id;
                        let motion = trouser_response(&mut self.trousers, model, retained.simulation_tick,
                            local.palette, &materials, binding.part_mesh(), false)?;
                        let drop = self.tug.drop;
                        if trace && drop > 0. {
                            eprintln!("Pants drop {model:x} tick={} depth={drop}", retained.simulation_tick);
                        }
                        object.set_trouser_motion(motion, drop);
                    } else if matches!(name.as_str(), "Leg" | "Sock") {
                        object.set_trouser_motion(None, self.tug.drop);
                        if trace && name == "Leg" {
                            let id = local.palette.scene().components[part.component_index].models[part.model_index].asset_id;
                            eprintln!("Leg layer {id:x} tick={} drop={}",retained.simulation_tick,self.tug.drop);
                        }
                    }
                    if name=="Jewellery"{
                        let (index,mesh)=binding.part_mesh();
                        let rows=local.palette.mesh_rows(index,mesh).map_err(|e|format!("chain palette {e:?}"))?;
                        object.set_chain_swing(self.chain.advance(retained.simulation_tick,rows.rows));
                    }
                    // Leave the entire board assembly at the takeoff point. At the
                    // other end the native on-foot pose owns it again. Never bank
                    // the wheels or deck with the airborne rider.
                    let board = matches!(name.as_str(), "SkateBoard" | "SkateTruck" | "SkateWheel");
                    let mut shift = travel_shift;
                    let mut bank = self.flight.as_ref().map_or([0.;3],travel_camera::Flight::bank);
                    if launch.is_some() && board {
                        shift = [0.;3];
                        bank = [0.;3];
                    }
                    object.set_travel_pose(dust,local.hips_position[1]-camera.camera[1],
                        [shift,local.hips_position,bank]);
                    object.set_injuries(wounds);
                    object.set_deck_break(if matches!(name.as_str(),"SkateBoard"|"SkateTruck"|"SkateWheel") {
                        retained.deck_break
                    } else { Default::default() },camera.camera);
                    selected_character_material::update_object(
                        renderer, binding, object, local.palette, &materials, &camera, local.ghost,
                        self.map.environment(), self.map.frame_environment(), self.lighting.coefficients,
                    )?;
                    // Move the culling box with the presentation pose. The
                    // simulation AABB can be a city away at the apex.
                    let mut bounds=local.bounds;
                    let mut position=local.hips_position;
                    for i in 0..3 {
                        position[i]+=shift[i];
                        for corner in &mut bounds {corner[i]+=shift[i];}
                    }
                    renderer.set_character_shadow_bounds(object, position, bounds)?;
                }
            }
        }
        self.update_party_skaters(renderer, scene, prior_party, &party, retained.simulation_tick, &camera)?;
        let mut scene_vehicles = Vec::new();
        match tick {
            Some(visual) => self.update_scene_characters(
                renderer, scene, prior_scene_characters, visual, &camera, &mut scene_vehicles,
            )?,
            None => scene.objects.extend(prior_scene_characters),
        }
        // RenderMan::UpdateVisibleTypes (0x82839be0) while a scene exists;
        // RenderView::DetermineVisibilityFromGameState (0x82829698) draws an
        // entity only when the mask covers its whole type, and in a photo
        // outro all but the photographers and maybe the other skaters. The
        // other entities keep updating, as the native only culls them.
        let nis = retained.nis.as_ref();
        let drawn = |kind: u32, model: u64, players_recipe: bool| nis.is_none_or(|nis| nis.draws(kind, model, players_recipe));
        let owner = phone_owner.filter(|(kind, recipe, _)| drawn(*kind, 0, *recipe));
        let phone = sidekick.as_ref().filter(|_| owner.is_some() && dust < 0.18 && travel_shift == [0.;3]);
        let ghost = owner.map_or(local.ghost, |(_, _, ghost)| ghost);
        let action = if drawn(local.entity_type, 0, local.players_recipe) && grounded {
            self.interaction
        } else {
            Default::default()
        };
        world_interactions::draw(
            renderer,
            &self.mounts,
            &mut scene.interaction_props[0],
            &camera,
            ghost,
            action,
            drink.as_ref().filter(|_| action.holding()).map(|(_, m)| *m),
        )?;
        if let Some(samples) = self.sidekick.draw(renderer, &mut scene.held_phone, &camera, ghost, phone, true)?
            && let Some(audio) = &self.audio
        {
            audio.play_gameplay_one_shot(samples);
        }
        for object in &mut scene.objects[..self.bindings.len()] {
            object.hidden = self.flight.as_ref().is_some_and(travel_camera::Flight::concealed)
                || !drawn(local.entity_type, 0, local.players_recipe);
        }
        let mut at = self.bindings.len();
        for ((objects, skater), phone) in self.party.iter().zip(&party).zip(&mut scene.peer_phones) {
            if let Some(phone) = phone { phone.hidden |= !drawn(skater.entity_type, 0, skater.players_recipe); }
            for object in &mut scene.objects[at..at + objects.bindings.len()] {
                object.hidden = !drawn(skater.entity_type, 0, skater.players_recipe);
            }
            at += objects.bindings.len();
        }
        // PostFX::RenderAOBoxes 0x828465b0 after the uber pass: a box under each skater the
        // game state draws (`CalculateDeckShadowMatrix` 0x82845f98), `board_occlusion.Texture`.
        let camera_rows = [view.right, view.up, view.forward, view.position];
        let mut deck_boxes: Vec<_> = party.iter()
            .filter(|skater| !skater.lobby_ghost && drawn(skater.entity_type, 0, skater.players_recipe))
            .flat_map(|skater| {
                use crate::gpu_renderer::deck_ao::{deck_box, piece_matrix};
                let decks = if let Some(fx) = skater.effects.filter(|fx| show_breakage && fx.deck.broken) {
                    [0, 1].map(|i| Some(piece_matrix(fx.deck, i)))
                } else {
                    [skater.palette.deck_world(), None]
                };
                decks.into_iter().flatten().filter_map(move |deck| deck_box(&deck, &clip_from_world, camera_rows))
            })
            .collect();
        if travel_shift == [0.;3] && dust < 0.18 && !local.lobby_ghost && drawn(local.entity_type, 0, local.players_recipe) {
            use crate::gpu_renderer::deck_ao::{deck_box, piece_matrix};
            if broken {
                deck_boxes.extend((0..2).filter_map(|i| {
                    deck_box(&piece_matrix(retained.deck_break, i), &clip_from_world, camera_rows)
                }));
            } else if let Some(deck) = local.palette.deck_world() {
                deck_boxes.extend(deck_box(&deck, &clip_from_world, camera_rows));
            }
        }
        scene.deck_ao = self.deck_occlusion.clone().map(|texture| crate::gpu_renderer::deck_ao::DeckAoFrame {
            texture,
            boxes: deck_boxes,
            fov: crate::gpu_renderer::deck_ao::fov(&clip_from_world, view.right, view.up),
        });
        // SceneRenderView::Render 0x828508f8: DrawName for each entity SceneRenderView::Cull
        // 0x828500a8 kept, none in a replay.
        let tags: Vec<crate::marker_ui::online_names::NameTag<'_>> = party
            .iter()
            .filter(|skater| {
                !retained.in_replay
                    && drawn(skater.entity_type, 0, skater.players_recipe)
                    && crate::gpu_renderer::world_box_in_view(&clip_from_world, skater.bounds)
            })
            .filter_map(|skater| {
                skater.name_tag.map(|tag| crate::marker_ui::online_names::NameTag { colour: tag.colour, name: &tag.name, index: tag.index, hips: skater.hips_position })
            })
            .collect();
        if let Some(ui) = self.marker_ui.as_ref() {
            let names = crate::marker_ui::online_names::NameView { clip_from_world: view.clip_from_world, camera: view.position };
            ui.update_online_names(renderer, scene, &tags, &names)?;
            // FrontEndManager::Render2D 0x82633be0: ChaseArrowMan::Render while no HUDManager2
            // visibility flag hides the HUD. Each arrow's pedestrian is where this frame draws it.
            let quads: Vec<_> = if ui.chase_arrows_shown() {
                retained.chase_arrows.iter().filter_map(|arrow| {
                    let visual = retained.pedestrians.iter().find(|visual| visual.entity_id == arrow.pedestrian)?;
                    let position = restore.and_then(|restore| restore.pedestrian(visual.entity_id))
                        .map_or(visual.position, |transform| visual.placement_at(transform).position);
                    let placement = skate2_core::ui::chase_arrows::placement(position, shadow.0, &view.clip_from_world);
                    skate2_core::ui::chase_arrows::quad(arrow.state, &placement, view.forward)
                }).collect()
            } else {
                Vec::new()
            };
            ui.update_chase_arrows(renderer, scene, &quads)?;
        }
        drop(span);
        let span = profile::span(profile::VIEW_DMO);
        self.dynamic_objects.update(
            renderer,
            &mut scene.dynamic_objects,
            &retained.dynamic_objects,
            view.position,
            restore,
        )?;
        if !drawn(ENTITY_DYNAMIC_OBJECT, 0, false) {
            scene.dynamic_objects.clear();
        }
        let dynamic_objects = scene.dynamic_objects.len();
        drop(span);
        let span = profile::span(profile::VIEW_VEHICLES);
        self.vehicles.update(
            renderer,
            &mut scene.dynamic_objects,
            &retained.vehicles,
            view.position,
            restore,
        )?;
        crate::weather::update_lamps(
            view.position, &self.vehicles.headlamps, &retained.pedestrians,
        );
        if crate::weather::current() == crate::weather::Mode::Snow {
            crate::weather_snow::publish_vehicle_wheels(
                retained.simulation_tick, self.vehicles.wheel_positions(&retained.vehicles),
            );
        }
        if !drawn(ENTITY_VEHICLE, 0, false) {
            scene.dynamic_objects.truncate(dynamic_objects);
        }
        if let Some((m, distance)) = taxi {
            let probe = self.map.light_probe_at([m[12], m[13] + 0.8, m[14]]);
            self.vehicles.draw_taxi(renderer, m, distance, probe, &mut scene_vehicles)?;
        }
        scene.dynamic_objects.extend(scene_vehicles);
        drop(span);
        let span = profile::span(profile::VIEW_PEDESTRIANS);
        self.pedestrians.update(renderer,&mut scene.objects,prior_pedestrians,&retained.pedestrians,
            &camera,self.map.frame_environment(),restore,|visual|drawn(ENTITY_PEDESTRIAN,visual.model_key,false))?;
        let prior_crowd = scene.crowd.take_targets();
        scene.crowd = crowd_frame(&mut self.crowd, renderer, prior_crowd, &retained.crowd, &camera, view.forward,
            self.map.frame_environment())?;
        drop(span);
        // The ambient effect's anchor: the local skater's audio centre of mass plus its hips' up
        // axis (`Update` 0x827ee4b4..d8), here the hips a metre up.
        let hips = retained.local.hips_position;
        scene.particles = self.particles.frame(
            renderer,
            &self.mounts,
            skate2_core::world_particles::ParticleCamera {
                right: view.right,
                up: view.up,
                forward: view.forward,
                position: view.position,
            },
            &camera,
            self.map.animation_delta(),
            Some([hips[0], hips[1] + 1.0, hips[2]]),
            self.map.emitter_waypoints(),
            (dust>0.).then_some((hips,dust)),
            travel_geometry,
            self.flight.as_ref().is_some_and(travel_camera::Flight::airborne),
        );
        scene.visual_indicators = match retained.visual_indicators.as_ref() {
            Some(indicators) => self.visual_indicators.frame(
                renderer,
                &self.mounts,
                indicators,
                self.map.visual_indicators(),
                &view,
                &clip_from_world,
                &camera,
                restore.and_then(PresentationRestorer::shown_tick).unwrap_or((retained.simulation_tick, 0.0)),
                retained.nis.as_ref(),
            ),
            None => None,
        };
        // Opt-in diagnostics only; leave normal playtests free of frame logging.
        static PED_TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        static PED_TRACE_FRAME: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);
        if tick.is_some() && *PED_TRACE.get_or_init(|| std::env::var_os("SKATE2_TRACE_PEDESTRIANS").is_some()) {
            let frame = u64::from(view.update_counter);
            if frame % 300 == 0 && PED_TRACE_FRAME.swap(frame, std::sync::atomic::Ordering::Relaxed) != frame {
                std::eprintln!("pedestrian presentation frame={frame} submitted={} meshes={} entities={:?}",
                    retained.pedestrians.len(), scene.objects.len().saturating_sub(self.bindings.len()),
                    retained.pedestrians.iter().map(|p| (p.entity_id, p.position)).collect::<Vec<_>>());
            }
        }
        Ok(())
    }
}

/// A skater as the last tick drew it, which the frames after it draw again.
struct RetainedSkater {
    palette: CharacterPalette,
    materials: Arc<Mutex<CharacterMaterialAdmission>>,
    hips_position: [f32; 3],
    bounds: [[f32; 3]; 2],
    ghost: CharacterGhostState,
    entity_type: u32,
    players_recipe: bool,
    /// Its online name while `mDrawPlayerName` is set.
    name_tag: Option<skate2_core::SkaterNameTag>,
    effects: Option<Arc<skate2_core::online::effects::Effects>>,
    /// A challenge's player watched from its pre-game lobby: its tick's ghost opacity holds,
    /// and it casts no deck shadow.
    lobby_ghost: bool,
}

impl RetainedSkater {
    /// The restored skater drawn with this palette, else the tick's.
    fn draw<'a>(&'a self, restore: Option<&'a PresentationRestorer>) -> SkaterDraw<'a> {
        match restore.and_then(|restore| restore.skater(&self.palette.identity())) {
            Some(restored) => SkaterDraw {
                palette: restored.palette,
                materials: &self.materials,
                hips_position: restored.hips_position,
                bounds: restored.bounds,
                ghost: if self.lobby_ghost { self.ghost } else { CharacterGhostState { opacity: restored.opacity, ghosted: restored.ghosted } },
                entity_type: self.entity_type,
                players_recipe: self.players_recipe,
                name_tag: self.name_tag.as_ref(),
                effects: self.effects.as_deref(),
                lobby_ghost: self.lobby_ghost,
            },
            None => SkaterDraw {
                palette: &self.palette,
                materials: &self.materials,
                hips_position: self.hips_position,
                bounds: self.bounds,
                ghost: self.ghost,
                entity_type: self.entity_type,
                players_recipe: self.players_recipe,
                name_tag: self.name_tag.as_ref(),
                effects: self.effects.as_deref(),
                lobby_ghost: self.lobby_ghost,
            },
        }
    }
}

/// One skater as a frame draws it.
struct SkaterDraw<'a> {
    palette: &'a CharacterPalette,
    materials: &'a Arc<Mutex<CharacterMaterialAdmission>>,
    hips_position: [f32; 3],
    bounds: [[f32; 3]; 2],
    ghost: CharacterGhostState,
    entity_type: u32,
    players_recipe: bool,
    name_tag: Option<&'a skate2_core::SkaterNameTag>,
    effects: Option<&'a skate2_core::online::effects::Effects>,
    lobby_ghost: bool,
}

/// The skater `PostFX::RenderShadows_CSM` 0x82855888 fits the cascades to.
#[derive(Clone, Copy)]
enum ShadowSkater {
    Local,
    Party(usize),
    /// Neither drawn skater: the tick's hips and bounds.
    Fixed(([f32; 3], [[f32; 3]; 2])),
}

/// The last tick's world inputs, which the frames after it draw again with the
/// restored camera and skaters.
struct RetainedFrame {
    injuries: [u8; 25],
    headwear: [[[f32; 4]; 2]; 2],
    footwear: [[[f32; 4]; 2]; 2],
    separated: [[[f32; 4]; 3]; 6],
    pelvis_legs:[[f32;4];6],
    soft:[[f32;4];32],
    spray:[[[f32;4];2];32],
    blood: [[f32; 4]; 384],
    deck_break: skate2_core::deck_break::Pose,
    simulation_tick: u32,
    hom_visual: Option<skate2_core::BailVisual>,
    traffic_light_status: [[f32; 4]; 2],
    world_painter: Result<skate2_core::WorldPainterKeys, String>,
    nis: Option<skate2_core::nis::manager::NisView>,
    /// The tick's Visual Director fade info (`VDReaderData::sFadeInfo`), in a career.
    challenge_fade: Option<f32>,
    /// The tick's Visual Director challenge success and failure info, in a career.
    result_info: skate2_core::challenge::vd_results::ResultInfo,
    /// The tick's own camera, drawn until the presentation restores one.
    camera: CameraView,
    local: RetainedSkater,
    party: Vec<RetainedSkater>,
    shadow_skater: ShadowSkater,
    dynamic_objects: Vec<skate2_core::SelectedDynamicObjectVisual>,
    vehicles: Vec<skate2_core::SelectedVehicleVisual>,
    pedestrians: Vec<skate2_core::SelectedPedestrianVisual>,
    /// The tick's `CrowdPresentation` targets and imposters.
    crowd: skate2_core::SelectedCrowdVisual,
    /// The tick's `ChaseArrowMan` arrows.
    chase_arrows: Vec<skate2_core::ui::chase_arrows::Arrow>,
    /// The tick's `VDReaderData` challenge indicator records, in a career.
    visual_indicators: Option<skate2_core::challenge::visual_director::VisualIndicatorFrame>,
    /// A replay draws the frame (`Presentation::IsInReplay`): no names.
    in_replay: bool,
}

/// `CrowdPresentation`'s six imposter targets.
const CROWD_TARGETS: usize = 6;

fn multiply(a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    std::array::from_fn(|row| std::array::from_fn(|column| (0..4).map(|k| a[row][k] * b[k][column]).sum()))
}

/// `RenderCrowdTargets`' pedestrians, each in its slot under its cell's camera: its own
/// view-projection over the game camera's position, which `g_vViewPos` keeps through the
/// atlas pass. Then the imposters, `SyncAnim`'s `UpdateTransform` facing this frame's camera,
/// sized by their target (`i_matModelTarget`) and mapped into its cell (`i_matTexture`).
fn crowd_frame(
    slots: &mut [crate::pedestrian_render::PedestrianRender],
    renderer: &GpuRenderer,
    prior: Vec<crate::gpu_renderer::crowd::Target>,
    crowd: &skate2_core::SelectedCrowdVisual,
    camera: &CameraRelativeClip,
    camera_z: [f32; 3],
    environment: crate::gpu_renderer::FrameEnvironment,
) -> crate::gpu_renderer::RenderResult<crate::gpu_renderer::crowd::Frame> {
    let mut prior = prior.into_iter();
    let mut targets = Vec::new();
    for (index, slot) in slots.iter_mut().enumerate() {
        let previous = prior.next().map(|target| target.objects).unwrap_or_default();
        let target = crowd.targets.get(index);
        let visuals = target.and_then(|target| target.pedestrian.as_ref()).map(std::slice::from_ref).unwrap_or_default();
        let clip = target.map_or([[0.0; 4]; 4], |target| multiply(&target.camera.view, &target.camera.projection));
        let clip_from_world: [f32; 16] = std::array::from_fn(|index| clip[index / 4][index % 4]);
        let atlas = CameraRelativeClip::new(&clip_from_world, camera.camera);
        let mut objects = Vec::new();
        slot.update(renderer, &mut objects, previous, visuals, &atlas, environment, None, |_| true)?;
        if let Some(target) = target {
            targets.push(crate::gpu_renderer::crowd::Target { objects, scissor: target.scissor });
        }
    }
    let imposters: Vec<_> = crowd
        .imposters
        .iter()
        .filter_map(|imposter| {
            let target = crowd.targets.get(imposter.target)?;
            let mut rows = multiply(&target.camera.model, &skate2_core::imposter_transform(camera_z, imposter.position));
            for (lane, origin) in rows[3].iter_mut().zip(camera.camera) {
                *lane -= origin;
            }
            let texture = target.camera.texture;
            Some(crate::gpu_renderer::crowd::Imposter {
                rows,
                texture: [
                    [texture[0][0], texture[1][0], texture[3][0], 0.0],
                    [texture[0][1], texture[1][1], texture[3][1], 0.0],
                ],
                colours: imposter.colours,
            })
        })
        .collect();
    Ok(renderer.crowd_frame(targets, &imposters, camera, [environment.fog_k1, environment.actor_fog_colour()]))
}

/// `eEntTyp` values of the gameplay entities a NIS can leave out (the scene
/// characters are `eEntTypNISChar`, 0x822; the skater's type comes with
/// the snapshot, as a NIS may borrow it).
const ENTITY_PEDESTRIAN: u32 = 0x222;
const ENTITY_VEHICLE: u32 = 0x422;
const ENTITY_DYNAMIC_OBJECT: u32 = 0x42;

/// A later skater's `SkaterPresEntity` objects and its lighting.
struct PartySkaterObjects {
    // Keep the integration history with the outfit, never a lobby index.
    trousers: trouser_motion::Motion,
    cloth: std::collections::BTreeMap<u64,ChainMotion>,
    chain: ChainMotion,
    sidekick: sidekick::Sidekick,
    palette: skate2_core::character::palette::CharacterPaletteIdentity,
    bindings: Vec<SelectedCharacterGpuBinding>,
    lighting: crate::render_irradiance::SkaterLighting,
}

/// A scene character's GPU objects and its lighting.
struct SceneCharacterObjects {
    palette: skate2_core::character::palette::CharacterPaletteIdentity,
    objects: SceneObjects,
    lighting: crate::render_irradiance::SkaterLighting,
}

/// A `SkaterPresEntity`'s skater material bindings, or a
/// `ColorizedSkaterPresEntity`'s living world or vehicle draws.
enum SceneObjects {
    Skater(Vec<SelectedCharacterGpuBinding>),
    Colorized(crate::pedestrian_render::ColorizedObjects),
    /// A Vehicle recipe's, drawn as dynamic objects.
    Vehicle(crate::vehicle_render::SceneVehicle),
}

impl SceneObjects {
    fn len(&self) -> usize {
        match self {
            Self::Skater(bindings) => bindings.len(),
            Self::Colorized(objects) => objects.len(),
            Self::Vehicle(_) => 0,
        }
    }
}

impl LiveSkatingView {
    /// The later skaters, drawn as the local skater is: each lit at its hips, ghosted and faded
    /// by its own `DoSimRestore`, casting by its own hips and `m_BB`. A skater keeps its objects
    /// and lighting while its palette stays; a new skater or recipe builds new objects.
    fn update_party_skaters(
        &mut self,
        renderer: &GpuRenderer,
        scene: &mut GpuScene,
        prior: Vec<GpuObject>,
        skaters: &[SkaterDraw<'_>],
        simulation_tick: u32,
        camera: &CameraRelativeClip,
    ) -> RenderResult<()> {
        let mut prior = prior.into_iter();
        let mut previous = Vec::with_capacity(self.party.len());
        for objects in self.party.drain(..) {
            let owned: Vec<GpuObject> = prior.by_ref().take(objects.bindings.len()).collect();
            if owned.len() != objects.bindings.len() {
                return Err("party skater object absent".into());
            }
            previous.push((objects, owned));
        }
        scene.peer_phones.resize_with(skaters.len(), || None);
        scene
            .interaction_props
            .resize_with(skaters.len() + 1, || None);
        for (index, (skater, handset)) in skaters.iter().zip(&mut scene.peer_phones).enumerate() {
            let probe = self.map.light_probe_at(skater.hips_position);
            let identity = skater.palette.identity();
            let materials = skater.materials.lock().map_err(|_| "party skater materials lock poisoned")?;
            let (mut objects, owned) = if let Some(at) = previous.iter().position(|(objects, _)| objects.palette == identity) {
                previous.remove(at)
            } else {
                let mut lighting = crate::render_irradiance::SkaterLighting::new(self.map.environment().default_irradiance);
                lighting.update_tick(probe, simulation_tick);
                let (bindings, owned) = selected_character_material::create_objects(
                    renderer, &self.mounts, skater.palette, &materials, camera, skater.ghost,
                    self.map.environment(), self.map.frame_environment(), lighting.coefficients,
                )?.into_iter().unzip();
                (PartySkaterObjects { palette: identity, bindings, lighting, sidekick: Default::default(), trousers: Default::default(), cloth: Default::default(), chain: Default::default() }, owned)
            };
            objects.lighting.update_tick(probe, simulation_tick);
            let fx = skater.effects;
            objects.sidekick.tick(simulation_tick, skater.palette.identity(), skate2_core::ui::components::Component::Sidekick.enabled() && fx.is_some_and(|f| f.phone),
                u16::from(fx.is_some_and(|f| f.tap)), false);
            let phone = objects.sidekick.pose(skater.palette, &self.mounts)?;
            let action = fx.map(|fx| fx.interaction).unwrap_or_default();
            let drink = sidekick::drink(skater.palette, &self.mounts, action)?;
            world_interactions::draw(
                renderer,
                &self.mounts,
                &mut scene.interaction_props[index + 1],
                camera,
                skater.ghost,
                action,
                drink.as_ref().map(|(_, m)| *m),
            )?;
            // The owner sends a complete target pose so joining mid-animation
            // or losing a packet never requires predicting a bail locally.
            let tug = fx.filter(|f| skate2_core::ui::components::Component::PantsDrop.enabled()
                && (f.pants.reach > 0. || f.pants.drop > 0.)
                && has_drop_legs(skater.palette.scene())).map(|f| f.pants).unwrap_or_default();
            let arms = if phone.is_none() && tug.reach > 0. {
                sidekick::tug_pose(skater.palette, tug)?
            } else {
                None
            };
            let palette = phone
                .as_ref()
                .map(|frame| &frame.palette)
                .or_else(|| drink.as_ref().map(|(p, _)| p))
                .or(arms.as_ref())
                .unwrap_or(skater.palette);
            let _ = objects.sidekick.draw(
                renderer,
                handset,
                camera,
                skater.ghost,
                phone.as_ref(),
                false,
            )?;
            let mut injuries = fx.and_then(|f| {
                crate::live_injuries::Frame::new(
                    f.injuries,
                    f.footwear,
                    f.headwear,
                    f.separated,
                    f.spray,
                    f.soft,
                    f.pelvis_legs,
                )
            });
            if let Some(frame) = &mut injuries {
                frame.relative_to(camera.camera);
                for binding in &objects.bindings {
                    let (part, mesh) = binding.part_mesh();
                    frame.observe(&materials.view(palette, part, mesh)?);
                }
            }
            for (binding, mut object) in objects.bindings.iter().zip(owned) {
                let (part, mesh) = binding.part_mesh();
                let slot = &palette.skinning().parts[part];
                let component = &palette.scene().components[slot.component_index];
                let name = &component.name;
                if matches!(name.as_str(), "Pants" | "Leg" | "Sock") {
                    let model = component.models[slot.model_index].asset_id;
                    let motion = if name == "Pants" {
                        trouser_response(&mut objects.trousers, model, simulation_tick,
                            palette, &materials, (part, mesh), true)?
                    } else { None };
                    object.set_trouser_motion(motion, tug.drop);
                    static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                    if *TRACE.get_or_init(|| std::env::var_os("SKATE2_TRACE_SOCKS").is_some())
                        && (tug.reach > 0. || simulation_tick % 60 == 0) {
                        eprintln!("Remote {name} {model:x} tick={simulation_tick} {tug:?} posed={}", arms.is_some());
                    }
                }
                if materials.view(palette,part,mesh)?.ce_motion.is_some() {
                    let rows=palette.mesh_rows(part,mesh)?;
                    let state=objects.cloth.entry(component.models[slot.model_index].asset_id).or_default();
                    object.set_chain_swing(state.advance(simulation_tick,rows.rows));
                } else if name == "Jewellery" {
                    let rows = palette.mesh_rows(part, mesh)?;
                    object.set_chain_swing(objects.chain.advance(simulation_tick, rows.rows));
                }
                let board = matches!(name.as_str(), "SkateBoard" | "SkateTruck" | "SkateWheel");
                let wounds = if let Some(frame) = &mut injuries && !board {
                    Some(frame.for_mesh(&materials.view(palette, part, mesh)?, name))
                } else { None };
                object.set_injuries(wounds);
                let deck = fx.filter(|_| board).map(|f| f.deck).unwrap_or_default();
                if name == "SkateBoard" && simulation_tick % 60 == 0 && deck.wear > 0.
                    && std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
                    eprintln!("Peer deck draw wear={} broken={}", deck.wear, deck.broken);
                }
                object.set_deck_break(deck, camera.camera);
                selected_character_material::update_object(
                    renderer, binding, &mut object, palette, &materials, camera, skater.ghost,
                    self.map.environment(), self.map.frame_environment(), objects.lighting.coefficients,
                )?;
                renderer.set_character_shadow_bounds(&mut object, skater.hips_position, skater.bounds)?;
                scene.objects.push(object);
            }
            self.party.push(objects);
        }
        Ok(())
    }

    /// The NIS scene characters (`SceneCharacterManager`'s renderables),
    /// each lit at its hips (`GetHipsPos`) and casting by its own hips and
    /// `m_BB` (`ShadowView::Cull`); a new set of characters builds new
    /// objects. They take the full opacity and are not ghosted.
    fn update_scene_characters(
        &mut self,
        renderer: &GpuRenderer,
        scene: &mut GpuScene,
        prior: Vec<GpuObject>,
        visual: &SelectedVisualSnapshot<'_>,
        camera: &CameraRelativeClip,
        vehicles: &mut Vec<crate::gpu_renderer::DynamicObjectDraw>,
    ) -> RenderResult<()> {
        let ghost = CharacterGhostState { opacity: 1.0, ghosted: false };
        let identities: Vec<_> = visual.scene_characters.iter().map(|c| c.palette.identity()).collect();
        let retained = identities.len() == self.scene_characters.len()
            && identities.iter().zip(&self.scene_characters).all(|(identity, objects)| *identity == objects.palette);
        if !retained {
            self.scene_characters.clear();
        }
        let mut prior = if retained { prior } else { Vec::new() }.into_iter();
        for (index, (character, identity)) in visual.scene_characters.iter().zip(identities).enumerate() {
            let materials = character.materials;
            let probe = self.map.light_probe_at(character.hips_position);
            let colorized = |irradiance| {
                character.colours.map(|colours| crate::pedestrian_render::ColorizedInputs {
                    colours,
                    irradiance,
                    position: character.hips_position,
                    bounds: character.world_bounds,
                })
            };
            if retained {
                let objects = &mut self.scene_characters[index];
                objects.lighting.update_tick(probe, visual.simulation_tick);
                let coefficients = objects.lighting.coefficients;
                match (&objects.objects, materials, colorized(coefficients)) {
                    (SceneObjects::Skater(bindings), Some(materials), _) => {
                        for binding in bindings {
                            let mut object = prior.next().ok_or("scene character object absent")?;
                            selected_character_material::update_object(
                                renderer, binding, &mut object, character.palette, materials, camera, ghost,
                                self.map.environment(), self.map.frame_environment(), coefficients,
                            )?;
                            renderer.set_character_shadow_bounds(&mut object, character.hips_position, character.world_bounds)?;
                            scene.objects.push(object);
                        }
                    }
                    (SceneObjects::Colorized(objects), None, Some(inputs)) => objects.update(
                        renderer, self.map.environment(), self.map.frame_environment(), character.palette, inputs, camera,
                        &mut prior, &mut scene.objects,
                    )?,
                    (SceneObjects::Vehicle(vehicle), None, Some(inputs)) => vehicle.draws(
                        character.palette, character.root, character.hips_position, inputs.colours, inputs.irradiance,
                        vehicles,
                    )?,
                    _ => return Err("scene character renderable changed kind".into()),
                }
            } else {
                let mut lighting = crate::render_irradiance::SkaterLighting::new(self.map.environment().default_irradiance);
                lighting.update_tick(probe, visual.simulation_tick);
                let objects = match (materials, colorized(lighting.coefficients)) {
                    (Some(materials), _) => {
                        let created = selected_character_material::create_objects(
                            renderer, &self.mounts, character.palette, materials, camera, ghost,
                            self.map.environment(), self.map.frame_environment(), lighting.coefficients,
                        )?;
                        let mut bindings = Vec::new();
                        for (binding, mut object) in created {
                            renderer.set_character_shadow_bounds(&mut object, character.hips_position, character.world_bounds)?;
                            bindings.push(binding);
                            scene.objects.push(object);
                        }
                        SceneObjects::Skater(bindings)
                    }
                    (None, Some(inputs)) if crate::vehicle_render::takes_vehicle_effects(&self.mounts, character.palette)? => {
                        let vehicle = self.vehicles.scene_vehicle(renderer, character.palette, character.local_bounds)?;
                        vehicle.draws(
                            character.palette, character.root, character.hips_position, inputs.colours, inputs.irradiance,
                            vehicles,
                        )?;
                        SceneObjects::Vehicle(vehicle)
                    }
                    (None, Some(inputs)) => SceneObjects::Colorized(crate::pedestrian_render::ColorizedObjects::create(
                        renderer, &self.mounts, self.map.environment(), self.map.frame_environment(), character.palette,
                        inputs, camera, &mut scene.objects,
                    )?),
                    (None, None) => return Err("scene character without materials or colours".into()),
                };
                self.scene_characters.push(SceneCharacterObjects { palette: identity, objects, lighting });
            }
        }
        Ok(())
    }
}

/// `PostFX::VisualFX_Animation` (`0x82847610`) with the Visual Director's fade info, which it
/// takes only without a tazer or Hall of Meat effect and without challenge
/// success or failure info ([`challenge_result`]): the bloom threshold drops by the fade
/// (`0x828485e8`); `m_bloomMultiply` keeps the function's (1, 1, 0, 0)
/// (`0x82847654..0x8284767c`), its x raised by half the threshold's overshoot below zero, at most
/// 0.5 (`0x82848600..0x8284864c`), where the branch without effects writes the vault's fine,
/// medium and coarse intensities; the grades are not written. `SetParameters`' ICE path then
/// replaces the bloom, `m_bloomMultiply` and the grades, so a NIS shows none of it.
fn challenge_fade(postfx: &mut crate::render_postfx::Frame, fade: f32) {
    let threshold = postfx.bloom[0] - fade;
    let fine = if threshold < 0. {
        let half = -threshold * 0.5;
        1. + if half > 0.5 { 0.5 } else { half }
    } else {
        1.
    };
    postfx.bloom = [threshold, postfx.bloom[1], 0., 1., fine];
    postfx.keep_matrices = true;
    postfx.white_fade = fade.clamp(0., 1.);
}

/// `VisualFX_Animation`'s challenge success branch (`0x82847e7c`, `bChallengeSuccessInfo`) or,
/// without it, its failure branch (`0x82848378`, `bChallengeFailedInfo`), ahead of the fade's:
/// the grades (`Blend_FXMatrices`), `m_NISNearDist`, `m_NISFarDist` and the bloom threshold and
/// saturation blend from the normal ones toward the success (or failure) post-fx by
/// `functions_success` (or `function_failure_effect_vs_time`: x 0, 1, 5, 10; y 0, 0, 1, 1) at
/// the info's value, and `m_bloomMultiply` keeps the function's (1, 1, 0, 0). The shipped
/// treatment's values are all 0 (`vd_results`), where both functions are 0, so everything
/// blended stays normal and only the bloom's intensities change.
fn challenge_result(postfx: &mut crate::render_postfx::Frame) {
    postfx.bloom = [postfx.bloom[0], postfx.bloom[1], 0., 1., 1.];
}

/// The NIS's part of `PostFX::SetParameters` (`0x8284bbf0`). The general
/// blocks' `bloomToWhiteValue` lowers the bloom threshold by twice its
/// value (`VisualFX_Animation` `0x82848718`), on the ICE path too.
fn nis_postfx(postfx: &mut crate::render_postfx::Frame, nis: &skate2_core::nis::manager::NisView, planes: [f32; 2]) {
    let white = if skate2_core::hud_theme::current().transition()==0 {nis.bloom_to_white} else {0.};
    let fade = (2. * white).min(1.);
    match nis.ice_postfx {
        Some(ice) => {
            ice_postfx(postfx, &ice, white, planes);
            postfx.white_fade = fade;
        }
        None => {
            postfx.bloom[0] = (-2f32).mul_add(white, postfx.bloom[0]);
            postfx.white_fade = postfx.white_fade.max(fade);
        }
    }
}

/// `SetParameters`' ICE path while `mICEPostfxActive`, from `mICEPostfxData`: it replaces the
/// game bloom with half the ICE threshold, saturation 1, `m_bloomMultiply` four times the ICE
/// intensity and four times `(1 - m_RadialBlur)` times it (`0x8284c104..0x8284c380`), and the
/// ICE fade colour as `g_FinalMult` (`0x8284c1f8..0x8284c260`). `ApplyFX_NEW` builds the near
/// and far grades, both with the near saturation (the far call reads
/// `nisNear.saturateIntensity` at `0x8284c1a0`).
fn ice_postfx(postfx: &mut crate::render_postfx::Frame, ice: &skate2_core::nis::manager::IcePostfx, white: f32, planes: [f32; 2]) {
    postfx.cinematic = true;
    let threshold = (-2f32).mul_add(white, ice.bloom[0] * 0.5);
    postfx.bloom = [threshold, 1., 0., (1. - ice.radial_blur) * ice.bloom[1] * 4., ice.bloom[1] * 4.];
    let [r, g, b, a] = ice.fade;
    let keep = 1. - a;
    postfx.final_mult = [r.mul_add(a, keep), g.mul_add(a, keep), b.mul_add(a, keep), keep];
    let [near, far] = ice.grade;
    let grade = |side: skate2_core::nis::manager::Grade| {
        crate::render_postfx_math::colour_matrix(side.contrast, side.midpoint, near.saturate + 1., [side.brightness; 3], side.colour)
    };
    postfx.ice = Some(crate::render_postfx::IceInputs {
        radial_blur: ice.radial_blur,
        scanline: ice.scanline,
        fisheye: ice.fisheye,
        matrices: [grade(near), grade(far)],
        lerp: [ice.far[1], ice.far[0]],
        tonemap: ice.tonemap,
        planes,
    });
}

/// The original renders one fixed 16:9 target:
/// `ViewCamera::SetPerspectiveMatrixRadians` 0x82840770 hard-codes
/// 1.777..., which the core projection keeps. Any other window shape keeps
/// that whole 16:9 view visible without stretching it: a wider window widens
/// the horizontal field (the vertical field stays the original's), a
/// narrower one widens the vertical field. Only the clip x or y row scales,
/// so depth is untouched and a 16:9 window stays bit-exact.
#[expect(
    clippy::cast_possible_truncation,
    reason = "f32 clip lanes scaled by an f64 aspect ratio"
)]
pub(crate) fn window_clip_from_world(clip_from_world: [f32; 16], (width, height): (u32, u32)) -> [f32; 16] {
    const NATIVE_ASPECT: f64 = 16.0 / 9.0;
    let aspect = f64::from(width.max(1)) / f64::from(height.max(1));
    let (x, y) = if aspect > NATIVE_ASPECT {
        (NATIVE_ASPECT / aspect, 1.0)
    } else {
        (1.0, aspect / NATIVE_ASPECT)
    };
    let mut clip = clip_from_world;
    for column in clip.chunks_exact_mut(4) {
        column[0] = (f64::from(column[0]) * x) as f32;
        column[1] = (f64::from(column[1]) * y) as f32;
    }
    clip
}

#[cfg(test)]
mod tests {
    use super::window_clip_from_world;

    #[test]
    fn a_nis_lowers_the_bloom_threshold_and_takes_the_ice_bloom_and_fade() {
        let frame = crate::render_postfx::Frame {
            bloom: [0.75, 0.3, 1.0, 2.0, 3.0],
            exposure: [0.0; 4],
            cube: 0,
            dt: 0.0,
            updated_at: std::time::Instant::now(),
            cinematic: false, camera_planes: None,
            final_mult: [1.0; 4],
            keep_matrices: false, tazer: false,
            hom: None,
            ice: None,
            fe_online_menu: false,
            luminance_scale: 1.0, city: None, lighting: None,
            white_fade: 0.0,
        };
        let mut nis = skate2_core::nis::manager::NisView { bloom_to_white: 0.25, ..Default::default() };
        let mut game = frame;
        super::nis_postfx(&mut game, &nis, [0.2, 1000.0]);
        assert_eq!(game.bloom, [0.25, 0.3, 1.0, 2.0, 3.0]);
        assert!(!game.cinematic);
        nis.ice_postfx = Some(skate2_core::nis::manager::IcePostfx { bloom: [1.5, 0.5], fade: [1.0, 0.0, 0.0, 0.25], ..Default::default() });
        let mut ice = frame;
        super::nis_postfx(&mut ice, &nis, [0.2, 1000.0]);
        assert!(ice.cinematic);
        assert_eq!(ice.bloom, [0.25, 1.0, 0.0, 2.0, 2.0]);
        assert_eq!(ice.final_mult, [1.0, 0.75, 0.75, 0.75]);
        let inputs = ice.ice.expect("ICE inputs");
        let identity = crate::render_postfx_math::colour_matrix(1.0, 0.5, 1.0, [0.0; 3], [1.0; 3]);
        assert_eq!((inputs.matrices, inputs.lerp, inputs.planes), ([identity; 2], [40.0, 150.0], [0.2, 1000.0]));
        assert_eq!((inputs.radial_blur, inputs.scanline, inputs.fisheye, inputs.tonemap), (0.0, 0.0, 1.0, 0.0));
    }

    #[test]
    fn a_challenge_fade_blooms_the_game_post_fx_and_a_nis_takes_none_of_it() {
        let frame = crate::render_postfx::Frame {
            bloom: [0.75, 0.3, 1.0, 2.0, 3.0],
            exposure: [0.0; 4],
            cube: 0,
            dt: 0.0,
            updated_at: std::time::Instant::now(),
            cinematic: false, camera_planes: None,
            final_mult: [1.0; 4],
            keep_matrices: false, tazer: false,
            hom: None,
            ice: None,
            fe_online_menu: false,
            luminance_scale: 1.0, city: None, lighting: None,
            white_fade: 0.0,
        };
        let mut half = frame;
        super::challenge_fade(&mut half, 0.5);
        assert_eq!(half.bloom, [0.25, 0.3, 0.0, 1.0, 1.0]);
        assert!(half.keep_matrices);
        assert_eq!(half.white_fade, 0.5);
        let mut full = frame;
        super::challenge_fade(&mut full, 1.0);
        assert_eq!(full.bloom, [-0.25, 0.3, 0.0, 1.0, 1.125]);
        let mut deep = frame;
        super::challenge_fade(&mut deep, 3.0);
        assert_eq!(deep.bloom, [-2.25, 0.3, 0.0, 1.0, 1.5]);
        assert_eq!(deep.white_fade, 1.0);
        let nis = skate2_core::nis::manager::NisView {
            ice_postfx: Some(skate2_core::nis::manager::IcePostfx::default()),
            ..Default::default()
        };
        let mut scene = full;
        super::nis_postfx(&mut scene, &nis, [0.2, 1000.0]);
        assert_eq!(scene.bloom, [0.7, 1.0, 0.0, 2.0, 2.0]);
        assert_eq!(scene.white_fade, 0.0, "the ICE path replaces the challenge fade's bloom");
        assert!(scene.cinematic && scene.ice.is_some());
    }

    #[test]
    fn a_photo_take_rolls_the_screen_zooms_the_bloom_and_grades_far_with_the_near_saturation() {
        use skate2_core::nis::manager::{Grade, IcePostfx, NisView};
        let frame = crate::render_postfx::Frame {
            bloom: [0.75, 0.3, 1.0, 2.0, 3.0],
            exposure: [0.0; 4],
            cube: 0,
            dt: 0.0,
            updated_at: std::time::Instant::now(),
            cinematic: false, camera_planes: None,
            final_mult: [1.0; 4],
            keep_matrices: false, tazer: false,
            hom: None,
            ice: None,
            fe_online_menu: false,
            luminance_scale: 1.0, city: None, lighting: None,
            white_fade: 0.0,
        };
        let near = Grade { brightness: 0.0, contrast: 1.0, midpoint: 0.5, saturate: -0.6957, colour: [1.0, 0.57, 0.49] };
        let far = Grade { brightness: 0.1, contrast: 2.5679, midpoint: 0.6602, saturate: 10.0, colour: [1.0, 0.63, 0.2] };
        let ice = IcePostfx { grade: [near, far], radial_blur: 1.0, scanline: 0.25, fisheye: 4.761_904_7, tonemap: 1.5, ..Default::default() };
        let nis = NisView { ice_postfx: Some(ice), ..Default::default() };
        let mut photo = frame;
        super::nis_postfx(&mut photo, &nis, [0.2, 1000.0]);
        // The full radial blur leaves the medium bloom level nothing.
        assert_eq!(photo.bloom[3..], [0.0, 2.0]);
        let inputs = photo.ice.expect("ICE inputs");
        let math = crate::render_postfx_math::colour_matrix;
        assert_eq!(inputs.matrices[0], math(1.0, 0.5, 1.0 - 0.6957, [0.0; 3], near.colour));
        assert_eq!(inputs.matrices[1], math(2.5679, 0.6602, 1.0 - 0.6957, [0.1; 3], far.colour));
        assert_eq!((inputs.radial_blur, inputs.scanline, inputs.fisheye, inputs.tonemap), (1.0, 0.25, 4.761_904_7, 1.5));
    }

    #[test]
    fn widescreen_keeps_pixels_square_and_the_native_frame_visible() {
        let clip = [
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ];
        assert_eq!(window_clip_from_world(clip, (1920, 1080)), clip);
        assert_eq!(window_clip_from_world(clip, (1280, 720)), clip);
        // 21:9 keeps the vertical field and narrows x by (16/9) / (21/9).
        let wide = window_clip_from_world(clip, (2520, 1080));
        assert_eq!(wide[1], clip[1]);
        assert!((wide[0] - clip[0] * 16.0 / 21.0).abs() < 1e-6);
        // 4:3 keeps the horizontal field and narrows y by (4/3) / (16/9).
        let tall = window_clip_from_world(clip, (1024, 768));
        assert_eq!(tall[0], clip[0]);
        assert!((tall[1] - clip[1] * 0.75).abs() < 1e-6);
        assert_eq!(tall[2..4], clip[2..4]);
    }
}

// Stereo signed PCM16 at the gameplay mix rate (48 kHz). See assets/audio/CREDITS.md.
fn deck_crack() -> std::sync::Arc<[f32]> {
    static PCM: std::sync::OnceLock<std::sync::Arc<[f32]>> = std::sync::OnceLock::new();
    PCM.get_or_init(|| {
        include_bytes!("../assets/audio/deck-snap.s16le")
            .chunks_exact(2)
            .map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.)
            .collect()
    }).clone()
}


// A remote recipe may be a fallback skater. Don't hide that outfit if
// the No Pants geometry was unavailable to its renderer.
fn has_drop_legs(scene: &skate2_core::character::CharacterScene) -> bool {
    scene.components.iter().any(|c| c.name == "Leg" && c.models.iter().any(|m|
        matches!(m.asset_id, 0xea16_e87d_e687_cf17 | 0x98cc_67af_fcfd_4e88 | 0x85a7_38ba_7ae9_c3e2)))
        && scene.components.iter().any(|c| c.name == "Pants" && c.models.len() > 1
            && c.models.iter().any(|m| m.asset_id == crate::pants_drop::LINER))
}

// A restored online palette already contains the animated thigh and shin
// transforms. Sample it exactly as for the owner, without streaming springs.
fn trouser_response(
    motion: &mut trouser_motion::Motion,
    model: u64,
    tick: u32,
    palette: &CharacterPalette,
    materials: &CharacterMaterialAdmission,
    (part, mesh): (usize, usize),
    remote: bool,
) -> RenderResult<Option<[f32; 6]>> {
    static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let trace = *TRACE.get_or_init(|| std::env::var_os("SKATE2_TRACE_SOCKS").is_some())
        && tick % 60 == 0 && model != crate::pants_drop::LINER;
    if !skate2_core::ui::components::Component::TrouserMotion.enabled() {
        *motion = Default::default();
        return Ok(None);
    }
    let loose = trouser_motion::loose(model);
    if !loose && !trace {
        return Ok(None);
    }
    let view = materials.view(palette, part, mesh)?;
    let delta = if loose {
        let rows = palette.mesh_rows(part, mesh)?;
        Some(motion.advance(model, tick, rows.rows, view.bone_names, &view.geometry.skin_palette))
    } else { None };
    if trace {
        eprintln!("Garment remote={remote} {model:x} tick={tick} waist={} cuffs={:?} motion={delta:?}",
            view.finish[13][2], &view.finish[6][..2]);
    }
    Ok(delta)
}

#[path = "trouser_motion.rs"]
mod trouser_motion;

// A short damped pendulum in the moving neck frame. Integrate once per
// simulation tick even if a chain has several materials or a replay pauses.
#[derive(Default)]
struct ChainMotion {
    last:Option<(u32,[f32;3])>,
    speed:Option<[f32;3]>,
    offset:[f32;2],
    rate:[f32;2],
}
impl ChainMotion {
    fn advance(&mut self,tick:u32,rows:&[[f32;4]])->[f32;2] {
        if !skate2_core::ui::components::Component::ChainMotion.enabled() {
            *self = Self::default();
            return [0.; 2];
        }
        let [a,b,c,..]=rows else{return [0.;2]};
        let pos=[a,b,c].map(|r|r[3]+r[1]*0.335+r[2]*0.015);
        if !pos.iter().all(|v|v.is_finite()){*self=Self::default();return [0.;2];}
        if self.last.is_some_and(|(t,_)|t==tick){return self.offset;}
        let Some((last,prev))=self.last.replace((tick,pos)) else{return self.offset};
        let steps=tick.saturating_sub(last);
        if steps==0 || steps>8 || (0..3).any(|i|(pos[i]-prev[i]).abs()>1.0+0.4*steps as f32){
            *self=Self{last:Some((tick,pos)),..Self::default()};return self.offset;
        }
        let v=std::array::from_fn(|i|(pos[i]-prev[i])*60./steps as f32);
        let prior=self.speed.replace(v).unwrap_or(v);
        for (i,col) in [0,2].into_iter().enumerate(){
            let len=(a[col]*a[col]+b[col]*b[col]+c[col]*c[col]).sqrt().max(0.001);
            let impulse=(0..3).map(|k|(prior[k]-v[k])*rows[k][col]).sum::<f32>()/len;
            if i==0 {self.rate[i]+=(impulse*0.19).clamp(-0.42,0.42);}
            for _ in 0..steps {
                let down=-b[col]/len;
                let gravity=if i==0 {3.1*down} else {7.4*(down-0.28).max(0.).powi(2)};
                self.rate[i]+=(gravity-51.*self.offset[i]-9.*self.rate[i])/60.;
                let next=self.offset[i]+self.rate[i]/60.;
                self.offset[i]=next.clamp(if i==0{-0.083}else{0.},if i==0{0.083}else{0.122});
                if self.offset[i]!=next {self.rate[i]*=-0.14;}
            }
        }
        if tick%30==0 && std::env::var_os("SKATE2_TRACE_CHAINS").is_some(){eprintln!("Chain motion {tick} {:?} {pos:?}",self.offset);}
        self.offset
    }
}
