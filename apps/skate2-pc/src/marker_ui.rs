//! Live original marker, trick-score and Hall of Meat HUDs. Authored APT
//! timelines, translated screen controllers and completed facts have separate owners.
mod assets;
mod beta_callout;
mod beta_profile;
mod hud_themes;
mod native_hud;
mod clips;
mod score_movie;
mod classic_motion;
mod hom_movie;
mod apt_random;
mod pause_movie;
mod map_movie;
mod jacked_movie;
mod central_movie;
mod minimap_movie;
mod localizer;
mod objective_movie;
mod tutorial_movie;
mod action_overlay_movie;
mod progression_popup;
mod signup_poster_movie;
mod skate101_movie;
mod hom_results_movie;
mod hom_annals_movie;
mod hom_skeleton_movie;
mod photo_select_movie;
mod receipt_movie;
mod subtitle_movie;
mod gestollie_movie;
mod ownthespot_movie;
mod spotfound_movie;
mod killedit_movie;
mod phototreatment_movie;
mod pro_bio_movie;
mod gvr_movie;
mod sanvantv_movie;
mod unlock_overlay_movie;
mod sponsor_overlay_movie;
mod slappys_movie;
mod skate_profile_movie;
mod letterbox;
mod revert_pop;
mod main_movie;
mod extras_movie;
mod dlc_movie;
mod replay_editor_movie;
mod trick_guide_movie;
mod contacts_movie;
mod replay_footage_movie;
mod skate_reel_movie;
mod credits_movie;
mod fmv_tutorial_movie;
mod freeskate_movie;
mod music_player_movie;
mod chyron_movie;
mod party_play_movie;
mod party_play_press_movie;
mod throwdown_results_movie;
mod hud_timer_movie;
mod big_black_timer_movie;
mod hud_throwmes_movie;
mod hud_abd_movie;
mod hud_leaderboard_movie;
mod hud_countdown_movie;
mod hud_dpo_movie;
mod hud_distance_movie;
mod hud_voting_movie;
mod online_eventlog_movie;
mod online_match_movie;
mod lobby_browser_movie;
mod online_hub_movie;
mod online_results_movie;
mod spectator_movie;
mod activity_overlay_movie;
mod activity_signup_movie;
pub(crate) mod online_names;
mod end_challenge_movie;
mod results_list;
mod challenge_failed_movie;
mod challenge_failed_small_movie;
mod end_challenge_small_movie;
mod party_play_change_movie;
mod settings_movie;
mod stick_preview;
mod colour_picker;
mod screen_manager;
mod edit_skater_movie;
mod studio;
pub(crate) mod overhead;
mod studio_pins;
use studio::menus::screens::{self as studio_screens, PageKey};
use crate::gpu_renderer::{
    GpuRenderer, GpuScene, RenderResult,
    marker_ui::{Batch, Textures},
};
use assets::Assets;
use clips::Clip;
pub(crate) use screen_manager::ScreenEvents;
use screen_manager::{Dimmer, Screen, ScreenManager};
use skate2_core::challenge::system::MissionTitle;
use skate2_core::nis::fe_overlays::{
    FIXED_PHOTO_TREATMENT, GVR_GOOFY, GVR_REGULAR, NON_FIXED_PHOTO_TREATMENT, PHOTO_TREATMENT, PRO_BIO_INFO, SAN_VAN_TV,
    LIVE_SPOT_BANNER, SPOT_FOUND, SPOT_KILLED, SPOT_OWNED, ScreenCommand, TUTORIAL_GESTURE_OLLIE,
};
use skate2_core::ui::{
    apt_playback::MovieClock,
    apt_timeline::{IDENTITY, concatenate},
    phonelist::*,
};
use skate2_formats::{
    apt::{Character, GeometryKind, Matrix},
    mount::MountSet,
};
use std::{
    num::NonZeroU32,
    time::{Duration, Instant},
};

/// A `FrontEndState_NIS` overlay screen's movie.
enum NisScreen {
    GestureOllie(gestollie_movie::GestOllieMovie),
    SpotOwned(ownthespot_movie::OwnTheSpotMovie),
    SpotFound(spotfound_movie::SpotFoundMovie),
    KilledIt(killedit_movie::KilledItMovie),
    PhotoTreatment(phototreatment_movie::PhotoTreatmentMovie),
    ProBio(pro_bio_movie::ProBioMovie),
    Gvr(gvr_movie::GvrMovie),
    SanVanTv(sanvantv_movie::SanVanTvMovie),
    /// A template whose movie is not translated.
    Unported,
}

impl NisScreen {
    fn root(&self) -> Option<&Clip> {
        match self {
            Self::GestureOllie(movie) => Some(&movie.root),
            Self::SpotOwned(movie) => Some(&movie.root),
            Self::SpotFound(movie) => Some(&movie.root),
            Self::KilledIt(movie) => Some(&movie.root),
            Self::PhotoTreatment(movie) => Some(&movie.root),
            Self::ProBio(movie) => Some(&movie.root),
            Self::Gvr(movie) => Some(&movie.root),
            Self::SanVanTv(movie) => Some(&movie.root),
            Self::Unported => None,
        }
    }

    fn tick(&mut self, assets: &Assets) -> RenderResult<()> {
        match self {
            Self::GestureOllie(movie) => movie.tick(assets),
            Self::SpotOwned(movie) => movie.tick(assets),
            Self::SpotFound(movie) => movie.tick(assets),
            Self::KilledIt(movie) => movie.tick(assets),
            Self::PhotoTreatment(movie) => movie.tick(assets),
            Self::ProBio(movie) => movie.tick(assets),
            Self::Gvr(movie) => movie.tick(assets),
            Self::SanVanTv(movie) => movie.tick(assets),
            Self::Unported => Ok(()),
        }
    }

    /// The movie's `Audio.PlaySound` requests, for the screens that make any.
    fn sounds(&mut self) -> Option<&mut Vec<&'static str>> {
        match self {
            Self::SpotOwned(movie) => Some(&mut movie.sounds),
            Self::SpotFound(movie) => Some(&mut movie.sounds),
            Self::KilledIt(movie) => Some(&mut movie.sounds),
            Self::PhotoTreatment(movie) => Some(&mut movie.sounds),
            Self::ProBio(movie) => Some(&mut movie.sounds),
            Self::GestureOllie(_) | Self::Gvr(_) | Self::SanVanTv(_) | Self::Unported => None,
        }
    }

    fn set_state(&mut self, assets: &Assets, state: i32, title: &MissionTitle, pro: &[String; 3]) -> RenderResult<()> {
        match self {
            Self::GestureOllie(movie) => movie.set_state(assets, state),
            Self::SpotOwned(movie) => movie.set_state(assets, state),
            Self::SpotFound(movie) => movie.set_state(assets, state, title),
            Self::KilledIt(movie) => movie.set_state(assets, state),
            Self::PhotoTreatment(movie) => movie.set_state(assets, state),
            Self::ProBio(movie) => movie.set_state(assets, state, pro),
            Self::Gvr(movie) => movie.set_state(assets, state),
            Self::SanVanTv(movie) => movie.set_state(assets, state),
            Self::Unported => Ok(()),
        }
    }
}

/// `StringHash64("default")`, the default `worldpainter_fe_location_triggers` key.
const DEFAULT_ZONE: u64 = 0xd7ed_bd36_2d7d_2152;

pub(crate) struct MarkerUi {
    defer_geometry: bool,
    geometry_pending: bool,
    settings: settings_movie::SettingsMovie,
    /// The music player Options pushes (FE state 30).
    music_player: music_player_movie::MusicPlayerMovie,
    /// screenmanager.apt's queues, through which the StartHub's, Options' and the music player's
    /// screens open.
    screens: ScreenManager,
    /// mainmisc.swf's `gDimmer`, which the `mbDimmer` of the state on top drives.
    dimmer: Dimmer,
    main: Option<main_movie::MainMovie>,
    extras: extras_movie::ExtrasMovie,
    /// PC: FE state 25's screen, the linked downloadable content.
    dlc: dlc_movie::DlcMovie,
    replay_editor: replay_editor_movie::ReplayEditorMovie,
    trick_guide:trick_guide_movie::TrickGuideMovie,
    contacts:contacts_movie::ContactsMovie,
    can_show_phone_options:bool,
    trick_guide_letterbox:letterbox::LetterBox,
    replay_footage: replay_footage_movie::FootageMovie,
    skate_reel:[skate_reel_movie::Movie;3],
    fmv: fmv_tutorial_movie::FmvTutorialMovie,
    /// FreeSkateOption's movie on the front end's APT layer.
    freeskate: freeskate_movie::FreeskateMovie,
    /// PartyPlay's movie on the front end's APT layer.
    party_play: party_play_movie::PartyPlayMovie,
    assets: Assets,
    root: Clip,
    score: score_movie::ScoreMovie,
    hom: hom_movie::HomMovie,
    pause: pause_movie::PauseMovie,
    map: map_movie::MapMovie,
    jacked: jacked_movie::JackedMovie,
    central: central_movie::CentralMovie,
    minimap: minimap_movie::MiniMapMovie,
    objective: objective_movie::ObjectiveMovie,
    tutorial: tutorial_movie::TutorialMovie,
    action_overlay: action_overlay_movie::ActionOverlayMovie,
    progression_popup: progression_popup::ProgressionPopup,
    name_popup: progression_popup::ProgressionPopup,
    /// PC: the main menu's Downloadable Content notice.
    dlc_popup: progression_popup::ProgressionPopup,
    /// PC: the main menu's update popup (`skate2_core::ui::update_prompt`).
    update_popup: progression_popup::ProgressionPopup,
    /// The several-challenges popup (FE state 34 over the sign-up HUD).
    sign_up_choice: progression_popup::ProgressionPopup,
    /// The lobby chat's prompt (T, PC port addition), in the cheat code prompt's popup.
    chat_popup: progression_popup::ProgressionPopup,
    signup_poster: signup_poster_movie::SignUpPosterMovie,
    unlock_overlay: unlock_overlay_movie::UnlockOverlayMovie,
    sponsor_overlay: sponsor_overlay_movie::SponsorOverlayMovie,
    slappys: slappys_movie::SlappysMovie,
    /// FE state 45's screen 93, skate.Profile: Career over the StartHub.
    skate_profile: skate_profile_movie::SkateProfileMovie,
    skate101: skate101_movie::Skate101Movie,
    hom_results:hom_results_movie::HomResultsMovie,
    hom_annals:hom_annals_movie::AnnalsMovie,
    photo_select: photo_select_movie::PhotoSelectMovie,
    /// `FrontEndState_Receipt`'s screen 122 over the editor.
    receipt: receipt_movie::ReceiptMovie,
    /// `FrontEndState_PressA`'s screen 64.
    party_play_press: party_play_press_movie::PartyPlayPressMovie,
    /// `FrontEndState_EndChallengeOptions`' screen 47 for a throwdown.
    throwdown_results: throwdown_results_movie::ThrowdownResultsMovie,
    end_challenge: end_challenge_movie::EndChallengeMovie,
    /// `FrontEndState_EndChallengeOptions`' screen 42 for a win without several players.
    end_small: end_challenge_small_movie::EndChallengeSmallMovie,
    /// `FrontEndState_EndChallengeOptions`' screen 44 for a loss with several players.
    failed: challenge_failed_movie::ChallengeFailedMovie,
    /// `FrontEndState_EndChallengeOptions`' screen 45 for a loss without several players.
    failed_small: challenge_failed_small_movie::ChallengeFailedSmallMovie,
    /// APT's `Math.random` stream, which every movie's script shares.
    random: apt_random::AptRandom,
    change_game: party_play_change_movie::PartyPlayChangeMovie,
    /// The turn-based challenges' HUD components: `TimerHUD`, `ThrowDownMessageHUD`, `ABDHUD`,
    /// `LeaderboardHUD`, `CountdownHUD` and `OnlineVotingHUD`.
    timer: hud_timer_movie::TimerMovie,
    big_black_timer:big_black_timer_movie::BigBlackTimerMovie,
    /// `DistanceMeter`'s hud2/huddistance.
    distance: hud_distance_movie::DistanceMovie,
    throwdown_message: hud_throwmes_movie::ThrowDownMessageMovie,
    /// PC port: a linked Skate 3 data folder's 1-Up letter banner (`Assets::skate3_hud`), and
    /// whether its HUD movies' textures await upload.
    skate3_throwdown_message: Option<hud_throwmes_movie::ThrowDownMessageMovie>,
    skate3_hud_textures: bool,
    beta_callout_movie: Option<usize>,
    beta_profile_movie: Option<usize>,
    beta_profile_portrait: Option<u64>,
    beta_callout: Option<(skate2_core::beta_trick_callouts::View, Clip)>,
    abd: hud_abd_movie::AbdMovie,
    leaderboard: hud_leaderboard_movie::LeaderboardMovie,
    dpo: hud_dpo_movie::DpoMovie,
    countdown: hud_countdown_movie::CountdownMovie,
    voting: hud_voting_movie::VotingMovie,
    /// `HUD2_OnlineEventLog`, loaded with the online HUD group while an online game runs.
    online_event_log: online_eventlog_movie::OnlineEventLogMovie,
    online_event_log_open: bool,
    /// The skate.TV overlay while a free skate's Spectate watches another player (PC port addition).
    spectator: spectator_movie::SpectatorMovie,
    /// `FreeskateActivityOverlayHUD` while a freeskate activity is proposed, and FE state 67's
    /// sign-up screen.
    activity_overlay: activity_overlay_movie::ActivityOverlayMovie,
    activity_signup: activity_signup_movie::ActivitySignUpMovie,
    /// `SetOnlineHudsVisible(false)`: the activity overlay hides the event log.
    online_event_log_hidden: bool,
    /// FE states 69 and 68's screens, which replace the Online options.
    online_custom: online_match_movie::OnlineMatchMovie,
    online_freeskate: online_match_movie::OnlineMatchMovie,
    /// The Lobby Browser, in place of the Online options.
    lobby_browser: lobby_browser_movie::LobbyBrowserMovie,
    online_match_intro: bool,
    /// FE state 68 is up in the main menu.
    online_freeskate_open: bool,
    /// The main menu's screens with `sFEStateInfo::mbDimmer`: the name prompts, FE states 68
    /// and 69 and the Lobby Browser on 69's screen.
    menu_dim: bool,
    /// FE state 44's screen, the online hub.
    online_hub: online_hub_movie::OnlineHubMovie,
    /// FE state 68 or 69 is up in the game (`mbDimmer`).
    online_hub_dim: bool,
    /// FE state 8's online display, screen 117.
    online_results: online_results_movie::OnlineResultsMovie,
    subtitle: subtitle_movie::SubtitleMovie,
    /// `FrontEndState_MoviePlayer` (FE state 28) is on the stack: `FEMoviePlayer` drives the
    /// subtitle line and the state's `gFEStateInfo` row hides the HUD.
    movie_open: bool,
    /// main.swf's `gChyron`: the music player's now-playing card.
    chyron: chyron_movie::ChyronMovie,
    /// `FrontEndState_NIS`'s overlay screens by screen manager id; the
    /// screen manager's layer draws them in that (depth) order.
    pub(crate) party_results: bool,
    nis_screens: std::collections::BTreeMap<i32, NisScreen>,
    live_spot_ticks: u32,
    minimap_direction: skate2_core::ui::minimap::Direction,
    minimap_frame: skate2_core::ui::minimap::Frame,
    minimap_icons: Vec<skate2_core::ui::minimap::Icon>,
    studio_bearing: studio_screens::Bearing,
    preview: overhead::Preview,
    studio_radar: bool,
    local_atlas: overhead::LocalAtlas,
    tiles: overhead::Tiles,
    district_sheet: Option<overhead::Layout>,
    flat_since: Option<Instant>,
    minimap_heading: f32,
    district_key: Option<u64>,
    /// `FrontEndManager::mZoneKey` (+0x25E0): the default key from the constructor, then the
    /// location triggers `ReceiveMsg` keeps; kept across games like the front end manager.
    zone_key: u64,
    minimap_enabled: bool,
    /// A free skate game's profile `mHUD` and `mMiniMap`: `StartInGame` shows the HUD by it
    /// (`eHUDVisibilityFlag_GameSettings`, `HudManagerSetVisibleOverride` once toggled) and
    /// `MiniMap::Show` (0x826bcc50) the minimap.
    gameplay_hud_settings: Option<(bool, bool)>,
    /// A profile free skate's challenge HUD for the next update: a teleporter's prompt and popup
    /// (`SelectedLiveSession::take_free_skate_hud`).
    free_skate_hud: Option<skate2_core::FreeSkateHud>,
    /// The teleporter prompt the action overlay shows in a free skate, which an object's prompt
    /// waits behind.
    free_skate_prompt: Option<(i32, skate2_core::challenge::signup_hud::SignUpHudView)>,
    /// What the career's HUD manager bound the free-skate components to.
    hud_binding: skate2_core::challenge::hud::HudBinding,
    editor: edit_skater_movie::EditSkaterMovie,
    editor_view: Option<skate2_core::ui::edit_skater::EditSkaterView>,
    gallery: Option<std::sync::Arc<crate::animated_graphics::Playback>>,
    jacked_request: bool,
    studio_pages: studio_screens::Screens,
    map_facts: MapRenderFacts,
    pause_state: skate2_core::ui::pause_menu::PauseMenuSnapshot,
    hom_hud: skate2_core::ui::hom_scoring::HomScoringHud,
    /// The front end's one spin (`AptIntegration`), which turns every `g3dSpinContainer`
    /// screen: the unlock overlay and the end-of-challenge screens.
    spin: skate2_core::ui::apt_projection::Spin,
    jolt: skate2_core::ui::apt_jolt::HudJolt,
    textures: Textures,
    fps_font: String,
    revert_pop: revert_pop::Tracker,
    attention: hud_themes::Attention,
    session_started: std::time::Instant,
    pub(crate) memory: crate::memory_meter::Meter,
    /// The career's HUD state (objective, sign-up prompt, poster, choice).
    career: Option<skate2_core::CareerHud>,
    hud: PhoneListHud,
    data: PhoneListData,
    /// The game's side of the phone's alerts, as the career last gave it.
    alert_facts: AlertFacts,
    phone_opened: Option<Instant>,
    pub(crate) public_spot: Option<skate2_core::ui::phonelist::PublicSpotPrompt>,
    pub(crate) interaction: skate2_core::world_interactions::View,
    previous: MarkerHudSnapshot,
    /// The movies' `Audio.PlaySound` requests of the frames since `take_sounds`.
    pending_sounds: Vec<&'static str>,
    clock: MovieClock,
    last: Option<Instant>,
    trace: bool,
}
impl MarkerUi {
    pub(crate) fn set_gameplay_hud_settings(&mut self, settings: Option<(bool, bool)>) {
        self.gameplay_hud_settings = settings;
    }
    /// A profile free skate's teleporter prompt and popup, which the next update shows.
    pub(crate) fn set_free_skate_hud(&mut self, hud: Option<skate2_core::FreeSkateHud>) {
        // Screen states an update has not shown yet stay ahead of the newer ones.
        self.free_skate_hud = match (self.free_skate_hud.take(), hud) {
            (Some(mut pending), Some(mut hud)) => {
                pending.signup_screen.append(&mut hud.signup_screen);
                hud.signup_screen = pending.signup_screen;
                Some(hud)
            }
            (_, hud) => hud,
        };
    }
    /// The Stick Settings pages' boxes: the playing controller's sticks as its pad reports them.
    pub(crate) fn set_stick_preview(&mut self, sticks: Option<[i16; 4]>) {
        self.settings.set_stick_preview(sticks);
    }
    pub(crate) fn set_options_menu(&mut self, state: skate2_core::ui::options::Snapshot) -> RenderResult<()> {
        use skate2_core::ui::options::Page;
        let closing = state.page == Page::Hidden && self.settings.state.page != Page::Hidden;
        let pending = self.settings.pending();
        self.settings.update(&self.assets, state, self.main.as_mut().map(|m| &mut m.letterbox))?;
        self.screens.track(Screen::Options, pending, self.settings.pending());
        // ExecutePopState82d672f8: the main menu's Show(true) -> OnGainFocus.
        if closing { if let Some(main)=self.main.as_mut() { main.gain_focus(&self.assets)?; } }
        self.sync_dimmer()?;
        self.collect_sounds();
        Ok(())
    }
    pub(crate) fn set_replay_editor(&mut self,state:Option<&skate2_core::ui::replay_editor::Snapshot>,states:&[u32],
        reel:Option<&skate2_core::ui::skate_reel::Snapshot>)->RenderResult<()> {
        self.memory.editor(state);
        let pending=self.replay_editor.pending();
        let footage=state.and_then(|s|s.footage.as_ref()).or_else(||reel.and_then(|s|s.footage.as_ref()));
        self.replay_editor.update(&self.assets,state.filter(|s|s.footage.is_none()),states)?;
        self.screens.track(Screen::ReplayEditor,pending,self.replay_editor.pending());
        let pending=self.replay_footage.pending();
        let popup=state.filter(|s|s.footage.is_some()).and_then(|s|s.popup.as_ref())
            .or_else(||reel.filter(|s|s.footage.is_some()).and_then(|s|s.popup.as_ref()));
        self.replay_footage.update(&self.assets,footage,popup)?;
        self.screens.track(Screen::ReplayFootage,pending,self.replay_footage.pending());
        self.sync_dimmer()
    }
    pub(crate) fn set_trick_guide(&mut self,state:Option<&skate2_core::ui::trick_guide::Snapshot>)->RenderResult<()> {
        let pending=self.trick_guide.pending();
        self.trick_guide.update(&self.assets,state,&mut self.trick_guide_letterbox)?;
        self.screens.track(Screen::TrickGuide,pending,self.trick_guide.pending());
        Ok(())
    }
    /// FE state 45, skate.Profile: Career over the StartHub: its screen and input.
    pub(crate) fn set_skate_profile(&mut self, state: Option<&skate2_core::ui::skate_profile::View>) -> RenderResult<()> {
        if self.beta_profile_movie.is_some()
            && !self.skate_profile.open()
            && state.is_some_and(|view| view.beta.is_some())
            && let Err(error) = beta_profile::refresh_portrait()
        {
            eprintln!("Beta Skate Profile portrait: {error}");
        }
        let pending = self.skate_profile.pending();
        self.skate_profile.update(&self.assets, state)?;
        self.screens.track(Screen::SkateProfile, pending, self.skate_profile.pending());
        self.sync_dimmer()
    }
    pub(crate) fn update_trick_guide(&mut self,renderer:&GpuRenderer,scene:&mut GpuScene,now:Instant,
        pause:&skate2_core::ui::pause_menu::PauseMenuSnapshot)->RenderResult<()> {
        // StartHub OnEnter8265e4d0 opens a fresh screen after TrickGuide leaves.
        // Retire its previous movie while this separate room owns rendering, so
        // the return produces a new IntroComplete and releases the input gate.
        self.apply_pause(pause,false)?;
        self.dimmer.enable(&self.assets,false)?;
        self.advance_movies(now)?;self.draw(renderer,scene)
    }
    pub(crate) fn set_music_player(&mut self, state: &skate2_core::ui::music_player::Snapshot) -> RenderResult<()> {
        let pending = self.music_player.pending();
        self.music_player.update(&self.assets, state)?;
        self.screens.track(Screen::MusicPlayer, pending, self.music_player.pending());
        self.sync_dimmer()
    }
    /// What the StartHub's, Options' and the music player's screens told their states since the
    /// last call.
    pub(crate) fn take_screen_events(&mut self) -> ScreenEvents {
        ScreenEvents {
            start_hub_intro: self.pause.take_intro_complete(),
            replay_editor_intro: self.replay_editor.take_intro_complete(),
            trick_guide_intro:std::mem::take(&mut self.trick_guide.intro),
            contacts_intro:std::mem::take(&mut self.contacts.intro),
            skate_profile_intro: std::mem::take(&mut self.skate_profile.intro),
            replay_editor_ready: self.replay_editor.take_editor_ready(),
            replay_footage_intro: self.replay_footage.take_intro(),
            skate_reel_intro:std::array::from_fn(|i|self.skate_reel[i].take_intro()),
            options_intro: self.settings.take_intro_complete(),
            music_player_loaded: self.music_player.take_loaded(),
            music_player_intro: self.music_player.take_intro_complete(),
        }
    }
    /// The front-end state on top, then the songs this frame shows on the chyron
    /// (`MusicPlayerManager::Play`'s restarts and the music system's `UpdateChyron`).
    /// `FrontEndManager::OpenOnlineHuds` (the online HUD group, with the event log) while an
    /// online game runs, and the log's `Refresh` (`eASCall_UpdateOnlineEventLog`) when it changed.
    pub(crate) fn update_online_event_log(&mut self, open: bool, log: Option<&skate2_core::online::event_log::EventLogSnapshot>) -> RenderResult<()> {
        if open && !self.online_event_log_open {
            self.online_event_log = online_eventlog_movie::OnlineEventLogMovie::new(&self.assets)?;
        }
        self.online_event_log_open = open;
        if let Some(log) = log.filter(|_| open) {
            self.online_event_log.refresh(&self.assets, log)?;
        }
        Ok(())
    }

    /// The skate.TV overlay naming the player a free skate's Spectate watches, while it does (PC
    /// port addition).
    pub(crate) fn update_online_spectator(&mut self, name: Option<&str>, city_viewer: bool) -> RenderResult<()> {
        self.spectator.update(&self.assets, name, city_viewer)
    }

    /// The freeskate activity overlay while a proposal shows it, with its type's icon loaded; FE
    /// state 67's screen while it is up, with the location's small image; and whether the overlay
    /// hides the event log. Whether the screen's intro completed.
    pub(crate) fn update_online_activities(
        &mut self,
        renderer: &GpuRenderer,
        overlay: Option<&skate2_core::online::activities::OverlayView>,
        sign_up: Option<&skate2_core::online::activities::SignUpView>,
        log_hidden: bool,
    ) -> RenderResult<bool> {
        self.activity_overlay.update(&self.assets, overlay)?;
        if let Some(name) = self.activity_overlay.icon_request.take() {
            let texture = match self.assets.ensure_dpo_icon(&name) {
                Ok((key, loaded)) => {
                    if loaded {
                        self.textures.extend(renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?);
                    }
                    Some(key)
                }
                Err(_) => None,
            };
            self.activity_overlay.set_icon(texture)?;
        }
        self.activity_signup.update(&self.assets, sign_up)?;
        if let Some(image) = self.activity_signup.image_request.take() {
            let texture = match self.assets.ensure_location_texture(&image) {
                Ok((key, loaded)) => {
                    if loaded {
                        self.textures.extend(renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?);
                    }
                    Some(key)
                }
                Err(_) => None,
            };
            self.activity_signup.set_image(texture)?;
        }
        self.online_event_log_hidden = log_hidden;
        Ok(self.activity_signup.take_intro_complete())
    }

    /// The lobby skate HUD's leaderboard ("lobbyhud"): its screen states on the challenge HUD's
    /// leaderboard movie, titled by `Mission.GetTitle()` in lobby skate.
    pub(crate) fn update_online_lobby_hud(&mut self, states: &[(i32, skate2_core::challenge::turn_hud::TurnHudView)],
        title: &skate2_core::challenge::system::MissionTitle,
        members: impl Iterator<Item = skate2_core::challenge::leaderboard_hud::LobbyMember>) -> RenderResult<()> {
        if !states.is_empty() {
            self.leaderboard.members.clear();
            self.leaderboard.members.extend(members);
            self.attention.room(&self.leaderboard.members);
        }
        for (state, view) in states {
            self.leaderboard.set_state(&self.assets, *state, view, title)?;
        }
        Ok(())
    }

    /// `SceneRenderView::Render`'s `DrawName` (0x827d7fe0) for this frame's named skaters, drawn
    /// into the scene after its meshes.
    pub(crate) fn update_online_names(&self, renderer: &GpuRenderer, scene: &mut GpuScene,
        tags: &[online_names::NameTag<'_>], view: &online_names::NameView) -> RenderResult<()> {
        // The online results movie dims the world, but overhead labels have
        // their own draw pass. Clear that pass until the board closes.
        let tags = if self.studio_pages.result.as_ref().is_some_and(|(v,_)| v.online.is_some()) {
            &[][..]
        } else { tags };
        let batches = online_names::batches(&self.assets, tags, view, renderer.dimensions())?;
        scene.online_names = renderer.upload_ui_batches(&self.textures, batches)?;
        Ok(())
    }

    /// `FrontEndManager::Render2D` (0x82633be0) draws the chase arrows while no `HUDManager2`
    /// visibility flag hides the HUD: not in the front-end states that hide it, nor over the trick
    /// guide and the replay screens.
    pub(crate) fn chase_arrows_shown(&self) -> bool {
        !(self.trick_guide.open() || self.replay_editor.open() || self.replay_footage.open()
            || self.hud_hidden() || self.hud_binding.hidden)
    }

    /// `ChaseArrowMan::Render` (0x82631638): each arrow's quad white on the front buffer, which the
    /// window fits as it fits the 3D view, with its texture from the HUD's icons.
    pub(crate) fn update_chase_arrows(&self, renderer: &GpuRenderer, scene: &mut GpuScene,
        quads: &[skate2_core::ui::chase_arrows::Quad]) -> RenderResult<()> {
        let size = renderer.dimensions();
        let mut batches = Vec::new();
        for quad in quads {
            // A texture the pres asset registry lacks draws nothing.
            let Ok(texture) = self.assets.texture(quad.texture) else { continue };
            let vertices = [0, 1, 2, 0, 2, 3].map(|index| {
                let corner = quad.corners[index];
                vertex(IDENTITY, [corner[0], corner[1]], [corner[2], corner[3]], [1.0, 1.0, 1.0, quad.alpha], size, true)
            });
            batches.push(Batch { texture: Some(texture.name.clone()), wrapped: false, vertices: vertices.to_vec() });
        }
        scene.chase_arrows = renderer.upload_ui_batches(&self.textures, batches)?;
        Ok(())
    }

    /// The lobby chat's prompt while it is open (its line with the cursor and the characters
    /// left), or the single player hub's nickname prompt, as the Online options show theirs.
    pub(crate) fn update_online_chat(&mut self, prompt: Option<&skate2_core::online::chat::ChatPrompt>, nickname: Option<&skate2_core::ui::profile_name::Prompt>,
        song: Option<&skate2_core::ui::custom_songs::SongPrompt>) -> RenderResult<()> {
        // The music player's Add Song: its prompts for the song's names, or why a file was not
        // added.
        if let Some(song) = song {
            let (description, buttons) = match &song.field {
                Some((text, cursor)) => {
                    let mut field = text.clone();
                    field.insert((*cursor).min(field.len()), '|');
                    let error = song.error.as_deref().unwrap_or("");
                    (format!("#{}\n\n{field}\n\n{error}", song.message), vec!["#Enter: Confirm".to_owned(), "#Esc: Cancel".to_owned()])
                }
                None => (format!("#{}", song.message), vec!["#Enter: OK".to_owned()]),
            };
            let dialog = ("#Add Song".to_owned(), description, 0);
            return self.chat_popup.update(&self.assets, Some(&dialog), Some(buttons.as_slice()));
        }
        if let Some(prompt) = nickname {
            let mut field = prompt.text.clone();
            field.insert(prompt.cursor, '|');
            let error = prompt.error.as_deref().unwrap_or("");
            let dialog = ("#Online Nickname".to_owned(), format!("#Please enter a nickname for online play:\n\n{field}\n\n{error}"), 0);
            return self.chat_popup.update(&self.assets, Some(&dialog), Some(&["#Enter: Confirm".to_owned(), "#Esc: Cancel".to_owned()]));
        }
        let dialog = prompt.map(|prompt| {
            // Ctrl+A's selection shows the line on the selection's blue, with no cursor.
            let field = if prompt.selected {
                let mark = |unit: u16| char::from_u32(u32::from(unit)).unwrap_or(' ');
                format!("{}{}{}", mark(TEXT_HIGHLIGHT_START), prompt.text, mark(TEXT_HIGHLIGHT_END))
            } else {
                let mut field = prompt.text.clone();
                field.insert(prompt.cursor, '|');
                field
            };
            let limit = skate2_net::protocol::CHAT_CHARACTERS;
            ("#Lobby Chat".to_owned(), format!("#{field}\n\n{}/{limit}", prompt.text.chars().count()), 0)
        });
        self.chat_popup.update(&self.assets, dialog.as_ref(), Some(&["#Enter: Send    Esc: Cancel".to_owned()]))
    }

    /// FE state 44 (the online hub) in the game: its screen and `SetScreenState` calls, the Host
    /// Options screen over it (FE state 68 or 69, dimmed), the popup over them or the game, and
    /// the hub's central messages.
    #[expect(clippy::too_many_arguments, reason = "the hub, its screen calls, the screen over it, the popup and its messages")]
    pub(crate) fn update_online_hub(&mut self, renderer: &GpuRenderer, hub: Option<&skate2_core::ui::online_hub::Snapshot>, opened: bool,
        calls: &[skate2_core::ui::online_hub::ScreenCall], screen: Option<&skate2_core::ui::online_match::Snapshot>,
        popup: Option<&skate2_core::ui::online_hub::Popup>, nickname: &str, central: &[skate2_core::challenge::hud::CentralMessage]) -> RenderResult<()> {
        self.online_hub.update(&self.assets, hub, opened, calls, popup)?;
        let preview = hub.and_then(|h| h.outfit.as_ref());
        if preview != self.online_hub.outfit.as_ref() {
            self.assets.textures.remove("peer_outfit");
            self.textures.remove("peer_outfit");
            if let Some(texture) = preview.and_then(|view| view.texture()) {
                self.textures.extend(renderer.upload_ui_textures(std::iter::once(&texture))?);
                self.assets.textures.insert(texture.name.clone(), texture);
            }
            self.online_hub.outfit = preview.cloned();
        }
        if self.main.is_none() {
            if update_online_match_movies(&mut self.assets, &mut self.textures, renderer, [&mut self.online_custom, &mut self.online_freeskate], screen, nickname)? {
                self.online_match_intro = true;
            }
            self.online_hub_dim = screen.is_some();
            self.sync_dimmer()?;
        }
        for message in central {
            self.central.show_formatted(&self.assets, &message.hal_id, &message.args, message.colour, true)?;
        }
        Ok(())
    }

    /// Whether the online hub's intro completed since the last call.
    pub(crate) fn take_online_hub_intro(&mut self) -> bool {
        self.online_hub.take_intro_complete()
    }

    /// Whether an online matchmaking screen's or the Lobby Browser's intro completed since the
    /// last call.
    pub(crate) fn take_online_match_intro(&mut self) -> bool {
        std::mem::take(&mut self.online_match_intro)
    }

    pub(crate) fn update_chyron(&mut self, state: i32, songs: &[u32]) -> RenderResult<()> {
        self.chyron.enter(&self.assets, state)?;
        for &song in songs {
            self.chyron.display(&self.assets, song)?;
        }
        Ok(())
    }
    /// `StateGameUnload`'s `PopAllHUDStates` and `HUDManager2::ExitToFE` 0x82cee828: every HUD
    /// component unloads with the game's screens, so the next game loads them new
    /// (`HUDManager2::Load`) over a reset HUD state.
    pub(crate) fn exit_to_front_end(&mut self) -> RenderResult<()> {
        let assets = &self.assets;
        self.root = Clip::new(assets, 0, 0)?;
        self.score = score_movie::ScoreMovie::new(assets)?;
        self.hom = hom_movie::HomMovie::new(assets)?;
        self.pause = pause_movie::PauseMovie::new(assets)?;
        self.replay_editor = replay_editor_movie::ReplayEditorMovie::new(assets)?;
        self.trick_guide=trick_guide_movie::TrickGuideMovie::new(assets)?;
        self.contacts=contacts_movie::ContactsMovie::new(assets)?;self.can_show_phone_options=false;
        self.trick_guide_letterbox=letterbox::LetterBox::new(assets)?;
        self.replay_footage = replay_footage_movie::FootageMovie::new(assets)?;
        self.skate_reel = [skate_reel_movie::Movie::new(assets,97)?,skate_reel_movie::Movie::new(assets,98)?,skate_reel_movie::Movie::new(assets,99)?];
        self.map = map_movie::MapMovie::new(assets)?;
        self.jacked = jacked_movie::JackedMovie::new(assets)?;
        self.central = central_movie::CentralMovie::new(assets)?;
        self.minimap = minimap_movie::MiniMapMovie::new(assets)?;
        self.objective = objective_movie::ObjectiveMovie::new(assets)?;
        self.tutorial = tutorial_movie::TutorialMovie::new(assets)?;
        self.action_overlay = action_overlay_movie::ActionOverlayMovie::new(assets)?;
        self.subtitle = subtitle_movie::SubtitleMovie::new(assets)?;
        self.progression_popup = progression_popup::ProgressionPopup::default();
        self.name_popup = progression_popup::ProgressionPopup::default();
        self.dlc_popup = progression_popup::ProgressionPopup::default();
        self.update_popup = progression_popup::ProgressionPopup::default();
        self.sign_up_choice = progression_popup::ProgressionPopup::default();
        self.chat_popup = progression_popup::ProgressionPopup::default();
        self.signup_poster = signup_poster_movie::SignUpPosterMovie::default();
        self.unlock_overlay = unlock_overlay_movie::UnlockOverlayMovie::default();
        self.sponsor_overlay = sponsor_overlay_movie::SponsorOverlayMovie::default();
        self.slappys = slappys_movie::SlappysMovie::default();
        self.skate_profile = skate_profile_movie::SkateProfileMovie::default();
        self.spin = skate2_core::ui::apt_projection::Spin::default();
        self.skate101 = skate101_movie::Skate101Movie::default();
        self.hom_results=hom_results_movie::HomResultsMovie::default();
        self.hom_annals=hom_annals_movie::AnnalsMovie::default();
        self.photo_select = photo_select_movie::PhotoSelectMovie::default();
        self.party_play_press = party_play_press_movie::PartyPlayPressMovie::default();
        self.throwdown_results = throwdown_results_movie::ThrowdownResultsMovie::default();
        self.end_challenge = end_challenge_movie::EndChallengeMovie::default();
        self.end_small = end_challenge_small_movie::EndChallengeSmallMovie::default();
        self.failed = challenge_failed_movie::ChallengeFailedMovie::default();
        self.failed_small = challenge_failed_small_movie::ChallengeFailedSmallMovie::default();
        self.change_game = party_play_change_movie::PartyPlayChangeMovie::default();
        self.timer = hud_timer_movie::TimerMovie::new(assets)?;
        self.big_black_timer=big_black_timer_movie::BigBlackTimerMovie::new(assets)?;
        self.distance = hud_distance_movie::DistanceMovie::new(assets)?;
        self.throwdown_message = hud_throwmes_movie::ThrowDownMessageMovie::new(assets)?;
        self.skate3_throwdown_message = match assets.skate3_hud {
            Some(hud) => Some(hud_throwmes_movie::ThrowDownMessageMovie::skate3(assets, hud.throwdown_message)?),
            None => None,
        };
        self.abd = hud_abd_movie::AbdMovie::new(assets)?;
        self.leaderboard = hud_leaderboard_movie::LeaderboardMovie::new(assets)?;
        self.dpo = hud_dpo_movie::DpoMovie::new(assets)?;
        self.countdown = hud_countdown_movie::CountdownMovie::new(assets)?;
        self.voting = hud_voting_movie::VotingMovie::new(assets)?;
        self.online_event_log = online_eventlog_movie::OnlineEventLogMovie::new(assets)?;
        self.spectator = spectator_movie::SpectatorMovie::new(assets)?;
        self.activity_overlay = activity_overlay_movie::ActivityOverlayMovie::new(assets)?;
        self.activity_signup = activity_signup_movie::ActivitySignUpMovie::default();
        self.online_event_log_hidden = false;
        self.online_custom = online_match_movie::OnlineMatchMovie::new(assets, online_match_movie::CUSTOM)?;
        self.online_freeskate = online_match_movie::OnlineMatchMovie::new(assets, online_match_movie::FREESKATE)?;
        self.lobby_browser = lobby_browser_movie::LobbyBrowserMovie::new(assets)?;
        self.online_freeskate_open = false;
        self.menu_dim = false;
        self.online_hub = online_hub_movie::OnlineHubMovie::new(assets)?;
        self.online_hub_dim = false;
        self.online_results = online_results_movie::OnlineResultsMovie::default();
        self.party_results = false;
        self.nis_screens.clear();
        self.minimap_direction = Default::default();
        self.minimap_frame = Default::default();
        self.minimap_icons.clear();
        self.minimap_heading = 0.;
        self.district_key = None;
        self.minimap_enabled = true;
        self.jacked_request = false;
        self.studio_pages = Default::default();
        self.map_facts = MapRenderFacts { snapshot: Default::default(), locations: Vec::new(), player: None };
        self.pause_state = Default::default();
        self.hom_hud = Default::default();
        self.jolt = Default::default();
        self.career = None;
        self.hud = Default::default();
        self.data = Default::default();
        self.alert_facts = AlertFacts::default();
        self.previous = Default::default();
        Ok(())
    }
    pub(crate) fn close_main_menu(&mut self)->RenderResult<()>{
        let Some(mut main)=self.main.take() else { return Ok(()) };
        self.screens.cancel(Screen::MainMenu);
        self.screens.cancel(Screen::Extras);
        self.screens.cancel(Screen::Dlc);
        for screen in [Screen::OnlineOptions,Screen::SkateReelGeneral,Screen::SkateReelPhoto] {self.screens.cancel(screen);}
        self.pending_sounds.append(&mut main.letterbox.sounds);
        self.pending_sounds.append(&mut self.freeskate.sounds);
        self.freeskate=freeskate_movie::FreeskateMovie::new(&self.assets)?;
        self.party_play=party_play_movie::PartyPlayMovie::new(&self.assets)?;
        self.extras=extras_movie::ExtrasMovie::new(&self.assets)?;
        self.dlc=dlc_movie::DlcMovie::new(&self.assets)?;
        self.skate_reel=[skate_reel_movie::Movie::new(&self.assets,97)?,skate_reel_movie::Movie::new(&self.assets,98)?,skate_reel_movie::Movie::new(&self.assets,99)?];
        Ok(())
    }
    /// The main menu's frame: its intro state and whether FreeSkateOption's and PartyPlay's
    /// intros completed.
    pub(crate) fn update_main_menu(&mut self,renderer:&GpuRenderer,scene:&mut GpuScene,now:Instant,
        frame:&skate2_core::ui::main_menu::Frame,freeskate_states:&[u32],party_play_states:&[u32])->RenderResult<(bool,bool,bool)>{
        self.geometry_pending = false;
        if self.main.is_none(){self.main=Some(main_movie::MainMovie::new(&self.assets)?);}
        self.advance_movies(now)?;
        if frame.skate_reel.as_ref().is_some_and(|s|s.page==skate2_core::ui::skate_reel::Page::General) {
            for path in skate_reel_movie::IMAGES {
                let (key,loaded)=self.assets.ensure_rx2_image(path)?;
                if loaded {self.textures.extend(renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?);}
            }
        }
        if let Some(skate2_core::ui::skate_reel::Page::Photo(slot))=frame.skate_reel.as_ref().map(|s|s.page) {
            let (key,loaded)=self.assets.ensure_replay_photo(slot)?;
            if loaded {self.textures.extend(renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?);}
        }
        self.resolve_footage_textures(renderer)?;
        self.menu_dim=frame.name_prompt.is_some()||frame.nickname_prompt.is_some()||frame.code_prompt.is_some()||frame.online_match.is_some()||frame.lobby_browser.is_some();
        self.sync_dimmer()?;
        let main=self.main.as_mut().expect("main movie created");
        let pending=main.pending();
        main.update(&self.assets,frame.menu_visible,frame.selected,frame.new_profile,frame.play)?;
        self.screens.track(Screen::MainMenu,pending,main.pending());
        let pending=self.extras.pending();
        self.extras.update(&self.assets,frame.extras.as_ref(),&mut main.letterbox)?;
        self.screens.track(Screen::Extras,pending,self.extras.pending());
        let pending=self.dlc.pending();
        self.dlc.update(&self.assets,frame.dlc.as_ref())?;
        self.screens.track(Screen::Dlc,pending,self.dlc.pending());
        // OnMenuSelect (0x82674b58) takes the letterbox away (EnableLetterBox(0)) before
        // GoToCustomFreeSkate pushes FE state 68; the Online options bring it back when entered.
        let freeskate=frame.online_match.as_ref().is_some_and(|screen|screen.freeskate);
        if freeskate&&!self.online_freeskate_open {main.letterbox.enable(&self.assets,false)?;}
        self.online_freeskate_open=freeskate;
        for (reel,screen) in self.skate_reel.iter_mut().zip([Screen::OnlineOptions,Screen::SkateReelGeneral,Screen::SkateReelPhoto]) {
            // Pushing FE state 68 or 69 leaves MainMenuOnlineOptions, whose OnLeave (0x8264b6d0)
            // closes screen 9; popping back enters it again, which opens it anew.
            let state=frame.skate_reel.as_ref().filter(|_|screen!=Screen::OnlineOptions||(frame.online_match.is_none()&&frame.lobby_browser.is_none()));
            let pending=reel.pending();reel.update(&self.assets,state,&mut main.letterbox)?;
            self.screens.track(screen,pending,reel.pending());
        }
        let name_dialog=frame.name_prompt.as_ref().map(|prompt| {
            let mut field=prompt.text.clone();field.insert(prompt.cursor,'|');
            let error=prompt.error.as_deref().unwrap_or("");
            ("ID_KEYBOARD_PROFILE_NAME_HEADER".to_owned(),
                format!("#It looks like you are on a fresh save, please enter a name for your skater:\n\n{field}\n\n{error}"),0)
        }).or_else(|| frame.nickname_prompt.as_ref().map(|prompt| {
            let mut field=prompt.text.clone();field.insert(prompt.cursor,'|');
            let error=prompt.error.as_deref().unwrap_or("");
            ("#Online Nickname".to_owned(),
                format!("#Please enter a nickname for online play:\n\n{field}\n\n{error}"),0)
        })).or_else(|| frame.code_prompt.as_ref().map(|prompt| {
            let mut field=prompt.text.clone();field.insert(prompt.cursor,'|');
            let error=prompt.error.as_deref().unwrap_or("");
            ("#Join By Code".to_owned(),
                format!("#Enter the 6 digit lobby code a friend gave you:\n\n{field}\n\n{error}"),0)
        }));
        let name_buttons:Vec<String>=if frame.name_prompt.is_none()&&(frame.nickname_prompt.is_some()||frame.code_prompt.is_some()) {
            vec!["#Enter: Confirm".into(),"#Esc: Cancel".into()]
        } else {vec!["#Enter: Confirm".into()]};
        self.name_popup.update(&self.assets,name_dialog.as_ref(),Some(&name_buttons))?;
        let dlc_popup=dlc_movie::DlcMovie::popup(frame.dlc.as_ref());
        self.dlc_popup.update(&self.assets,dlc_popup.as_ref().map(|(dialog,_)|dialog),dlc_popup.as_ref().map(|(_,options)|options.as_slice()))?;
        // PC: the changelog's body scrolls; the update's other popups are sk8popup's own.
        match frame.update_prompt.as_ref() {
            Some(prompt@skate2_core::ui::update_prompt::UpdatePrompt::Changelog(changelog)) =>
                self.update_popup.show_scrolling(&self.assets,prompt.dialog(),changelog.scroll)?,
            prompt => self.update_popup.show(&self.assets,prompt.map(skate2_core::ui::update_prompt::UpdatePrompt::dialog))?,
        }
        self.freeskate.update(&self.assets,frame.freeskate.as_ref(),freeskate_states,&mut main.letterbox)?;
        // LoadRX2Texture: the location's large image, once the screen asks for it.
        let image=match frame.party_play.as_ref().and_then(|party_play|party_play.image.as_deref()) {
            Some(image)=>match self.assets.ensure_location_texture(image) {
                Ok((key,loaded))=>{
                    if loaded {
                        let uploaded=renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?;
                        self.textures.extend(uploaded);
                    }
                    Some(key)
                }
                Err(_)=>None,
            },
            None=>None,
        };
        self.party_play.update(&self.assets,frame.party_play.as_ref(),party_play_states,&mut main.letterbox,image.as_deref())?;
        if update_online_match_movies(&mut self.assets,&mut self.textures,renderer,[&mut self.online_custom,&mut self.online_freeskate],
            frame.online_match.as_ref(),&frame.online_nickname)? {self.online_match_intro=true;}
        if update_lobby_browser_movie(&mut self.assets,&mut self.textures,renderer,&mut self.lobby_browser,frame.lobby_browser.as_ref())? {
            self.online_match_intro=true;
        }
        let intro=main.intro_complete;
        let freeskate_intro=self.freeskate.take_intro_complete();
        let party_play_intro=self.party_play.take_intro_complete();
        let mut batches=Vec::new();
        let studio = skate2_core::hud_theme::current().menus();
        let settings_studio = studio && self.settings.on_stack() && !self.settings.state.music_player;
        let main_studio = studio && frame.menu_visible && !self.settings.on_stack();
        // Options' push keeps the main menu (mbKeepPrevious) hidden: ExecutePushState's Show(false)
        // hides its screen, the pop's Show(true) shows it at once under Options' outro.
        if !self.settings.on_stack() {
            // ReadyScreen assigns increasing depths. A new main menu on Back
            // draws above the departing Extras screen, just as Extras draws
            // above the old main menu when entering it.
            let mut menus=[(Screen::MainMenu,&main.root),(Screen::Extras,&self.extras.root),(Screen::OnlineOptions,&self.skate_reel[0].root)];
            menus.sort_by(|(a,_),(b,_)|if self.screens.over(*a,*b) {std::cmp::Ordering::Greater} else if self.screens.over(*b,*a) {std::cmp::Ordering::Less} else {std::cmp::Ordering::Equal});
            for (_,clip) in menus {
                if studio {continue;}
                flatten_projected(&self.assets,clip,IDENTITY,Colour::default(),(1280,720),&mut batches,true,None)?;
            }
            if !studio {
            flatten_projected(&self.assets,&self.freeskate.root,IDENTITY,Colour::default(),(1280,720),&mut batches,true,None)?;
            flatten_projected(&self.assets,&self.party_play.root,IDENTITY,Colour::default(),(1280,720),&mut batches,true,None)?;
            }
        }
        let clip=crate::gpu_renderer::CameraRelativeClip::new(
            &crate::live_skating_view::window_clip_from_world(frame.clip,renderer.dimensions()),
            [frame.camera[12],frame.camera[13],frame.camera[14]]);
        // Render3D8262a550 draws the APT quad, then the secondary texture's at alpha .7.
        let tint=f32::from_bits(0x3f34fdf4);
        let quad=world_quad(&clip,&frame.wall,frame.scale,[tint,tint,tint,1.]);
        let secondary=match frame.freeskate.as_ref().and_then(|freeskate|freeskate.image.as_deref()) {
            Some(image)=>{
                let (key,loaded)=self.assets.ensure_location_texture(image)?;
                if loaded {
                    let uploaded=renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?;
                    self.textures.extend(uploaded);
                }
                let (wall,scale)=&frame.secondary;
                Some((key,world_quad(&clip,wall,*scale,[tint,tint,tint,f32::from_bits(0x3f333333)])))
            }
            None=>None,
        };
        let preview = secondary.as_ref().map(|(key,_)| key.clone()).or(image);
        renderer.update_world_ui(scene,&self.textures,batches,quad,if studio {None} else {secondary})?;
        // The dimmer (mainmisc.swf's _level8) under Options in main.swf's gScreenManager (depth 12),
        // then gLetterBox (14) and gChyron (15). The DLC screen's template entry (0x82fdb3f8) is
        // placement 0 as Options' is, not the wall's 1.
        self.assets.package_motion.begin(renderer.dimensions());
        let mut overlay=Vec::new();
        if self.movie_open {
            // main.swf's gSubtitle precedes loaded screen layers.
            flatten_projected(&self.assets,&self.subtitle.root,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
        }
        // SkateLighting hides the running dimmer movie while showing the live preview.
        if !studio && self.settings.state.page == skate2_core::ui::options::Page::Hdr {
            overlay.push(calibration_panel(renderer.dimensions()));
        } else if !studio && !self.settings.state.page.lighting_preview() {
            flatten_projected(&self.assets,&self.dimmer.clip,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
        }
        if main_studio {
            studio::menus::main(&self.assets,renderer.dimensions(),&mut overlay,frame)?;
        }
        let online_list=frame.online_match.is_some() || frame.lobby_browser.is_some();
        let original_online=!studio || skate2_core::hud_theme::current().online_style()==2;
        if studio && !self.settings.on_stack() && !main_studio && !(online_list && original_online) {
            let mut render=||studio::menus::front(&self.assets,renderer.dimensions(),&mut overlay,frame,self.party_play.step,preview.as_deref());
            if online_list {skate2_core::hud_theme::with_online_panel(render)?;} else {(render)()?;}
        }
        if settings_studio {
            studio::menus::settings(&self.assets,renderer.dimensions(),&mut overlay,&self.settings.state,self.settings.stick_raw)?;
        }
        self.assets.package_motion.finish(&self.assets,&mut overlay);
        for clip in [(!studio).then_some(&self.settings.root),(!studio).then_some(&self.dlc.root)].into_iter().flatten() {
            flatten_projected(&self.assets,clip,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
        }
        let mut reel_screens=[(Screen::SkateReelGeneral,&self.skate_reel[1].root,&self.skate_reel[1].popup),
            (Screen::ReplayFootage,&self.replay_footage.root,&self.replay_footage.popup),
            (Screen::SkateReelPhoto,&self.skate_reel[2].root,&self.skate_reel[2].popup)];
        reel_screens.sort_by(|(a,_,_),(b,_,_)|if self.screens.over(*a,*b) {std::cmp::Ordering::Greater} else if self.screens.over(*b,*a) {std::cmp::Ordering::Less} else {std::cmp::Ordering::Equal});
        for (screen,root,popup) in reel_screens {
            if !studio || screen==Screen::SkateReelPhoto {
            flatten_projected(&self.assets,root,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
            }
            if let Some(popup)=&popup.popup {flatten_projected(&self.assets,popup,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;}
        }
        for clip in [original_online.then_some(&self.online_custom.root),original_online.then_some(&self.online_freeskate.root),original_online.then_some(&self.lobby_browser.root)].into_iter().flatten() {
            flatten_projected(&self.assets,clip,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
        }
        if let Some(popup)=&self.lobby_browser.popup.popup {
            flatten_projected(&self.assets,popup,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
        }
        if let Some(popup)=&self.skate_reel[0].popup.popup {flatten_projected(&self.assets,popup,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;}
        // The main menu keeps its original APT placement, including the button bar.
        let mut main_mask=MaskDepth::default();
        main_mask.frontend=true;
        if !studio
            || frame.skate_reel.as_ref().is_some_and(|s|matches!(s.page,skate2_core::ui::skate_reel::Page::Photo(_))) {
            flatten_masked(&self.assets,&main.letterbox.clip,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None,&mut main_mask)?;
        }
        flatten_projected(&self.assets,&self.extras.credits.root,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
        if let Some(tutorial) = &self.fmv.tutorial {
            flatten_projected(&self.assets,tutorial,fmv_tutorial_movie::PLACEMENT,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
        }
        if let Some(popup) = &self.extras.popup.popup {
            flatten_projected(&self.assets,popup,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
        }
        if let Some(popup) = &self.name_popup.popup {
            flatten_projected(&self.assets,popup,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
        }
        if let Some(popup) = &self.dlc_popup.popup {
            flatten_projected(&self.assets,popup,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
        }
        if let Some(popup) = &self.update_popup.popup {
            flatten_projected(&self.assets,popup,IDENTITY,Colour::default(),renderer.dimensions(),&mut overlay,true,None)?;
        }
        if let Some(bits) = frame.skate_reel.as_ref().filter(|s| s.popup.is_none()).and_then(|s| s.name_picker) {
            studio::name_picker(&self.assets, &self.assets.fonts[&self.fps_font], renderer.dimensions(),
                &mut overlay, bits, &frame.online_nickname);
        }
        if settings_studio {
            if self.settings.state.page.theme()
                && !self.textures.contains_key(overhead::IMAGE)
                && let Some(texture)=overhead::ready() {
                self.textures.extend(renderer.upload_ui_textures(std::iter::once(texture))?);
            }
            let start=overlay.len();
            self.theme_preview(renderer.dimensions(),&mut overlay)?;
            crate::gpu_renderer::marker_ui::scale_group(&mut overlay[..start]);
            crate::gpu_renderer::marker_ui::scale_group(&mut overlay[start..]);
            self.draw_workspace(renderer.dimensions(),&mut overlay)?;
            scene.marker_ui=renderer.upload_ui_batches(&self.textures,overlay)?;
        } else {
            renderer.update_marker_ui(scene,&self.textures,overlay)?;
        }
        self.finish_frame(renderer,scene)?;
        Ok((intro,freeskate_intro,party_play_intro))
    }
    pub fn take_extras_events(&mut self) -> (bool, bool, bool) { self.extras.take_events() }
    /// The Downloadable Content screen's `IntroComplete` since the last call.
    pub fn take_dlc_intro(&mut self) -> bool { self.dlc.take_intro() }
    /// PC: the changelog popup's last starting line, from its layout, while it shows.
    pub fn changelog_scroll_limit(&self) -> Option<usize> { self.update_popup.scroll_limit }
    /// The mounted downloadable content's strings join the screens' (the game's own first).
    pub fn add_dlc_strings(&mut self, mounts: &MountSet) { self.assets.add_dlc_strings(mounts); }
    pub fn take_jacked_request(&mut self)->bool{std::mem::take(&mut self.jacked_request)}
    /// The sign-up poster screen's `IntroComplete` since the last call.
    pub fn take_poster_intro_complete(&mut self) -> bool {
        self.signup_poster.take_intro_complete()
    }
    /// The unlock overlay screen's `IntroComplete` since the last call.
    pub fn take_unlock_intro_complete(&mut self) -> bool {
        self.unlock_overlay.take_intro_complete()
    }
    /// The unlock overlay's `Cash_SetCashAnimDone` since the last call.
    pub fn take_cash_anim_done(&mut self) -> bool {
        self.unlock_overlay.take_cash_anim_done()
    }
    /// Slappy's blog's top screen's `IntroComplete` since the last call.
    pub fn take_slappys_intro_complete(&mut self) -> bool {
        self.slappys.take_intro_complete()
    }
    /// The sponsor overlay screen's `IntroComplete` and `OutroComplete` since the last call.
    pub fn take_sponsor_screen(&mut self) -> (bool, bool) {
        self.sponsor_overlay.take_screen()
    }
    /// The Skate 101 screen's `IntroComplete` since the last call.
    pub fn take_skate101_intro_complete(&mut self) -> bool {
        self.skate101.take_intro_complete()
    }
    /// The change-game screen's `IntroComplete` since the last call.
    pub fn take_change_game_intro(&mut self) -> bool {
        self.change_game.take_intro_complete()
    }
    /// The end-of-challenge screen's `IntroComplete` and `OutroComplete` since the last call.
    pub fn take_end_options_screen(&mut self) -> (bool, bool) {
        let intro = self.throwdown_results.take_intro_complete()
            | self.online_results.take_intro_complete()
            | self.end_challenge.take_intro_complete()
            | self.end_small.take_intro_complete()
            | self.failed.take_intro_complete()
            | self.failed_small.take_intro_complete();
        let outro = self.throwdown_results.take_outro_complete()
            | self.online_results.take_outro_complete()
            | self.end_challenge.take_outro_complete()
            | self.end_small.take_outro_complete()
            | self.failed.take_outro_complete()
            | self.failed_small.take_outro_complete();
        (intro, outro)
    }
    /// The `Audio.PlaySound` arguments the movies produced since the last call.
    pub(crate) fn take_sounds(&mut self) -> Vec<skate2_core::ui::FeSoundRequest> {
        let mut sounds:Vec<_>=std::mem::take(&mut self.pending_sounds).into_iter().map(skate2_core::ui::FeSoundRequest::Play).collect();
        sounds.append(&mut self.hom_results.sounds);
        sounds.extend(std::mem::take(&mut self.hom_annals.sounds).into_iter().map(skate2_core::ui::FeSoundRequest::Play));sounds
    }
    pub fn take_hom_annals_intro_complete(&mut self)->bool {std::mem::take(&mut self.hom_annals.ready)}
    pub fn take_hom_results_intro_complete(&mut self)->bool {std::mem::take(&mut self.hom_results.ready)}
    /// Moves the requests out of the movies, which clear their lists on their next update.
    /// Frames can outnumber the ticks that take them.
    fn collect_sounds(&mut self) {
        let sounds = &mut self.pending_sounds;
        for list in [&mut self.score.sounds, &mut self.hom.sounds, &mut self.pause.sounds, &mut self.map.sounds,
            &mut self.central.sounds, &mut self.minimap.sounds, &mut self.objective.sounds, &mut self.editor.sounds,
            &mut self.dimmer.sounds, &mut self.settings.letterbox.sounds, &mut self.freeskate.sounds,
            &mut self.throwdown_message.sounds, &mut self.abd.sounds,
            &mut self.countdown.sounds, &mut self.sponsor_overlay.sounds, &mut self.slappys.sounds,
            &mut self.replay_footage.sounds,&mut self.trick_guide_letterbox.sounds] {
            sounds.append(list);
        }
        if let Some(main) = self.main.as_mut() {
            sounds.append(&mut main.letterbox.sounds);
        }
        if let Some(movie) = self.skate3_throwdown_message.as_mut() {
            sounds.append(&mut movie.sounds);
        }
        for reel in &mut self.skate_reel {sounds.append(&mut reel.sounds);}
        for list in self.nis_screens.values_mut().filter_map(NisScreen::sounds) {
            sounds.append(list);
        }
    }
    /// Keep spike logging active even while the Sidekick is closed.
    fn finish_frame(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene) -> RenderResult<()> {
        scene.preview_cover=self.preview_cover();
        self.collect_sounds();
        self.memory.sample(renderer);
        Ok(())
    }
    pub fn load(mounts: &MountSet, renderer: &GpuRenderer) -> RenderResult<Self> {
        let mut assets = Assets::load(mounts)?;
        let beta_callout_movie = assets.load_beta_callout()
            .inspect_err(|error| eprintln!("Beta Trick Callouts HUD: {error}")).ok().flatten();
        let beta_profile_movie = beta_profile::load(&mut assets)
            .inspect_err(|error| eprintln!("Beta Skate Profile: {error}")).ok().flatten();
        let root = Clip::new(&assets, 0, 0)?;
        let mut score = score_movie::ScoreMovie::new(&assets)?;
        let hom = hom_movie::HomMovie::new(&assets)?;
        let pause = pause_movie::PauseMovie::new(&assets)?;
        let settings = settings_movie::SettingsMovie::new(&assets)?;
        let map = map_movie::MapMovie::new(&assets)?;
        let jacked = jacked_movie::JackedMovie::new(&assets)?;
        let central = central_movie::CentralMovie::new(&assets)?;
        let minimap = minimap_movie::MiniMapMovie::new(&assets)?;
        let objective = objective_movie::ObjectiveMovie::new(&assets)?;
        let tutorial = tutorial_movie::TutorialMovie::new(&assets)?;
        let action_overlay = action_overlay_movie::ActionOverlayMovie::new(&assets)?;
        let editor = edit_skater_movie::EditSkaterMovie::new(&assets)?;
        let subtitle = subtitle_movie::SubtitleMovie::new(&assets)?;
        let chyron = chyron_movie::ChyronMovie::new(&assets)?;
        let timer = hud_timer_movie::TimerMovie::new(&assets)?;
        let big_black_timer=big_black_timer_movie::BigBlackTimerMovie::new(&assets)?;
        let distance = hud_distance_movie::DistanceMovie::new(&assets)?;
        let throwdown_message = hud_throwmes_movie::ThrowDownMessageMovie::new(&assets)?;
        let abd = hud_abd_movie::AbdMovie::new(&assets)?;
        let leaderboard = hud_leaderboard_movie::LeaderboardMovie::new(&assets)?;
        let countdown = hud_countdown_movie::CountdownMovie::new(&assets)?;
        let dpo = hud_dpo_movie::DpoMovie::new(&assets)?;
        let voting = hud_voting_movie::VotingMovie::new(&assets)?;
        let online_event_log = online_eventlog_movie::OnlineEventLogMovie::new(&assets)?;
        let spectator = spectator_movie::SpectatorMovie::new(&assets)?;
        let activity_overlay = activity_overlay_movie::ActivityOverlayMovie::new(&assets)?;
        let online_custom = online_match_movie::OnlineMatchMovie::new(&assets, online_match_movie::CUSTOM)?;
        let online_freeskate = online_match_movie::OnlineMatchMovie::new(&assets, online_match_movie::FREESKATE)?;
        let lobby_browser = lobby_browser_movie::LobbyBrowserMovie::new(&assets)?;
        let online_hub = online_hub_movie::OnlineHubMovie::new(&assets)?;
        let label = score.root.named(&["mcTrickAnim0", "mcTrickName", "mcText", "labelText"])?;
        let Character::Text(text) = label.definition(&assets)? else {
            return Err("trick name is not text".into());
        };
        let Some(Character::Font { name, .. }) = &assets.movies[label.asset].movie.characters[text.font_id as usize] else {
            return Err("trick name font absent".into());
        };
        let fps_font = name.clone();
        studio_screens::register_artwork(&mut assets)?;
        studio_pins::register(&mut assets);
        let textures = renderer.upload_ui_textures(assets.textures.values())?;
        Ok(Self {
            defer_geometry: false,
            geometry_pending: false,
            settings,
            music_player: music_player_movie::MusicPlayerMovie::new(&assets)?,
            screens: ScreenManager::default(),
            dimmer: Dimmer::new(&assets)?,
            main:None,
            extras: extras_movie::ExtrasMovie::new(&assets)?,
            dlc: dlc_movie::DlcMovie::new(&assets)?,
            replay_editor: replay_editor_movie::ReplayEditorMovie::new(&assets)?,
            trick_guide:trick_guide_movie::TrickGuideMovie::new(&assets)?,
            contacts:contacts_movie::ContactsMovie::new(&assets)?,can_show_phone_options:false,
            trick_guide_letterbox:letterbox::LetterBox::new(&assets)?,
            replay_footage: replay_footage_movie::FootageMovie::new(&assets)?,
            skate_reel:[skate_reel_movie::Movie::new(&assets,97)?,skate_reel_movie::Movie::new(&assets,98)?,skate_reel_movie::Movie::new(&assets,99)?],
            fmv: Default::default(),
            freeskate: freeskate_movie::FreeskateMovie::new(&assets)?,
            party_play: party_play_movie::PartyPlayMovie::new(&assets)?,
            assets,
            root,
            score,
            hom,
            pause,
            map,
            jacked,
            central,
            minimap,
            objective,
            tutorial,
            action_overlay,
            progression_popup: progression_popup::ProgressionPopup::default(),
            name_popup: progression_popup::ProgressionPopup::default(),
            dlc_popup: progression_popup::ProgressionPopup::default(),
            update_popup: progression_popup::ProgressionPopup::default(),
            sign_up_choice: progression_popup::ProgressionPopup::default(),
            chat_popup: progression_popup::ProgressionPopup::default(),
            signup_poster: signup_poster_movie::SignUpPosterMovie::default(),
            unlock_overlay: unlock_overlay_movie::UnlockOverlayMovie::default(),
            sponsor_overlay: sponsor_overlay_movie::SponsorOverlayMovie::default(),
            slappys: slappys_movie::SlappysMovie::default(),
            skate_profile: skate_profile_movie::SkateProfileMovie::default(),
            skate101: skate101_movie::Skate101Movie::default(),
            hom_results:hom_results_movie::HomResultsMovie::default(),
            hom_annals:hom_annals_movie::AnnalsMovie::default(),
            photo_select: photo_select_movie::PhotoSelectMovie::default(),
            receipt: receipt_movie::ReceiptMovie::default(),
            party_play_press: party_play_press_movie::PartyPlayPressMovie::default(),
            throwdown_results: throwdown_results_movie::ThrowdownResultsMovie::default(),
            end_challenge: end_challenge_movie::EndChallengeMovie::default(),
            end_small: end_challenge_small_movie::EndChallengeSmallMovie::default(),
            failed: challenge_failed_movie::ChallengeFailedMovie::default(),
            failed_small: challenge_failed_small_movie::ChallengeFailedSmallMovie::default(),
            random: apt_random::AptRandom::new(),
            change_game: party_play_change_movie::PartyPlayChangeMovie::default(),
            timer,
            big_black_timer,
            distance,
            throwdown_message,
            skate3_throwdown_message: None,
            skate3_hud_textures: false,
            beta_callout_movie,
            beta_callout: None,
            beta_profile_movie,
            beta_profile_portrait: None,
            abd,
            leaderboard,
            dpo,
            countdown,
            voting,
            online_event_log,
            online_event_log_open: false,
            spectator,
            activity_overlay,
            activity_signup: activity_signup_movie::ActivitySignUpMovie::default(),
            online_event_log_hidden: false,
            online_custom,
            online_freeskate,
            lobby_browser,
            online_match_intro: false,
            online_freeskate_open: false,
            menu_dim: false,
            online_hub,
            online_hub_dim: false,
            online_results: online_results_movie::OnlineResultsMovie::default(),
            subtitle,
            movie_open: false,
            chyron,
            party_results: false,
            nis_screens: std::collections::BTreeMap::new(),
            live_spot_ticks: 0,
            minimap_direction: Default::default(),
            minimap_frame: Default::default(),
            minimap_icons: Vec::new(),
            studio_bearing: Default::default(),
            preview: Default::default(), studio_radar: false, local_atlas:Default::default(),tiles:Default::default(),district_sheet:None,flat_since:None,
            minimap_heading: 0.,
            district_key: None,
            zone_key: DEFAULT_ZONE,
            minimap_enabled: true,
            gameplay_hud_settings: None,
            free_skate_hud: None,
            free_skate_prompt: None,
            hud_binding: Default::default(),
            editor,
            editor_view: None,
            gallery: None,
            jacked_request:false,
            studio_pages: Default::default(),
            map_facts: MapRenderFacts { snapshot: Default::default(), locations: Vec::new(), player: None },
            pause_state: Default::default(),
            hom_hud: Default::default(),
            spin: Default::default(),
            jolt: Default::default(),
            textures,
            fps_font,
            revert_pop: Default::default(),
            attention: hud_themes::Attention::default(),
            session_started: std::time::Instant::now(),
            memory: Default::default(),
            career: None,
            hud: Default::default(),
            data: Default::default(),
            alert_facts: AlertFacts::default(),
            phone_opened: None,
            public_spot: None,
            interaction: Default::default(),
            previous: Default::default(),
            pending_sounds: Vec::new(),
            clock: Default::default(),
            last: None,
            trace: std::env::var("SKATE2_TRACE_MARKER_UI").is_ok_and(|v| v == "1"),
        })
    }
    pub fn update(
        &mut self,
        renderer: &GpuRenderer,
        scene: &mut GpuScene,
        now: Instant,
        facts: MarkerHudSnapshot,
        scoring: &[skate2_core::ui::trick_backend::PhysicsFrame],
        scoring_tuning: skate2_core::ui::trick_display::DisplayTuning,
        pause: &skate2_core::ui::pause_menu::PauseMenuSnapshot,
        map: &skate2_core::ui::map_menu::MapMenuSnapshot,
        locations: &[skate2_core::ui::map_menu::MapLocation],
        player_pose: Option<([f32; 2], [f32; 2])>,
        minimap_frame: &skate2_core::ui::minimap::Frame,
        minimap_icons: &[skate2_core::ui::minimap::Icon],
        world:Option<String>, mounts:&std::sync::Arc<skate2_formats::mount::MountSet>,fatal:bool,
        clip_from_world: &[f32;16],
        career: Option<&skate2_core::CareerHud>,
    ) -> RenderResult<()> {
        self.editor_view = None;
        self.advance_movies(now)?;
        self.objective.sounds.clear();
        scene.career_photo = career.and_then(|career| career.photo_save_slot);
        self.hud_binding = career.map(|career| career.binding).unwrap_or_default();
        if let Some(career) = career {
            self.assets.profile_name.clone_from(&career.profile_name);
            self.assets.sponsor_labels.clone_from(&career.sponsor_labels);
            self.apply_career_hud_screens(career, !pause.visible)?;
            self.career = Some(career.clone());
        }
        // A free skate's action overlay: a teleporter's prompt as its sign-up HUD set it, each
        // state in order as the career's screen takes them, and an object's prompt while no
        // teleporter's is up.
        let free_skate = self.free_skate_hud.take().filter(|_| career.is_none());
        let had_prompt = self.free_skate_prompt.is_some();
        match free_skate.as_ref() {
            Some(hud) => {
                for (state, view) in &hud.signup_screen {
                    self.action_overlay.set_state(&self.assets, *state, view)?;
                    self.free_skate_prompt = (*state > 0).then(|| (*state, view.clone()));
                }
            }
            None if had_prompt && career.is_none() => {
                self.free_skate_prompt = None;
                self.action_overlay.set_state(&self.assets, 0, &Default::default())?;
            }
            None => self.free_skate_prompt = None,
        }
        // An object's prompt comes back as the teleporter's leaves.
        let prompt_left = had_prompt && self.free_skate_prompt.is_none() && facts.prop.is_some();
        if career.is_none() && self.free_skate_prompt.is_none()
            && (prompt_left || facts.prop_tick!=self.previous.prop_tick || facts.prop!=self.previous.prop)
        {
            let view=skate2_core::challenge::signup_hud::SignUpHudView {dmo:facts.prop.map(|p|p.params),..Default::default()};
            self.action_overlay.set_state(&self.assets,if facts.prop.is_some(){4}else{0},&view)?;
        }
        let free_dialog = free_skate.as_ref().and_then(|hud| hud.dialog.as_ref());
        let free_options = free_skate.as_ref().and_then(|hud| hud.dialog_options.as_deref());
        self.progression_popup.update(&self.assets, career.and_then(|c| c.dialog.as_ref()).or(free_dialog),
            career.and_then(|c| c.dialog_options.as_deref()).or(free_options))?;
        self.sign_up_choice.update_sign_up_choice(&self.assets, career.and_then(|c| c.sign_up_choice.as_ref()))?;
        self.signup_poster.update(&self.assets, career.and_then(|c| c.poster.as_ref()), renderer.dimensions())?;
        self.update_unlock_overlay(career.and_then(|c| c.unlock_overlay.as_ref()))?;
        self.sponsor_overlay.update(&self.assets, career.and_then(|c| c.sponsor_overlay.as_ref()), &mut self.spin)?;
        self.slappys.update(&self.assets, career.and_then(|c| c.slappys.as_ref()), career.map_or(&[][..], |c| c.slappys_screen.as_slice()))?;
        self.skate101.update(&self.assets, career.and_then(|c| c.skate101.as_ref()))?;
        self.hom_results.update(&self.assets,career.and_then(|c|c.hom_results.as_ref()))?;
        self.hom_annals.update(&self.assets,career.and_then(|c|c.hom_annals.as_ref()))?;
        self.photo_select.update(&self.assets, career.and_then(|c| c.photo_select.as_ref()), career.map_or(&[][..], |c| c.photo_select_screen.as_slice()))?;
        self.party_play_press.update(&self.assets, career.and_then(|c| c.press_a.as_ref()))?;
        self.update_end_options(career)?;
        self.update_change_game(renderer, career)?;
        if let Some(career) = career {
            if !self.movie_open {
                self.subtitle.update(&self.assets, career.nis.subtitle, career.subtitles)?;
            }
            // Controlled playback through the screen manager, without awarding a spot.
            static BANNERS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            if *BANNERS.get_or_init(|| std::env::var_os("SKATE2_DIAGNOSTIC_BANNERS").is_some()) {
                use std::sync::atomic::{AtomicU32, Ordering};
                static FRAME: AtomicU32 = AtomicU32::new(0);
                let id = LIVE_SPOT_BANNER;
                let tick = FRAME.fetch_add(1, Ordering::Relaxed);
                let mut send = |cmd| self.apply_nis_screen(cmd, &career.mission_title, &career.pro_info);
                match tick {
                    240 | 520 => {
                        let killed = tick == 520;
                        send(ScreenCommand::Create { id, template: if killed { SPOT_KILLED } else { SPOT_OWNED } })?;
                        send(ScreenCommand::SetState { id, state: if killed { 4 } else { 0 } })?;
                    }
                    310 | 339 | 389 | 590 | 619 | 668 => crate::render_window::request_diagnostic_capture(),
                    _ => {}
                }
            }
            for command in &career.nis_screens {
                self.apply_nis_screen(*command, &career.mission_title, &career.pro_info)?;
            }
        }
        self.apply_pause(pause, map.visible)?;
        self.preview.active=world.clone().unwrap_or_else(||"BAM".into());
        self.preview.mounts=Some(std::sync::Arc::clone(mounts));
        self.apply_map(renderer, map, locations, player_pose)?;
        self.sync_dimmer()?;
        // Original FrontEndManager.Update82640130 advances these counters
        // once per game update. Uncapped presentation frames must not shorten
        // the 140-update stance delay or accelerate the shared landing jolt.
        // Preserve intermediate trick notifications when rendering catches up.
        for frame in scoring {
            for command in &frame.backend_commands{
                if let skate2_core::ui::trick_backend::BackendCommand::ShowCentralMessage(key)=command{
                    self.central.show(&self.assets,key,!self.pause_state.visible)?;
                }
            }
            self.central.update(&self.assets)?;
            self.jolt.update(scoring_tuning.jolt_speed, scoring_tuning.jolt_distance,
                scoring_tuning.jolt_recovery);
            self.score.update(&self.assets, std::slice::from_ref(frame), scoring_tuning, self.hud_binding.trick_display)?;
            self.jacked_request|=self.score.take_jacked_request();
            if let Some(distance) = self.score.jolt.take() { self.jolt.trigger(distance); }
            // Free skate has no completed career HoM challenge records.
            let hom = self.hom_hud.advance(&frame.hom, career.map_or(0,|c|c.hom_completed as u32));
            self.hom.update(&self.assets, std::slice::from_ref(&hom), &mut self.random)?;
        }
        // Shown by the instance FixupActiveComponents bound: "main"'s or a challenge group's.
        let profile_minimap = self.gameplay_hud_settings.is_none_or(|(_, mini_map)| mini_map);
        let minimap_shown = match self.hud_binding.minimap {
            skate2_core::challenge::hud::Binding::Main => self.minimap_enabled && profile_minimap,
            skate2_core::challenge::hud::Binding::Group(shown) => shown && profile_minimap,
            skate2_core::challenge::hud::Binding::Unbound => false,
        };
        self.minimap.show(&self.assets,facts.visible && !pause.visible && minimap_shown)?;
        self.minimap.no_skate_zone(&self.assets,minimap_frame.no_skate_zone)?;
        self.minimap_heading=self.minimap_direction.update(minimap_frame);
        if skate2_core::hud_theme::current().index(skate2_core::hud_theme::Setting::MapHeading)==1 {
            let (x,z)=(clip_from_world[3],clip_from_world[11]);
            if x.hypot(z)>0.01 { self.minimap_heading=(-x).atan2(-z); }
        }
        if fatal {self.flat_since.get_or_insert(now);}else{self.flat_since=None;}
        self.studio_bearing.update(clip_from_world);
        let delta=[minimap_frame.position[0]-self.minimap_frame.position[0],minimap_frame.position[1]-self.minimap_frame.position[1]];
        if self.district_key!=Some(minimap_frame.district_key) || delta[0].hypot(delta[1])>12.
            || self.minimap_frame.no_skate_zone!=minimap_frame.no_skate_zone {
            self.attention.wake();
        }
        // Use one presentation pose per peer, including at the +/- pi seam.
        // Keep new arrivals and teleports immediate, with no stale slot history.
        let mut next=minimap_frame.clone();
        next.peers.sort_by_key(|p|p.index);
        if self.minimap_frame.district_key == next.district_key && delta[0].hypot(delta[1])<12. {
            for peer in &mut next.peers {
                let Some(old)=self.minimap_frame.peers.iter().find(|p|p.index==peer.index && p.colour==peer.colour) else {continue};
                let dx=peer.position[0]-old.position[0];
                let dz=peer.position[1]-old.position[1];
                if dx.hypot(dz)>6. {continue;}
                let diff=peer.heading-old.heading;
                peer.heading=old.heading+diff.sin().atan2(diff.cos())*0.18;
                let amount=(dx.hypot(dz)*0.35).clamp(0.2,0.8);
                peer.position=[old.position[0]+dx*amount,old.position[1]+dz*amount];
            }
        }
        self.minimap_frame=next;
        if skate2_core::hud_theme::current().menus() && let Some(label)=self.preview.nearest(minimap_frame.position,locations) {
            self.minimap_frame.district_name=Some(label);
        }
        if let Some(name)=world.as_deref() && self.preview.points.is_empty(){
            self.minimap_frame.district_name=Some(if skate2_core::skate1_city::is_city(name) {"San Vanelona".into()}
            else if let Some(spec)=skate2_core::skate3::district_spec(name){spec.title.into()}
            else {name.trim_start_matches("DLC_").trim_start_matches("DIST_").replace('_'," ")});
        }
        if self.minimap_icons.is_empty() {self.minimap_icons=minimap_icons.to_vec();}
        if self.district_key != Some(minimap_frame.district_key) {
            if self.trace {
                std::eprintln!("minimap district={:016x} name={:?} main_challenge={} position={:?} hud={} icons={} enabled_icons={}",
                    minimap_frame.district_key,minimap_frame.district_name,minimap_frame.main_challenge,minimap_frame.position,
                    facts.visible,minimap_icons.len(),minimap_icons.iter().filter(|icon|icon.visible).count());
            }
            self.district_key=Some(minimap_frame.district_key);
            // ReceiveMsg(cMsgWorldPainter_KeyChange)8263de80 keeps mZoneKey for keys 0 and -1;
            // UpdateDistrictZoneName82638820 shows nothing for the default key and, while a main
            // challenge runs (all of Party Play), sets mZoneKey to -1 instead of naming the area.
            let key=minimap_frame.district_key;
            if !pause.visible && key!=0 && key!=u64::MAX {
                self.zone_key=key;
                if key!=DEFAULT_ZONE {
                    if minimap_frame.main_challenge {self.zone_key=u64::MAX;}
                    else if !skate2_core::hud_theme::current().menus() && let Some(name)=&minimap_frame.district_name {self.central.district(&self.assets,name)?;}
                }
            }
        }
        // An online game's B Spectate, or Party Play's B Instant Restart, takes the options row
        // the career's Contacts has (PC port addition); Party Play's menu opens for it alone.
        let b_row = quick_menu_b_row(&facts);
        time_travel_prompt(&mut self.root, (facts.time_travel || facts.subway.is_some()) && facts.bumper_held,
            self.can_show_phone_options, facts.subway.unwrap_or("Time Travel"));
        let context = HudContext {
            can_show_marker: facts.permissions.is_some() || facts.instant_restart,
            can_show_options: self.can_show_phone_options || b_row.is_some(),
            marker: facts.permissions,
        };
        let mut commands = Vec::new();
        let phone_visible=facts.visible && !facts.phone_hidden;
        if self.hud.state() == PhoneListState::Uninitialized || self.hud.visible() != phone_visible
        {
            self.hud.show(
                phone_visible,
                facts.bumper_held,
                true,
                context,
                &mut commands,
            );
        } else if facts.bumper_held != self.previous.bumper_held {
            self.hud.input(
                if facts.bumper_held {
                    INPUT_LEFT_BUMPER
                } else {
                    INPUT_LEFT_BUMPER_RELEASED
                },
                context,
                &mut commands,
            );
        }
        // The B row comes, goes or changes while the menu is up: the menu takes its layout anew.
        if self.hud.active() && b_row != quick_menu_b_row(&self.previous) {
            commands.push(HudCommand::SetScreenState(if context.can_show_options {
                ScreenState::MaximizedWithOptions
            } else {
                ScreenState::MaximizedMarkerOnly
            }));
        }
        if facts.successful_sets != self.previous.successful_sets {
            self.data.marker_set_succeeded();
        }
        self.hud
            .update(Some(&mut self.data), context, &mut commands);
        if self.trace && !commands.is_empty() {
            std::eprintln!(
                "marker-ui held={} permissions={:?} successful_sets={} commands={:?}",
                facts.bumper_held,
                facts.permissions,
                facts.successful_sets,
                commands
            );
        }
        for command in commands {
            match command {
                HudCommand::SetScreenState(state) => {
                    self.set_state(state, facts.permissions.unwrap_or_default(), if self.can_show_phone_options { None } else { b_row })?
                }
                HudCommand::CentralHudForceOutro=>self.central.force_outro(&self.assets)?,
                // Frontend audio is retained by its respective movie owner.
                // Retain native controller commands without inventing sounds.
                HudCommand::SetPhoneListGroupFilter
                | HudCommand::ClearGroupFilter
                | HudCommand::PlayOpenSound => {}
                // Y-release is consumed by the session's frontend input owner,
                // which opens Contacts and queues its sound before SIM pauses.
                HudCommand::PlayPhoneOptionsSound | HudCommand::PushPhoneOptionsState => {}
            }
        }
        if self.hud.active() && self.hud.visible() && facts.bumper_held {
            self.phone_opened.get_or_insert(now);
        } else {
            self.phone_opened = None;
        }
        self.previous = facts;
        self.draw(renderer, scene)
    }
    /// Frontend continues on wall time while the last completed world stays frozen.
    /// `FrontEndState_Unlock::OnEnter` (`0x82659370`) forces the central
    /// HUD's outro (`CentralHUD::ForceCentralHUDOutro` `0x826bc348`) before it
    /// opens the screen. Its `cMsgResultScreenEffect` to the presentation is
    /// not ported.
    fn update_unlock_overlay(&mut self, view: Option<&skate2_core::challenge::unlock_overlay::UnlockOverlayView>) -> RenderResult<()> {
        if view.is_some() && !self.unlock_overlay.open {
            self.central.force_outro(&self.assets)?;
        }
        self.unlock_overlay.update(&self.assets, view, &mut self.spin)
    }
    /// `FrontEndManager::Update` (`0x82640220..40`) runs the HUD while in
    /// game, including paused front-end screens. `take_career_hud` drains
    /// these calls, so every consumer must apply them even when drawing the
    /// HUD is suppressed; otherwise a hide/show transition is lost on resume.
    fn apply_career_hud_screens(&mut self, career: &skate2_core::CareerHud, central_visible: bool) -> RenderResult<()> {
        self.hud_binding = career.binding;
        // Observe the score rows that actually reached results, without
        // consuming another HUD update or logging player names.
        if let Some(view) = &career.end_options
            && std::env::var_os("SKATE2_DIAGNOSTIC_PARTY_BATCH").is_some()
        {
            static REPORTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            let board = &view.leaderboard;
            if board.num_players > 0 && !REPORTED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                let ranks: Vec<_> = board.players.iter().take(board.num_players as usize)
                    .map(|row| (row.position, row.score, row.float_score)).collect();
                eprintln!("Party results (rank, points, value) {ranks:?}");
            }
        }
        if self.beta_callout.as_ref().map(|(view, _)| *view) != career.beta_callout {
            self.beta_callout = self.beta_callout_movie.zip(career.beta_callout).and_then(|(asset, view)| {
                match beta_callout::panel(&self.assets, asset, view) {
                    Ok(clip) => Some((view, clip)),
                    Err(error) => {
                        eprintln!("Beta Trick Callouts HUD: {error}");
                        self.beta_callout_movie = None;
                        None
                    }
                }
            });
        }
        self.assets.pro_film_pro_name.clone_from(&career.pro_film_pro_name);
        self.assets.frontend_arguments.clone_from(&career.frontend_arguments);
        self.can_show_phone_options=career.can_show_phone_options;
        self.alert_facts=career.phone_alert_facts;
        if career.phone_data_dirty || self.data.service_icons!=career.phone_service_icons {
            self.data.service_icons=career.phone_service_icons;
            self.data.dirty=true;
        }
        let pending=self.contacts.pending();self.contacts.update(&self.assets,career.contacts.as_ref())?;
        self.screens.track(Screen::Contacts,pending,self.contacts.pending());
        for message in &career.central_messages {
            self.central.show_formatted(&self.assets, &message.hal_id, &message.args, message.colour, central_visible)?;
        }
        for change in &career.modified_central {
            match change {
                skate2_core::challenge::hud::ModifiedCentral::Show { message, stay_up } => {
                    self.central.show_modified(&self.assets, &message.hal_id, &message.args, message.colour, *stay_up, central_visible)?;
                }
                skate2_core::challenge::hud::ModifiedCentral::Clear => self.central.clear_modified(&self.assets)?,
            }
        }
        for (state, view) in &career.objective_screen {
            self.objective.set_state(&self.assets, *state, view)?;
        }
        for (state, view) in &career.tutorial_screen {
            self.tutorial.set_state(&self.assets, *state, view)?;
        }
        for (state, view) in &career.signup_screen {
            self.action_overlay.set_state(&self.assets, *state, view)?;
        }
        self.apply_turn_huds(career)
    }

    /// The challenge system went outside a game unload: its HUD's last screen states, and
    /// nothing of the challenge stays. `FrontEndState_NIS`'s screens and subtitle go with its NIS,
    /// and the HUD no longer reads the challenge's last update.
    pub(crate) fn end_career(&mut self, last: &skate2_core::CareerHud) -> RenderResult<()> {
        self.apply_career_hud_screens(last, !self.pause_state.visible)?;
        let screens: Vec<i32> = self.nis_screens.keys().copied().collect();
        for id in screens {
            self.apply_nis_screen(ScreenCommand::Destroy { id }, &last.mission_title, &last.pro_info)?;
        }
        self.subtitle.update(&self.assets, None, last.subtitles)?;
        self.career = None;
        Ok(())
    }

    /// PC port: whether a linked Skate 3 data folder's 1-Up letters can show, its HUD movies
    /// loaded on first use (`Assets::ensure_skate3_hud`) and their textures uploaded with the next
    /// draw; without its letter banner the game's shows.
    fn ensure_skate3_hud(&mut self) -> bool {
        if self.assets.ensure_skate3_hud() {
            self.skate3_hud_textures = true;
            if let Some(hud) = self.assets.skate3_hud {
                match hud_throwmes_movie::ThrowDownMessageMovie::skate3(&self.assets, hud.throwdown_message) {
                    Ok(movie) => self.skate3_throwdown_message = Some(movie),
                    Err(error) => eprintln!("skate 3 data: its 1-Up letter banner cannot show ({error})"),
                }
            }
        }
        self.assets.skate3_hud.is_some()
    }

    /// The turn HUD components' screen states, each with the data its movie reads then.
    fn apply_turn_huds(&mut self, career: &skate2_core::CareerHud) -> RenderResult<()> {
        for (state,view) in &career.big_black_timer_screen{self.big_black_timer.set_state(&self.assets,*state,view)?;}
        for (state, view) in &career.timer_screen {
            self.timer.set_state(&self.assets, *state, view)?;
        }
        for (state, view) in &career.distance_screen {
            self.distance.set_state(&self.assets, *state, view)?;
        }
        for (state, view) in &career.throwdown_screen {
            // PC port: a linked Skate 3 data folder's 1-Up shows Skate 3's own letter banner.
            if matches!(view, skate2_core::challenge::turn_hud::TurnHudView::ThrowDown { skate3_letters: true })
                && self.ensure_skate3_hud()
                && let Some(movie) = self.skate3_throwdown_message.as_mut()
            {
                movie.set_state(&self.assets, *state)?;
            } else {
                self.throwdown_message.set_state(&self.assets, *state)?;
            }
        }
        for (state, view) in &career.abd_screen {
            self.abd.set_state(&self.assets, *state, view)?;
        }
        for (state, view) in &career.leaderboard_screen {
            if matches!(view, skate2_core::challenge::turn_hud::TurnHudView::Leaderboard { skate3_letters: true, .. }) {
                self.ensure_skate3_hud();
            }
            self.leaderboard.set_state(&self.assets, *state, view, &career.mission_title)?;
        }
        for (state, view) in &career.countdown_screen {
            self.countdown.set_state(&self.assets, *state, view, self.zone_key)?;
        }
        for (state, _) in &career.voting_screen {
            self.voting.set_state(&self.assets, *state)?;
        }
        for (state, view) in &career.dpo_screen {
            self.dpo.set_state(&self.assets, *state, view)?;
        }
        Ok(())
    }
    /// `FrontEndState_EndChallengeOptions::OnEnter` (`0x82658880`) forces the central HUD's
    /// outro before it opens its screen: 47 for a throwdown, 41 and 42 for a win with and
    /// without several players, 44 and 45 for a loss with and without.
    fn update_end_options(&mut self, career: Option<&skate2_core::CareerHud>) -> RenderResult<()> {
        use skate2_core::challenge::results::screen;
        let view = career.and_then(|c| c.end_options.as_ref());
        self.party_results = view.is_some_and(|v| {
            (0..3).any(|i| v.leaderboard.option(i, v.options.win)
                == skate2_core::challenge::results::option::EXIT_PARTY_PLAY)
        });
        if view.is_some()
            && !self.throwdown_results.open
            && !self.end_challenge.open
            && !self.end_small.open
            && !self.failed.open
            && !self.failed_small.open
        {
            self.central.force_outro(&self.assets)?;
        }
        let online = view.filter(|v| v.options.screen == screen::ONLINE);
        self.online_results.update(&self.assets, online)?;
        self.pending_sounds.append(&mut self.online_results.sounds);
        if let Some(view) = view
            && !matches!(
                view.options.screen,
                screen::THROWDOWN | screen::RESULTS | screen::RESULTS_GVR | screen::RESULTS_SMALL | screen::FAILED | screen::FAILED_SMALL | screen::ONLINE
            )
        {
            return Err(format!("end challenge screen {} is not translated", view.options.screen).into());
        }
        let failed = view.filter(|v| v.options.screen == screen::FAILED);
        self.failed.update(&self.assets, failed, &mut self.random)?;
        let failed_small = view.filter(|v| v.options.screen == screen::FAILED_SMALL);
        self.failed_small.update(&self.assets, failed_small, &mut self.random)?;
        let lobby = skate2_core::challenge::system::MissionTitle::Lobby;
        let title = career.map_or(&lobby, |c| &c.mission_title);
        self.studio_pages.result = if let Some(v) = view.filter(|_| skate2_core::hud_theme::current().menus()) {
            Some((v.clone(), String::from_utf16_lossy(&localizer::mission_title(&self.assets, title)?)))
        } else { None };
        let throwdown = view.filter(|v| v.options.screen == screen::THROWDOWN);
        self.throwdown_results.update(&self.assets, throwdown, title, &mut self.spin)?;
        let small = view.filter(|v| v.options.screen == screen::RESULTS_SMALL);
        self.end_small.update(&self.assets, small, title, &mut self.spin, &mut self.random)?;
        let results = view.filter(|v| matches!(v.options.screen, screen::RESULTS | screen::RESULTS_GVR));
        self.end_challenge.update(&self.assets, results, title, &mut self.spin)
    }
    /// FE state 39's screen 65: opened and closed with the state, given its `SetState`s and the
    /// location image `LoadRX2Texture` names. Entering the state turns the dimmer on and leaving it
    /// for FE state 8 turns it off (`sFEStateInfo::mbDimmer`); the screen's own calls do nothing.
    fn update_change_game(&mut self, renderer: &GpuRenderer, career: Option<&skate2_core::CareerHud>) -> RenderResult<()> {
        let view = career.and_then(|c| c.change_game.as_ref());
        let states = career.map_or(&[][..], |c| c.change_game_screen.as_slice());
        let image = match view.and_then(|view| view.image.as_deref()) {
            Some(image) => match self.assets.ensure_location_texture(image) {
                Ok((key, loaded)) => {
                    if loaded {
                        let uploaded = renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?;
                        self.textures.extend(uploaded);
                    }
                    Some(key)
                }
                Err(_) => None,
            },
            None => None,
        };
        self.change_game.update(&self.assets, view, states, image.as_deref())?;
        self.sync_dimmer()
    }
    /// `StateManagerFrontEnd::EnableDimmer` (0x82656a30) with the `gFEStateInfo` (0x82fded80)
    /// `mbDimmer` of the state on top, which `ExecutePushState` (0x82d694e8) and `ExecutePopState`
    /// (0x82d672f8) send: Options (73), the music player (30), the challenge map (21), Party Play's
    /// change game (39) and the jacked overlay (42) dim; the StartHub (7), the main menu (22), the
    /// end-of-challenge options (8) and the game do not. The screens' own
    /// `ScreenManager.EnableDimmer` calls reach a method screenmanager.apt never defines.
    /// A popup over the map is FE state 34, whose `mbDimmer` is off. Every caller asks this one
    /// condition: two that disagreed would restart the dimmer's intro and outro each frame.
    fn sync_dimmer(&mut self) -> RenderResult<()> {
        let map_popup = self.map_facts.snapshot.career.as_ref().is_some_and(|career| career.popup.is_some());
        // Slappy's blog, its articles and covers (61 to 63) and skate.Profile (45) have mbDimmer.
        // Studio provides its own contrast. Avoid the opaque stock wash over
        // its live camera, but keep it behind the original specialty screens.
        let dim_settings = self.settings.on_stack() && !skate2_core::hud_theme::current().menus();
        let on = dim_settings || (self.map_facts.snapshot.visible && !map_popup) || self.change_game.open
            || self.extras.text_entry() || (self.pause_state.visible && self.pause_state.jacked) || self.slappys.open() || self.hom_annals.open
            || self.skate_profile.open()
            || self.replay_footage.dimming() || self.skate_reel[1].dimming()
            || if self.main.is_some() { self.menu_dim } else { self.online_hub_dim };
        self.dimmer.enable(&self.assets, on)
    }
    /// A frame while the unlock overlay or Skate 101 pauses the game: the
    /// front end keeps updating (`FrontEndManager::Update`) over the retained
    /// world.
    pub fn update_career_frontend(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene,
        now: Instant, career: &skate2_core::CareerHud) -> RenderResult<()> {
        scene.career_photo = career.photo_save_slot;
        self.assets.profile_name.clone_from(&career.profile_name);
        self.assets.sponsor_labels.clone_from(&career.sponsor_labels);
        self.advance_movies(now)?;
        self.apply_career_hud_screens(career, !self.pause_state.visible)?;
        self.update_unlock_overlay(career.unlock_overlay.as_ref())?;
        self.sponsor_overlay.update(&self.assets, career.sponsor_overlay.as_ref(), &mut self.spin)?;
        self.slappys.update(&self.assets, career.slappys.as_ref(), &career.slappys_screen)?;
        self.sync_dimmer()?;
        self.skate101.update(&self.assets, career.skate101.as_ref())?;
        self.hom_results.update(&self.assets,career.hom_results.as_ref())?;
        self.hom_annals.update(&self.assets,career.hom_annals.as_ref())?;
        // ExecutePushState82d69604 -> StartHub::OnLeave8264c4d8 closes the
        // parent screen while Slappy's state owns the paused front end.
        let pause = self.pause_state;
        self.apply_pause(&pause, self.map_facts.snapshot.visible)?;
        self.photo_select.update(&self.assets, career.photo_select.as_ref(), &career.photo_select_screen)?;
        self.update_end_options(Some(career))?;
        self.update_change_game(renderer, Some(career))?;
        self.progression_popup.update(&self.assets, career.dialog.as_ref(), career.dialog_options.as_deref())?;
        self.sign_up_choice.update_sign_up_choice(&self.assets, career.sign_up_choice.as_ref())?;
        if !self.movie_open {
            self.subtitle.update(&self.assets, career.nis.subtitle, career.subtitles)?;
        }
        self.career = Some(career.clone());
        self.draw(renderer, scene)
    }
    /// `FrontEndState_MoviePlayer` on the stack or not, with `FEMoviePlayer`'s subtitle line
    /// and the profile's subtitles option. `RefreshSubtitle` (0x82614c80) runs the screen's
    /// refresh with the option or `mbOverrideProfileSetting`; `Stop` (0x82639380) clears and
    /// refreshes the line as the state leaves.
    pub(crate) fn set_movie_state(&mut self, open: bool, subtitle: skate2_core::ui::movie_player::MovieSubtitle,
        subtitles: bool, screen: Option<skate2_core::ui::movie_player::MovieScreen>) -> RenderResult<Option<u64>> {
        let was_open = std::mem::replace(&mut self.movie_open, open);
        if open || was_open {
            self.subtitle.update(&self.assets, subtitle.text, subtitles || subtitle.override_profile)?;
        }
        self.fmv.update(&self.assets, screen)
    }
    /// A frame while `FrontEndState_MoviePlayer` pauses the game: the front end keeps updating
    /// (`FrontEndManager::Update`) with the HUD hidden. A subtitled movie with the subtitles
    /// option on plays under the front end (`FEMoviePlayer::Play` 0x82638fb8 clears
    /// `mbForeground`), so the subtitle layer shows over it.
    pub fn update_movie_frontend(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene, now: Instant) -> RenderResult<()> {
        self.advance_movies(now)?;
        self.draw(renderer, scene)
    }
    /// The NIS's line in the last career update (`FESubtitle::mSubtitleText`), shown or not.
    pub(crate) fn nis_subtitle_line(&self) -> Option<u32> {
        self.career.as_ref().and_then(|career| career.nis.subtitle)
    }
    /// The line the subtitle layer shows.
    pub(crate) fn subtitle_shown(&self) -> Option<u32> {
        self.subtitle.shown()
    }
    pub fn update_pause(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene,
        now: Instant, pause: &skate2_core::ui::pause_menu::PauseMenuSnapshot,
        map: &skate2_core::ui::map_menu::MapMenuSnapshot,
        locations: &[skate2_core::ui::map_menu::MapLocation],
        player_pose: Option<([f32; 2], [f32; 2])>,
        career: Option<&skate2_core::CareerHud>,
    ) -> RenderResult<()> {
        // ExecutePopState82d672f8 closes the child screen and re-enters the
        // hub even though the simulation remains paused. Consume the fresh
        // career view here so Slappy's outro also runs on this return path.
        self.slappys.update(&self.assets, career.and_then(|c| c.slappys.as_ref()),
            career.map_or(&[][..], |c| c.slappys_screen.as_slice()))?;
        self.hom_annals.update(&self.assets, career.and_then(|c| c.hom_annals.as_ref()))?;
        self.career = career.cloned();
        // ExecuteActions' pushes and pops come before the next APT tick.
        self.apply_pause(pause, map.visible)?;
        self.apply_map(renderer, map, locations, player_pose)?;
        self.sync_dimmer()?;
        self.advance_movies(now)?;
        if let Some(career) = career {
            self.apply_career_hud_screens(career, !pause.visible)?;
        }
        self.draw(renderer, scene)
    }
    pub fn update_editor(&mut self,renderer:&GpuRenderer,scene:&mut GpuScene,
        now:Instant,view:&skate2_core::ui::edit_skater::EditSkaterView,mounts:&MountSet)
        ->RenderResult<(bool,bool)> {
        self.geometry_pending = false;
        self.advance_movies(now)?;
        let new_slot = match (self.editor_view.as_ref().and_then(|v| v.graphic_preview.as_ref()), view.graphic_preview.as_ref()) {
            (Some(old), Some(next)) => !std::sync::Arc::ptr_eq(old, next),
            (None, None) => false,
            _ => true,
        };
        if new_slot || !view.visible { self.gallery = None; }
        if view.visible && self.gallery.is_none() && let Some(gif) = view.graphic_preview.as_ref().and_then(|v| v.gif.clone()) {
            self.gallery = crate::animated_graphics::Playback::start(skate2_core::custom_graphics::Animation::preview(gif));
        }
        if new_slot || self.editor_view.as_ref() != Some(view) {
        let names:Vec<_>=view.rows.iter().skip(view.window_start).take(16).filter_map(|r|r.texture.clone()).collect();
        if self.assets.ensure_cac_textures(mounts,&names)? {
        let uploaded = renderer.upload_ui_textures(self.assets.textures.iter()
            .filter(|(key,_)|!self.textures.contains_key(*key)).map(|(_,texture)|texture))?;
        self.textures.extend(uploaded);
        }
        let mut localized=view.clone();
        let localize=|value:&str|->RenderResult<String>{
            if value=="0" || value=="#" {Ok(String::new())}
            else if value.starts_with("ID_") || value.starts_with('#') {self.assets.localize(value)}
            else {Ok(value.into())}
        };
        localized.title=localize(&view.title)?;
        localized.help_a=localize(&view.help_a)?;
        localized.help_b=localize(&view.help_b)?;
        localized.help_start=localize(&view.help_start)?;
        localized.help_x=localize(&view.help_x)?;
        localized.help_y=localize(&view.help_y)?;
        for row in &mut localized.rows {
            let selected=row.description_candidates.iter().find_map(|key|self.assets.localize(key).ok());
            row.title=if let Some(title)=selected.as_ref().filter(|_|row.description_candidates.contains(&row.title)){title.clone()}else{localize(&row.title)?};
            row.subtitle=if row.subtitle.starts_with("ID_CAC_PART_") {
                localize(&row.subtitle).unwrap_or_else(|_|"T-Shirt".to_owned())
            } else {localize(&row.subtitle)?};
            // Resolve localized labels before adding precision. Material sliders have
            // ten detents, while continuous morph controls already use 0..100.
            if matches!(row.kind.as_str(), "slider" | "morph") && !row.title.contains('%') {
                let unit = if row.kind == "slider" { 10 } else { 1 };
                let percent = row.value.clamp(0, 100 / unit) * unit;
                row.title.push_str(&format!("  {percent}%"));
            }
            row.description=if let Some(description)=selected {description}else{localize(&row.description)?};
        }
        // UpdateSponsorLogo's LoadRX2Texture of the selected part's brand logo (screens.big);
        // FETextureData's load of a logo the archive lacks shows nothing.
        if let Some(row)=localized.rows.get_mut(view.selected) {
            row.sponsor_logo=match row.sponsor_logo.take() {
                Some(path)=>match self.assets.ensure_rx2_image(&path) {
                    Ok((key,loaded))=>{
                        if loaded {self.textures.extend(renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?);}
                        Some(key)
                    }
                    Err(_)=>None,
                },
                None=>None,
            };
        }
        self.editor.update(&self.assets,&localized)?;
        self.receipt.update(&self.assets,view.receipt.as_ref())?;
        self.editor_view = Some(view.clone());
        }
        // Playback advances even on a stationary selection. Retain the last
        // frame between deadlines and upload the poster on a slot change.
        let frame = self.gallery.as_ref().and_then(|worker| worker.poll())
            .and_then(|update| std::sync::Arc::try_unwrap(update).map_or_else(
                |shared| shared.levels.first().cloned(), |owned| owned.levels.into_iter().next()));
        if let Some(level) = frame.or_else(|| {
            let image = view.graphic_preview.as_ref().filter(|_| new_slot)?;
            Some(skate2_formats::material::LinearTextureLevel {
                level: 0, face: 0, width: image.width as u32, height: image.height as u32,
                width_in_blocks: image.width as u32, height_in_blocks: image.height as u32,
                bytes_per_block: 4, row_pitch: image.width as u32 * 4,
                data: image.pixels.iter().flatten().copied().collect(),
            })
        }) {
            let texture = skate2_core::texture::NativeTexture {
                dictionary_index: 0, guid: 0, name: "custom_graphics_slot_preview.texture".into(),
                texture_type: skate2_formats::material::TextureType::TwoDimensional,
                endian: skate2_formats::material::TextureEndian::None,
                width: level.width, height: level.height, depth: 1, mip_levels: 1,
                pixel_format: skate2_formats::material::PIXEL_FORMAT_A8R8G8B8,
                packed_mips: false, mip_data_offset: 0, encoded_data: Vec::new(), linear_levels: vec![level],
            };
            self.textures.extend(renderer.upload_ui_textures(std::iter::once(&texture))?);
        }
        let mut batches=Vec::new();
        self.assets.package_motion.begin(renderer.dimensions());
        // CaC::Shutdown82659dfc uses ShowScreen(false) before the room fades.
        // Keep ticking the retained outro for cleanup, but hide its drawing.
        if view.visible {
        if let Some((outfit, status)) = &view.client_preview {
            studio::menus::client_preview(&self.assets, renderer.dimensions(), &mut batches, outfit, status);
        } else if let Some(localized) = self.editor.previous.as_ref() {
            let font = self.assets.fonts.values().find(|font| font.file.eq_ignore_ascii_case("helvetica_presto"))
                .unwrap_or(&self.assets.fonts[&self.fps_font]);
            let start=batches.len();
            studio::draw(&self.assets,font,renderer.dimensions(),&mut batches,localized);
            if skate2_core::hud_theme::current().studio_layout()==0 {
                hud_themes::edge(&mut batches[start..],renderer.dimensions(),-1.);
            }
            if crate::desktop::show_tools() {
                studio::preview_controls(&self.assets,font,renderer.dimensions(),&mut batches);
            }
        }
        }
        self.assets.package_motion.finish(&self.assets,&mut batches);
        if view.visible {
        if let Some(receipt) = &self.receipt.root {
            flatten_projected(&self.assets,receipt,IDENTITY,Colour::default(),
                renderer.dimensions(),&mut batches,true,None)?;
        }
        if let Some(popup) = &self.editor.popup {
            crate::desktop::discard(&mut batches);
            flatten_projected(&self.assets,popup,IDENTITY,Colour::default(),
                renderer.dimensions(),&mut batches,true,None)?;
        }
        }
        renderer.update_marker_ui(scene,&self.textures,batches)?;
        self.finish_frame(renderer, scene)?;
        Ok((self.editor.intro_complete,self.editor.outro_complete))
    }
    /// FE state 7 is on top while the pause is up as the StartHub (not the jacked overlay, 42) with
    /// neither Options (73, or the music player 30 over it), the challenge map (21), nor
    /// Slappy's blog/coverage/Annals (61-63/77) pushed over it: each push's `UpdateOnLeave` closes the hub's screen, each pop's `UpdateOnEnter` opens a
    /// new one.
    fn apply_pause(&mut self, pause: &skate2_core::ui::pause_menu::PauseMenuSnapshot, map: bool) -> RenderResult<()> {
        if pause.visible&&!self.pause_state.visible{self.central.clear(&self.assets)?;}
        let view = self.career.as_ref().map(|career| &career.start_hub);
        let (new_challenges, new_blogs) = view.map_or((0, 0), |view| (view.new_challenges, view.new_blogs));
        let rows = pause.options().iter()
            .map(|&option| {
                let (label, count) = pause.option_label(option, new_challenges, new_blogs);
                pause_movie::HubRow { option, label, count, enabled: pause.item_enabled(option) }
            })
            .collect::<Vec<_>>();
        let hub = pause.visible && !pause.jacked && !self.settings.on_stack() && !map
            && !self.slappys.open() && !self.hom_annals.open && !self.replay_editor.open() && !self.replay_footage.open()
            && !self.trick_guide.open() && !self.skate_profile.open();
        let pending = self.pause.pending();
        if hub && self.pause.rows_change(rows.len()) {
            // The game behind the hub changed (an online challenge ending into its lobby): the
            // hub is set up again for it.
            let layout = pause_movie::HubLayout::new(&self.assets, pause, view)?;
            self.pause.set_layout(layout);
        }
        self.pause.update(&self.assets, hub, pause.selected, &rows)?;
        if self.pause.pending() {
            let layout = pause_movie::HubLayout::new(&self.assets, pause, view)?;
            self.pause.set_layout(layout);
        }
        self.screens.track(Screen::StartHub, pending, self.pause.pending());
        self.jacked.update(&self.assets,pause.visible&&pause.jacked)?;
        self.pause.update_quit(&self.assets,pause.popup)?;
        self.pause_state = *pause;
        Ok(())
    }
    fn apply_map(&mut self, renderer: &GpuRenderer, snapshot: &skate2_core::ui::map_menu::MapMenuSnapshot,
        locations: &[skate2_core::ui::map_menu::MapLocation],
        player_pose: Option<([f32; 2], [f32; 2])>,
    ) -> RenderResult<()> {
        // GetCategoryHAL8261cb48 formats the authored category count after
        // localization; destination names are direct original HAL strings.
        let style=skate2_core::hud_theme::current();
        self.studio_radar=false;
        self.district_sheet=None;
        self.preview.layout=None;
        if snapshot.visible && let Some(atlas) = &snapshot.atlas && atlas.tab == 0 {
            if let Some(mounts)=&self.preview.mounts {
                overhead::start(std::sync::Arc::clone(mounts));
                if !self.textures.contains_key(overhead::IMAGE) && let Some(texture)=overhead::ready(){
                    self.textures.extend(renderer.upload_ui_textures(std::iter::once(texture))?);
                }
                if let Some(texture)=self.tiles.poll(mounts,atlas,&self.textures){
                    self.textures.extend(renderer.upload_ui_textures(std::iter::once(&texture))?);
                }
            }
            self.map_facts.snapshot=snapshot.clone();
            return Ok(());
        }
        if style.menus() || snapshot.atlas.is_some() {
            if snapshot.atlas.is_some() && let Some(mounts) = &self.preview.mounts {
                overhead::start(std::sync::Arc::clone(mounts));
            }
            self.preview.select(snapshot,locations);
            if self.preview.world=="BAM" {
                if !self.textures.contains_key(overhead::IMAGE) && let Some(texture)=overhead::ready() {
                    self.textures.extend(renderer.upload_ui_textures(std::iter::once(texture))?);
                }
                self.studio_radar=self.preview.active=="BAM" && self.textures.contains_key(overhead::IMAGE);
            } else if (snapshot.visible || matches!(style.index(skate2_core::hud_theme::Setting::MinimapStyle),0|3|4))
                && let Some(mounts)=&self.preview.mounts {
                let world=&self.preview.world;
                if let Some(texture)=self.local_atlas.update(mounts,world) {
                    self.textures.extend(renderer.upload_ui_textures(std::iter::once(&texture))?);
                }
                self.preview.layout=self.local_atlas.layout(world);
                self.preview.unavailable=self.local_atlas.unavailable(world);
                if self.preview.active==*world {
                    self.district_sheet=self.preview.layout;
                    self.studio_radar=self.district_sheet.is_some();
                }
            }
        }
        if !snapshot.visible && !self.map_facts.snapshot.visible { return Ok(()); }
        if !snapshot.visible {
            self.map.update(&self.assets, false, &[], 0, "", None)?;
            self.map.update_popup(&self.assets, None)?;
            self.map_facts.snapshot.visible = false;
            self.map_facts.snapshot.career = None;
            return Ok(());
        }
        use skate2_core::ui::city_map::{survey, SIZE, IMAGE};
        if snapshot.cursor.is_some_and(|c|!c.classic)
            && !self.textures.contains_key(IMAGE)
            && let Some(survey)=survey(){
            let level = skate2_formats::material::LinearTextureLevel {
                level: 0, face: 0, width: SIZE as u32, height: SIZE as u32,
                width_in_blocks: SIZE as u32, height_in_blocks: SIZE as u32,
                bytes_per_block: 4, row_pitch: SIZE as u32 * 4,
                data: survey.pixels(),
            };
            let texture = skate2_core::texture::NativeTexture {
                dictionary_index: 0, guid: 0, name: IMAGE.into(),
                texture_type: skate2_formats::material::TextureType::TwoDimensional,
                endian: skate2_formats::material::TextureEndian::None,
                width: level.width, height: level.height, depth: 1, mip_levels: 1,
                pixel_format: skate2_formats::material::PIXEL_FORMAT_A8R8G8B8,
                packed_mips: false, mip_data_offset: 0, encoded_data: Vec::new(), linear_levels: vec![level],
            };
            self.textures.extend(renderer.upload_ui_textures(std::iter::once(&texture))?);
        }
        if let Some(image) = snapshot.map.as_ref() {
            match self.assets.ensure_map(image) {
                Ok(loaded) if !loaded.is_empty() => {
                    self.textures.extend(renderer.upload_ui_textures(loaded.iter().filter_map(|key| self.assets.textures.get(key)))?);
                }
                Ok(_) => {}
                Err(error) => eprintln!("map: {} not loaded, the default map stays: {error}", image.name),
            }
        }
        if let Some(career) = snapshot.career.as_deref() {
            self.apply_challenge_map(renderer, career)?;
            self.map_facts.snapshot = snapshot.clone();
            self.map_facts.player =
                player_pose.map(|(position, forward)| (position, forward[0].atan2(forward[1])));
            return Ok(());
        }
        let rows = snapshot.rows(locations);
        let labels = rows.iter().map(|row| {
            self.assets.localize(row.localization_key).map(|label| {
                if row.location_key.is_none() { label.replace("%d", &row.count.to_string()) }
                else { label }
            })
        }).collect::<RenderResult<Vec<_>>>()?;
        let count = skate2_core::ui::map_menu::MapMenuSnapshot::count(snapshot.category, locations);
        let title = if snapshot.atlas.is_some() && snapshot.category == skate2_core::ui::map_menu::MapCategory::Skate1 {
            skate2_core::ui::map_menu::MapCategory::Locations.localization_key()
        } else {
            snapshot.category.localization_key()
        };
        let title = self.assets.localize(title)?
            .replace("%d", &count.to_string());
        let info_title = snapshot.info_location.map(|key| {
            let location = locations.iter().find(|location| location.key == key)
                .ok_or("Map selected location is absent")?;
            self.assets.localize(&location.localization_key)
        }).transpose()?;
        let rows: Vec<_> = labels.iter().map(|label| (label.as_str(), true)).collect();
        let info = info_title.map(|title| map_movie::InfoPanel { title, option: "ID_COMMON_TELEPORT", property: None });
        self.map.update(&self.assets, snapshot.visible, &rows, snapshot.selected, &title, info.as_ref())?;
        self.map_facts.snapshot = snapshot.clone();
        if self.map_facts.locations != locations { self.map_facts.locations = locations.to_vec(); }
        self.map_facts.player = player_pose.map(|(position, forward)|
            (position, forward[0].atan2(forward[1])));
        Ok(())
    }
    /// The career's FrontEndState_ChallengeMap on screen 14: the Stuff panel's title and rows,
    /// the info component and the letterbox's buttons (UpdateLetterBox 5e64).
    fn apply_challenge_map(
        &mut self,
        renderer: &GpuRenderer,
        career: &skate2_core::challenge::stuff_menu::ChallengeMapView,
    ) -> RenderResult<()> {
        use skate2_core::challenge::stuff_menu::Letterbox;
        let rows = career
            .rows
            .iter()
            .map(|text| self.menu_text(text))
            .collect::<RenderResult<Vec<_>>>()?;
        let title = self.menu_text(&career.title)?;
        let info = career
            .info
            .as_ref()
            .map(|info| -> RenderResult<map_movie::InfoPanel> {
                let property = info
                    .property
                    .as_ref()
                    .map(|property| self.property_panel(renderer, property))
                    .transpose()?;
                Ok(map_movie::InfoPanel { title: self.menu_text(&info.title)?, option: info.option, property })
            })
            .transpose()?;
        let rows: Vec<_> = rows.iter().map(|label| (label.as_str(), true)).collect();
        self.map.update(&self.assets, true, &rows, career.selected, &title, info.as_ref())?;
        let hom = career.hom.as_ref().map(|paths| -> RenderResult<[map_movie::HomPathPanel; 4]> {
            let mut localized = Vec::with_capacity(4);
            for path in paths {
                let objective = match &path.objective {
                    Some((hal, args)) => String::from_utf16(&localizer::format_custom(&self.assets, hal, args)?)?,
                    None => String::new(),
                };
                localized.push(map_movie::HomPathPanel { reached: path.reached, total: path.total, objective });
            }
            localized.try_into().map_err(|_| "Hall of Meat requires four authored paths".into())
        }).transpose()?;
        self.map.update_hom(hom.as_ref())?;
        self.map.update_popup(&self.assets, career.popup)?;
        // kLBConfig_Stuff's X names the other view: mSTUFF_COMPLETED_CHALLENGE_TEXT among the
        // available challenges, mSTUFF_ACTIVE_CHALLENGE_TEXT among the completed ones.
        let buttons: &[(&'static str, &'static str)] = match career.letterbox {
            Letterbox::Basic => &[("B", "ID_COMMON_BACK"), ("A", "ID_COMMON_SELECT")],
            Letterbox::Stuff {
                populate_active: true,
            } => &[
                ("B", "ID_COMMON_BACK"),
                ("A", "ID_COMMON_SELECT"),
                ("X", "ID_CHALLENGE_MAP_COMPLETED_CHALLENGES"),
            ],
            Letterbox::Stuff {
                populate_active: false,
            } => &[
                ("B", "ID_COMMON_BACK"),
                ("A", "ID_COMMON_SELECT"),
                ("X", "ID_CHALLENGE_MAP_ACTIVE_CHALLENGES"),
            ],
            Letterbox::Back => &[("B", "ID_COMMON_BACK")],
        };
        self.map.set_buttons(&self.assets, buttons)
    }
    /// `challenge_info`'s purchase texts: the description through `FormatStringCustom`, the
    /// location image `LoadRX2Texture` loads (none when the archive lacks it), the price as
    /// `GetPropertyPriceOrPaid` formats it (`FormatCurrency` with the literal prefix) or
    /// `ID_CIC_PURCHASED`, and `Cash_GetFormattedCashString` of the wallet.
    fn property_panel(
        &mut self,
        renderer: &GpuRenderer,
        property: &skate2_core::challenge::stuff_menu::PropertyView,
    ) -> RenderResult<map_movie::PropertyPanel> {
        let image = match self.assets.ensure_location_texture(&property.image) {
            Ok((key, loaded)) => {
                if loaded {
                    let uploaded = renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?;
                    self.textures.extend(uploaded);
                }
                Some(key)
            }
            Err(_) => None,
        };
        let price = match property.price {
            Some(cost) => localizer::format_currency(&self.assets, cost as f32),
            None => self.assets.localize("ID_CIC_PURCHASED")?,
        };
        Ok(map_movie::PropertyPanel {
            description: self.menu_text(&property.description)?,
            image,
            price,
            cash: property.cash.map(|cash| localizer::format_currency(&self.assets, cash as f32)),
        })
    }
    /// A Stuff panel text as the screen shows it: a copied HAL id as a text field shows one
    /// (the constructor sets ID_CHALLENGE_MAP_STUFF so), a category's label through FormatString
    /// with its count printed in (GetCategoryHAL 8261cb48), an item's HAL id through
    /// FormatStringCustom (GetChallengeHAL 82639770).
    fn menu_text(
        &self,
        text: &skate2_core::challenge::stuff_menu::MenuText,
    ) -> RenderResult<String> {
        use skate2_core::challenge::stuff_menu::MenuText;
        Ok(match text {
            MenuText::Empty => String::new(),
            MenuText::Copied(label) if label.starts_with("ID_") || label.starts_with('#') => {
                String::from_utf16(&self.assets.initial_text(label))?
            }
            MenuText::Copied(label) => label.clone(),
            MenuText::Category { hal, count } => {
                let label = skate2_formats::localization::string_hash(hal.as_bytes());
                String::from_utf16(&localizer::format_hal(&self.assets, label)?)?
                    .replace("%d", &count.to_string())
            }
            MenuText::Formatted(hal) => {
                String::from_utf16(&localizer::format_custom(&self.assets, hal, "")?)?
            }
        })
    }
    fn advance_movies(&mut self, now: Instant) -> RenderResult<()> {
        let elapsed = self
            .last
            .map_or(0, |last| now.duration_since(last).as_millis() as u32);
        self.last = Some(
            self.last
                .map_or(now, |last| last + Duration::from_millis(u64::from(elapsed))),
        );
        let steps = self.clock.advance(
            elapsed,
            NonZeroU32::new(self.assets.movies[0].movie.milliseconds_per_frame)
                .ok_or("APT zero frame duration")?,
            false,
        );
        for _ in 0..steps {
            // The screen manager's onEnterFrame runs before its screens' frame actions.
            let linked = self.screens.tick();
            // AptIntegration::Update (0x826014c0) advances the spin before the movies.
            self.spin.update();
            self.fmv.tick(&self.assets)?;
            self.replay_editor.tick(&self.assets)?;
            self.trick_guide.tick(&self.assets,&mut self.trick_guide_letterbox)?;
            self.contacts.tick(&self.assets)?;
            if std::mem::take(&mut self.contacts.destroyed){self.screens.destroy();}
            self.trick_guide_letterbox.tick(&self.assets)?;
            if std::mem::take(&mut self.trick_guide.destroyed){self.screens.destroy();}
            self.skate_profile.tick(&self.assets)?;
            if std::mem::take(&mut self.skate_profile.destroyed) {self.screens.destroy();}
            if self.replay_editor.take_outro_complete() {self.screens.destroy();}
            self.replay_footage.tick(&self.assets)?;
            if self.replay_footage.take_outro() {self.screens.destroy();}
            if let Some(main)=self.main.as_mut(){
                main.tick(&self.assets)?;
                if main.take_outro_complete() {
                    self.screens.destroy();
                }
                self.extras.tick(&self.assets, &mut main.letterbox)?;
                self.dlc.tick(&self.assets, &mut main.letterbox)?;
                if self.dlc.take_outro_complete() {
                    self.screens.destroy();
                }
                for reel in &mut self.skate_reel {
                    reel.tick(&self.assets,&mut main.letterbox)?;
                    if reel.take_outro() {self.screens.destroy();}
                }
                if self.extras.take_outro_complete() {
                    self.screens.destroy();
                }
                self.freeskate.tick(&self.assets, &mut main.letterbox)?;
                self.party_play.tick(&self.assets, &mut main.letterbox)?;
            }
            self.online_custom.tick(&self.assets)?;
            self.online_freeskate.tick(&self.assets)?;
            self.lobby_browser.tick(&self.assets)?;
            self.online_hub.tick(&self.assets)?;
            self.root.tick(&self.assets)?;
            self.score.tick(&self.assets)?;
            self.hom.tick(&self.assets)?;
            self.central.tick(&self.assets)?;
            self.minimap.tick(&self.assets)?;
            self.objective.tick(&self.assets)?;
            self.tutorial.tick(&self.assets)?;
            self.action_overlay.tick(&self.assets)?;
            self.progression_popup.tick(&self.assets)?;
            self.name_popup.tick(&self.assets)?;
            self.dlc_popup.tick(&self.assets)?;
            self.update_popup.tick(&self.assets)?;
            self.sign_up_choice.tick(&self.assets)?;
            self.chat_popup.tick(&self.assets)?;
            self.signup_poster.tick(&self.assets)?;
            self.unlock_overlay.tick(&self.assets)?;
            self.sponsor_overlay.tick(&self.assets)?;
            self.slappys.tick(&self.assets)?;
            self.skate101.tick(&self.assets)?;
            self.hom_results.tick(&self.assets)?;
            self.hom_annals.tick(&self.assets)?;
            self.photo_select.tick(&self.assets)?;
            self.party_play_press.tick(&self.assets)?;
            self.throwdown_results.tick(&self.assets)?;
            self.end_challenge.tick(&self.assets)?;
            self.online_results.tick(&self.assets)?;
            self.end_small.tick(&self.assets)?;
            self.failed.tick(&self.assets)?;
            self.failed_small.tick(&self.assets)?;
            self.change_game.tick(&self.assets)?;
            self.timer.tick(&self.assets)?;
            self.big_black_timer.tick(&self.assets)?;
            self.distance.tick(&self.assets)?;
            self.throwdown_message.tick(&self.assets)?;
            if let Some(movie) = self.skate3_throwdown_message.as_mut() {
                movie.tick(&self.assets)?;
            }
            self.abd.tick(&self.assets)?;
            self.leaderboard.tick(&self.assets)?;
            self.dpo.tick(&self.assets)?;
            self.countdown.tick(&self.assets)?;
            self.voting.tick(&self.assets)?;
            if self.online_event_log_open {
                self.online_event_log.tick(&self.assets)?;
            }
            self.spectator.tick(&self.assets)?;
            self.activity_overlay.tick(&self.assets)?;
            self.activity_signup.tick(&self.assets)?;
            self.subtitle.root.tick(&self.assets)?;
            self.chyron.tick(&self.assets)?;
            for screen in self.nis_screens.values_mut() {
                screen.tick(&self.assets)?;
            }
            // Live awards have no ICE timeline to cue the exit or close the
            // movie. Use the movie clock so pause and frame rate stay in sync.
            if let Some(screen) = self.nis_screens.get_mut(&LIVE_SPOT_BANNER) {
                self.live_spot_ticks += 1;
                let lifetime = if let NisScreen::SpotOwned(m) = screen {
                    if self.live_spot_ticks == 180 {
                        m.set_state(&self.assets, 1)?;
                    }
                    226
                } else {
                    240
                };
                if self.live_spot_ticks >= lifetime {
                    self.nis_screens.remove(&LIVE_SPOT_BANNER);
                }
            }
            self.pause.tick(&self.assets)?;
            if self.pause.take_outro_complete() {
                self.screens.destroy();
            }
            self.settings.tick(&self.assets, self.main.as_mut().map(|m| &mut m.letterbox))?;
            if self.settings.take_outro_complete() {
                self.screens.destroy();
            }
            self.music_player.tick(&self.assets)?;
            if self.music_player.take_outro_complete() {
                self.screens.destroy();
            }
            self.map.tick(&self.assets)?;
            self.editor.tick(&self.assets)?;
            self.receipt.tick(&self.assets)?;
            self.jacked.tick(&self.assets)?;
            self.dimmer.tick(&self.assets)?;
            // AptLinker::Update links the loaded screens after the tick's actions.
            for screen in linked {
                match screen {
                    Screen::StartHub => self.pause.link(&self.assets)?,
                    Screen::Contacts=>self.contacts.link(&self.assets)?,
                    Screen::ReplayEditor => self.replay_editor.link(&self.assets)?,
                    Screen::TrickGuide=>self.trick_guide.link(&self.assets,&mut self.trick_guide_letterbox)?,
                    Screen::SkateProfile => self.skate_profile.link(&self.assets)?,
                    Screen::ReplayFootage => self.replay_footage.link(&self.assets)?,
                    Screen::OnlineOptions|Screen::SkateReelGeneral|Screen::SkateReelPhoto=>{
                        let i=match screen {Screen::OnlineOptions=>0,Screen::SkateReelGeneral=>1,_=>2};
                        if let Some(main)=self.main.as_mut() {self.skate_reel[i].link(&self.assets,&mut main.letterbox)?;}
                    }
                    Screen::Options => self.settings.link(&self.assets, self.main.as_mut().map(|m| &mut m.letterbox))?,
                    Screen::MusicPlayer => self.music_player.link(&self.assets)?,
                    Screen::MainMenu => {
                        if let Some(main)=self.main.as_mut() {
                            main.link(&self.assets)?;
                        }
                    }
                    Screen::Extras => {
                        if let Some(main)=self.main.as_mut() {
                            self.extras.link(&self.assets,&mut main.letterbox)?;
                        }
                    }
                    Screen::Dlc => {
                        if let Some(main)=self.main.as_mut() {
                            self.dlc.link(&self.assets,&mut main.letterbox)?;
                        }
                    }
                }
            }
            if self.music_player.take_letterbox_off() {
                self.settings.enable_letterbox(&self.assets, false, self.main.as_mut().map(|m| &mut m.letterbox))?;
            }
            // StateManagerFrontEndBase::Update asks for the screens of the states that entered.
            self.screens.update_states();
        }
        Ok(())
    }
    /// The DPO HUD's `LoadRX2Texture`: the named icon, loaded and uploaded once.
    fn resolve_dpo_icon(&mut self, renderer: &GpuRenderer) -> RenderResult<()> {
        let Some(name) = self.dpo.icon_request.take() else { return Ok(()) };
        let texture = match self.assets.ensure_dpo_icon(&name) {
            Ok((key, loaded)) => {
                if loaded {
                    let uploaded = renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?;
                    self.textures.extend(uploaded);
                }
                Some(key)
            }
            Err(_) => None,
        };
        self.dpo.set_icon(texture)
    }
    /// The sponsor overlay's `LoadRX2Texture` logos, each loaded and uploaded once.
    fn resolve_sponsor_logos(&mut self, renderer: &GpuRenderer) -> RenderResult<()> {
        for (index, path) in self.sponsor_overlay.image_requests() {
            let texture = match self.assets.ensure_rx2_image(&path) {
                Ok((key, loaded)) => {
                    if loaded {
                        let uploaded = renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?;
                        self.textures.extend(uploaded);
                    }
                    Some(key)
                }
                Err(_) => None,
            };
            self.sponsor_overlay.set_image(index, texture);
        }
        Ok(())
    }
    /// Keep Update (FrontEndManager 0x82640130) separate from the APT render
    /// list consumer (AptRender 0x829f6b20 / Render2D 0x82631a98). Intermediate
    /// catch-up ticks still execute all scripts, resource requests and sounds.
    pub(crate) fn begin_geometry_batch(&mut self) {
        self.defer_geometry = true;
    }
    pub(crate) fn finish_geometry_batch(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene) -> RenderResult<()> {
        self.defer_geometry = false;
        if std::mem::take(&mut self.geometry_pending) {
            self.draw_geometry(renderer, scene)?;
        }
        Ok(())
    }
    fn resolve_footage_textures(&mut self,renderer:&GpuRenderer)->RenderResult<()> {
        for (replay,slot) in self.replay_footage.texture_requests() {
            let (key,loaded)=self.assets.ensure_replay_thumbnail(replay,slot)?;
            if loaded {self.textures.extend(renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?);}
        }
        Ok(())
    }
    fn draw(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene) -> RenderResult<()> {
        if self.skate_profile.open()
            && let Some((key, image)) = beta_profile::portrait_image(self.beta_profile_portrait)
        {
            self.textures.extend(renderer.upload_ui_textures(std::iter::once(&image))?);
            self.assets.textures.insert(image.name.clone(), image);
            self.assets.forget_texture_suffixes();
            self.beta_profile_portrait = Some(key);
        }
        if std::mem::take(&mut self.skate3_hud_textures) {
            let uploaded = renderer.upload_ui_textures(self.assets.textures.iter()
                .filter(|(key, _)| !self.textures.contains_key(*key)).map(|(_, texture)| texture))?;
            self.textures.extend(uploaded);
        }
        self.resolve_dpo_icon(renderer)?;
        self.resolve_sponsor_logos(renderer)?;
        self.resolve_footage_textures(renderer)?;
        for (slot, thumbnail) in self.slappys.photo_requests() {
            let texture = match self.assets.ensure_career_photo(slot, thumbnail) {
                Ok(Some((key, loaded))) => {
                    if loaded { self.textures.extend(renderer.upload_ui_textures(self.assets.textures.get(&key).into_iter())?); }
                    Some(key)
                }
                Ok(None) => None,
                Err(error) => {
                    eprintln!("career: could not load photo slot {slot}: {error}");
                    None
                }
            };
            self.slappys.set_photo(slot, thumbnail, texture.as_deref());
        }
        if self.defer_geometry {
            self.geometry_pending = true;
        } else {
            self.geometry_pending = false;
            self.draw_geometry(renderer, scene)?;
        }
        // Drain sounds every update: several movie owners clear their lists
        // on the next tick. Batching geometry must not lose these events.
        self.finish_frame(renderer, scene)
    }
    /// Whether the front-end state on top, a NIS or the profile settings hide the HUD.
    fn hud_hidden(&self) -> bool {
        // StartHub gFEStateInfo.mShowHUD=HideExceptOnline; no online HUD here.
        // The sign-up poster's (32), unlock overlay's (10), end-of-challenge (8), change-game
        // (39) and movie player's (28) states hide the HUD outright, as FrontEndState_NIS and the
        // NIS HUD flag do.
        // PhoneList FE state74 has mShowHUD=Hide (82fdf348).
        self.contacts.open() || self.pause_state.visible || self.signup_poster.open || self.unlock_overlay.open || self.sponsor_overlay.open
            || self.slappys.open()
            || self.throwdown_results.open || self.end_challenge.open || self.end_small.open || self.failed.open || self.online_results.open
            || self.failed_small.open
            || self.hom_results.open || self.hom_annals.open || self.change_game.open || self.photo_select.open || self.movie_open
            || self.career.as_ref().is_some_and(|career| career.nis.hud_hidden)
            || (self.gameplay_hud_settings.is_some_and(|(hud, _)| !hud)
                && !skate2_core::gore::online_hall_of_meat())
            // gFEStateInfo[44], [45], [68] and [69]: mShowHUD Hide.
            || self.online_hub.open() || self.skate_profile.open() || (self.main.is_none() && self.online_hub_dim)
    }
    pub(crate) fn sample_revert_pop(&mut self, state: &skate2_audio::system::GameAudioState,
        world: Option<&crate::game_audio::AudioWorldInput>) {
        if skate2_core::hud_theme::current().revert_pop() {
            self.revert_pop.sample(state, world);
        } else {
            self.revert_pop = Default::default();
        }
    }

    fn draw_geometry(&mut self, renderer: &GpuRenderer, scene: &mut GpuScene) -> RenderResult<()> {
        let mut batches = Vec::new();
        let studio = skate2_core::hud_theme::current().menus();
        let size = renderer.dimensions();
        let mut presented = None;
        if self.map_facts.snapshot.visible && let Some(atlas) = &self.map_facts.snapshot.atlas {
            return skate2_core::hud_theme::with_studio_map(|| {
                let key = if atlas.tab == 0 {
                    studio_screens::regional_overview(&self.assets, size, &mut batches, atlas,
                        &self.tiles, &self.textures)?;
                    PageKey::Map
                } else {
                    studio_screens::atlas(&self.assets, size, &mut batches, &self.map, &self.map_facts,
                        self.textures.contains_key(overhead::IMAGE), &self.preview)?
                };
                self.studio_pages.animate(key, &mut batches);
                if let Some((popup, selected)) = self.map_facts.snapshot.career.as_ref().and_then(|v| v.popup) {
                    studio_screens::dialog(&self.assets, size, &mut batches, popup.title(),
                        popup.description(), popup.options(), selected, false)?;
                }
                renderer.update_marker_ui(scene, &self.textures, batches)
            });
        }
        self.assets.package_motion.begin(size);
        if studio && self.trick_guide.open() {
            studio_screens::tricks(&self.assets, size, &mut batches, &self.trick_guide)?;
            self.assets.package_motion.finish(&self.assets,&mut batches);
            self.studio_pages.animate(PageKey::Trick, &mut batches);
            return renderer.update_marker_ui(scene,&self.textures,batches);
        }
        if self.trick_guide.open() {
            for clip in [&self.trick_guide.root,&self.trick_guide_letterbox.clip] {
                flatten_projected(&self.assets,clip,IDENTITY,Colour::default(),renderer.dimensions(),&mut batches,true,None)?;
            }
            return renderer.update_marker_ui(scene,&self.textures,batches);
        }
        if self.replay_editor.open() || self.replay_footage.open() {
            flatten_projected(&self.assets,&self.dimmer.clip,IDENTITY,Colour::default(),renderer.dimensions(),&mut batches,true,None)?;
            let editor=(&self.replay_editor.root,&self.replay_editor.popup);
            let footage=(&self.replay_footage.root,&self.replay_footage.popup);
            let screens=if self.screens.over(Screen::ReplayEditor,Screen::ReplayFootage) {[footage,editor]} else {[editor,footage]};
            for (root,popup) in screens {
                let first = batches.len();
                if studio {
                    if std::ptr::eq(root, &self.replay_footage.root) {
                        if let Some(f) = &self.replay_footage.shown {
                            studio::menus::library(&self.assets,size,&mut batches,f)?;
                            presented = Some((PageKey::Library,first,batches.len()));
                        }
                    } else if self.replay_editor.open() {
                        let page = studio_screens::editor(&self.assets,size,&mut batches,&self.replay_editor)?;
                        presented = Some((page,first,batches.len()));
                    }
                } else {
                    flatten_projected(&self.assets,root,IDENTITY,Colour::default(),size,&mut batches,true,None)?;
                }
                studio_screens::popup(&self.assets,size,&mut batches,popup)?;
            }
            if let Some((key,first,end)) = presented {
                self.studio_pages.animate(key,&mut batches[first..end]);
            }
            self.assets.package_motion.finish(&self.assets,&mut batches);
            return renderer.update_marker_ui(scene,&self.textures,batches);
        }
        // gDimmer: mainmisc.swf's _level8, which AptRenderingIntegration::Render2D (0x82631a98)
        // draws first, under the 3D levels and main.swf's screens.
        if self.settings.state.page != skate2_core::ui::options::Page::Hdr
            && !studio
        {
            flatten_projected(&self.assets, &self.dimmer.clip, IDENTITY, Colour::default(),
                renderer.dimensions(), &mut batches, true, None)?;
        }
        // main.swf's gSubtitle: a _level0 ScreenLayer clip, under the loaded
        // levels the HUD and the screens use.
        flatten(&self.assets, &self.subtitle.root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
        // Focus_Left826082b0 adds the same landing offset to every 3D HUD
        // matrix's ty before projecting, including the marker phone.
        let hud_matrix = Matrix { ty: self.jolt.offset(), ..IDENTITY };
        use skate2_core::hud_theme::Setting;
        let prefs = skate2_core::hud_theme::current();
        let custom_online=studio && prefs.online_style()!=2;
        let mut dock = hud_themes::Dock::default();
        let hud_hidden = self.hud_hidden();
        if !hud_hidden {
        let start=batches.len();
        let mut navigation=Vec::new();
        self.draw_minimap(size,hud_matrix,&mut navigation)?;
        batches.extend(navigation);
        dock.navigation=start..batches.len();
        dock.compass=studio && skate2_core::hud_theme::current().index(skate2_core::hud_theme::Setting::MinimapStyle)==1;
        // The native letter movie already knows the linked 1-Up strip.
        let linked_up = self.leaderboard.shows_skate3_letters() && prefs.index(Setting::ChallengeStyle) == 3;
        let custom_challenge = studio && prefs.index(Setting::ChallengeStyle) != 2 && !linked_up;
        dock.lobby = self.leaderboard.lobby();
        let custom_board = if studio && dock.lobby {
            prefs.lobby_style() != 2
        } else { custom_challenge };
        let custom_timer = studio && prefs.index(Setting::TimerStyle) != 2;
        let objectives=batches.len();
        // ObjectiveHUD's template places hudobjective2 in g3dHUDRight.
        if custom_challenge {
            let mut right=Vec::new();
            let mut info=vec![&self.objective.root,&self.tutorial.root,
                &self.dpo.root,&self.big_black_timer.root];

            if self.distance.visible==Some(true) {info.push(&self.distance.root);}
            if let Some((_, callout)) = &self.beta_callout { info.push(callout); }
            let standings = self.leaderboard.root.visible && !self.leaderboard.studio_rows.is_empty();
            studio_screens::gameplay::captions(&self.assets,size,&mut right,&info,
                studio_screens::gameplay::Anchor::Objectives { standings })?;
            // Keep the live button prompts and vote states alongside themed objectives.
            if !custom_online {
                let start = right.len();
                flatten_projected(&self.assets, &self.voting.root, hud_matrix, Colour::default(),
                    (1280, 720), &mut right, true, None)?;
                project_gameplay_hud_right(size, &mut right[start..]);
            }
            batches.extend(right);
        } else {
            let mut layer=Vec::new();

            let start = layer.len();
            flatten_projected(&self.assets, &self.objective.root, hud_matrix, Colour::default(),
                (1280, 720), &mut layer, true, None)?;
            project_gameplay_hud_right(renderer.dimensions(), &mut layer[start..]);
            // TutorialInstructionHUD's template places hudtutorial there too.
            let start = layer.len();
            flatten_projected(&self.assets, &self.tutorial.root, hud_matrix, Colour::default(),
                (1280, 720), &mut layer, true, None)?;
            project_gameplay_hud_right(renderer.dimensions(), &mut layer[start..]);
            // LeaderboardHUD's (0x82fdb848), OnlineVotingHUD's (0x82fdb8c8) and DPOHUD's
            // (0x82fdb888) templates place theirs there too.
            for root in [&self.leaderboard.root, &self.voting.root, &self.dpo.root] {
                if custom_online && std::ptr::eq(root, &self.voting.root) {continue;}
                if studio && std::ptr::eq(root, &self.leaderboard.root) { continue; }
                let start = layer.len();
                flatten_projected(&self.assets, root, hud_matrix, Colour::default(), (1280, 720), &mut layer, true, None)?;
                project_gameplay_hud_right(renderer.dimensions(), &mut layer[start..]);
            }
            batches.extend(layer);
        }
        dock.objectives=objectives..batches.len();
        if !custom_board && studio {
            let start = batches.len();
            flatten_projected(&self.assets, &self.leaderboard.root, hud_matrix, Colour::default(),
                (1280, 720), &mut batches, true, None)?;
            project_gameplay_hud_right(size, &mut batches[start..]);
            dock.board=start..batches.len();
        }
        if custom_board {
            let first=batches.len();
            studio_screens::gameplay::board(&self.assets,size,&mut batches,&self.leaderboard)?;
            dock.board=first..batches.len();
            studio_screens::movies::penalty_overlay(&self.assets,size,&mut batches,&self.leaderboard)?;
        }
        if custom_online && self.voting.root.visible {
            studio_screens::vote(&self.assets,size,&mut batches,self.voting.rating)?;
        }
        if custom_timer {
            let first=batches.len();
            if self.timer.visible==Some(true) {
                studio_screens::gameplay::captions(&self.assets,size,&mut batches,&[&self.timer.root],studio_screens::gameplay::Anchor::Timer)?;
            }
            dock.timer=first..batches.len();
        }
        if custom_challenge {
            let first=batches.len();
            studio_screens::gameplay::history(&self.assets,size,&mut batches,&self.abd)?;
            dock.history=first..batches.len();
        }
        let score=batches.len();
        if studio {
            let mut left=Vec::new();
            if self.hud_binding.trick_display==Some(true) {
                studio_screens::gameplay::score(&self.assets,size,&mut left,&self.score,hud_matrix)?;
            }
            batches.extend(left);
        } else {
            let mut layer=Vec::new();

            if self.hud_binding.trick_display == Some(true) {
                let start = layer.len();
                flatten_hud(&self.assets, &self.score.root, hud_matrix, Colour::default(),
                    renderer.dimensions(), &mut layer)?;
                if prefs.screen_edges() {
                    native_hud::score_stage(&mut layer, start, size);
                }
            }
            batches.extend(layer);
        }
        dock.score=score..batches.len();
        if !custom_challenge {
            let first = batches.len();
            let mut layer = Vec::new();
            // ABDHUD's template (0x82fdb878) places hudabd in HUD layer 5, as the score.
            let start = layer.len();
            if studio || prefs.screen_edges() {
                native_hud::history(&self.assets,&self.abd,hud_matrix,size,&mut layer)?;
            } else {
                flatten_hud(&self.assets, &self.abd.root, hud_matrix, Colour::default(), renderer.dimensions(), &mut layer)?;
            }
            if studio || score == first {
                hud_themes::edge(&mut layer[start..], renderer.dimensions(), -1.);
            }
            batches.extend(layer);
            if studio || score == first { dock.history = first..batches.len(); }
            else { dock.score.end = batches.len(); }
        }
        if !custom_challenge && let Some((_, callout)) = &self.beta_callout {
            flatten_projected(&self.assets, callout, hud_matrix, Colour::default(), renderer.dimensions(), &mut batches, false, None)?;
        }
        // HUD2_OnlineEventLog's template (0x82fdb8b8) is placement 5 too.
        if self.online_event_log_open && !self.online_event_log_hidden {
            let start = batches.len();
            let mut events = Vec::new();
            if studio && prefs.index(Setting::EventsStyle) != 2 {
                studio_screens::gameplay::captions(&self.assets, size, &mut events,
                    &[&self.online_event_log.root], studio_screens::gameplay::Anchor::Events(&self.online_event_log.locations))?;
            } else {
                flatten_hud(&self.assets, &self.online_event_log.root, hud_matrix, Colour::default(), renderer.dimensions(), &mut events)?;
                hud_themes::edge(&mut events, renderer.dimensions(), -1.);
            }
            batches.extend(events);
            dock.events=start..batches.len();
        }
        // OnlineSpectatorOverlay's skate.TV overlay, in HUD layer 5 as the event log.
        if custom_challenge {
            let mut center=Vec::new();
            flatten(&self.assets, &self.spectator.root, hud_matrix, Colour::default(), size, &mut batches)?;
            let mut roots=vec![&self.activity_overlay.root,&self.central.root,&self.throwdown_message.root,&self.countdown.root];
            if let Some(params) = self.action_overlay.move_objects() {
                studio_screens::move_objects(&self.assets, size, &mut batches, params)?;
            } else if let Some(action) = self.action_overlay.active_panel() {
                roots.push(action);
            }
            if let Some(movie)=&self.skate3_throwdown_message {roots.push(&movie.root);}
            studio_screens::gameplay::captions(&self.assets,size,&mut center,&roots,studio_screens::gameplay::Anchor::Center(&self.abd.root))?;
            batches.extend(center);
        } else {
        flatten(&self.assets, &self.spectator.root, hud_matrix, Colour::default(), renderer.dimensions(), &mut batches)?;
        // FreeskateActivityOverlayHUD's template (0x82fdb8e8) is placement 5 as well.
        flatten(&self.assets, &self.activity_overlay.root, hud_matrix, Colour::default(), renderer.dimensions(), &mut batches)?;
        flatten(&self.assets,&self.central.root,IDENTITY,Colour::default(),renderer.dimensions(),&mut batches)?;
        // SignUpHUD's template places actionoverlay2 at placement 0, as hudcentral.
        flatten(&self.assets,&self.action_overlay.root,IDENTITY,Colour::default(),renderer.dimensions(),&mut batches)?;
        }
        if !custom_timer {
        let first = batches.len();
        // TimerHUD's (0x82fdb7d8) and ThrowDownMessageHUD's (0x82fdb7f8) templates are
        // placement 0 as well.
        flatten(&self.assets, &self.timer.root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
        if studio {
            native_hud::timer_stage(&mut batches, first, size);
            dock.timer = first..batches.len();
        }
        }
        if !custom_challenge {
        // BigBlackTimerHUD template73 (82fdb7e8) uses g3dHUDRight/type6.
        // Keep bbtimer.apt's authored transform/size; only its native layer projects it.
        let start = batches.len();
        flatten_projected(&self.assets, &self.big_black_timer.root, hud_matrix, Colour::default(),
            (1280, 720), &mut batches, true, None)?;
        project_gameplay_hud_right(renderer.dimensions(), &mut batches[start..]);
        flatten(&self.assets, &self.throwdown_message.root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
        if let Some(movie) = &self.skate3_throwdown_message {
            flatten(&self.assets, &movie.root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
        }
        // So are DistanceMeter's (0x82fdb808) and CountdownHUD's (0x82fdb828).
        flatten(&self.assets, &self.distance.root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
        flatten(&self.assets, &self.countdown.root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
        }
        let start = batches.len();
        let native_phone = studio && prefs.studio_sidekick() && prefs.index(Setting::PhoneStyle) == 2;
        let active = self.hud.active() && self.hud.visible();
        if native_phone || (active && prefs.studio_sidekick()) {
            let mut phone = Vec::new();
            let split = if native_phone {
                native_hud::phone(&self.assets, &self.root, hud_matrix, size, &mut phone,
                    active && self.previous.bumper_held, self.can_show_phone_options, quick_menu_b_row(&self.previous))?;
                phone.len()
            } else {
                studio_screens::sidekick(&self.assets, size, &mut phone, &self.previous, self.can_show_phone_options)?
            };
            let overlay = studio && self.minimap.root.visible && match prefs.index(Setting::MinimapStyle) {
                3 | 4 => true, 0 => self.studio_radar, _ => false,
            };
            if active && !overlay {
                studio_screens::phone_clock(&self.assets, size, &mut phone, self.phone_opened)?;
            }
            batches.extend(phone);
            dock.phone=start..start+split;
            dock.clock=start+split..batches.len();
        } else {
            flatten_hud(
                &self.assets,
                &self.root,
                hud_matrix,
                Colour::default(),
                renderer.dimensions(),
                &mut batches,
            )?;
            if self.hud.visible() && self.hud.state()==PhoneListState::Maximized
                && let Some(hour)=crate::weather::hour()
            {
                studio::clock(hud_matrix,renderer.dimensions(),&mut batches,hour);
            }
            hud_themes::edge(&mut batches[start..], renderer.dimensions(), -1.);
            dock.phone=start..batches.len();
        }
        }
        if self.previous.visible && !self.previous.bumper_held && !self.pause_state.visible
            && let Some((from, to)) = self.previous.subway_route
        {
            studio_screens::subway(&self.assets, renderer.dimensions(), &mut batches, from, to)?;
        }
        if self.previous.visible && !self.previous.bumper_held && !self.pause_state.visible
            && let Some(spot) = &self.public_spot
        {
            studio_screens::public_spot(&self.assets, renderer.dimensions(), &mut batches, spot)?;
        } else if self.previous.visible
            && !self.previous.bumper_held
            && !self.pause_state.visible
            && self.previous.subway_route.is_none()
            && !self.settings.on_stack()
            && let Some(label) = self.interaction.prompt
        {
            studio_screens::interaction(
                &self.assets,
                renderer.dimensions(),
                &mut batches,
                label,
                self.interaction.opacity,
            )?;
        }
        // StartHub layer2 uses the same FocusLeft matrix as HUD layer5; main.swf's _level0
        // screens draw over it.
        // FrontEndManager::ShowScreen(false) hides the hub's screen during its quit's save.
        let mut sample=0..0;
        let modern_settings = studio;
        if studio && !self.pause_state.screen_hidden {
            studio::menus::pause(&self.assets,renderer.dimensions(),&mut batches,&self.pause)?;
        } else if !self.pause_state.screen_hidden {
            flatten(&self.assets, &self.pause.root, hud_matrix, Colour::default(),
                renderer.dimensions(), &mut batches)?;
        }
        if let Some(view) = &self.online_hub.outfit {
            studio::menus::outfit(&self.assets,renderer.dimensions(),&mut batches,view)?;
        } else if custom_online {
            if let Some(menu) = self.online_hub.current_menu() {
                skate2_core::hud_theme::with_online_panel(||studio::menus::hub(&self.assets,renderer.dimensions(),&mut batches,menu))?;
            }
        } else {
            flatten(&self.assets, &self.online_hub.root, hud_matrix, Colour::default(), renderer.dimensions(), &mut batches)?;
        }
        if self.main.is_none() {
            for movie in [&self.online_custom, &self.online_freeskate] {
                if custom_online {
                    if let Some(view) = &movie.shown {
                        skate2_core::hud_theme::with_online_panel(||studio::menus::matchmaking(&self.assets,renderer.dimensions(),&mut batches,view))?;
                    }
                } else {
                    flatten_projected(&self.assets, &movie.root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches, true, None)?;
                }
            }
        }
        // FreeskateActivity_SignUp's template entry (0x82fdba18) is placement 0.
        if custom_online {
            skate2_core::hud_theme::with_online_panel(||studio_screens::activity(&self.assets,size,&mut batches,&self.activity_signup))?;
        } else {
            if let Some(root) = &self.activity_signup.root {
                flatten_projected(&self.assets, root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches, true, None)?;
            }
        }
        if studio {
            if let Some(view)=&self.contacts.shown {
                let first=batches.len();
                let mut contacts=Vec::new();
                studio::menus::services(&self.assets,size,&mut contacts,view)?;
                batches.extend(contacts);
                dock.phone=first..batches.len();
            }
            if let Some(view)=&self.change_game.shown {
                studio::menus::party_change(&self.assets,renderer.dimensions(),&mut batches,view,self.change_game.selection)?;
            }
        } else {
            flatten_projected(&self.assets, &self.contacts.root, hud_matrix, Colour::default(),
                renderer.dimensions(), &mut batches, false, None)?;
            if let Some(root) = &self.change_game.root {
                flatten(&self.assets, root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
            }
        }
        if studio {
            if self.map_facts.snapshot.visible && self.map_facts.snapshot.cursor.is_none_or(|c| c.classic) {
                let first = batches.len();
                let key = studio_screens::atlas(&self.assets,size,&mut batches,&self.map,&self.map_facts,self.textures.contains_key(overhead::IMAGE), &self.preview)?;
                presented = Some((key,first,batches.len()));
            }
        } else {
            flatten_projected(&self.assets, &self.map.root, IDENTITY, Colour::default(),
                renderer.dimensions(), &mut batches, true, Some(&self.map_facts))?;
        }
        // Options' screen 120, the music player's 35 and skate.Profile's 93 are flat screens in
        // gScreenManager (depth 12), each at the depth its ReadyScreen gave it, so the one opened
        // later draws over the others; gLetterBox (14) and gChyron (15) are above.

        studio_screens::popup(&self.assets,size,&mut batches,&self.contacts.popup)?;
        let studio_profile = studio && self.skate_profile.view().is_some_and(|v| v.beta.is_none());
        let mut projected_profile = None;
        if let Some(asset) = self.beta_profile_movie
            && let (Some(root), Some(view)) = (self.skate_profile.root.as_ref(), self.skate_profile.view())
            && let Some(snapshot) = view.beta
        {
            match beta_profile::project(&self.assets, asset, root, view, snapshot) {
                Ok(clip) => projected_profile = Some(clip),
                Err(error) => {
                    static REPORTED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
                    REPORTED.get_or_init(|| eprintln!("Beta Skate Profile: {error}"));
                }
            }
        }
        if !modern_settings && self.settings.state.page == skate2_core::ui::options::Page::Hdr {
            batches.push(calibration_panel(renderer.dimensions()));
        }
        if modern_settings {
            studio::menus::settings(&self.assets,renderer.dimensions(),&mut batches,&self.settings.state,self.settings.stick_raw)?;
            let start=batches.len();
            self.theme_preview(size,&mut batches)?;
            sample=start..batches.len();
        }
        let music_studio=studio || self.music_player.target.source.is_some()
            || (self.music_player.target.ambient.is_some() && self.music_player.target.state==skate2_core::ui::music_player::AptState::Ambient);
        if music_studio {
            studio::menus::music(&self.assets,renderer.dimensions(),&mut batches,&self.music_player.target)?;
        }
        let mut screens = vec![(Screen::Options, (!modern_settings).then_some(&self.settings.root)), (Screen::MusicPlayer, (!music_studio).then_some(&self.music_player.root)),
            (Screen::SkateProfile, projected_profile.as_ref().or(self.skate_profile.root.as_ref()))];
        screens.sort_by(|(a, _), (b, _)| if self.screens.over(*a, *b) {std::cmp::Ordering::Greater}
            else if self.screens.over(*b, *a) {std::cmp::Ordering::Less} else {std::cmp::Ordering::Equal});
        for (screen, clip) in screens {
            if screen == Screen::SkateProfile && studio_profile {
                if let Some(view) = self.skate_profile.view() {
                    studio_screens::profile(&self.assets,size,&mut batches,view)?;
                }
                continue;
            }
            let Some(clip) = clip else { continue };
            flatten_projected(&self.assets, clip, IDENTITY, Colour::default(),
                renderer.dimensions(), &mut batches, true, None)?;
        }
        if !studio {
            flatten(&self.assets, &self.map.letterbox, IDENTITY, Colour::default(),size, &mut batches)?;
        }
        if !self.settings.in_front_end() && !modern_settings {
            flatten_projected(&self.assets, &self.settings.letterbox.clip, IDENTITY, Colour::default(),
                renderer.dimensions(), &mut batches, true, None)?;
        }
        if self.hud.active() && self.hud.visible() && self.previous.bumper_held
            && !hud_hidden && !self.map_facts.snapshot.visible && !self.replay_editor.open() {
            let metrics = renderer.show_metrics().then(|| (renderer.render_fps(), self.memory.sample(renderer)));
            let start=batches.len();
            let mut bar=Vec::new();
            let media=skate2_core::phone_music::custom().then(||crate::studio_media::current().label());
            studio_screens::session_bar(&self.assets, size, &mut bar, media.as_deref().unwrap_or_else(||self.chyron.track()),
                metrics, self.session_started.elapsed(), self.phone_opened)?;
            batches.extend(bar);
            dock.session=start..batches.len();
        }
        flatten(&self.assets,&self.jacked.root,IDENTITY,Colour::default(),
            renderer.dimensions(),&mut batches)?;
        if skate2_core::gore::on(skate2_core::gore::Setting::Score) && !hud_hidden
            && matches!(self.hud_binding.hom_scoring,skate2_core::challenge::hud::Binding::Main
                | skate2_core::challenge::hud::Binding::Group(true)) {
            if studio {
                if self.hom.root.visible {
                    let first=batches.len();
                    let flat=self.flat_since.map_or(0.,|at|(at.elapsed().as_secs_f32()/0.9).min(1.));
                    let split = if prefs.index(Setting::MeatStyle) == 2 {
                        native_hud::meat(&self.assets, size, &mut batches, &self.hom.root, flat, self.session_started.elapsed().as_secs_f32())?
                    } else {
                        studio_screens::gameplay::monitor(&self.assets,size,&mut batches,self.hom.score,flat,self.session_started.elapsed().as_secs_f32())?
                    };
                    dock.bail=first..split;
                    dock.pulse=split..batches.len();
                    if prefs.index(Setting::MeatStyle) == 2 {
                        native_hud::stickers(&self.assets, size, &mut batches, &self.hom.root)?;
                    }
                }
        } else {
        flatten(&self.assets, &self.hom.root, IDENTITY, Colour::default(),
                renderer.dimensions(), &mut batches)?;
        }
        }
        if studio {
            if self.skate101.shown.is_none() && let Some(v) = &self.signup_poster.shown {
                let first = batches.len();
                studio_screens::signup(&self.assets,size,&mut batches,v)?;
                presented = Some((PageKey::SignUp,first,batches.len()));
            }
        } else {
            if let Some(root) = &self.signup_poster.root {
                flatten(&self.assets, root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
            }
        }
        // Skate101's template entry places skate101 at placement 0, drawn
        // flat; its state leaves the HUD as it is.
        if !studio && let Some(root) = &self.skate101.root {
            flatten(&self.assets, root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
        }
        // PhotoSelect's template entry (0x82fdba98) places photoselect in g3dHUDRight; its
        // state hides the HUD (gFEStateInfo[5], HudManagerShow(0)).
        if studio {
            if let Some(v) = &self.hom_results.previous {
                let first = batches.len();
                studio_screens::meat(&self.assets,size,&mut batches,v)?;
                presented = Some((PageKey::Results,first,batches.len()));
            }
            if let Some(v) = &self.photo_select.shown {
                let first = batches.len();
                studio_screens::photo(&self.assets,size,&mut batches,v)?;
                presented = Some((PageKey::Photo,first,batches.len()));
            }
            if let Some(v) = &self.party_play_press.shown {
                let first = batches.len();
                studio_screens::party(&self.assets,size,&mut batches,v)?;
                presented = Some((PageKey::SignUp,first,batches.len()));
            }
        } else {
            if let Some(root)=&self.hom_results.root {
                flatten(&self.assets,root,IDENTITY,Colour::default(),renderer.dimensions(),&mut batches)?;
            }
            if let Some(root) = &self.photo_select.root {
                let start = batches.len();
                flatten_projected(&self.assets, root, IDENTITY, Colour::default(), (1280, 720), &mut batches, true, None)?;
                project_focus_right(renderer.dimensions(), &mut batches[start..]);
            }
            // PartyPlayPressA's template entry (0x82fdb758) is eFEScreenType_2D as well.
            if let Some(root) = &self.party_play_press.root {
                flatten(&self.assets, root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
            }
        }
        if self.party_results && self.change_game.shown.is_none() {
            // Drop outgoing gameplay and replay geometry, including any
            // full-screen transition, before drawing the results and dialogs.
            batches.clear();
            presented = None;
            dock = hud_themes::Dock::default();
            sample = 0..0;
        }
        if studio {
            if self.change_game.shown.is_none()
                && let Some((view,title)) = &self.studio_pages.result
            {
                let first = batches.len();
                studio_screens::results(&self.assets,size,&mut batches,view,title)?;
                presented = Some((PageKey::Results,first,batches.len()));
            }
        } else {
            // ThrowDownEndChallengeOptions' (0x82fdb648), EndChallengeOptions' (0x82fdb5e8) and
            // EndChallengeOptions_Small's (0x82fdb5f8) template entries place their screens at
            // placement 4, the g3dSpinContainer, turned by AptIntegration's one spin.
            for root in [&self.throwdown_results.root, &self.end_challenge.root, &self.end_small.root].into_iter().flatten() {
                let start = batches.len();
                flatten_projected(&self.assets, root, IDENTITY, Colour::default(), (1280, 720), &mut batches, true, None)?;
                project_spin(renderer.dimensions(), self.spin.angle, &mut batches[start..]);
            }
            // RankedOnlineEndChallengeOptions' template entry (0x82fdbaa8) is placement 0.
            if let Some(root) = &self.online_results.root {
                flatten(&self.assets, root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
            }
            // EndChallengeOptionsFail's (0x82fdb618) and EndChallengeOptionsFail_Small's (0x82fdb628)
            // template entries are placement 0.
            for root in [&self.failed.root, &self.failed_small.root].into_iter().flatten() {
                flatten(&self.assets, root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
            }
        }
        if self.map_facts.snapshot.visible && let Some(cursor)=self.map_facts.snapshot.cursor {
            let font=self.assets.fonts.values().find(|font|font.file.eq_ignore_ascii_case("helvetica_presto")).unwrap_or(&self.assets.fonts[&self.fps_font]);
            studio::map(&self.assets,font,renderer.dimensions(),&mut batches,cursor,&self.map_facts,self.textures.contains_key(skate2_core::ui::city_map::IMAGE));
        }
        // The NIS overlay templates are placement 0 as well, each above the
        // ones opened before it (mScreenArrayDepth).
        // The Spot Owned movie can outlive the highlight. Let its timeline
        // finish without drawing the banner over the local scoreboard.
        for screen in self.nis_screens.values() {
            let Some(root) = screen.root() else { continue; };
            let banner = match screen {
                NisScreen::SpotOwned(m) => m.banner_state.map(|state| (false, state, m.banner_ticks)),
                NisScreen::KilledIt(m) => m.banner_state.map(|state| (true, state, m.banner_ticks)),
                _ => None,
            };
            if let Some((killed, state, ticks)) = banner {
                if self.party_results || !root.visible { continue; }
                if studio_screens::movies::celebration(&self.assets, renderer.dimensions(), &mut batches,
                    killed, state, ticks as f32 / 60.) { continue; }
            }
            flatten(&self.assets, root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
        }
        if studio {
            if let Some(v) = &self.skate101.shown {
                let first = batches.len();
                studio_screens::tutorial(&self.assets,size,&mut batches,v)?;
                presented = Some((PageKey::SignUp,first,batches.len()));
            } else if let Some(v) = &self.unlock_overlay.screen {
                let first = batches.len();
                studio_screens::unlock(&self.assets,size,&mut batches,v)?;
                presented = Some((PageKey::Rewards,first,batches.len()));
            }
            if self.sponsor_overlay.open {
                let first = batches.len();
                studio_screens::sponsor(&self.assets,size,&mut batches,&self.sponsor_overlay)?;
                presented = Some((PageKey::Rewards,first,batches.len()));
            }
        } else {
            // UnlockOverlay's template places unlockoverlay at placement 4, the
            // g3dSpinContainer: flattened on the stage, then turned by the spin.
            if let Some(root) = &self.unlock_overlay.root {
                let start = batches.len();
                flatten_projected(&self.assets, root, IDENTITY, Colour::default(), (1280, 720), &mut batches, true, None)?;
                project_spin(renderer.dimensions(), self.spin.angle, &mut batches[start..]);
            }
            // Sponsor's template entry places sponsoroverlay at placement 4 as well.
            if let Some(root) = &self.sponsor_overlay.root {
                let start = batches.len();
                flatten_projected(&self.assets, root, IDENTITY, Colour::default(), (1280, 720), &mut batches, true, None)?;
                project_spin(renderer.dimensions(), self.spin.angle, &mut batches[start..]);
            }
            // SlappysBlog's, SlappysArticles' and SlappysCovers' template entries are placement 0.
        }
        if studio && self.slappys.open() {
            let first = batches.len();
            studio_screens::blog(&self.assets, size, &mut batches, &self.slappys)?;
            presented = Some((PageKey::Library,first,batches.len()));
        } else if !studio {
            for root in self.slappys.roots() {
                flatten(&self.assets, root, IDENTITY, Colour::default(), renderer.dimensions(), &mut batches)?;
            }
        }
        // Annals screen128: template82fdbb58 placement0, above its parent screen.
        if studio {
            if let Some(v) = &self.hom_annals.previous {
                let first = batches.len();
                studio_screens::annals(&self.assets,size,&mut batches,v)?;
                presented = Some((PageKey::Annals,first,batches.len()));
            }
        } else {
            if let Some(root)=&self.hom_annals.root {
                flatten(&self.assets,root,IDENTITY,Colour::default(),renderer.dimensions(),&mut batches)?;
            }
        }
        if let Some((key,first,end)) = presented {
            self.studio_pages.animate(key,&mut batches[first..end]);
        } else {
            self.studio_pages.reset();
        }
        if studio {
            if let Some((popup,index))=self.pause.popup_selection {
                studio_screens::dialog(&self.assets,size,&mut batches,"ID_COMMON_WARNING_TITLE",popup.message(),&["ID_COMMON_NO","ID_COMMON_YES"],index,false)?;
            }
        } else if let Some(popup)=&self.pause.popup {
            flatten_projected(&self.assets,popup,IDENTITY,Colour::default(),renderer.dimensions(),&mut batches,true,None)?;
        }
        if custom_online {
            if let Some((title, text, options, index, cancel)) = &self.online_hub.studio_dialog {
                skate2_core::hud_theme::with_online_panel(||studio_screens::dialog(&self.assets, size, &mut batches, title, text, options, *index, *cancel))?;
            }
        } else if let Some(popup)=&self.online_hub.popup {
            flatten_projected(&self.assets,popup,IDENTITY,Colour::default(),renderer.dimensions(),&mut batches,true,None)?;
        }
        studio_screens::popup(&self.assets,size,&mut batches,&self.progression_popup)?;
        studio_screens::popup(&self.assets,size,&mut batches,&self.sign_up_choice)?;
        if studio {
            if let Some((template,index)) = self.map.popup_shown {
                studio_screens::dialog(&self.assets,size,&mut batches,template.title(),template.description(),template.options(),index,false)?;
            }
        } else if let Some(popup) = &self.map.popup {
            flatten_projected(&self.assets, popup, IDENTITY, Colour::default(),size,&mut batches,true,None)?;
        }
        studio_screens::popup(&self.assets,size,&mut batches,&self.chat_popup)?;
        self.assets.package_motion.finish(&self.assets,&mut batches);
        if let Some(tutorial) = &self.fmv.tutorial {
            flatten_projected(&self.assets,tutorial,fmv_tutorial_movie::PLACEMENT,Colour::default(),renderer.dimensions(),&mut batches,true,None)?;
        }
        if let Some(font) = self.assets.fonts.values().find(|font| font.file.eq_ignore_ascii_case("helvetica_presto"))
            .or_else(|| self.assets.fonts.get(&self.fps_font))
        {
            if skate2_core::hud_theme::current().revert_pop() {
                let first=batches.len();
                let mut cue=Vec::new();
                self.revert_pop.draw(&self.assets, font, size, &mut cue);
                batches.extend(cue);
                dock.pop=first..batches.len();
            }
        }
        // Scale each widget around its own bounds before edge docking.
        let mut spans=[&dock.navigation,&dock.phone,&dock.clock,&dock.session,&dock.pop,&dock.events,&dock.score,&dock.objectives,&dock.pulse,&dock.bail,&dock.history,&dock.timer,&dock.board,&sample];
        spans.sort_by_key(|r|r.start);
        let mut end=0;
        for span in spans {
            if span.is_empty() || span.start<end {continue;}
            crate::gpu_renderer::marker_ui::scale_group(&mut batches[end..span.start]);
            let style=skate2_core::hud_theme::current();
            let factor=style.scale()*if studio && *span!=sample {style.hud_scale()} else {1.};
            crate::gpu_renderer::marker_ui::scale_by(&mut batches[span.clone()],factor);
            end=span.end;
        }
        crate::gpu_renderer::marker_ui::scale_group(&mut batches[end..]);
        if studio {
            let relevant=self.previous.bumper_held || self.pause_state.visible || self.minimap_frame.main_challenge
                || self.map_facts.snapshot.visible || self.settings.on_stack() || self.public_spot.as_ref().is_some_and(|p|p.expanded);
            if relevant {self.attention.wake();}
            self.attention.fade(&dock,&mut batches,prefs.index(Setting::Visibility));
        }
        dock.apply(&mut batches);
        // Keep song changes independent of the session bar and passive HUD fading.
        let notice = prefs.index(Setting::SongNotice);
        if notice != 3 && self.chyron.root.visible && let Some(start) = self.chyron.started {
            let first = batches.len();
            let elapsed = start.elapsed().as_secs_f32();
            let exit = self.chyron.exit.map(|t| t.elapsed().as_secs_f32());
            if !studio_screens::movies::now_playing(&self.assets, size, &mut batches, &self.chyron.fields, elapsed, exit) {
                flatten(&self.assets, &self.chyron.root, IDENTITY, Colour::default(), size, &mut batches)?;
            }
            let group = &mut batches[first..];
            if notice == 0 {
                studio_screens::motion(group, elapsed, false);
            } else if elapsed < 0.23 {
                let phase = (1. - elapsed / 0.23).powi(2);
                for v in group.iter_mut().flat_map(|b| &mut b.vertices) {
                    if notice == 1 { v[0] -= 0.12 * phase * v[3]; }
                    v[9] *= 1. - phase;
                }
            }
        }
        if modern_settings { self.draw_workspace(size,&mut batches)?; }
        scene.marker_ui=renderer.upload_ui_batches(&self.textures,batches)?;
        Ok(())
    }
    /// The front end screen manager's work on a NIS overlay screen.
    fn apply_nis_screen(&mut self, command: ScreenCommand, title: &MissionTitle, pro: &[String; 3]) -> RenderResult<()> {
        match command {
            ScreenCommand::Create { id, template } => {
                let screen = match template {
                    TUTORIAL_GESTURE_OLLIE => NisScreen::GestureOllie(gestollie_movie::GestOllieMovie::new(&self.assets)?),
                    SPOT_OWNED => NisScreen::SpotOwned(ownthespot_movie::OwnTheSpotMovie::new(&self.assets)?),
                    SPOT_FOUND => NisScreen::SpotFound(spotfound_movie::SpotFoundMovie::new(&self.assets)?),
                    SPOT_KILLED => NisScreen::KilledIt(killedit_movie::KilledItMovie::new(&self.assets)?),
                    PHOTO_TREATMENT => NisScreen::PhotoTreatment(phototreatment_movie::PhotoTreatmentMovie::new(&self.assets, phototreatment_movie::ASSET)?),
                    FIXED_PHOTO_TREATMENT => NisScreen::PhotoTreatment(phototreatment_movie::PhotoTreatmentMovie::new(&self.assets, phototreatment_movie::FIXED)?),
                    NON_FIXED_PHOTO_TREATMENT => NisScreen::PhotoTreatment(phototreatment_movie::PhotoTreatmentMovie::new(&self.assets, phototreatment_movie::NON_FIXED)?),
                    PRO_BIO_INFO => NisScreen::ProBio(pro_bio_movie::ProBioMovie::new(&self.assets)?),
                    GVR_REGULAR => NisScreen::Gvr(gvr_movie::GvrMovie::new(&self.assets, gvr_movie::REGULAR)?),
                    GVR_GOOFY => NisScreen::Gvr(gvr_movie::GvrMovie::new(&self.assets, gvr_movie::GOOFY)?),
                    SAN_VAN_TV => NisScreen::SanVanTv(sanvantv_movie::SanVanTvMovie::new(&self.assets)?),
                    _ => {
                        eprintln!("marker UI: NIS overlay screen template {template} not ported");
                        NisScreen::Unported
                    }
                };
                if id == LIVE_SPOT_BANNER {
                    self.live_spot_ticks = 0;
                }
                self.nis_screens.insert(id, screen);
            }
            ScreenCommand::SetState { id, state } => {
                if let Some(screen) = self.nis_screens.get_mut(&id) {
                    screen.set_state(&self.assets, state, title, pro)?;
                }
            }
            ScreenCommand::Destroy { id } => {
                if let Some(list) = self.nis_screens.get_mut(&id).and_then(NisScreen::sounds) {
                    self.pending_sounds.append(list);
                }
                self.nis_screens.remove(&id);
            }
        }
        Ok(())
    }
    fn set_state(
        &mut self,
        state: ScreenState,
        permissions: MarkerPermissions,
        b_row: Option<&str>,
    ) -> RenderResult<()> {
        let minimized = self.data.minimized_menu(self.alert_facts);
        let quick = self.root.named(&["mcQuickMenu"])?;
        match state {
            ScreenState::Hidden => quick.goto(&self.assets, "hidden")?,
            ScreenState::Minimized => update_minimized_menu(quick, &self.assets, minimized)?,
            ScreenState::MaximizedWithOptions | ScreenState::MaximizedMarkerOnly => {
                quick.goto(&self.assets, "maximized")?;
                quick.named(&["mQuickOpen"])?.goto(
                    &self.assets,
                    if state == ScreenState::MaximizedWithOptions {
                        "main"
                    } else {
                        "main2"
                    },
                )?;
                self.refresh(permissions, b_row)?;
            }
            ScreenState::RefreshMarkerPermissions => self.refresh(permissions, b_row)?,
            ScreenState::TrySetMarker => quick
                .named(&["mQuickOpen", "mTextHelp1"])?
                .goto(&self.assets, "pulse")?,
            ScreenState::TryUseMarker => {} // Original SetState52 only traces.
        }
        Ok(())
    }
    /// The quick menu's rows; with `b_row`, the options row is that B command (PC port addition:
    /// an online game's Spectate, Party Play's Instant Restart): its text, and its button (the
    /// unnamed one at depth 28 of `main`) B in place of the placement's own.
    fn refresh(&mut self, p: MarkerPermissions, b_row: Option<&str>) -> RenderResult<()> {
        /// `main`'s button beside the options row.
        const OPTIONS_BUTTON_DEPTH: i32 = 28;
        let menu = self.root.named(&["mcQuickMenu", "mQuickOpen"])?;
        for (help, allowed, label) in [
            ("mTextHelp0", p.use_allowed, "ID_PHONELIST_GOTO_MARKER"),
            ("mTextHelp1", p.set_allowed, "ID_PHONELIST_PLACE_MARKER"),
            ("mTextHelp2", true, "ID_PHONELIST_OPTIONS_TITLE"),
        ] {
            let text = menu.named(&[help, "mText"])?;
            if help != "mTextHelp2" {
                text.goto(&self.assets, if allowed { "enabled" } else { "disabled" })?;
            }
            text.named(&["labelText"])?.text = Some(match b_row {
                Some(command) if help == "mTextHelp2" => command.encode_utf16().collect(),
                _ => self.assets.strings[label].clone(),
            });
        }
        if let Some(button) = menu.children.get_mut(&OPTIONS_BUTTON_DEPTH) {
            let image = if b_row.is_some() { Some("B".to_owned()) } else { button.clip.properties.get("mButtonImage").cloned() };
            if let Some(image) = image {
                button.clip.named(&["mButtonRender"])?.properties.insert("_test".into(), image);
            }
        }
        for name in ["labelText", "labelText_glow"] {
            menu.named(&["mcTextHeader", name])?.text =
                Some(self.assets.strings["ID_PHONELIST_TITLE"].clone());
        }
        Ok(())
    }
}

fn time_travel_prompt(root: &mut Clip, visible: bool, contacts: bool, action: &str) {
    let Ok(menu) = root.named(&["mcQuickMenu", "mQuickOpen"]) else { return };
    const TEXT: i32 = i32::MAX - 1;
    const BUTTON: i32 = i32::MAX;
    if !visible || !contacts {
        menu.children.remove(&TEXT);
        menu.children.remove(&BUTTON);
        return;
    }
    if menu.children.contains_key(&BUTTON) {
        if let Some(child) = menu.children.get_mut(&TEXT)
            && let Ok(label) = child.clip.named(&["mText", "labelText"]) {
            label.text = Some(action.encode_utf16().collect());
        }
        return;
    }
    let Some(mut text) = menu.children.values().find(|child| child.entry.name.as_deref() == Some("mTextHelp2")).cloned() else { return };
    let Some(mut button) = menu.children.get(&28).cloned() else { return };
    let Ok(label) = text.clip.named(&["mText", "labelText"]) else { return };
    let Ok(icon) = button.clip.named(&["mButtonRender"]) else { return };
    label.text = Some(action.encode_utf16().collect());
    icon.properties.insert("_test".into(), "B".into());
    for row in [&mut text, &mut button] {
        row.entry.name = None;
        row.entry.events.clear();
        row.entry.matrix.tx += 160.;
    }
    menu.children.insert(TEXT, text);
    menu.children.insert(BUTTON, button);
}

/// LB's quick menu's B command in its options row (PC port addition), by its label.
fn quick_menu_b_row(facts: &MarkerHudSnapshot) -> Option<&'static str> {
    if facts.spectate {
        Some("Spectate")
    } else if facts.instant_restart {
        Some("Instant Restart")
    } else if facts.subway.is_some() {
        facts.subway
    } else if facts.time_travel {
        Some("Time Travel")
    } else {
        None
    }
}

/// `hudphonelist.UpdateMinimizedMenu`: the quick menu plays `minimized` under
/// ID_PHONELIST_USE_PHONE, its alert line shown only for an alert, and each icon slot plays its
/// label; with nothing to show it plays `hidden`.
fn update_minimized_menu(quick: &mut Clip, assets: &Assets, menu: MinimizedMenu) -> RenderResult<()> {
    let (icons, alert) = match menu {
        MinimizedMenu::Hidden => return quick.goto(assets, "hidden"),
        MinimizedMenu::Services(icons) => (icons, None),
        MinimizedMenu::Alert(text) => (["off"; 2], Some(text)),
    };
    quick.goto(assets, "minimized")?;
    for name in ["labelText", "labelText_glow"] {
        quick.named(&["mcTextHeader", name])?.text = Some(assets.strings["ID_PHONELIST_USE_PHONE"].clone());
    }
    let line = quick.named(&["mAlert"])?;
    line.visible = alert.is_some();
    if let Some(text) = alert {
        for name in ["labelText", "labelTextGlow"] {
            line.named(&["mTextAlert", name])?.text = Some(assets.strings[text].clone());
        }
    }
    for (slot, label) in icons.into_iter().enumerate() {
        quick.named(&[&format!("mIconServices{slot}")])?.goto(assets, label)?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Colour {
    scale: [u8; 4],
    bias: [u8; 4],
}
impl Default for Colour {
    fn default() -> Self {
        Self {
            scale: [255; 4],
            bias: [0; 4],
        }
    }
}
fn rgba(value: u32) -> [u8; 4] {
    [
        (value >> 16) as u8,
        (value >> 8) as u8,
        value as u8,
        (value >> 24) as u8,
    ]
}
impl Colour {
    fn append(self, scale: u32, bias: u32) -> Self {
        let s = rgba(scale);
        let b = rgba(bias);
        Self {
            scale: std::array::from_fn(|i| {
                ((f32::from(self.scale[i]) * f32::from(s[i])) * f32::from_bits(0x3b808081)) as u8
            }),
            bias: std::array::from_fn(|i| self.bias[i].saturating_add(b[i])),
        }
    }
    fn apply(self, colour: [f32; 4]) -> [f32; 4] {
        std::array::from_fn(|i| {
            colour[i].mul_add(
                f32::from(self.scale[i]) * f32::from_bits(0x3b808081),
                f32::from(self.bias[i]) * f32::from_bits(0x3b808081),
            )
        })
    }
}
fn point(m: Matrix, p: [f32; 2]) -> [f32; 2] {
    [
        m.c.mul_add(p[1], m.a * p[0]) + m.tx,
        m.d.mul_add(p[1], m.b * p[0]) + m.ty,
    ]
}
/// The PC port's `shape_bands` property: a shape drawn in horizontal bands, each
/// `[source_top, source_bottom, top, bottom]` drawing the shape between its first two heights
/// stretched between the last two, and the rest of the shape left out.
fn shape_bands(bands: &[[f32; 4]]) -> String {
    bands.iter().map(|band| band.map(|height| height.to_string()).join(",")).collect::<Vec<_>>().join(";")
}
fn parse_shape_bands(value: &str) -> RenderResult<Vec<[f32; 4]>> {
    value.split(';').map(|band| -> RenderResult<[f32; 4]> {
        let heights = band.split(',').map(str::parse).collect::<Result<Vec<f32>, _>>()?;
        heights.try_into().map_err(|_| "shape band is not four heights".into())
    }).collect()
}
/// A triangle list drawn in `bands` (`shape_bands`): each point to draw, with the shape's point
/// it shows.
fn band_triangles(triangles: &[[f32; 2]], bands: &[[f32; 4]]) -> Vec<([f32; 2], [f32; 2])> {
    let mut out = Vec::new();
    for triangle in triangles.chunks_exact(3) {
        for &[source_top, source_bottom, top, bottom] in bands {
            let polygon = clip_at(&clip_at(triangle, source_top, true), source_bottom, false);
            let scale = (bottom - top) / (source_bottom - source_top);
            for i in 1..polygon.len().saturating_sub(1) {
                for p in [polygon[0], polygon[i], polygon[i + 1]] {
                    out.push(([p[0], (p[1] - source_top).mul_add(scale, top)], p));
                }
            }
        }
    }
    out
}
/// The part of a convex polygon below the height `at` (at greater heights) or, without `below`,
/// above it.
fn clip_at(polygon: &[[f32; 2]], at: f32, below: bool) -> Vec<[f32; 2]> {
    let inside = |p: [f32; 2]| if below { p[1] >= at } else { p[1] <= at };
    let mut out = Vec::with_capacity(polygon.len() + 1);
    for (i, &p) in polygon.iter().enumerate() {
        let q = polygon[(i + 1) % polygon.len()];
        if inside(p) {
            out.push(p);
        }
        if inside(p) != inside(q) {
            let t = (at - p[1]) / (q[1] - p[1]);
            out.push([(q[0] - p[0]).mul_add(t, p[0]), at]);
        }
    }
    out
}

/// SetApt3DFocusLeftMatrix826082b0, default angle11.25/distance624.
/// Native inverse-view cancels the same APT camera's view. ViewMan::Init
/// 8284911c copies perspective60deg,near1,far10000 into camera7. Native
/// projection82840770 uses radians*2/pi (not a conventional tan-half-FOV).
fn project(p: [f32; 2], (width, height): (u32, u32)) -> [f32; 4] {
    static PROJECTION: std::sync::OnceLock<skate2_core::ui::apt_projection::FocusLeftProjection> =
        std::sync::OnceLock::new();
    let mut clip = PROJECTION
        .get_or_init(|| skate2_core::ui::apt_projection::FocusLeftProjection::new(11.25, 624.))
        .project(p);
    let aspect = width as f32 / height.max(1) as f32;
    clip[0] *= ((16. / 9.) / aspect).min(1.);
    clip[1] *= (aspect / (16. / 9.)).min(1.);
    clip
}
fn vertex(m: Matrix, p: [f32; 2], uv: [f32; 2], colour: [f32; 4], size: (u32, u32), flat: bool) -> [f32; 10] {
    let p = point(m, p);
    let c = if flat {
        // HOMScoringHUD template type0: original 1280x720 2D stage.
        let aspect = size.0 as f32 / size.1.max(1) as f32;
        [(p[0] / 640. - 1.) * ((16. / 9.) / aspect).min(1.),
         (1. - p[1] / 360.) * (aspect / (16. / 9.)).min(1.), 0., 1.]
    } else { project(p, size) };
    [
        c[0], c[1], c[2], c[3], uv[0], uv[1], colour[0], colour[1], colour[2], colour[3],
    ]
}
// Shade only the selectors. Keep the scene visible at actual output levels.
fn calibration_panel(size: (u32, u32)) -> Batch {
    Batch {
        texture: None,
        wrapped: false,
        vertices: quad(IDENTITY, [441., 182., 799., 510.], [0., 0., 1., 1.],
            [0.012, 0.016, 0.022, 0.86], size, true),
    }
}

fn quad(
    m: Matrix,
    bounds: [f32; 4],
    uv: [f32; 4],
    colour: [f32; 4],
    size: (u32, u32),
    flat: bool,
) -> Vec<[f32; 10]> {
    let p = [
        [bounds[0], bounds[1]],
        [bounds[2], bounds[1]],
        [bounds[2], bounds[3]],
        [bounds[0], bounds[3]],
    ];
    let t = [
        [uv[0], uv[1]],
        [uv[2], uv[1]],
        [uv[2], uv[3]],
        [uv[0], uv[3]],
    ];
    [0, 1, 2, 0, 2, 3]
        .map(|i| vertex(m, p[i], t[i], colour, size, flat))
        .to_vec()
}
fn flatten_hud(assets:&Assets,clip:&Clip,m:Matrix,colour:Colour,size:(u32,u32),out:&mut Vec<Batch>)->RenderResult<()> {
    flatten_masked(assets,clip,m,colour,size,out,flat_stage(clip),None,&mut MaskDepth::default())
}

fn flatten(
    assets: &Assets,
    clip: &Clip,
    m: Matrix,
    colour: Colour,
    size: (u32, u32),
    out: &mut Vec<Batch>,
) -> RenderResult<()> {
    flatten_projected(assets, clip, m, colour, size, out, flat_stage(clip), None)
}
fn flat_stage(clip:&Clip)->bool {
    // Projection belongs to the screen, not an imported control's asset.
    // eFEScreenType_2D (0) templates draw on camera 8's flat stage, as do
    // main.swf's own layers (letterbox, subtitle): SignUpHUD 0x82fdb8f8,
    // SignUp_Poster 0x82fdb488, Skate101 0x82fdbbc8, the NIS overlays
    // 0x82fdb458..0x82fdb688, PhotoTreatment 0x82fdb728, Pro_Bio_Info
    // 0x82fdb5b8, gestollie 0x82fdbb88, the GVR badges 0x82fdbb98/0x82fdbba8
    // NISSanVanTV 0x82fdbbd8 and the fixed and non-fixed photo treatments
    // 0x82fdb738/0x82fdb748, PartyPlayPressA 0x82fdb758, PartyPlayChangeGame 0x82fdb768,
    // TimerHUD 0x82fdb7d8, ThrowDownMessageHUD 0x82fdb7f8, CountdownHUD 0x82fdb828,
    // EndChallengeOptionsFail 0x82fdb618, EndChallengeOptionsFail_Small 0x82fdb628 and
    // RankedOnlineEndChallengeOptions 0x82fdbaa8 among them.
    matches!(clip.asset, 3 | 9 | 11 | 13 | 14 | 32 | 33 | 35 | 36 | 37..=47 | 52 | 54 | 55 | 58 | 68 | 70 | 80 | 81 | 83 | 112)
}
/// The letterbox's children the port carries to the window's edges: the bars and their film
/// strips (`mcLetterbox`, character 24, depths 1, 4, 20 and 23), stretched to a wider window's
/// width, and the page title and buttons (`mInfo`, character 11, depths 3 and 1), all of them
/// moved to a narrower window's top and bottom (`letterbox_edge_shift`). What the strips draw
/// beyond the stage belongs to the bars there, so none of it is left out as off the stage.
fn letterbox_edge(clip: &Clip, depth: i32) -> bool {
    clip.asset == 11 && matches!((clip.character, depth), (24, 1 | 4 | 20 | 23) | (11, 1 | 3))
}

/// PC tall-window adaptation, as the backgrounds fill wide windows: in a window narrower than
/// 16:9 the letterbox's bars keep to the window's top and bottom edges rather than the
/// stage's. `mcLetterbox` (letterbox character 24) places the top bar and its film strip at
/// depths 20 and 23 and the bottom ones at 1 and 4; its `mInfo` (character 11) holds the page
/// title (`mTitle`, depth 3) in the top bar and the buttons (`mcBottomMenu`, depth 1) in the
/// bottom one. Answers the stage y shift of the child at `depth`.
fn letterbox_edge_shift(clip: &Clip, depth: i32, (width, height): (u32, u32)) -> f32 {
    if clip.asset != 11 {
        return 0.;
    }
    let fit = (width as f32 / height.max(1) as f32 / (16. / 9.)).min(1.);
    let shift = 360. * (1. - fit) / fit;
    match (clip.character, depth) {
        (24, 20 | 23) | (11, 3) => -shift,
        (24, 1 | 4) | (11, 1) => shift,
        _ => 0.,
    }
}
#[derive(Clone, Debug, Default)]
struct MapRenderFacts {
    snapshot: skate2_core::ui::map_menu::MapMenuSnapshot,
    locations: Vec<skate2_core::ui::map_menu::MapLocation>,
    /// World X/Z and Actor heading; retained while FRONTEND owns pause.
    player: Option<([f32; 2], f32)>,
}
fn flatten_projected(
    assets: &Assets, clip: &Clip, m: Matrix, colour: Colour,
    size: (u32, u32), out: &mut Vec<Batch>, flat: bool, map: Option<&MapRenderFacts>,
) -> RenderResult<()> {
    let start=out.len();
    flatten_masked(assets, clip, m, colour, size, out, flat, map, &mut MaskDepth::default())?;
    if clip.asset!=11 && map.is_none() {
        hud_themes::panel(&mut out[start..],size);
    }
    Ok(())
}
/// One clip and its display list while a movie draws; what the clip draws itself is hidden
/// where the movie's masks hold depth 0 at that moment.
fn flatten_masked(
    assets: &Assets, clip: &Clip, m: Matrix, colour: Colour, size: (u32, u32),
    out: &mut Vec<Batch>, flat: bool, map: Option<&MapRenderFacts>, mask: &mut MaskDepth,
) -> RenderResult<()> {
    if !clip.visible || (colour.scale[3] == 0 && colour.bias[3] == 0) {
        return Ok(());
    }
    let start = out.len();
    let mut fitted = false;
    if let Some(texture)=clip.properties.get("cac_texture") {
        let texture=assets.texture(texture)?;
        let bounds=pause_movie::bounds(clip,assets)?.ok_or("CAC image component has no authored bounds")?;
        out.push(Batch {texture:Some(texture.name.clone()),wrapped:false,
            vertices:quad(m,[bounds.left,bounds.top,bounds.right,bounds.bottom],
                [0.,0.,1.,1.],colour.apply([1.;4]),size,flat)});
        mask.finish(assets, clip, &mut out[start..], size, fitted);
        return Ok(());
    }
    let colour=if let Some(value)=clip.properties.get("cac_colour") {
        // swatch_renderer sets RGB transform while retaining inherited alpha.
        let rgb=rgba(value.parse::<u32>()?);
        let painted=colour.apply(rgb.map(|v|f32::from(v)/255.));
        Colour {scale:[0,0,0,colour.scale[3]],bias:[
            (painted[0]*255.) as u8,(painted[1]*255.) as u8,(painted[2]*255.) as u8,colour.bias[3]]}
    } else {colour};
    if clip.properties.get("_type").map(String::as_str)==Some("CustomTimeline") {
        replay_editor_movie::draw_timeline(assets,clip,m,colour,size,out,flat)?;
        mask.finish(assets, clip, &mut out[start..], size, fitted);
        return Ok(());
    }
    if clip.properties.get("_type").map(String::as_str) == Some(stick_preview::TYPE) {
        stick_preview::draw(clip, m, colour, size, out, flat)?;
        mask.finish(assets, clip, &mut out[start..], size, fitted);
        return Ok(());
    }
    if let Some(kind) = clip.properties.get("_type").map(String::as_str).filter(|kind| colour_picker::draws(kind)) {
        colour_picker::draw(clip, kind, m, colour, size, out, flat)?;
        mask.finish(assets, clip, &mut out[start..], size, fitted);
        return Ok(());
    }
    if clip.properties.get("_type").map(String::as_str) == Some("MapRenderComponent") {
        render_map_component(assets, clip, m, size, out, flat, map)?;
        mask.finish(assets, clip, &mut out[start..], size, fitted);
        return Ok(());
    }
    if clip.properties.get("_type").map(String::as_str) == Some("MiniMapComponent") {
        return Ok(()); // Custom drawing at depth3 belongs to draw_minimap.
    }
    if clip.properties.get("_type").map(String::as_str) == Some("CustomButton") {
        let button = clip
            .properties
            .get("_test")
            .ok_or("CustomButton has no texture name")?;
        let t = assets.texture(&format!("button_{button}.Texture"))?;
        out.push(Batch {
            texture: Some(t.name.clone()),
            wrapped: false,
            vertices: quad(
                m,
                [-24., -24., t.width as f32 - 24., t.height as f32 - 24.],
                [0., 0., 1., 1.],
                colour.apply([1.; 4]),
                size,
                flat,
            ),
        });
        mask.finish(assets, clip, &mut out[start..], size, fitted);
        return Ok(());
    }
    match clip.definition(assets)? {
        Character::Shape { .. } => {
            // PC window adaptation: stretch background artwork only.
            // Original APT: map19 is the backdrop, letterbox3 the 1280-wide
            // bars, dimmer2 the 1280x720 textured screen, subtitle1 the
            // 1280-wide band behind a subtitle, and challenge_signup's
            // intro/outro transition: field30 and film37 (1280x720), the
            // strip42/44/47/51, its dust33 and light58/64, which no other
            // part of the poster draws. sk8popup2, receipt1, challengefailed2
            // and challengefailed_small2 (each failure screen's 1280x720 dim),
            // Skate101's shape2 and ranked_results_overall's shape8 are the
            // screens' full-stage backgrounds, separate from their panels.
            // Keep their authored matrices/UVs/fades and all foreground
            // geometry unchanged. Every one fills a wider window's width, and
            // one as tall as the stage a narrower window's height.
            let background = flat && matches!((clip.asset, clip.character),
                (9, 19) | (11, 3) | (12, 2) | (25, 2) | (36, 1)
                | (33, 30 | 33 | 37 | 42 | 44 | 47 | 51 | 58 | 64) | (74, 1) | (81, 1)
                | (challenge_failed_movie::ASSET | challenge_failed_small_movie::ASSET, 2)
                | (skate101_movie::ASSET, 2) | (online_results_movie::ASSET, 8));
            fitted = background;
            let background_width = if background {
                (size.0 as f32 / size.1.max(1) as f32 / (16. / 9.)).max(1.)
            } else { 1. };
            let bands = clip.properties.get("shape_bands").map(|s| parse_shape_bands(s)).transpose()?;
            if let Some(shape) = assets.movies[clip.asset]
                .geometry
                .shape(clip.character as i32)
            {
                let (top, bottom) = shape.elements.iter().flat_map(|e| &e.positions)
                    .map(|&p| point(m, p)[1])
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(top, bottom), y| (top.min(y), bottom.max(y)));
                if std::env::var_os("SKATE2_TRACE_LETTERS").is_some() && (clip.asset == 57 || clip.asset + 2 >= assets.movies.len()) {
                    static SEEN: std::sync::Mutex<Vec<(usize, u32)>> = std::sync::Mutex::new(Vec::new());
                    if let Ok(mut seen) = SEEN.lock() && !seen.contains(&(clip.asset, clip.character)) {
                        seen.push((clip.asset, clip.character));
                        let (left, right) = shape.elements.iter().flat_map(|e| &e.positions).map(|&p| point(m, p)[0]).fold((f32::INFINITY, f32::NEG_INFINITY), |(l, r), x| (l.min(x), r.max(x)));
                        eprintln!("letters draw: asset {} shape {} x {left}..{right} y {top}..{bottom} m {m:?} size {size:?}", clip.asset, clip.character);
                    }
                }
                let background_height = if background && bottom - top >= 719. {
                    (size.1 as f32 / size.0.max(1) as f32 * (16. / 9.)).max(1.)
                } else { 1. };
                for e in &shape.elements {
                    if e.kind == GeometryKind::Line {
                        continue;
                    }
                    let texture =
                        if e.kind == GeometryKind::Solid {
                            None
                        } else {
                            Some(assets.texture(&format!(
                                "{}_textures\\{}.Texture",
                                assets.movies[clip.asset].texture_owner,
                                e.texture_id
                            ))?)
                        };
                    let c = colour.apply(e.colour);
                    if c[3] <= 0. {
                        continue;
                    }
                    let to_vertex = |(p, source): ([f32; 2], [f32; 2])| {
                        let uv = texture.map_or([0.; 2], |t| {
                            let q = point(e.texture_matrix, source);
                            [q[0] / t.width as f32, q[1] / t.height as f32]
                        });
                        let mut v = vertex(m, p, uv, c, size, flat);
                        v[0] *= background_width;
                        v[1] *= background_height;
                        v
                    };
                    let vertices = if let Some(bands) = &bands {
                        band_triangles(&e.positions, bands).into_iter().map(to_vertex).collect()
                    } else {
                        e.positions.iter().map(|&p| to_vertex((p, p))).collect()
                    };
                    out.push(Batch {
                        texture: texture.map(|t| t.name.clone()),
                        wrapped: e.kind == GeometryKind::TextureWrapped,
                        vertices,
                    });
                }
            }
        }
        Character::Text(text) => {
            let definition = assets.movies[clip.asset]
                .movie
                .characters
                .get(text.font_id as usize)
                .and_then(Option::as_ref)
                .ok_or("APT text font absent")?;
            let Character::Font { name, .. } = definition else {
                return Err("APT font ID not a font".into());
            };
            let name = clip.properties.get("text_font").unwrap_or(name);
            let font = assets.apt_font(name)?;
            let t = assets
                .textures
                .get(&font.texture)
                .ok_or("font atlas missing")?;
            let units = clip.text.as_deref().ok_or("APT text was not initialized")?;
            // Original button_menu.SetInfo changes its TextFormat at runtime.
            let height = clip.properties.get("text_height")
                .map(|s| s.parse::<f32>()).transpose()?.unwrap_or(text.height);
            let text_colour = clip.properties.get("text_colour")
                .map(|s| s.parse::<u32>()).transpose()?.unwrap_or(text.colour);
            let scale = font.scale.map(|s| s * height);
            let c = colour.apply(rgba(text_colour).map(|v| f32::from(v) * f32::from_bits(0x3b808081)));
            let mut vertices = Vec::new();
            let width = clip.properties.get("text_width").map(|s|s.parse::<f32>()).transpose()?.unwrap_or(text.bounds.right-text.bounds.left);
            let multiline = clip.properties.get("text_multiline").map_or(text.multiline, |s|s=="true");
            let lines = native_text_lines(units, multiline, width, |c| {
                font.metrics.mapped_glyph(c).map_or(0., |g| g.advance * scale[0])
            });
            // PC: the text between the highlight marks (a prompt's Ctrl+A) sits on a selection's
            // blue, in white; the marks draw nothing.
            let mut highlighting = false;
            let mut highlights = Vec::new();
            for (line_index, line) in lines.into_iter().enumerate() {
                let extent = line
                    .iter()
                    .filter_map(|&c| font.metrics.mapped_glyph(c))
                    .map(|g| g.advance * scale[0])
                    .sum::<f32>();
                let left=clip.properties.get("text_left").map(|s|s.parse::<f32>()).transpose()?.unwrap_or(text.bounds.left);
                let top=clip.properties.get("text_top").map(|s|s.parse::<f32>()).transpose()?.unwrap_or(text.bounds.top);
                let alignment=clip.properties.get("text_alignment").map(|s|s.parse::<u32>()).transpose()?.unwrap_or(text.alignment as u32);
                let align = match alignment {
                    0 => 0.,
                    1 => width - extent,
                    2 => (width - extent) * 0.5,
                    _ => return Err("unhandled APT text alignment".into()),
                };
                // AllocateString82601fe0 supplies line offsets0,0 and scale1.
                let y = top + line_index as f32 * font.metrics.line_height * scale[1];
                let mut pen = left + align;
                let mut span: Option<[f32; 2]> = None;
                let mut lit = Vec::with_capacity(line.len());
                for &unit in line {
                    match unit {
                        TEXT_HIGHLIGHT_START => highlighting = true,
                        TEXT_HIGHLIGHT_END => highlighting = false,
                        _ => {
                            let Some(glyph) = font.metrics.mapped_glyph(unit) else { continue };
                            let advance = glyph.advance * scale[0];
                            if highlighting {
                                span = Some(span.map_or([pen, pen + advance], |[from, _]| [from, pen + advance]));
                            }
                            pen += advance;
                            lit.push(highlighting);
                        }
                    }
                }
                if let Some([from, to]) = span {
                    highlights.push([from, y, to, font.metrics.line_height.mul_add(scale[1], y)]);
                }
                let white = colour.apply([1.0; 4]);
                for ((bounds, uv), lit) in glyph_quads(font, t, line, scale, [left + align, y]).zip(lit.into_iter().chain(std::iter::repeat(false))) {
                    vertices.extend(quad(m, bounds, uv, if lit { white } else { c }, size, flat));
                }
            }
            if !highlights.is_empty() {
                let blue = colour.apply(TEXT_HIGHLIGHT_COLOUR);
                out.push(Batch {
                    texture: None,
                    wrapped: false,
                    vertices: highlights.into_iter().flat_map(|bounds| quad(m, bounds, [0.0; 4], blue, size, flat)).collect(),
                });
            }
            out.push(Batch {
                texture: Some(t.name.clone()),
                wrapped: false,
                vertices,
            });
        }
        Character::Bitmap { .. } => {
            return Err("standalone marker bitmap requires placement implementation".into());
        }
        Character::Sprite(_) | Character::Animation(_) | Character::Font { .. } => {}
    }
    mask.finish(assets, clip, &mut out[start..], size, fitted);
    // AptDecoupleTreeTraversal (0x82a003d0) walks the display list in depth order. A
    // placement whose clip depth is below 0x8000 as u16 is a mask (0x82a004c8):
    // AptDecoupleClippedTreeTraversal (0x829f8bf8) Adds its geometry and that of each
    // following sibling past its clip depth. The siblings up to the clip depth draw under it,
    // a mask among them as content, and the first sibling past it or the list's end Subtracts
    // the same geometry (AptDecoupleTreeTraversalClipper 0x829f8a88).
    let children: Vec<_> = clip.children.iter().collect();
    let mut active: Option<(i16, std::ops::Range<usize>)> = None;
    let mut index = 0;
    while let Some(&(&depth, child)) = children.get(index) {
        if !active.as_ref().is_some_and(|(clip_depth, _)| *clip_depth >= depth as i16) {
            if let Some((_, geometry)) = active.take() {
                mask_siblings(assets, &children[geometry], m, colour, mask, MaskOperation::Subtract)?;
            }
            if (child.entry.clip_depth as u32 & 0xffff) < 0x8000 {
                if !flat {
                    return Err("Apt mask on a perspective level not ported".into());
                }
                let clip_depth = child.entry.clip_depth as i16;
                let mut end = index + 1;
                while children.get(end).is_some_and(|&(&next, _)| next as i16 > clip_depth) {
                    end += 1;
                }
                mask_siblings(assets, &children[index..end], m, colour, mask, MaskOperation::Add)?;
                active = Some((clip_depth, index..end));
                index = end;
                continue;
            }
        }
        // The native trick timer parks unused wedges beyond the stage. Moving
        // its whole display list to a Studio dock would bring them back on screen.
        if clip.asset==2 && clip.character==56 && (7..=17).contains(&depth)
            && (child.entry.matrix.tx < -100. || child.entry.matrix.ty > 180.)
            && skate2_core::hud_theme::current().menus()
        {
            index+=1;
            continue;
        }
        let mut m = concatenate(m, child.entry.matrix);
        let shift = if flat { letterbox_edge_shift(clip, depth, size) } else { 0. };
        m.ty += shift;
        let colour = colour.append(child.entry.colour_scale, child.entry.colour_bias);
        // The letterbox's bars and strips the port carries to the window's edges draw whole.
        let edge = u32::from(flat && letterbox_edge(clip, depth));
        let traced = trace_offstage_enabled();
        if traced {
            mask.path.push(child.entry.name.clone().unwrap_or_else(|| format!("#{depth}")));
        }
        mask.window_fitted += edge;
        let child_start=out.len();
        flatten_masked(assets, &child.clip, m, colour, size, out, flat, map, mask)?;
        if edge!=0 && clip.character==11 && !mask.frontend {
            hud_themes::edge(&mut out[child_start..],size,if depth==3 {-1.} else {1.});
        }
        mask.window_fitted -= edge;
        if traced {
            mask.path.pop();
        }
        index += 1;
    }
    if let Some((_, geometry)) = active {
        mask_siblings(assets, &children[geometry], m, colour, mask, MaskOperation::Subtract)?;
    }
    Ok(())
}

/// The `AptMaskRenderOperation` a mask's geometry draws with.
#[derive(Clone, Copy)]
enum MaskOperation {
    Add,
    Subtract,
}

/// The UI depth buffer's mask rectangles while one movie draws
/// (`AptRenderingIntegration::DrawRenderingUnit` 0x8261da48): an Add writes its rectangle at
/// depth 0 and keeps it in `m_maskX..m_maskY1`, a Subtract writes depth 1 back over the kept
/// rectangle, and content drawn at z 0.5 with LESSEQUAL (`ZTestEnable_ZWriteDisable`) is
/// hidden where depth 0 remains.
#[derive(Default)]
struct MaskDepth {
    frontend: bool,
    hidden: Vec<[f32; 4]>,
    kept: Option<[f32; 4]>,
    /// The clip's ancestors the port moves to the window's edges (`letterbox_edge_shift`).
    window_fitted: u32,
    /// The instance names down to the clip, kept while `SKATE2_TRACE_OFFSTAGE` traces.
    path: Vec<String>,
}

impl MaskDepth {
    fn add(&mut self, rect: [f32; 4]) {
        self.hidden.push(rect);
        self.kept = Some(rect);
    }

    fn subtract(&mut self) {
        let Some(kept) = self.kept else { return };
        self.hidden = self.hidden.iter().flat_map(|&rect| rect_minus(rect, kept)).collect();
    }

    fn occlude(&self, batches: &mut [Batch], size: (u32, u32)) {
        for &rect in &self.hidden {
            occlude(batches, rect, size);
        }
    }

    /// What one clip draws itself: hidden under the masks, then left out where it lies wholly
    /// off the stage ([`offstage`]), unless the port fits it to the window.
    fn finish(&self, assets: &Assets, clip: &Clip, batches: &mut [Batch], size: (u32, u32), fitted: bool) {
        self.occlude(batches, size);
        if fitted || self.window_fitted > 0 {
            return;
        }
        for batch in batches {
            if offstage(&batch.vertices, size) {
                if trace_offstage_enabled() {
                    let label = format!("{} {}", assets.movies[clip.asset].texture_owner, self.path.join("/"));
                    trace_offstage(&label, &batch.vertices, size);
                }
                batch.vertices.clear();
            }
        }
    }
}

/// How much of the window's width and height the 1280x720 stage takes: the UI keeps the whole
/// stage, centred, so a window of another shape has room beside or above and below it.
#[expect(clippy::cast_precision_loss, reason = "window pixels as a ratio")]
fn window_fit((width, height): (u32, u32)) -> [f32; 2] {
    let aspect = width as f32 / height.max(1) as f32;
    [((16. / 9.) / aspect).min(1.), (aspect / (16. / 9.)).min(1.)]
}

/// PC window adaptation. The original renders one 1280x720 target, so what APT parks off the
/// stage while it is not in use (below, above or beside it) is never seen. A window of another
/// shape shows the world around the stage, and would show those parked draws there, so a draw
/// lying wholly outside the stage's place in the window is left out. Anything the stage shows
/// any of draws as before, and a 16:9 window leaves everything to the GPU's own clipping.
fn offstage(vertices: &[[f32; 10]], size: (u32, u32)) -> bool {
    const EDGE: f32 = 1e-4;
    let fit = window_fit(size);
    if (fit[0] >= 1. && fit[1] >= 1.) || vertices.is_empty() {
        return false;
    }
    // Left, right, below and above the stage.
    let mut outside = [true; 4];
    for v in vertices {
        if v[3] <= 0. {
            return false;
        }
        let (x, y) = (v[0] / v[3] / fit[0], v[1] / v[3] / fit[1]);
        outside[0] &= x <= EDGE - 1.;
        outside[1] &= x >= 1. - EDGE;
        outside[2] &= y <= EDGE - 1.;
        outside[3] &= y >= 1. - EDGE;
    }
    outside.contains(&true)
}

/// `SKATE2_TRACE_OFFSTAGE`: each draw left off the stage, once per label, with where it lies on
/// the 1280x720 stage.
fn trace_offstage_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("SKATE2_TRACE_OFFSTAGE").is_some())
}

fn trace_offstage(label: &str, vertices: &[[f32; 10]], size: (u32, u32)) {
    static SEEN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    let Ok(mut seen) = SEEN.lock() else { return };
    if seen.iter().any(|known| known == label) {
        return;
    }
    seen.push(label.to_owned());
    let fit = window_fit(size);
    let [mut left, mut top, mut right, mut bottom] = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    for v in vertices {
        let x = (v[0] / v[3] / fit[0] + 1.) * 640.;
        let y = (1. - v[1] / v[3] / fit[1]) * 360.;
        left = left.min(x);
        right = right.max(x);
        top = top.min(y);
        bottom = bottom.max(y);
    }
    eprintln!("offstage: {label} left out at x {left:.0}..{right:.0} y {top:.0}..{bottom:.0}");
}

/// The parts of rectangle `a` outside rectangle `b`.
fn rect_minus(a: [f32; 4], b: [f32; 4]) -> Vec<[f32; 4]> {
    let inner = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    if !(inner[0] < inner[2] && inner[1] < inner[3]) {
        return vec![a];
    }
    let mut parts = Vec::new();
    if a[1] < inner[1] {
        parts.push([a[0], a[1], a[2], inner[1]]);
    }
    if inner[3] < a[3] {
        parts.push([a[0], inner[3], a[2], a[3]]);
    }
    if a[0] < inner[0] {
        parts.push([a[0], inner[1], inner[0], inner[3]]);
    }
    if inner[2] < a[2] {
        parts.push([inner[2], inner[1], a[2], inner[3]]);
    }
    parts
}

/// Each listed placement's mask geometry under its own matrix and colour.
fn mask_siblings(
    assets: &Assets, siblings: &[(&i32, &clips::Child)], m: Matrix, colour: Colour, mask: &mut MaskDepth,
    operation: MaskOperation,
) -> RenderResult<()> {
    for (_, child) in siblings {
        let m = concatenate(m, child.entry.matrix);
        let colour = colour.append(child.entry.colour_scale, child.entry.colour_bias);
        mask_geometry(assets, &child.clip, m, colour, mask, operation)?;
    }
    Ok(())
}

/// `AptDecoupleTreeTraversalClipper` (0x829f8a88) for one item: one with a display list draws
/// its children in depth order under its matrix and colour, any other its own rendering unit.
fn mask_geometry(
    assets: &Assets, clip: &Clip, m: Matrix, colour: Colour, mask: &mut MaskDepth,
    operation: MaskOperation,
) -> RenderResult<()> {
    if !clip.children.is_empty() {
        for child in clip.children.values() {
            let m = concatenate(m, child.entry.matrix);
            let colour = colour.append(child.entry.colour_scale, child.entry.colour_bias);
            mask_geometry(assets, &child.clip, m, colour, mask, operation)?;
        }
        return Ok(());
    }
    // DrawRenderingUnit draws nothing under an accumulated alpha scale of 0 (0x8261da98).
    if colour.scale[3] == 0 {
        return Ok(());
    }
    match clip.definition(assets)? {
        Character::Shape { .. } => {}
        Character::Sprite(_) | Character::Animation(_) => return Ok(()),
        _ => return Err("Apt mask geometry other than shapes not ported".into()),
    }
    match operation {
        MaskOperation::Add => mask.add(mask_rect(assets, clip, m)?),
        MaskOperation::Subtract => mask.subtract(),
    }
    Ok(())
}

/// DrawRenderingUnit's Add (0x8261db08..0x8261dc24): vertices 0 and 3 of the shape's first
/// rendering unit, moved by the accumulated translation alone, bound the rectangle written to
/// depth 0.
fn mask_rect(assets: &Assets, clip: &Clip, m: Matrix) -> RenderResult<[f32; 4]> {
    let shape = assets.movies[clip.asset]
        .geometry
        .shape(clip.character as i32)
        .ok_or("Apt mask geometry absent")?;
    let unit = shape.elements.first().ok_or("Apt mask shape has no rendering unit")?;
    if unit.kind != GeometryKind::Solid {
        return Err("Apt mask over a textured or line unit not ported".into());
    }
    let (Some(a), Some(b)) = (unit.positions.first(), unit.positions.get(3)) else {
        return Err("Apt mask unit has fewer than four vertices".into());
    };
    let span = |a: f32, b: f32| if a >= b { (b, a) } else { (a, b) };
    let (left, right) = span(a[0] + m.tx, b[0] + m.tx);
    let (top, bottom) = span(a[1] + m.ty, b[1] + m.ty);
    Ok([left, top, right, bottom])
}

/// What a mask rectangle at depth 0 hides from content drawn at 0.5 with
/// LESSEQUAL: each triangle keeps its parts in the four regions around the
/// rectangle, whose shared edges rasterise once. A rectangle without area
/// hides nothing.
fn occlude(batches: &mut [Batch], rect: [f32; 4], size: (u32, u32)) {
    let corner = |x, y| {
        let v = vertex(IDENTITY, [x, y], [0.; 2], [0.; 4], size, true);
        [v[0], v[1]]
    };
    let (a, b) = (corner(rect[0], rect[1]), corner(rect[2], rect[3]));
    let (x0, x1, y0, y1) = (a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1]));
    if !(x0 < x1 && y0 < y1) {
        return;
    }
    // Half-planes as (axis, bound, keep the side below the bound).
    let regions: [&[(usize, f32, bool)]; 4] = [
        &[(0, x0, true)],
        &[(0, x1, false)],
        &[(0, x0, false), (0, x1, true), (1, y0, true)],
        &[(0, x0, false), (0, x1, true), (1, y1, false)],
    ];
    for batch in batches {
        let mut kept = Vec::with_capacity(batch.vertices.len());
        for triangle in batch.vertices.chunks_exact(3) {
            for planes in regions {
                let mut polygon = triangle.to_vec();
                for &(axis, bound, below) in planes {
                    polygon = clip_polygon(&polygon, axis, bound, below);
                }
                for i in 1..polygon.len().saturating_sub(1) {
                    kept.extend([polygon[0], polygon[i], polygon[i + 1]]);
                }
            }
        }
        batch.vertices = kept;
    }
}

/// One Sutherland-Hodgman step, every vertex attribute interpolated.
fn clip_polygon(polygon: &[[f32; 10]], axis: usize, bound: f32, below: bool) -> Vec<[f32; 10]> {
    let inside = |v: &[f32; 10]| if below { v[axis] <= bound } else { v[axis] >= bound };
    let mut out = Vec::with_capacity(polygon.len() + 2);
    for (i, p) in polygon.iter().enumerate() {
        let q = &polygon[(i + 1) % polygon.len()];
        if inside(p) {
            out.push(*p);
        }
        if inside(p) != inside(q) {
            let t = (bound - p[axis]) / (q[axis] - p[axis]);
            let mut v: [f32; 10] = std::array::from_fn(|k| (q[k] - p[k]).mul_add(t, p[k]));
            v[axis] = bound;
            out.push(v);
        }
    }
    out
}

/// SkateAptString82a70b28 wraps multiline fields at the last space and treats
/// '^' as an authored forced break. An unbroken word is never split. Explicit
/// newlines are retained for the existing host-generated multiline controls.
/// The marks a text puts around what it shows selected (PC: the lobby chat's Ctrl+A), private
/// use characters no font draws, and the selection's colour, a Windows selection's blue.
pub(super) const TEXT_HIGHLIGHT_START: u16 = 0xE000;
pub(super) const TEXT_HIGHLIGHT_END: u16 = 0xE001;
const TEXT_HIGHLIGHT_COLOUR: [f32; 4] = [0.0, 0.471, 0.843, 1.0];

fn native_text_lines<'a>(units: &'a [u16], multiline: bool, width: f32,
    advance: impl Fn(u16) -> f32) -> Vec<&'a [u16]> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut last_space = None;
    let mut extent = 0.;
    for (i, &c) in units.iter().enumerate() {
        if c == 10 || (multiline && c == 94) {
            lines.push(&units[start..i]);
            start = i + 1;
            extent = 0.;
            last_space = None;
            continue;
        }
        if multiline && c == 32 { last_space = Some(i); }
        extent += advance(c);
        if multiline && extent > width {
            if let Some(split) = last_space.take() {
                lines.push(&units[start..split]);
                start = split + 1;
                extent = units[start..=i].iter().map(|&c| advance(c)).sum();
            }
        }
    }
    lines.push(&units[start..]);
    lines
}

/// FE states 68 and 69's screens with the state they show, the location image each loads;
/// whether an intro completed.
fn update_online_match_movies(assets: &mut Assets, textures: &mut Textures, renderer: &GpuRenderer, movies: [&mut online_match_movie::OnlineMatchMovie; 2],
    snapshot: Option<&skate2_core::ui::online_match::Snapshot>, nickname: &str) -> RenderResult<bool> {
    let mut intro = false;
    for movie in movies {
        movie.update(assets, snapshot, nickname)?;
        // LoadRX2Texture of the location's small image.
        if let Some(image) = movie.image_request.take()
            && let Ok((key, loaded)) = assets.ensure_location_texture(&image)
        {
            if loaded {
                textures.extend(renderer.upload_ui_textures(assets.textures.get(&key).into_iter())?);
            }
            movie.set_image(&key)?;
        }
        intro |= movie.take_intro_complete();
    }
    Ok(intro)
}

/// The Lobby Browser's screen with the state it shows and the location image of each card in
/// view (`LoadRX2Texture`); whether its intro completed.
fn update_lobby_browser_movie(assets: &mut Assets, textures: &mut Textures, renderer: &GpuRenderer, movie: &mut lobby_browser_movie::LobbyBrowserMovie,
    snapshot: Option<&skate2_core::ui::lobby_browser::Snapshot>) -> RenderResult<bool> {
    let mut images = std::collections::BTreeMap::new();
    for lobby in snapshot.map_or(&[][..], |snapshot| snapshot.lobbies.as_slice()) {
        if let Ok((key, loaded)) = assets.ensure_location_texture(&lobby.image) {
            if loaded {
                textures.extend(renderer.upload_ui_textures(assets.textures.get(&key).into_iter())?);
            }
            images.insert(lobby.image.clone(), key);
        }
    }
    movie.update(assets, snapshot, &images)?;
    Ok(movie.take_intro_complete())
}

/// CustomControlRender826363xx -> FEMapManager::RenderMap82631f70.
/// Its original custom shape supplies pPositions[1] as symmetric half extents.
fn render_map_component(assets: &Assets, clip: &Clip, m: Matrix,
    size: (u32, u32), out: &mut Vec<Batch>, flat: bool,
    facts: Option<&MapRenderFacts>,
) -> RenderResult<()> {
    let shape_clip = clip.children.values().find(|child| {
        assets.movies[child.clip.asset].geometry.shape(child.clip.character as i32).is_some()
    }).ok_or("MapRenderComponent has no authored shape")?;
    let shape = assets.movies[shape_clip.clip.asset].geometry
        .shape(shape_clip.clip.character as i32).ok_or("map geometry absent")?;
    let element = shape.elements.first().ok_or("map shape has no render strip")?;
    let half = element.positions.get(1).ok_or("map strip has no second position")?;
    let bounds = [-half[0].abs(), -half[1].abs(), half[0].abs(), half[1].abs()];
    let m = concatenate(m, shape_clip.entry.matrix);
    let info = assets.map(facts.and_then(|facts| facts.snapshot.map.as_ref()));
    let texture = assets.texture(&info.texture)?;
    // Native RenderMap uses white, not inherited colour; caller tests visibility.
    out.push(Batch { texture: Some(texture.name.clone()), wrapped: false,
        vertices: quad(m, bounds, [0.,0.,1.,1.], [1.;4], size, flat) });
    let Some(facts) = facts else { return Ok(()); };
    draw_map_icons(assets, facts, point(m, [0., 0.]), 1., size, out, flat, None)
}

// Keep the authored viewport for imported and Original maps. The overhead map is in world metres.
fn draw_map_icons(assets: &Assets, facts: &MapRenderFacts, center: [f32; 2], scale: f32,
    size: (u32, u32), out: &mut Vec<Batch>, flat: bool,
    overhead: Option<studio_screens::SurveyView>,
) -> RenderResult<()> {
    use skate2_core::ui::{map_menu::MapCategory, map_viewport::MapViewport};
    let info = assets.map(facts.snapshot.map.as_ref());
    let viewport = MapViewport { x_max: info.extents[0], x_min: info.extents[1],
        y_max: info.extents[2], y_min: info.extents[3],
        texture_width: info.pixels[0], texture_height: info.pixels[1] };
    let rows = facts.snapshot.rows(&facts.locations);
    let row = rows.get(facts.snapshot.selected);
    let category = if facts.snapshot.category == MapCategory::Root {
        MapCategory::Locations
    } else if facts.snapshot.category == MapCategory::Locations {
        row.map_or(MapCategory::Locations, |row| row.category)
    } else { facts.snapshot.category };
    let selected = facts.snapshot.info_location.or_else(|| row.and_then(|row| row.location_key));

    // RenderIconOnScreenMap8262e350 uses identity matrix and adds map translation
    // to native texture-pixel offsets. It does not scale by the map quad matrix.
    let custom = studio_pins::enabled();
    let mut icon = |name: &str, world: [f32;2], width: f32, heading: Option<f32>, focus: bool| -> RenderResult<()> {
        let (center, scale) = if let Some(view) = overhead {
            let Some(point) = view.pin(world) else {return Ok(())};
            (point, 0.78)
        } else { (center, scale) };
        let offset = if overhead.is_some() { [0.,0.] } else { viewport.screen_offset(world, MapViewport::DEFAULT_ICON_SCALE) };
        let width = width * scale;
        let half = width * 0.5;
        if offset[0] < -(info.pixels[0] as f32 * 0.5)
            || offset[0] > info.pixels[0] as f32 * 0.5
            || offset[1] < -(info.pixels[1] as f32 * 0.5)
            || offset[1] > info.pixels[1] as f32 * 0.5 { return Ok(()); }
        if custom {
            let point = [center[0]+scale*offset[0], center[1]+scale*offset[1]];
            studio_pins::draw(assets, out, size, name, point, focus, heading, 1., 1.);
            return Ok(());
        }
        let t = assets.texture(name)?;
        let mut vertices = Vec::with_capacity(6);
        let p = [[-half,-half],[half,-half],[half,half],[-half,half]];
        let uv = [[0.,0.],[1.,0.],[1.,1.],[0.,1.]];
        for i in [0,1,2,0,2,3] {
            let mut q = p[i];
            if let Some(heading) = heading {
                q[1] -= width * 0.25;
                let (sin,cos) = (heading + std::f32::consts::PI).sin_cos();
                q = [cos*q[0]+sin*q[1],cos*q[1]-sin*q[0]];
            }
            q[0] += center[0] + scale * offset[0]; q[1] += center[1] + scale * offset[1];
            vertices.push(vertex(IDENTITY, q, uv[i], [1.;4], size, flat));
        }
        out.push(Batch { texture: Some(t.name.clone()), wrapped:false, vertices });
        Ok(())
    };
    // Keep original draw order for game icons. Group the Studio selection
    // last so it stays readable in a cluster of nearby spots.
    if !custom && let Some((position,heading)) = facts.player {
        icon(&assets.local_player_icon, position, 32., Some(heading), false)?;
    }
    for focus in [false,true] {
        if focus && !custom { break; }
        if let Some(career) = facts.snapshot.career.as_deref() {
            for pin in &career.icons {
                if (custom && pin.highlighted == focus) || (!custom && assets.texture(&pin.texture).is_ok()) {
                    icon(&pin.texture, pin.position, pin.size, None, pin.highlighted)?;
                }
            }
        } else {
            for location in facts.locations.iter().filter(|location| !location.icon.is_empty()) {
                let active = selected == Some(location.key);
                if custom && active != focus { continue; }
                if category == MapCategory::Locations || location.category == category {
                    icon(&location.icon, location.world_position, if active {64.} else {32.}, None, active)?;
                }
            }
        }
    }
    if custom && let Some((position,heading)) = facts.player {
        icon(&assets.local_player_icon, position, 32., Some(heading), false)?;
    }
    online_names::map_arrows(out, size, flat, &facts.snapshot.peers, facts.player.map(|p| p.0), |world| {
        if let Some(view) = overhead { return view.pin(world); }
        let [x,y] = viewport.screen_offset(world, MapViewport::DEFAULT_ICON_SCALE);
        if x.abs() > info.pixels[0] as f32 * 0.5 || y.abs() > info.pixels[1] as f32 * 0.5 { return None; }
        Some([center[0]+scale*x,center[1]+scale*y])
    }, |point| overhead.is_none_or(|view| view.contains_pin(point)));
    Ok(())
}

/// Shared original bitmap bearings, advances and atlas coordinates.
fn glyph_quads<'a>(font: &'a assets::Font, atlas: &'a skate2_core::texture::NativeTexture,
    units: &'a [u16], scale: [f32; 2], origin: [f32; 2],
) -> impl Iterator<Item = ([f32; 4], [f32; 4])> + 'a {
    units.iter().filter_map(move |&unit| font.metrics.mapped_glyph(unit))
        .scan(origin[0], move |x, g| {
            let left = g.x_offset.mul_add(scale[0], *x);
            let top = (g.y_offset + font.metrics.ascent).mul_add(scale[1], origin[1]);
            *x += g.advance * scale[0];
            Some((
                [left, top, g.width.mul_add(scale[0], left), g.height.mul_add(scale[1], top)],
                [g.u / atlas.width as f32, g.v / atlas.height as f32,
                 (g.u + g.width) / atlas.width as f32, (g.v + g.height) / atlas.height as f32],
            ))
        })
}

fn project_focus_right(size: (u32, u32), batches: &mut [Batch]) {
    static RIGHT: std::sync::OnceLock<skate2_core::ui::apt_projection::FocusLeftProjection> = std::sync::OnceLock::new();
    let projection = RIGHT.get_or_init(|| skate2_core::ui::apt_projection::FocusLeftProjection::focus_right(11.25, 624.));
    project_stage(size, projection, batches);
}

// The HUD ASI applies its right-edge offset after projecting these gameplay layers.
fn project_gameplay_hud_right(size: (u32, u32), batches: &mut [Batch]) {
    project_focus_right(size, batches);
    hud_themes::edge(batches, size, 1.);
}

/// `SetApt3DSpinMatrix` (`0x82608be0`) for the `g3dSpinContainer` screens:
/// flattened on the 1280x720 stage, then every vertex is projected through
/// the spin's current angle (degrees).
fn project_spin(size: (u32, u32), angle: f32, batches: &mut [Batch]) {
    use skate2_core::ui::apt_projection::{DISTANCE_OF_3D, FocusLeftProjection};
    project_stage(size, &FocusLeftProjection::spin(angle, DISTANCE_OF_3D), batches);
}

/// Stage-flattened vertices through a 3D screen's projection.
fn project_stage(size: (u32, u32), projection: &skate2_core::ui::apt_projection::FocusLeftProjection, batches: &mut [Batch]) {
    let aspect = size.0 as f32 / size.1.max(1) as f32;
    for batch in batches {
        for vertex in &mut batch.vertices {
            let p = [(vertex[0] + 1.) * 640., (1. - vertex[1]) * 360.];
            let mut clip = projection.project(p);
            clip[0] *= ((16. / 9.) / aspect).min(1.);
            clip[1] *= (aspect / (16. / 9.)).min(1.);
            vertex[..4].copy_from_slice(&clip);
        }
        if offstage(&batch.vertices, size) {
            if trace_offstage_enabled() {
                trace_offstage(&format!("projected {}", batch.texture.as_deref().unwrap_or("solid")), &batch.vertices, size);
            }
            batch.vertices.clear();
        }
    }
}

/// One `AptRenderingIntegration` quad: 1280x720 at `scale` about the wall's origin, projected.
/// The quad's corners rebased on the camera as `world_clip` rebases the world's vertices, so the
/// photo's depth against its wall 2.6 cm behind resolves as the world's own does.
#[expect(clippy::cast_possible_truncation, reason = "the f64 rebase narrows to the f32 GPU lanes")]
fn world_quad(clip: &crate::gpu_renderer::CameraRelativeClip, wall: &[[f32; 4]; 4], scale: f32, colour: [f32; 4]) -> Vec<[f32; 10]> {
    [(-640., 360., 0., 0.), (640., 360., 1., 0.), (-640., -360., 0., 1.),
        (-640., -360., 0., 1.), (640., 360., 1., 0.), (640., -360., 1., 1.)]
        .map(|(x, y, u, v)| {
            let p: [f32; 4] = std::array::from_fn(|i| {
                let origin = if i < 3 { f64::from(wall[3][i]) - f64::from(clip.camera[i]) } else { f64::from(wall[3][i]) };
                (f64::from(wall[0][i] * x * scale) + f64::from(wall[1][i] * y * scale) + origin) as f32
            });
            let q: [f32; 4] = std::array::from_fn(|i| (0..4).map(|j| clip.clip_from_camera[j * 4 + i] * p[j]).sum());
            [q[0], q[1], q[2], q[3], u, v, colour[0], colour[1], colour[2], colour[3]]
        })
        .to_vec()
}

#[cfg(test)]
mod tests;
