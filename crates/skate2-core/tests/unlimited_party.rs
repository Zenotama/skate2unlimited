//! Exercise player ownership and map filtering through the public setup controller.
use skate2_core::{
    online::catalog::net_challenge_type,
    skate3::{LOCATION_IMAGE, Skate3Data},
    ui::{
        freeskate_option::Character,
        party_play::{Action, ChangeAction, ChangeGame, Controller, Game, Location, MapGame, Mode},
        pause_menu::PauseMenuInput,
    },
};

fn check_setup(game: Game, venues: &[Location], pads: &[i32], city: MapGame) {
    let select = PauseMenuInput { select: true, ..Default::default() };
    let left = PauseMenuInput { left: true, ..Default::default() };
    let right = PauseMenuInput { right: true, ..Default::default() };
    let native = Location { key: 1, title: "Home".into(), image: "native".into() };
    let mut lists = Game::ALL.map(|_| vec![native.clone()]);
    lists[game as usize].extend_from_slice(venues);
    let skaters = (0..4).map(|i| Character { marquee: Some(i), label: format!("Skater {i}") }).collect();
    let mut menu = Controller::new(skaters, lists);
    for _ in 2..pads.len() {
        menu.update(right, 0);
    }
    menu.update(select, 0);
    for (i, &pad) in pads.iter().enumerate() {
        assert_eq!(menu.mode(), Mode::PlayerJoin);
        menu.update(select, pad);
        // A different controller cannot accept this player's skater.
        menu.update(select, (pad + 1) % 4);
        assert_eq!(menu.mode(), Mode::PlayerSelectCharacter);
        for _ in 0..i { menu.update(right, pad); }
        menu.update(select, pad);
    }
    assert_eq!(menu.mode(), Mode::GameSelect);
    for _ in 0..game as usize { menu.update(right, 0); }
    menu.update(select, 0);
    let (toward_city, toward_home) = if city == MapGame::Skate1 { (right, left) } else { (left, right) };
    menu.update(toward_city, 0);
    assert_eq!(menu.snapshot().map_game, Some(city));
    menu.update(select, 0);
    for venue in venues {
        assert_eq!(menu.snapshot().location, venue.title);
        menu.update(right, 0);
    }
    // The last venue wraps to the first without leaking across games.
    let Action::EnterGame(mut play) = menu.update(select, 0) else { panic!("no game") };
    assert_eq!(play.game, game);
    assert_eq!(play.location, venues[0]);
    assert_eq!(play.players.len(), pads.len());
    let mut change = ChangeGame::open(&mut play.backend);
    change.update(PauseMenuInput { down: true, ..Default::default() }, &mut play.backend, play.location.key);
    change.update(toward_home, &mut play.backend, play.location.key);
    assert_eq!(play.backend.current(), Some(&native));
    assert_eq!(
        change.update(select, &mut play.backend, play.location.key),
        ChangeAction::Switch(native)
    );
    let mut again = ChangeGame::open(&mut play.backend);
    again.update(PauseMenuInput { down: true, ..Default::default() }, &mut play.backend, play.location.key);
    again.update(toward_city, &mut play.backend, play.location.key);
    assert_eq!(play.backend.current(), Some(&venues[0]));
    assert_eq!(
        again.update(select, &mut play.backend, play.location.key),
        ChangeAction::Restart
    );
    for (i, player) in play.players.iter().enumerate() {
        assert_eq!(player.controller, pads[i]);
        assert_eq!(player.character.marquee, Some(i as u64));
    }
}

#[test]
fn shared_and_individual_pads_keep_their_skaters_when_switching_worlds() {
    let linked: Vec<_> = (2..=4).map(|key| Location {
        key, title: format!("#Linked {key}"), image: LOCATION_IMAGE.into(),
    }).collect();
    for game in Game::ALL {
        for n in 2..=4 {
            check_setup(game, &linked, &[0; 4][..n], MapGame::Skate3);
            check_setup(game, &linked, &[0, 1, 2, 3][..n], MapGame::Skate3);
        }
    }
}

#[test]
fn linked_party_locations_wrap_within_each_game() {
    let Some(root) = std::env::var_os("SKATE3_DATA") else { return };
    let data = Skate3Data::open(std::path::Path::new(&root)).unwrap();
    for game in Game::ALL {
        let kind = net_challenge_type(game.challenge_type()).unwrap();
        let venues: Vec<_> = data.online_spots(kind).into_iter().map(|spot| Location {
            key: spot.key, title: format!("#{}", spot.title), image: LOCATION_IMAGE.into(),
        }).collect();
        assert!(!venues.is_empty(), "{game:?}");
        check_setup(game, &venues, &[0, 1, 2, 3], MapGame::Skate3);
    }
}

#[test]
fn skate1_turn_games_are_selectable_without_skate3_images() {
    let skate = [
        "mp_skate_suburbs_school", "mp_skate_suburbs_communitycenter", "mp_skate_suburbs_mansion",
        "mp_skate_financial_matrix", "mp_skate_financial_parkade", "mp_skate_urbanres_artgallery",
        "mp_skate_financial_xgames", "mp_skate_financial_library",
    ];
    let ramps = [
        "hom_ol_spotbattle_megapark_challengelocator",
        "hom_ol_spotbattle_urbanres_minimega_challengelocator",
    ];
    for (game, names) in [(Game::Skate, skate.as_slice()), (Game::Hom, ramps.as_slice())] {
        let venues: Vec<_> = names.iter().map(|name| Location {
            key: skate2_formats::attrib::string_hash64(&format!("skate1_party_{name}")),
            title: format!("#{name}"),
            image: "any_location".into(),
        }).collect();
        for pads in [&[0, 0][..], &[0, 1, 2], &[0, 1, 2, 3]] {
            check_setup(game, &venues, pads, MapGame::Skate1);
        }
    }
}
