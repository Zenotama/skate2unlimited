//! One-shot startup into public, Unlimited-only All of New San Van.
//! A normal PlayNow search creates a mixed eight-player game on a miss.
//! Look for a skating seat first, then explicitly create a city game.
use super::{MatchRequest, OnlineNotice, SelectedLiveSession, SignIn, trace};
use skate2_net::{
    clients::{CITY_CAPACITY, CITY_KEY, CITY_SKATERS, Family},
    protocol::{ClientMessage, LobbyInfo, PlayNowMode, challenge, request},
};
use std::time::{Duration, Instant};

enum Step {
    SigningIn,
    Listing,
    Entering,
}

pub(super) struct Pending {
    step: Step,
    since: Instant,
}

fn playable(lobby: &LobbyInfo) -> bool {
    let watching = lobby
        .names
        .iter()
        .filter(|s| s.starts_with("[TV] "))
        .count();
    lobby.challenge_type == challenge::ONLINE_FREE_SKATE
        && lobby.challenge_key == CITY_KEY
        && lobby.max_players == CITY_CAPACITY
        && lobby.players < CITY_CAPACITY
        && usize::from(lobby.players).saturating_sub(watching) < usize::from(CITY_SKATERS)
}

impl<T, C> SelectedLiveSession<T, C> {
    pub(in super::super) fn start_city_login(&mut self) {
        self.online_sign_in();
        if let Some(reel) = self
            .main_menu
            .as_mut()
            .and_then(|menu| menu.skate_reel.as_mut())
        {
            reel.city_loading();
            self.online.city_start = Some(Pending {
                step: Step::SigningIn,
                since: Instant::now(),
            });
        }
    }

    pub(super) fn update_city_login(&mut self) {
        let Some(pending) = &mut self.online.city_start else {
            return;
        };
        if pending.since.elapsed() >= Duration::from_secs(25) {
            // Drop a late reply with its connection rather than enter a
            // lobby after the failure notice has already been dismissed.
            self.online.city_start = None;
            self.online.client = None;
            self.online.sign_in = SignIn::Offline;
            self.online.user_id = None;
            self.online.searching = None;
            self.online.notices.push(OnlineNotice::MatchFailed);
        } else if matches!(pending.step, Step::SigningIn) && self.online.sign_in == SignIn::SignedIn
        {
            if !self.online.client_filters {
                self.online.city_start = None;
                self.online.notices.push(OnlineNotice::CityUnavailable);
                return;
            }
            pending.step = Step::Listing;
            pending.since = Instant::now();
            trace(format_args!("startup city: listing public lobbies"));
            self.online.send(ClientMessage::ListLobbies);
        }
    }

    pub(super) fn city_start_list(&mut self, lobbies: &[LobbyInfo]) -> bool {
        let Some(pending) = &mut self.online.city_start else {
            return false;
        };
        if !matches!(pending.step, Step::Listing) {
            return false;
        }
        pending.step = Step::Entering;
        pending.since = Instant::now();
        if let Some(lobby) = lobbies.iter().find(|lobby| playable(lobby)) {
            trace(format_args!("startup city: joining game {}", lobby.game));
            self.online
                .send(ClientMessage::JoinLobby { game: lobby.game });
        } else {
            trace(format_args!(
                "startup city: creating a public Unlimited hub"
            ));
            self.online.send(ClientMessage::GameRequest {
                request: request::NEXT_CLIENTS,
                value: Family::Unlimited as u64,
            });
            self.online_play_now(MatchRequest {
                mode: PlayNowMode::Freeskate,
                ranked: false,
                challenge_type: challenge::ONLINE_FREE_SKATE,
                challenge_key: Some(CITY_KEY),
                private: false,
                create: true,
                fallback_key: skate2_net::clients::CITY_AUTO,
            });
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skate2_net::protocol::Phase;

    #[test]
    fn startup_only_joins_an_active_city_seat() {
        let mut info = LobbyInfo {
            game: 2,
            challenge_type: challenge::ONLINE_FREE_SKATE,
            challenge_key: CITY_KEY,
            players: 16,
            max_players: CITY_CAPACITY,
            phase: Phase::LobbySkate,
            names: vec![],
        };
        assert!(!playable(&info));
        info.names.push("[TV] Watcher".to_owned());
        assert!(playable(&info));
        info.players = 1;
        info.max_players = 8;
        assert!(!playable(&info));
        info.max_players = CITY_CAPACITY;
        info.challenge_key = 0;
        assert!(!playable(&info));
    }
}
