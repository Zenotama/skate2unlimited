//! Runtime corpus test. All three inputs stay external, as in the PC game.
use super::*;
use crate::{
    challenge::{
        keys::{class, hash64},
        objectives::field,
    },
    skate3::{Skate3Data, dlc},
};
use std::path::Path;

#[test]
#[ignore = "requires mounted Skate 2, Skate 3 and optionally SKATE3_SOLO_PACKS"]
fn linked_solo_challenges() {
    let packs: Vec<_> = std::env::var_os("SKATE3_SOLO_PACKS")
        .into_iter()
        .flat_map(|paths| std::env::split_paths(&paths).collect::<Vec<_>>())
        .map(|p| Arc::new(dlc::Pack::open(&p).unwrap()))
        .collect();
    let data = Skate3Data::open_with(Path::new(&std::env::var_os("SKATE3_DATA").unwrap()), &packs)
        .unwrap();
    let mounts = mounts();
    let mut db = AttribDb::load_career(&mounts).unwrap();
    let data = Arc::new(data);
    struct RestoreLink(Option<Arc<Skate3Data>>);
    impl Drop for RestoreLink {
        fn drop(&mut self) {
            crate::skate3::set_linked(self.0.take());
        }
    }
    let _link = RestoreLink(crate::skate3::linked());
    crate::skate3::set_linked(Some(Arc::clone(&data)));
    data.graft_solo(&mut db);
    let mut totals = [0; 4];
    let mut scripts = 0;
    let mut scored = Vec::new();
    let db = Arc::new(db);
    let global = mounts
        .read_path(r"data\script\challenge\global.lua")
        .unwrap();
    for event in &data.solo {
        let Some(title) = db
            .attribute(class::CHALLENGES, event.key, hash64("Title"))
            .and_then(|a| a.text(0))
        else {
            continue;
        };
        assert_eq!(title, format!("#{}", event.title));
        let index = crate::skate3::solo::CATEGORIES
            .iter()
            .position(|&id| id == event.category)
            .unwrap();
        totals[index] += 1;
        let name = db
            .attribute(class::CHALLENGES, event.key, 0x942a_b8ae_e4b4_14ed)
            .and_then(|a| a.text(0))
            .unwrap();
        let hulls = super::super::assets::challenge_hull_names(&db, event.key, name);
        assert!(
            !hulls.is_empty()
                && hulls
                    .iter()
                    .all(|h| !h.is_empty() && !h.starts_with("s3_solo_")),
            "{title} {hulls:?}"
        );
        if title == "#Bridging the Gap" {
            assert_eq!(hulls, ["photo_univ_06"]);
        }
        let list = db
            .attribute(class::CHALLENGES, event.key, hash64("Objectives"))
            .unwrap();
        assert!(!list.is_empty());
        for n in 0..list.len() {
            let (c, k) = list.ref_spec(n).unwrap();
            let source = db
                .attribute(c, k, field::OBJECTIVE_DEFINITION)
                .unwrap()
                .text(0)
                .unwrap();
            let wrapper = format!("function goal(vars)\n{source}\nend");
            super::super::lua::compiler::compile(wrapper.as_bytes(), "goal")
                .unwrap_or_else(|error| panic!("{title}: {error}"));
            scripts += 1;
        }
        if index == 0 {
            let score = |field: &str| {
                db.attribute(class::CHALLENGES, event.key, hash64(field))
                    .and_then(|a| a.i32(0))
                    .unwrap()
            };
            let pair = (score("PointRequirement"), score("KilledItScore"));
            assert!(pair.1 >= pair.0 && pair.0 > 0);
            match title {
                "#Bump Riser" => assert_eq!(pair, (650, 1000)),
                "#Library Exit" => assert_eq!(pair, (600, 1000)),
                _ => {}
            }
        }
        eprintln!("solo {index} {} {title} {}", event.stream, list.len());
        let mut system = ChallengeSystem::new_career(Arc::clone(&db), &global).unwrap();
        system
            .world_mut()
            .locations
            .extend(data.locator_transforms());
        system.set_boot_flow_executed();
        system.start_in_game(false);
        system.game_load();
        system.loading_reset();
        use super::super::stuff_menu::{ChallengeMap, MapAction, MapInput};
        let world = system.world_mut();
        let mut map = ChallengeMap::open(world);
        map.switch_game(world, 3);
        assert_eq!(map.view(world).rows.len(), 5);
        let down = MapInput {
            down: true,
            ..Default::default()
        };
        let select = MapInput {
            select: true,
            ..Default::default()
        };
        for _ in 0..index {
            map.update(world, down);
        }
        map.update(world, select);
        let keys = map.view(world).district_challenges.unwrap();
        let row = keys.iter().position(|&k| k == event.key).unwrap();
        for _ in 0..row {
            map.update(world, down);
        }
        let view = map.view(world);
        assert_eq!(view.preview_key, Some(event.key), "{title}");
        assert_eq!(view.preview_world.as_deref(), Some(event.stream));
        map.update(world, select);
        assert!(map.view(world).info.is_some());
        assert_eq!(
            map.update(world, select),
            MapAction::TeleportChallenge(event.key)
        );
        if index == 0 {
            assert!(system.prepare_map_challenge(event.key, false));
        } else {
            system.start_challenge_during_load();
        }
        let mut ready = 0;
        for _ in 0..500 {
            if system
                .update_map_challenge_load(event.key, &mut ready)
                .unwrap()
            {
                break;
            }
            answer_hull_requests(&mut system);
        }
        assert!(ready > 3, "{title}");
        let mut outputs = Vec::new();
        for _ in 0..300 {
            frame_replaying(&mut system, &mut outputs);
        }
        assert_eq!(
            system.main_challenge_state().as_deref(),
            Some("challenge_running"),
            "{title}"
        );
        assert!(!main_objectives(&system).is_empty(), "{title}");
        if index == 0 {
            use super::super::{objectives::Status, system::Field};
            // Supply the actual boundary and spot triggers from the graft before
            // reporting a landed sequence. This exercises TU3 -> Lua ID matching.
            system.world_mut().player = riding();
            assert!(run_to_evaluation(&mut system, 600, &mut outputs), "{title}");
            let (c, o) = list.ref_spec(0).unwrap();
            let boundary = db.attribute(c, o, field::SCORING_BOUNDARY).unwrap();
            let volumes = db
                .attribute(
                    class::CHALLENGE_LOCAL_DATA,
                    event.key,
                    0x0a67_5615_20c8_5c04,
                )
                .unwrap();
            let read = |b: &[u8]| u64::from_be_bytes(b[8..16].try_into().unwrap());
            system.post(Event::TriggerCollision {
                enter: true,
                volume: read(&boundary.value_bytes(0).unwrap()),
                player: 0,
            });
            frame_speaking(&mut system, &mut outputs);
            system.post(local_message("cMsgSequenceBegin", Vec::new()));
            frame_speaking(&mut system, &mut outputs);
            for i in 0..volumes.len() {
                system.post(Event::TriggerCollision {
                    enter: true,
                    volume: read(&volumes.value_bytes(i).unwrap()),
                    player: 0,
                });
                frame_speaking(&mut system, &mut outputs);
            }
            system.post(local_message(
                "cMsgSequenceComplete",
                vec![
                    ("SequenceScore", Field::Number(5000.0)),
                    ("StartVisualGameTick", Field::Number(0.0)),
                    ("StartTick", Field::Number(0.0)),
                    ("TotalTrickCount", Field::Number(1.0)),
                    ("StoredTrickCount", Field::Number(1.0)),
                    ("Wipedout", Field::Bool(false)),
                    ("UsedSessionMarker", Field::Bool(false)),
                    ("StartSimGameTick", Field::Number(0.0)),
                ],
            ));
            frame_speaking(&mut system, &mut outputs);

            let states = main_objectives(&system);
            eprintln!("score {title} {states:?}");
            if states.first() == Some(&(Status::Complete, 5000)) {
                scored.push(event.key);
            }
        }
        assert!(
            errors_without_ai(&outputs).is_empty(),
            "{title}: {:?}",
            errors_without_ai(&outputs)
        );
    }
    eprintln!("{totals:?} {scripts} scripts");
    assert_eq!(scored.len(), totals[0]);
    assert!(totals.iter().all(|&n| n > 0));
    assert!(totals[0] >= 16);
    if packs.is_empty() {
        assert_eq!(totals[0], 16);
    }
}
