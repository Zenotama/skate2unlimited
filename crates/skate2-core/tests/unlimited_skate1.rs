//! Unlimited's map and subway on a native disc link with no converted archives.
use skate2_core::{challenge::attrib_db::AttribDb, skate1, skate1_city, skate3};
use skate2_formats::{
    host_path,
    mount::{MountSet, MountedBig},
};
use skate2_net::protocol::challenge::{ONLINE_FREE_SKATE, OWN_THE_SPOT, SKATE};
use std::{path::PathBuf, sync::Arc};

#[test]
#[ignore = "needs the English Skate 1 and Skate 2 discs"]
fn native_link_registers_travel_and_online_places_without_custom_archives() {
    let source = PathBuf::from(std::env::var_os("SKATE1_DATA").expect("Skate 1 disc"));
    let stock = PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").expect("Skate 2 disc"));
    let data = Arc::new(skate1::Skate1Data::open(&source, None).unwrap());
    let mut mounts = MountSet::new();
    let path = host_path::on_disk(&stock.join("data/db/db.big"));
    mounts.push(MountedBig::open(path, false).unwrap());
    skate1::set_linked(Some(Arc::clone(&data)));
    let mut db = AttribDb::load_career(&mounts).unwrap();
    assert_eq!(data.graft_online_challenges(&mut db), 35);
    assert_eq!(data.online_spots(OWN_THE_SPOT).len(), 26);
    assert_eq!(data.online_spots(SKATE).len(), 9);
    assert_eq!(data.online_spots(ONLINE_FREE_SKATE).len(), 23);

    check_solo_and_ramps(&db, &data);
    check_party_filter(&data);
    check_map_settings();
    assert!(skate1_city::visuals::lens().is_some());
    skate1_city::ambience::graft_from(&data.db, &mut db).unwrap();
    let emitters = skate1_city::emitters::load_native(&data, &mut db).unwrap();
    assert!(!emitters.banks.is_empty() && emitters.volumes.len() > 4);
    mounts.push(
        MountedBig::open(
            host_path::on_disk(&stock.join("data/content/worldbam.big")),
            false,
        )
        .unwrap(),
    );
    mounts.set_skate1(Some(Arc::clone(&data.stream)));
    skate1_city::time_travel::prepare_native(&mounts).unwrap();
    assert_eq!(skate1_city::map_stream(), data.district.spec.stream);
    assert_eq!(data.district.spots.len(), 34);
    for spot in &data.district.spots {
        let (stream, location, found) = skate3::linked_teleport(spot.key).unwrap();
        assert!(skate1::is_world(stream));
        assert_eq!(location, data.district.render_location);
        assert_eq!(found.locator, spot.locator);
        assert_eq!(found.transform, spot.transform);
    }
    for spot in &data.online {
        let found = skate3::linked_online_spot(spot.key).unwrap();
        assert!(skate1::is_world(found.stream));
        assert_eq!(found.name, spot.name);
    }
    let stations: Vec<_> = skate1_city::subway_stops().collect();
    assert_eq!(stations.len(), 9, "{stations:?}");
    skate1::set_linked(None);
    assert!(skate3::linked_teleport(data.district.spots[0].key).is_none());
    assert!(skate3::linked_online_spot(data.online[0].key).is_none());
    assert_eq!(skate1_city::subway_stops().count(), 0);
}

fn check_solo_and_ramps(db: &AttribDb, data: &skate1::Skate1Data) {
    use skate2_core::challenge::keys::{class, hash_value32, hash64};
    let triggers = native_triggers(data);
    let check = |name: &str| {
        let key = hash64(name);
        let global = |field| {
            db.attribute(class::CHALLENGE_GLOBAL_DATA, key, hash64(field))
                .unwrap_or_else(|| panic!("{name} missing {field}"))
        };
        let world = global("WorldLocation").ref_spec(0).unwrap().1;
        assert_eq!(world, data.district.render_location);
        let locator = global("Location").text(0).unwrap();
        assert!(
            data.locator_transforms()
                .contains_key(&hash_value32(locator))
        );
        let title = db
            .attribute(class::CHALLENGES, key, hash64("Title"))
            .unwrap()
            .text(0)
            .unwrap();
        assert!(title.starts_with('#') && title.len() > 1);
        eprintln!("{name} {title} {locator}");
    };
    for number in 1..=20 {
        let name = format!("skate1_solo_ots_{number:02}");
        check(&name);
        let source = hash64(&format!("fp_u1_ownspot{number:02}"));
        for field in ["OTSScoringBoundary", "OTSTriggerBoundary", "OTSSpotVolumes"] {
            let original = data
                .db
                .attribute(class::CHALLENGES, source, hash64(field))
                .unwrap();
            let (table, dest) = if field == "OTSSpotVolumes" {
                (class::CHALLENGE_LOCAL_DATA, 0x0a67_5615_20c8_5c04)
            } else {
                (class::CHALLENGES, hash64(field))
            };
            let hosted = db.attribute(table, hash64(&name), dest).unwrap();
            assert_eq!(original.len(), hosted.len());
            for i in 0..original.len() {
                let id =
                    u64::from_be_bytes(original.value_bytes(i).unwrap()[8..16].try_into().unwrap());
                assert_eq!(hosted.value_bytes(i).unwrap()[8..16], id.to_be_bytes());
                assert!(triggers.contains(&id), "{name} {field} missing {id:016x}");
            }
        }
        assert!(
            db.collections(class::PROGRESSION_CHALLENGES)
                .iter()
                .any(|&key| db.layout_text(class::PROGRESSION_CHALLENGES, key, 1)
                    == Some(name.as_str()))
        );
    }
    for suffix in ["megapark", "urbanres_minimega"] {
        check(&format!(
            "skate1_party_hom_ol_spotbattle_{suffix}_challengelocator"
        ));
    }
    for number in 1..=26 {
        assert!(!db.has_collection(
            class::CHALLENGES,
            hash64(&format!("skate1_party_ots_{number:02}"))
        ));
    }
}

fn check_party_filter(data: &skate1::Skate1Data) {
    use skate2_core::ui::party_play::{BackEnd, Game, Location, MapGame};
    for (game, kind) in [(Game::Skate, SKATE), (Game::SpotBattle, OWN_THE_SPOT)] {
        let mut locations = Game::ALL.map(|_| Vec::new());
        let list = &mut locations[game as usize];
        list.push(Location {
            key: 1,
            title: "#Other".into(),
            image: skate3::LOCATION_IMAGE.into(),
        });
        let spots = data.online_spots(kind);
        list.extend(spots.iter().map(|spot| Location {
            key: spot.key,
            title: format!("#{}", spot.title),
            image: skate3::LOCATION_IMAGE.into(),
        }));
        let mut party = BackEnd {
            game,
            location: 0,
            locations,
            map_game: Some(MapGame::Skate1),
        };
        party.refresh_locations();
        for spot in spots {
            assert_eq!(party.current().unwrap().key, spot.key);
            party.step_location(true);
        }
        assert_eq!(party.location, 1);
        party.map_game = Some(MapGame::Skate3);
        party.refresh_locations();
        party.step_location(true);
        assert_eq!(party.current().unwrap().key, 1);
    }
}

/// Read the actual simulation collections, including the native stream's file headers.
fn native_triggers(data: &skate1::Skate1Data) -> std::collections::HashSet<u64> {
    use skate2_formats::{
        pegasus::{TRIGGER_INSTANCE_DATA_TYPE_ID, TriggerInstanceData},
        rw4::Arena,
        stream::{CollectionMap, CollectionPayload, decode_arena},
    };
    let world = data.district.spec.stream;
    let folder = format!(r"data\content\world\stream\{world}");
    let read = |name: &str| {
        data.stream
            .read(&format!(r"{folder}\{name}"))
            .unwrap()
            .unwrap()
    };
    let map = CollectionMap::parse(&read(&format!("{world}_Sim.xsm"))).unwrap();
    let mut ids = std::collections::HashSet::new();
    let mut gate_found = false;
    for row in map.collections {
        let path = format!(r"{folder}\{}.xsf", row.filename);
        let file = data.stream.read_shared(&path).unwrap().unwrap();
        if !gate_found {
            data.stream.set_gates_closed(true);
            gate_found = data.stream.read_shared(&path).unwrap().unwrap() != file;
            data.stream.set_gates_closed(false);
            if gate_found {
                assert_eq!(
                    &*data.stream.read_shared(&path).unwrap().unwrap(),
                    &*file,
                    "opening gates must invalidate the cached closed collection"
                );
            }
        }
        let payload = &file[row.payload_offset as usize..][..row.payload_size as usize];
        for asset in CollectionPayload::parse(payload, row.asset_count)
            .unwrap()
            .assets
        {
            let resources = decode_arena(&payload[asset.data_range]).unwrap().resources;
            let arena = Arena::parse(&resources).unwrap();
            for entry in arena
                .dictionary
                .iter()
                .filter(|entry| entry.type_id == TRIGGER_INSTANCE_DATA_TYPE_ID)
            {
                let bytes = arena.object_bytes(&resources, entry).unwrap();
                ids.extend(
                    TriggerInstanceData::parse(bytes)
                        .unwrap()
                        .instances
                        .into_iter()
                        .map(|trigger| trigger.local_guid),
                );
            }
        }
    }
    assert!(
        gate_found,
        "no collision collection responded to Gate Access"
    );
    ids
}

fn check_map_settings() {
    use skate1_city::settings::Setting;
    use skate2_core::ui::{
        options::{Controller, Page, ProfileSettings, Row, VideoScreen},
        pause_menu::PauseMenuInput,
    };
    let mut profile = ProfileSettings::default();
    let mut menu = Controller::default();
    menu.open(true, VideoScreen::Game, &profile);
    menu.acknowledge_intro();
    for (row, page) in [
        (Row::Mods, Page::Mods),
        (Row::CityMapSettings, Page::CityMap),
    ] {
        for _ in 0..menu.snapshot().rows().len() {
            let view = menu.snapshot();
            if view.rows()[view.selected] == row {
                break;
            }
            menu.update(
                PauseMenuInput {
                    down: true,
                    ..Default::default()
                },
                &mut profile,
            );
        }
        menu.update(
            PauseMenuInput {
                select: true,
                ..Default::default()
            },
            &mut profile,
        );
        assert_eq!(menu.snapshot().page, page);
    }
    assert_eq!(
        menu.snapshot().rows()[0],
        Row::Component(skate2_core::ui::components::Component::Map)
    );
    assert_eq!(
        &menu.snapshot().rows()[1..],
        [
            Setting::Pedestrians,
            Setting::Traffic,
            Setting::Gates,
            Setting::PedestrianRoster,
            Setting::TrafficRoster,
        ]
        .map(Row::CityMap)
    );
}
