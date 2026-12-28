//! Public matchmaking at the same spawn used by the first online player.
use super::super::world_travel::TravelWorld;
use super::{EventText, MatchRequest, SelectedLiveError, SelectedLiveSession, SignIn, trace};
use crate::challenge::visual_director::{self as vd, LocationRibbon, VisualIndicatorFrame};
use crate::ui::{pause_menu::PauseMenuInput, phonelist::PublicSpotPrompt};
use skate2_formats::localization::string_hash;
use skate2_net::protocol::{ClientMessage, LobbyInfo, Phase};
use skate2_net::protocol::{GameAttributes, PlayNowMode, challenge};
use std::collections::BTreeMap;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Default)]
struct Attendance {
    players: u32,
    playing: u32,
    open: u32,
}
impl Attendance {
    fn line(&self) -> String {
        let state = if self.open == 0 {
            "Full".to_string()
        } else if self.playing != 0 {
            format!("{} in play", self.playing)
        } else {
            format!("{} open", self.open)
        };
        format!("{} online   /   {state}", self.players)
    }
}

pub(super) fn mode_name(kind: u8) -> &'static str {
    match kind {
        challenge::OWN_THE_SPOT => "Spot Battle",
        challenge::SLAP => "Lap",
        challenge::BEST_TRICK => "Best Trick",
        challenge::JAM => "Jam",
        challenge::ONE_UP => "1-Up",
        challenge::SKATE => "S.K.A.T.E.",
        challenge::DEATH_RACE => "Death Race",
        challenge::HALL_OF_MEAT => "Hall of Meat",
        challenge::ONLINE_FREE_SKATE => "Freeskate",
        _ => "Online",
    }
}

struct Spot {
    kind: u8,
    key: u64,
    title: Arc<str>,
    at: [f32; 3],
    ribbon: LocationRibbon,
}

// Freeskate destinations remain available through matchmaking and travel.
// Only events with a challenge belong on the city's walk-up markers.
fn public_event_types() -> impl Iterator<Item = u8> {
    (0..challenge::COUNT).filter(|&kind| kind != challenge::ONLINE_FREE_SKATE)
}

impl Spot {
    fn request(&self, create: bool) -> MatchRequest {
        MatchRequest {
            mode: PlayNowMode::Custom,
            challenge_type: self.kind,
            challenge_key: Some(self.key),
            fallback_key: self.key,
            ranked: false,
            private: false,
            create,
        }
    }
}

#[derive(Default)]
pub(in super::super) struct PublicSpots {
    world: Option<String>,
    attendance: BTreeMap<(u8, u64), Attendance>,
    polled: Option<Instant>,
    refreshed: Option<Instant>,
    spots: Vec<Spot>,
    nearby: Vec<(f32, usize)>,
    choices: Vec<usize>,
    selected: Option<usize>,
    missing_name: bool,
    pub(super) pending: Option<MatchRequest>,
    switching: bool,
    pub(in super::super) visible: bool,
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

fn event_enabled(flags: crate::ui::components::Disabled, kind: u8) -> bool {
    use crate::ui::components::Component as C;
    flags.enabled(match kind {
        challenge::OWN_THE_SPOT => C::Spot,
        challenge::SLAP => C::Lap,
        challenge::BEST_TRICK => C::BestTrick,
        challenge::JAM => C::Jam,
        challenge::ONE_UP => C::OneUp,
        challenge::SKATE => C::Skate,
        challenge::DEATH_RACE => C::Race,
        challenge::HALL_OF_MEAT => C::Meat,
        _ => return false,
    })
}

impl PublicSpots {
    pub(super) fn clear_activity(&mut self) {
        self.attendance.clear();
        self.polled = None;
        self.refreshed = None;
    }
    pub(super) fn observe(&mut self, lobbies: &[LobbyInfo]) {
        self.attendance.clear();
        self.refreshed = Some(Instant::now());
        for l in lobbies {
            if l.players == 0 || l.challenge_key == skate2_net::clients::CITY_KEY {
                continue;
            }
            let n = self
                .attendance
                .entry((l.challenge_type, l.challenge_key))
                .or_default();
            n.players += u32::from(l.players);
            n.open += u32::from(l.max_players.saturating_sub(l.players));
            if l.phase == Phase::Challenge {
                n.playing += u32::from(l.players);
            }
        }
    }
    fn active(&self, index: usize) -> Option<&Attendance> {
        if self.refreshed?.elapsed() > Duration::from_secs(22) {
            return None;
        }
        let s = self.spots.get(index)?;
        self.attendance.get(&(s.kind, s.key))
    }
    fn locate(&mut self, position: [f32; 3]) {
        self.nearby.clear();
        self.choices.clear();
        let flags = crate::ui::components::current();
        for (index, spot) in self.spots.iter().enumerate() {
            if !event_enabled(flags, spot.kind) { continue; }
            let d = distance(spot.at, position);
            if d <= 60. * 60. {
                self.nearby.push((d, index));
                if d <= 25. && (spot.at[1] - position[1]).abs() <= 3. {
                    self.choices.push(index);
                }
            }
        }
        self.nearby
            .sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        if !self.selected.is_some_and(|i| self.choices.contains(&i)) {
            self.selected = None;
            self.missing_name = false;
        }
    }

    fn choose(&mut self, input: PauseMenuInput) -> Option<MatchRequest> {
        if input.cancel {
            self.selected = None;
            self.missing_name = false;
        } else if let Some(index) = self.selected {
            let count = self.choices.len();
            let at = self.choices.iter().position(|i| *i == index)?;
            if input.dpad_left || input.dpad_right {
                let step = if input.dpad_left { count - 1 } else { 1 };
                self.selected = Some(self.choices[(at + step) % count]);
            } else if input.select || input.misc {
                return Some(self.spots[index].request(input.misc));
            }
        } else if input.right_click {
            self.selected = self.nearest();
        }
        None
    }

    fn nearest(&self) -> Option<usize> {
        self.nearby
            .iter()
            .map(|p| p.1)
            .find(|i| self.choices.contains(i))
    }
}

impl<T, C> SelectedLiveSession<T, C> {
    pub(super) fn online_world_here(&mut self, key: u64) -> Result<bool, SelectedLiveError> {
        let world =
            self.online_challenge_world(key)?.and_then(
                |(key, file)| match TravelWorld::of_location(&file, key) {
                    TravelWorld::Additional { file, .. } => Some(file),
                    TravelWorld::Main | TravelWorld::Keep => None,
                },
            );
        Ok(match (self.loaded_additional_world(), world) {
            (None, None) => true,
            (Some(here), Some(world)) => here.eq_ignore_ascii_case(&world),
            _ => false,
        })
    }

    fn index_public_spots(&mut self) -> Result<Vec<Spot>, SelectedLiveError> {
        let titles = self.online_titles()?;
        let mut spots = Vec::new();
        for kind in public_event_types() {
            for entry in self.online_challenge_list_all(kind)? {
                let key = entry.key;
                // As in Custom Match, the linked 1-Ups have a working graph, the base ones don't.
                if kind == challenge::ONE_UP && Self::linked_online_spot(key).is_none() {
                    continue;
                }
                if !self.online_world_here(key)? {
                    continue;
                }
                let Ok(spawn) = self.online_spawn(key, 0) else {
                    continue;
                };
                if !spawn.iter().all(|v| v.is_finite()) {
                    continue;
                }
                let Some((db, _)) = self.freeskate.data.as_ref() else {
                    continue;
                };
                let title = entry
                    .title
                    .strip_prefix('#')
                    .or_else(|| {
                        titles
                            .get(&string_hash(entry.title.as_bytes()))
                            .map(String::as_str)
                    })
                    .unwrap_or(&entry.title);
                let at = [spawn[12], spawn[13], spawn[14]];
                trace(format_args!(
                    "public spot {} {title} {key:016x} at {at:?}",
                    mode_name(kind)
                ));
                spots.push(Spot {
                    kind,
                    key,
                    title: Arc::from(title),
                    at,
                    ribbon: vd::spot_ribbon(db, &spawn),
                });
            }
        }
        Ok(spots)
    }

    pub(in super::super) fn update_public_spots(
        &mut self,
        allowed: bool,
        input: PauseMenuInput,
    ) -> Result<bool, SelectedLiveError> {
        let city = self
            .online
            .game
            .as_ref()
            .is_some_and(|g| g.city() && g.entered && !g.watching_city());
        if !crate::ui::components::Component::PublicSpots.enabled() {
            self.online.spots.visible = false;
            self.online.spots.selected = None;
            return Ok(false);
        }
        if !allowed
            || !skate2_net::online_play_enabled()
            || self.online.searching.is_some()
            || self.online.code_join.is_some()
            || self.online.spots.pending.is_some()
            || self.online_chat_open()
            || self.online_spectating()
            || !city
        {
            self.online.spots.selected = None;
            return Ok(false);
        }
        let Some(actor) = self
            .inner
            .player
            .as_ref()
            .and_then(|p| p.selected.actor.as_deref())
        else {
            return Ok(false);
        };
        let pos = super::super::local_skater_position(
            self.inner.world.as_ref().map(|w| &w.world),
            actor,
        )?;
        let world = self.loaded_additional_world().unwrap_or("");
        if self.online.spots.world.as_deref() != Some(world) {
            let world = world.to_owned();
            let spots = self.index_public_spots().unwrap_or_else(|e| {
                trace(format_args!("public spot index unavailable: {e:?}"));
                Vec::new()
            });
            self.online.spots = PublicSpots {
                world: Some(world),
                spots,
                ..Default::default()
            };
        }
        if self.online.browser.is_none()
            && self
                .online
                .spots
                .polled
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(10))
        {
            self.online.spots.polled = Some(Instant::now());
            self.online.send(ClientMessage::ListLobbies);
        }
        let spots = &mut self.online.spots;
        spots.visible = true;
        spots.locate(pos);
        let was_open = spots.selected.is_some();
        if let Some(request) = spots.choose(input) {
            trace(format_args!("public spot selected {request:?}"));
            self.online_sign_in();
            if matches!(self.online.sign_in, SignIn::Connecting | SignIn::SignedIn) {
                self.online.spots.pending = Some(request);
                self.online.spots.selected = None;
                self.online_signing_in();
                self.dispatch_public_spot()?;
            } else {
                self.online.spots.missing_name = true;
            }
        }
        Ok(was_open || self.online.spots.selected.is_some())
    }

    pub(super) fn dispatch_public_spot(&mut self) -> Result<(), SelectedLiveError> {
        if self.online.spots.switching && self.online.searching.is_none() {
            self.online.spots.switching = false;
            if self.online.game.is_none() && !self.main_menu_pending {
                self.pop_all_front_end_states()?;
                self.request_main_menu()?;
            }
        }
        if self.online.sign_in == SignIn::Connecting {
            return Ok(());
        }
        if let Some(request) = self.online.spots.pending.take()
            && self.online.signed_in()
            && !self.main_menu_pending
            && self.main_menu.is_none()
        {
            if self.online.game.as_ref().is_some_and(|g| g.city()) {
                self.online_leave_game();
                self.online.spots.switching = true;
            }
            self.online_play_now(request);
        }
        Ok(())
    }

    /// The expanded event picker owns the D-pad while city play continues.
    pub fn public_spot_open(&self) -> bool {
        self.online.spots.visible && self.online.spots.selected.is_some()
            && crate::ui::components::Component::PublicSpots.enabled()
    }

    /// Shared by live skating and the front end while the scene is held.
    pub fn public_spot_prompt(&self) -> Option<PublicSpotPrompt> {
        let spots = &self.online.spots;
        if !spots.visible || !crate::ui::components::Component::PublicSpots.enabled() {
            return None;
        }
        let city = self.online.game.as_ref().is_some_and(|g| g.city());
        let index = spots.selected.or_else(|| spots.nearest()).or_else(|| {
            if !city {
                return None;
            }
            spots
                .nearby
                .iter()
                .find(|(_, i)| spots.active(*i).is_some())
                .map(|p| p.1)
        })?;
        let distance_m = if spots.choices.contains(&index) {
            None
        } else {
            Some(spots.nearby.iter().find(|p| p.1 == index)?.0.sqrt().ceil() as u32)
        };
        let activity = if city {
            spots.active(index).map(Attendance::line).or_else(|| {
                spots
                    .refreshed
                    .filter(|at| at.elapsed() <= Duration::from_secs(22))
                    .map(|_| "No public session listed".into())
            })
        } else {
            None
        };
        let spot = &spots.spots[index];
        Some(PublicSpotPrompt {
            title: Arc::clone(&spot.title),
            mode: mode_name(spot.kind),
            expanded: spots.selected.is_some(),
            leaving_city: self.online.game.is_some(),
            missing_name: spots.missing_name && spots.selected.is_some(),
            distance_m,
            activity,
            number: spots.choices.iter().position(|i| *i == index).unwrap_or(0) + 1,
            count: spots.choices.len(),
        })
    }

    pub(in super::super) fn add_public_arrows(&self, frame: &mut VisualIndicatorFrame) {
        let spots = &self.online.spots;
        if !spots.visible || !crate::ui::components::Component::PublicSpots.enabled() {
            return;
        }
        if !crate::ui::components::Component::NodeArrows.enabled() { return; }
        let start = frame.location_ribbons.len();
        for &(_, i) in &spots.nearby {
            if frame.location_ribbons.len() >= (start + 6).min(vd::MAX_LOCATION_RIBBONS) {
                break;
            }
            let ribbon = spots.spots[i].ribbon;
            if !frame.location_ribbons.iter().any(|other| {
                let a = other.transform;
                let b = ribbon.transform;
                distance([a[12], a[13], a[14]], [b[12], b[13], b[14]]) < 6.25
            }) {
                frame.location_ribbons.push(ribbon);
            }
        }
    }

    pub(super) fn announce_lobby(&mut self, attributes: &GameAttributes, host: u64) {
        let action = if self.online.user_id == Some(host) {
            "created"
        } else {
            "joined"
        };
        let privacy = if attributes.private {
            "private"
        } else {
            "public"
        };
        let mode = mode_name(attributes.challenge_type);
        let title = self
            .online_challenge_list_all(attributes.challenge_type)
            .ok()
            .and_then(|entries| {
                entries
                    .into_iter()
                    .find(|entry| entry.key == attributes.challenge_key)
            })
            .and_then(|entry| {
                entry
                    .title
                    .strip_prefix('#')
                    .map(str::to_owned)
                    .or_else(|| {
                        self.online
                            .titles
                            .as_ref()?
                            .get(&string_hash(entry.title.as_bytes()))
                            .cloned()
                    })
            });
        let mut message = format!("You {action} a {privacy} {mode} lobby");
        if let Some(title) = title {
            message.push_str(" - ");
            message.push_str(&title);
        }
        trace(format_args!("{message}"));
        self.online.event_log.add(EventText::literal(message));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn spot(kind: u8, key: u64, at: [f32; 3]) -> Spot {
        Spot {
            kind,
            key,
            at,
            title: "Test".into(),
            ribbon: LocationRibbon {
                transform: [0.; 16],
                spline_key: 0,
                colour_key: 0,
                render_settings_key: 0,
                style: Default::default(),
            },
        }
    }

    #[test]
    fn attendance_groups_only_the_same_event_and_expires() {
        let mut sites = PublicSpots::default();
        sites.spots.push(spot(challenge::SKATE, 1, [0.; 3]));
        let mut lobby = LobbyInfo {
            game: 1,
            challenge_type: challenge::SKATE,
            challenge_key: 1,
            players: 3,
            max_players: 8,
            phase: Phase::Challenge,
            names: vec![],
        };
        let first = lobby.clone();
        lobby.challenge_type = challenge::BEST_TRICK;
        sites.observe(&[first, lobby]);
        let group = sites.active(0).unwrap();
        assert_eq!((group.players, group.open, group.playing), (3, 5, 3));
        sites.refreshed = Some(Instant::now() - Duration::from_secs(30));
        assert!(sites.active(0).is_none());
    }

    #[test]
    fn shared_start_requires_explicit_choice_and_preserves_exact_key() {
        let mut state = PublicSpots {
            spots: vec![
                spot(challenge::OWN_THE_SPOT, 42, [0.; 3]),
                spot(challenge::SKATE, 43, [0.; 3]),
                spot(challenge::JAM, 44, [0., 4., 0.]),
                spot(challenge::DEATH_RACE, 45, [6., 0., 0.]),
            ],
            ..Default::default()
        };
        state.locate([0.; 3]);
        assert_eq!(state.choices, [0, 1]);
        let accept = PauseMenuInput {
            select: true,
            ..Default::default()
        };
        assert!(state.choose(accept).is_none());
        let open = PauseMenuInput {
            right_click: true,
            ..Default::default()
        };
        assert!(state.choose(open).is_none());
        let request = state.choose(accept).unwrap();
        assert_eq!(
            (
                request.challenge_key,
                request.fallback_key,
                request.challenge_type
            ),
            (Some(42), 42, challenge::OWN_THE_SPOT)
        );
        assert!(!request.private && !request.ranked && !request.create);
        state.choose(PauseMenuInput {
            dpad_left: true,
            ..Default::default()
        });
        let request = state
            .choose(PauseMenuInput {
                misc: true,
                ..Default::default()
            })
            .unwrap();
        assert!(request.create && !request.private && !request.ranked);
        assert_eq!(
            (request.challenge_key, request.challenge_type),
            (Some(43), challenge::SKATE)
        );
        state.choose(PauseMenuInput {
            cancel: true,
            ..Default::default()
        });
        assert!(state.choose(accept).is_none());
        state.choose(open);
        state.locate([100., 0., 0.]);
        assert!(state.nearby.is_empty() && state.selected.is_none());
        assert!(state.choose(accept).is_none());
    }

    #[test]
    fn city_markers_offer_competitive_events_only() {
        let events: Vec<_> = public_event_types().collect();
        assert!(!events.contains(&challenge::ONLINE_FREE_SKATE));
        assert_eq!(events.len(), usize::from(challenge::COUNT) - 1);
        for kind in events {
            let request = spot(kind, 123, [0.; 3]).request(false);
            assert_eq!(request.mode, PlayNowMode::Custom);
            assert_eq!(request.challenge_type, kind);
            assert_ne!(mode_name(kind), "Online");
        }
    }
}
