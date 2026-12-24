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
    // Only exercise WinChallenge and disk persistence when explicitly
    // pointed at a fresh scratch save root for this run.
    let results = std::env::var_os("SKATE3_TEST_LOT_RESULTS").is_some();
    if results {
        let root =
            std::env::var_os("SKATE2_SAVE_ROOT").expect("set a fresh scratch SKATE2_SAVE_ROOT");
        assert!(Path::new(&root).read_dir().unwrap().next().is_none());
    }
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
    {
        let mut live = AttribDb::load_career(&mounts).unwrap();
        data.graft_spots(&mut live);
        let global = mounts.read_path(r"data\script\challenge\global.lua").unwrap();
        let mut system = ChallengeSystem::new_career(Arc::new(live), &global).unwrap();
        system.world_mut().locations.extend(data.locator_transforms());
        system.set_boot_flow_executed();
        system.start_in_game(false);
        system.game_load();
        system.loading_reset();
        let world = system.world_mut();
        let mut map = super::super::stuff_menu::ChallengeMap::open(world);
        map.switch_game(world, 3);
        assert_eq!(map.view(world).rows.len(), 2);
        for event in &data.solo {
            if event.category != super::super::stuff_menu::category::S3_SPOTS {
                assert!(world.activities.find(event.key).is_none());
            } else if world.activities.find(event.key).is_some() {
                let items = map.menu.items(super::super::stuff_menu::category::S3_SPOTS);
                assert!(items.iter().any(|item| item.key == event.key), "missing map entry {}", event.title);
                super::super::signup::set_spot_district(world, Some(event.stream));
                super::super::signup::check_linked_signup(world, event.key, true);
                super::super::signup::set_spot_district(world, None);
                super::super::signup::check_linked_signup(world, event.key, false);
                let pins = super::super::map_icons::nearby_icons(world, event.stream, event.position, false);
                assert!(pins.iter().any(|p| p.visible && p.position == event.position && p.texture.starts_with("mini_spot")));
            }
        }
    }
    // Exercise the archived conversions separately from the shipping catalog.
    data.graft_solo(&mut db);
    use crate::challenge::tricks::{TRICK_GROUP_CLASS, TRICKS};
    assert_eq!(
        db.attribute(TRICK_GROUP_CLASS, hash64("3flips"), TRICKS)
            .unwrap()
            .len(),
        8
    );
    let mut totals = [0; 6];
    let mut lots = Vec::new();
    for (lot, stages) in data.playable_lots() {
        let missing: Vec<_> = stages
            .iter()
            .filter(|stage| {
                db.attribute(class::CHALLENGES, stage.key, hash64("Title"))
                    .is_none()
            })
            .map(|e| &e.title)
            .collect();
        eprintln!("lot {} {} missing {missing:?}", lot.title, stages.len());
        if missing.is_empty() {
            lots.push(stages);
        }
    }
    eprintln!(
        "{} available lots {} stages",
        lots.len(),
        lots.iter().map(Vec::len).sum::<usize>()
    );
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
        assert_eq!(map.view(world).rows.len(), 6);
        let down = MapInput {
            down: true,
            ..Default::default()
        };
        let select = MapInput {
            select: true,
            ..Default::default()
        };
        let lot = lots
            .iter()
            .position(|stages| stages.iter().any(|e| e.key == event.key));
        for _ in 0..if lot.is_some() { 3 } else { index } {
            map.update(world, down);
        }
        map.update(world, select);
        if let Some(lot) = lot {
            assert_eq!(map.view(world).rows.len(), lots.len());
            for _ in 0..lot {
                map.update(world, down);
            }
            map.update(world, select);
            assert_eq!(
                map.view(world).district_challenges.unwrap(),
                lots[lot].iter().map(|e| e.key).collect::<Vec<_>>()
            );
        } else {
            assert_ne!(index, 5, "orphan {title}");
        }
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
        use super::super::objectives::Status;
        if lot.is_some() {
            system.world_mut().player = riding();
            assert!(run_to_evaluation(&mut system, 600, &mut outputs), "{title}");
            let started = main_objectives(&system);
            assert!(started.len() >= list.len(), "{title}: {started:?}");
            if title == "#Rainbow Grind Tag" {
                let (c, o) = list.ref_spec(0).unwrap();
                assert_eq!(
                    db.attribute(c, o, field::FRACTION_DENOMINATOR)
                        .unwrap()
                        .i16(0),
                    Some(6)
                );
                assert_eq!(
                    db.attribute(c, o, field::MASTER_OBJECTIVE).unwrap().bool(0),
                    Some(true)
                );
            }
            for tick in 0..2 {
                system.post(local_message("cMsgSequenceBegin", Vec::new()));
                frame_speaking(&mut system, &mut outputs);
                if title == "#Where is Stairbank?" && tick == 0 {
                    // Below the source threshold.
                    landed(&mut system, &mut outputs, 249.0);
                    assert_ne!(main_objectives(&system)[0].0, Status::Complete);
                } else {
                    landed(&mut system, &mut outputs, 250.0);
                }
            }
            if title == "#Step Up to Step Down" {
                // Off-target sequences above must not contribute. Two
                // in-volume landings of 3250 should own the 6500 goal.
                for expected in [Status::Active, Status::Complete] {
                    system.post(local_message("cMsgSequenceBegin", Vec::new()));
                    frame_speaking(&mut system, &mut outputs);
                    system.post(Event::TriggerCollision {
                        enter: true,
                        volume: 3202084649599900811,
                        player: 0,
                    });
                    frame_speaking(&mut system, &mut outputs);
                    landed(&mut system, &mut outputs, 3250.0);
                    eprintln!(
                        "Black Box {:?} {:?}",
                        main_objectives(&system),
                        errors(&outputs)
                    );
                    assert_eq!(main_objectives(&system)[0].0, expected);
                }
            }
            if title == "#Where is Stairbank?" {
                let states = main_objectives(&system);
                eprintln!("Quarry before {started:?} after {states:?}");
                assert_eq!(states[0].0, Status::Complete);
            }
            if results {
                // This part isolates end-of-stage routing from skating.
                // Complete any remaining goals via the test-only harness.
                for _ in 0..=list.len() {
                    if system.diagnostic_complete_active_objectives().is_empty() {
                        break;
                    }
                    frame_replaying(&mut system, &mut outputs);
                }
                for _ in 0..900 {
                    frame_replaying(&mut system, &mut outputs);
                    if outputs
                        .iter()
                        .any(|o| matches!(o,Output::OpenEndChallengeOptions(opts) if opts.win))
                    {
                        break;
                    }
                }
                assert!(
                    outputs
                        .iter()
                        .any(|o| matches!(o,Output::OpenEndChallengeOptions(opts) if opts.win)),
                    "{title} state {:?} errors {:?}",
                    system.main_challenge_state(),
                    errors(&outputs)
                );
                system.post(Event::Challenge(super::super::system::Message::new(
                    "cMsgHUDContinue",
                    Vec::new(),
                )));
                for _ in 0..60 {
                    frame_replaying(&mut system, &mut outputs);
                }
                assert!(
                    crate::skate3::lots::completed().contains(&event.key),
                    "{title}"
                );
                assert!(
                    system.world.activities.main.is_none(),
                    "{title} {:?}",
                    system.main_challenge_state()
                );
            }
        }
        if index == 0 {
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
            eprintln!(
                "spot triggers {title} {} {}",
                read(&boundary.value_bytes(0).unwrap()),
                read(&volumes.value_bytes(0).unwrap())
            );
            let start = event
                .spot_start
                .unwrap_or_else(|| panic!("missing start for {title}"));
            assert!(start.iter().all(|v| v.is_finite()));
            assert!(start[8].hypot(start[10]) > 0.5);
            for _ in 0..240 {
                recorded_frame(&mut system, &mut outputs);
            }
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
            for _ in 0..90 {
                recorded_frame(&mut system, &mut outputs);
            }
            let score = |key| {
                db.attribute(class::CHALLENGES, event.key, hash64(key))
                    .unwrap()
                    .i32(0)
                    .unwrap()
            };
            let target = score("PointRequirement");
            let kill = score("KilledItScore");
            let points = if scored.len() % 2 == 0 {
                kill + 1
            } else {
                target + 1
            };
            landed(&mut system, &mut outputs, points as f32);
            let states = main_objectives(&system);
            eprintln!("score {title} {states:?}");
            for _ in 0..360 {
                system.world_mut().tick += 1;
                frame_replaying(&mut system, &mut outputs);
                system.store_replay_frame();
            }
            let popups: Vec<_> = outputs
                .iter()
                .filter_map(|o| match o {
                    Output::SpotCelebration { killed } => Some(*killed),
                    _ => None,
                })
                .collect();
            let replays = outputs
                .iter()
                .filter(|o| matches!(o, Output::RunReplayNis { .. }))
                .count();
            if crate::hud_theme::current().index(crate::hud_theme::Setting::SpotReplay) == 0 {
                assert_eq!(popups, [points >= kill], "{title} {replays} replays");
                assert_eq!(replays, 0);
            } else {
                assert!(popups.is_empty());
                assert_eq!(replays, 1, "{title}");
            }
            assert!(
                outputs.iter().any(|o| matches!(o, Output::AutoSave)),
                "{title}"
            );
            assert_eq!(
                system.main_challenge_state().as_deref(),
                Some("challenge_running"),
                "{title}"
            );
            if states.first() == Some(&(Status::Complete, points as u32)) {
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
    assert!(
        totals
            .iter()
            .enumerate()
            .all(|(index, &n)| index == 3 || n > 0)
    );
    let stage_count = lots.iter().map(Vec::len).sum::<usize>();
    assert!(lots.len() >= 10);
    if results {
        let wins = crate::skate3::lots::completed();
        assert_eq!(wins.len(), stage_count);
        for stages in &lots {
            let key = stages[0].key;
            assert!(
                crate::skate3::lots::result_title(key)
                    .unwrap()
                    .starts_with("#Lot owned")
            );
        }
    }
    if packs.is_empty() {
        assert_eq!((lots.len(), stage_count), (10, 85));
    }
    if [
        "San Van Party Pack",
        "Danny Way's Hawaiian Dream",
        "Maloof Money Cup 2010 NYC",
        "Black Box Distribution Skate Park",
    ]
    .iter()
    .all(|title| packs.iter().any(|pack| pack.title == *title))
    {
        assert!(lots.len() >= 16 && stage_count >= 124);
    }
    assert!(totals[0] >= 16);
    if packs.is_empty() {
        assert_eq!(totals[0], 16);
    }
}

fn landed(system: &mut ChallengeSystem, outputs: &mut Vec<Output>, score: f32) {
    use super::super::system::Field;
    system.post(local_message(
        "cMsgSequenceComplete",
        vec![
            ("SequenceScore", Field::Number(score)),
            ("StartVisualGameTick", Field::Number(0.0)),
            ("StartTick", Field::Number(0.0)),
            ("TotalTrickCount", Field::Number(1.0)),
            ("StoredTrickCount", Field::Number(1.0)),
            ("Wipedout", Field::Bool(false)),
            ("UsedSessionMarker", Field::Bool(false)),
            ("StartSimGameTick", Field::Number(0.0)),
        ],
    ));
    frame_speaking(system, outputs);
}
