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
        feet: Vec3::NEG_Z,
        online: None,
        balance: Some(4),
        carrying: true,
        left: false,
    }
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
        s.debris(now, (tick == DISCARD).then_some(Vec3::Y), |a, b| {
            Ok(if b.y <= 0.034 {
                collisions += 1;
                Some((Vec3::Y, (a.y - 0.034) / (a.y - b.y)))
            } else {
                None
            })
        });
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
    s.debris(u32::from(DISCARD), Some(Vec3::Y), |_, _| Ok(None));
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
