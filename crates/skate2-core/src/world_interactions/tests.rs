use super::*;
#[test]
fn native_machine_lock_survives_player_queries_and_stream_out() {
    use crate::living_world_grind_services::waypoints::{Waypoint, WaypointGroup};
    let mut group = WaypointGroup {
        allocation: 0,
        source: None,
        centroid: [0.; 4],
        points: vec![Waypoint {
            allocation: 1,
            source_index: 0,
            location: [0.; 4],
            orientation: [0.; 4],
            locking_entity: None,
        }],
    };
    let target = vending().target;
    let mut registry = Registry(vec![(1, target), (2, Target { id: 23, ..target })]);
    assert!(unoccupied(&group));
    group.points[0].lock(17).unwrap();
    assert!(!unoccupied(&group));
    registry.unload(1);
    assert_eq!(registry.0.len(), 1);
    assert_eq!(registry.0[0].1.id, 23);
    assert_eq!(group.points[0].locking_entity, Some(17));
    group.points[0].unlock();
    assert!(unoccupied(&group));
    registry.unload(2);
    assert!(registry.0.is_empty());
}
fn vending() -> Offer {
    Offer {
        target: Target {
            kind: Kind::Vending,
            id: 19,
            point: Vec3::ZERO,
            forward: Vec3::Z,
        },
        feet: Vec3::NEG_Z * 0.18,
        online: None,
        balance: Some(4),
        carrying: false,
        board_right: false,
    }
}

#[test]
fn right_carry_flips_once_and_waits_for_the_native_drop_or_pass() {
    let camera = glam::Mat3::IDENTITY.to_cols_array_2d();
    for pass in [true, false] {
        let mut v = Offer {
            carrying: true,
            board_right: true,
            ..vending()
        };
        let mut s = Session::default();
        let mut decisions = 0;
        let mut pulses = 0;
        for tick in 0..=100 {
            let drive = s.approach(Some(v), tick, camera);
            if drive.release {
                let mut p = crate::input_pad::XboxPadSample {
                    buttons: 0,
                    left_trigger: 0,
                    right_trigger: 0,
                    left_x: 0,
                    left_y: 0,
                    right_x: 0,
                    right_y: 0,
                };
                crate::studio_controls::Filter {
                    interacting: true,
                    approach: drive,
                    ..Default::default()
                }
                .apply(&mut p);
                assert_eq!((p.left_trigger, p.right_trigger), (0, 255));
                pulses += 1;
            }
            if !pass && tick == 45 {
                v.carrying = false;
            }
            s.accept_with(Some(v), tick, 1, false, true, || {
                decisions += 1;
                pass
            });
            assert!(s.current().is_some());
            if tick <= if pass { PASS_TICKS } else { 45 } {
                assert_eq!(s.view.action.tick, 0);
            }
        }
        assert_eq!(decisions, 1);
        assert_eq!(pulses, i32::from(!pass));
        assert!(!s.view.action.left);
        assert!(s.view.action.tick > 0);
        assert_eq!(s.handoff(100), if pass { 1. } else { 0. });
        let mut stalled = Session::default();
        let held = Offer {
            carrying: true,
            board_right: true,
            ..vending()
        };
        stalled.accept_with(Some(held), 0, 1, false, true, || pass);
        assert_eq!(stalled.accept(Some(held), 181, 0, false, true), None);
        assert!(stalled.current().is_none());
    }
    for carrying in [true, false] {
        let mut s = Session::default();
        let v = Offer {
            carrying,
            ..vending()
        };
        s.accept_with(Some(v), 0, 1, false, true, || {
            panic!("unexpected board choice")
        });
        assert_eq!(s.active.unwrap().vend, Some(0));
    }
}

#[test]
fn locomotion_releases_on_pickup_and_no_longer_requires_machine_or_balance() {
    let mut s = Session::default();
    let v = vending();
    s.accept(Some(v), 0, 1, false, true);
    assert!(s.attached(u32::from(COLLECT - 1)));
    assert!(!s.attached(u32::from(COLLECT)));
    assert_eq!(
        s.accept(Some(v), u32::from(COLLECT), 0, false, true),
        Some(2)
    );
    for tick in COLLECT..FINISH {
        assert!(s.walking());
        assert!(s.compatible(None));
        assert!(!s.compatible(Some(7)));
        assert!(!s.attached(u32::from(tick)));
        assert_eq!(s.accept(None, u32::from(tick), 0x1000, false, true), None);
        assert_eq!(s.view.action.tick, tick);
        assert_eq!(s.view.action.holding(), tick < DISCARD);
    }
    s.accept(None, u32::from(FINISH), 0, false, true);
    assert!(s.current().is_none());
}

#[test]
fn approach_uses_camera_axes_and_does_not_vend_while_blocked() {
    let mut s = Session::default();
    let mut v = Offer {
        feet: Vec3::NEG_Z,
        ..vending()
    };
    s.accept(Some(v), 0, 1, false, true);
    let front = glam::Mat3::IDENTITY.to_cols_array_2d();
    assert_eq!(s.approach(Some(v), 8, front).stick, [0, 22500]);
    let reverse = glam::Mat3::from_rotation_y(std::f32::consts::PI).to_cols_array_2d();
    assert_eq!(s.approach(Some(v), 9, reverse).stick, [0, -22500]);
    s.accept(Some(v), 40, 0, false, true);
    assert_eq!(s.view.action.tick, 0);
    v.feet = v.target.stance();
    assert_eq!(s.approach(Some(v), 44, front).stick, [0; 2]);
    s.accept(Some(v), 44, 0, false, true);
    s.accept(Some(v), 50, 0, false, true);
    assert_eq!(s.view.action.tick, 6);
}

#[test]
fn rotated_front_and_level_gate() {
    for i in 0..16 {
        let q = glam::Quat::from_rotation_y(i as f32 * std::f32::consts::TAU / 16.);
        let point = Vec3::new(i as f32 * 16., 10., 13.);
        let f = q * Vec3::Z;
        let t = Target {
            forward: f,
            point,
            ..vending().target
        };
        assert!(t.accessible(point - f, f));
        for (p, h) in [
            (point + f, f),
            (point - f, -f),
            (point + Vec3::Y, f),
            (point + q * Vec3::X, f),
            (point - 2. * f, f),
        ] {
            assert!(!t.accessible(p, h));
        }
    }
}

#[test]
fn one_charge_at_delivery_and_release_before_repeat() {
    let mut s = Session::default();
    let mut v = vending();
    for round in 0..2 {
        let start = round * 1000;
        s.accept(Some(v), start, 0, false, true);
        for i in 0..=FINISH + 1 {
            let charge = s.accept(Some(v), start + 1 + u32::from(i), 1, false, true);
            assert_eq!(charge, (i == COLLECT).then_some(2));
            if let Some(value) = charge {
                *v.balance.as_mut().unwrap() -= value;
            }
            assert_eq!(s.view.action.holding(), (COLLECT..DISCARD).contains(&i));
        }
        assert!(s.current().is_none());
    }
    assert_eq!(v.balance, Some(0));
    s.accept(Some(v), 2200, 0, false, true);
    s.accept(Some(v), 2201, 1, false, true);
    assert_eq!(s.view.prompt, Some("Not enough cash"));
    assert!(s.current().is_none());
}

#[test]
fn free_skate_is_free_prompts_optional_and_chords_pass_through() {
    for online in [None, Some(7)] {
        let mut s = Session::default();
        let v = Offer {
            online,
            balance: None,
            ..vending()
        };
        s.accept(Some(v), 0, 0x101, false, true);
        assert!(s.current().is_none());
        s.accept(Some(v), 1, 1, false, true);
        assert!(s.current().is_none());
        s.accept(Some(v), 2, 0, false, false);
        assert!(s.view.prompt.is_none());
        s.accept(Some(v), 3, 1, false, false);
        assert!(s.current().is_some());
        assert_eq!(
            s.accept(Some(v), 3 + u32::from(COLLECT), 0, false, false),
            None
        );
        assert!(s.view.action.holding());
    }
}

#[test]
fn interrupt_or_lose_ownership_before_delivery() {
    let v = vending();
    for (offer, cancel) in [
        (None, false),
        (Some(v), true),
        (Some(Offer { feet: Vec3::X, ..v }), false),
        (
            Some(Offer {
                balance: Some(1),
                ..v
            }),
            false,
        ),
        (
            Some(Offer {
                online: Some(4),
                balance: None,
                ..v
            }),
            false,
        ),
        (
            Some(Offer {
                target: Target {
                    id: 100,
                    ..v.target
                },
                ..v
            }),
            false,
        ),
    ] {
        let mut s = Session::default();
        s.accept(Some(v), 0, 1, false, true);
        assert_eq!(s.accept(offer, u32::from(COLLECT), 1, cancel, true), None);
        assert!(s.current().is_none());
        assert_eq!(s.view.action, Snapshot::default());
    }
}

#[test]
fn swept_empty_can_bounces_and_expires() {
    let mut s = Session::default();
    let v = vending();
    s.accept(Some(v), 0, 1, false, true);
    let mut collisions = 0;
    for tick in DISCARD..=LAST {
        let now = u32::from(tick);
        s.accept(Some(v), now, 0, false, true);
        s.debris(
            now,
            (tick == DISCARD).then_some((Vec3::Y, Vec3::X)),
            |a, b| {
                Ok(if b.y <= 0.034 {
                    collisions += 1;
                    Some((Vec3::Y, (a.y - 0.034) / (a.y - b.y)))
                } else {
                    None
                })
            },
        );
        if let Some(p) = s.view.action.loose {
            assert!(p[1] > 0.)
        }
    }
    assert!(collisions > 1);
    assert!(s.drop.is_none() && !s.view.action.active());
}

#[test]
#[ignore = "requires mounted owner media"]
fn mounted_body_tracks_cover_every_tick_and_keep_board_separate() {
    let root = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").unwrap());
    let mut mounts = skate2_formats::mount::MountSet::new();
    mounts.push(
        skate2_formats::mount::MountedBig::open(root.join("data/big/anim.big"), false).unwrap(),
    );
    let bank = animation::Bank::load(&mounts).expect("body clips");
    let db = skate2_formats::andale::AndaleDatabase::parse(
        &mounts
            .read_path("data/anim/PedestrianSkeletonPres.abin")
            .unwrap(),
    )
    .unwrap();
    for (height, left, carrying) in [(0.85, false, true), (1., true, true), (1.18, false, false)] {
        let mut bind = vec![
            skate2_formats::andale::AndaleSqt {
                scale: [1.; 4],
                rotation: [0., 0., 0., 1.],
                translation: [0.; 4]
            };
            26
        ];
        for (i, b) in bind.iter_mut().enumerate().skip(1) {
            b.translation[1] = match i {
                1 => height,
                17 | 18 | 21 | 22 => -0.43 * height,
                _ => 0.06 * height,
            };
        }
        for tick in 0..FINISH {
            let mut pose = bind.clone();
            let motion = animation::Motion {
                bank: bank.clone(),
                target: vending().target,
                carrying,
                pass: 0.,
                action: Snapshot {
                    machine: 19,
                    tick,
                    left,
                    loose: None,
                },
            };
            assert!(
                motion.apply(
                    &mut pose,
                    &bind,
                    &db.hierarchy.parents,
                    glam::Mat4::IDENTITY.to_cols_array()
                ),
                "tick {tick}"
            );
            assert!(
                pose.iter()
                    .all(|b| glam::Quat::from_array(b.rotation).is_normalized()
                        && Vec3::from_slice(&b.translation).is_finite())
            );
            assert_eq!(pose[25].rotation, bind[25].rotation);
            if tick == COLLECT {
                assert_ne!(pose[18].rotation, bind[18].rotation);
            }
        }
    }
}
#[test]
#[ignore = "requires mounted owner media"]
fn mounted_skater_clears_cabinet_and_walks_with_the_can() {
    use glam::{Mat4, Quat};
    use skate2_formats::{
        andale::AndaleDatabase,
        mount::{MountSet, MountedBig},
    };
    let root = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").unwrap());
    let mut mounts = MountSet::new();
    mounts.push(MountedBig::open(root.join("data/big/anim.big"), false).unwrap());
    let bank = animation::Bank::load(&mounts).unwrap();
    let db = AndaleDatabase::parse(
        &mounts
            .read_path("data/anim/SkaterPresentationDB.abin")
            .unwrap(),
    )
    .unwrap();
    let rest: Vec<_> = db.poses[0]
        .parts
        .iter()
        .take(6)
        .flat_map(|part| part.sample_raw_pose_sqt().unwrap())
        .collect();
    let parents = &db.hierarchy.parents;
    assert_eq!(db.hierarchy.bone_names[12], "righthand");
    assert_eq!(db.hierarchy.bone_names[16], "lefthand");
    let target = vending().target;
    for size in [0.85, 1., 1.18] {
        let mut bind = rest.clone();
        for b in &mut bind[..25] {
            for c in &mut b.translation[..3] {
                *c *= size;
            }
        }
        let pos = |pose: &[_], i| animation::pivot(pose, parents, i).unwrap();
        let mut live = bind.clone();
        let deck = pos(&live, 12) - Vec3::Y * 0.09;
        live[25].translation[..3].copy_from_slice(&deck.to_array());
        let mut motion = animation::Motion {
            bank: bank.clone(),
            target,
            carrying: true,
            pass: 0.,
            action: Snapshot {
                machine: 19,
                ..Snapshot::default()
            },
        };
        let mut last = deck;
        for step in 0..=PASS_TICKS {
            motion.pass = step as f32 / PASS_TICKS as f32;
            let mut pose = live.clone();
            assert!(motion.apply(&mut pose, &bind, parents, Mat4::IDENTITY.to_cols_array()));
            let board = pos(&pose, 25);
            assert!(board.distance(last) < 0.115, "pass discontinuity {step}");
            if step == PASS_TICKS {
                assert!(board.distance(pos(&pose, 16)) < 0.10);
            }
            last = board;
        }
        for tick in 0..FINISH {
            let mut pose = live.clone();
            motion.action.tick = tick;
            let walking = tick >= COLLECT + 16;
            let world = if walking {
                Mat4::from_rotation_translation(Quat::from_rotation_y(1.2), Vec3::X * 8.)
            } else {
                Mat4::from_translation(target.stance())
            };
            assert!(motion.apply(&mut pose, &bind, parents, world.to_cols_array()));
            if tick < COLLECT {
                let head = world.transform_point3(pos(&pose, 8));
                assert!(head.z <= 0.201, "size {size}, tick {tick}, head {head:?}");
            } else if walking {
                for i in [1, 17, 18, 19, 20, 21, 22, 23, 24] {
                    assert_eq!(pose[i], live[i], "overwrote the walking pose at {tick}");
                }
            }
        }
    }
}

#[test]
fn interaction_snapshot_survives_transport_and_late_join() {
    use crate::online::effects::Effects;
    use skate2_net::frames::{self, FrameReceiver, FrameSender, NetFrame};
    use skate2_net::protocol::{ClientMessage, ServerMessage};
    use std::net::{Ipv4Addr, UdpSocket};
    let socket = || {
        let s = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        s.set_read_timeout(Some(std::time::Duration::from_secs(3)))
            .unwrap();
        s
    };
    let (player, relay, observer) = (socket(), socket(), socket());
    let transfer = |from: &UdpSocket, to: &UdpSocket, wire: Vec<u8>| {
        let mut data = vec![0; 65535];
        assert_eq!(
            from.send_to(&wire, to.local_addr().unwrap()).unwrap(),
            wire.len()
        );
        let (len, addr) = to.recv_from(&mut data).unwrap();
        assert_eq!(addr, from.local_addr().unwrap());
        data.truncate(len);
        data
    };
    let mut send = FrameSender::default();
    let mut recv = FrameReceiver::default();
    for tick in [1, COLLECT, DRINK, DISCARD, FINISH, LAST] {
        let action = if tick == LAST {
            Snapshot::default()
        } else {
            Snapshot {
                machine: 19,
                tick,
                left: true,
                loose: (tick >= DISCARD).then_some([0.3, 1., 0.8]),
            }
        };
        let fx = Effects {
            interaction: action,
            ..Effects::default()
        };
        let mut audio_words = vec![0; frames::AUDIO_WORDS];
        let payload = fx.extended([0.; 3]);
        frames::append_effects(&mut audio_words, &payload);
        let frame = NetFrame {
            tick: u32::from(tick),
            header: [0; frames::HEADER_WORDS],
            pose: Some(vec![[0.; 12]; 148]),
            twist: [0.; 4],
            camera: Vec::new(),
            audio_floats: Vec::new(),
            audio_words,
            hud: Vec::new(),
        };
        let run = send.encode(&[frame]).expect("wire");
        let datagram = transfer(&player, &relay, ClientMessage::Frames(run).encode());
        let ClientMessage::Frames(run) = ClientMessage::decode(&datagram).unwrap() else {
            panic!("client frame")
        };
        let datagram = transfer(
            &relay,
            &observer,
            ServerMessage::RemoteFrames { slot: 1, run }.encode(),
        );
        let ServerMessage::RemoteFrames { slot: 1, run } =
            ServerMessage::decode(&datagram).unwrap()
        else {
            panic!("observer frame")
        };
        if tick == DRINK {
            recv = FrameReceiver::default();
        }
        let received = recv.decode(&run).unwrap().unwrap();
        let sample = recv.complete(&received[0]);
        assert_eq!(sample.pose.unwrap().len(), 148);
        let peer = frames::effects(&sample.audio_words)
            .and_then(Effects::decode)
            .unwrap_or_default();
        assert_eq!(peer.interaction, action);
        assert!(recv.decode(&run).unwrap().is_none());
    }
}

#[test]
fn conflict_order_favours_an_earlier_claim_then_the_lower_player_id() {
    let new = Snapshot {
        machine: 3,
        tick: 8,
        ..Snapshot::default()
    };
    let prior = Snapshot { tick: 94, ..new };
    assert!(new.yields_to(prior, 1, 2));
    assert!(!prior.yields_to(new, 2, 1));
    assert!(new.yields_to(new, 2, 1));
    assert!(!new.yields_to(new, 1, 2));
    assert!(!new.yields_to(
        Snapshot {
            machine: 4,
            ..prior
        },
        2,
        1
    ));
    assert!(!new.yields_to(
        Snapshot {
            tick: FINISH,
            ..prior
        },
        2,
        1
    ));
}

#[test]
fn repeated_use_clears_the_preceding_empty_and_its_network_position() {
    let mut s = Session::default();
    let v = vending();
    s.accept(Some(v), 0, 1, false, true);
    s.accept(Some(v), u32::from(DISCARD), 0, false, true);
    s.debris(u32::from(DISCARD), Some((Vec3::Y, Vec3::ZERO)), |_, _| {
        Ok(None)
    });
    s.accept(Some(v), u32::from(FINISH), 0, false, true);
    s.accept(Some(v), u32::from(FINISH) + 1, 1, false, true);
    assert!(s.view.action.active());
    assert!(s.drop.is_none() && s.view.action.loose.is_none());
}
#[test]
fn interaction_filters_only_its_edge_and_yields_to_takeover() {
    use crate::{input_pad::XboxPadSample, studio_controls::Filter};
    let pad = |buttons| XboxPadSample {
        buttons,
        left_trigger: 0,
        right_trigger: 0,
        left_x: 900,
        left_y: 0,
        right_x: 0,
        right_y: 0,
    };
    let filter = Filter {
        gestures: 1,
        ..Default::default()
    };
    for b in [1, 2, 4, 8, 0x101, 0x2001, 0x30] {
        let mut p = pad(b);
        filter.apply(&mut p);
        assert_eq!(p.buttons, if b == 1 { 0 } else { b });
    }
    let active = Filter {
        interacting: true,
        ..filter
    };
    let mut p = pad(0x2000);
    active.apply(&mut p);
    assert_eq!((p.buttons, p.left_x), (0, 0));
    let mut p = pad(0);
    p.left_x = i16::MIN;
    active.apply(&mut p);
    assert_eq!(p.left_x, i16::MIN);
}
