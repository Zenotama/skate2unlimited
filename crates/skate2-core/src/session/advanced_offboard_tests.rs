use super::*;

fn press(right: bool) -> [f32; 2] {
    if right { [0., 0.79] } else { [0.79, 0.] }
}

#[test]
fn threshold_edges_both_feet_both_grips_both_requests() {
    for threshold in (100..=500u32).step_by(25) {
        for fps in [30., 60., 120., 144.] {
            let frame: f64 = 1000. / fps;
            for delta in [-1., 0., 1.] {
                for natural in 0..=1 {
                    for start in [false, true] {
                        for right in [false, true] {
                            let mut hand = start;
                            let mut c = Controls::default();
                            let mut step = |pressure, ms| {
                                let out = c.advance(pressure, Some(hand), threshold, ms);
                                if let Some(target) = out.change {
                                    assert_ne!(target, hand);
                                    hand = target;
                                    let (relative, bits) = stance(natural, 0x96ac_7542, target);
                                    assert_eq!(relative, u32::from((natural == 1) != target));
                                    assert_eq!(bits & 0x3fff_ffff, 0x16ac_7542);
                                    assert_eq!(bits >> 30, if target { 0 } else { 3 });
                                }
                                (hand, out)
                            };
                            let pad = press(right);
                            let expected = if delta < 0. { [1., 0.] } else { [0., 1.] };
                            assert_eq!(step(pad, frame).1.triggers, Some(NEUTRAL));
                            let mut remaining = f64::from(threshold) + delta;
                            while remaining > frame + delta.max(0.) + 1e-6 {
                                assert_eq!(step(pad, frame).1.triggers, Some(NEUTRAL));
                                remaining -= frame;
                            }
                            let (mut current, mut out) = step(NEUTRAL, remaining);
                            assert_eq!(out.motion.is_some(), start != right);
                            let mut changes = 0;
                            for _ in 0..90 {
                                if out.motion.is_none() {
                                    break;
                                }
                                assert_eq!(out.triggers, Some(NEUTRAL));
                                (current, out) = step(NEUTRAL, frame);
                                changes += usize::from(out.change.is_some());
                            }
                            assert_eq!(changes, usize::from(start != right));
                            assert_eq!(current, right);
                            assert_eq!(out.triggers, Some(expected));
                            assert_eq!(step(NEUTRAL, frame).1.triggers, Some(NEUTRAL));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn overlapping_pulls_beat_throw_and_require_full_rearm() {
    for threshold in (100..=500u32).step_by(25) {
        for first in [true, false] {
            for delay in [0., 16., 74., f64::from(threshold)] {
                let mut c = Controls::default();
                let mut hand = first;
                for _ in 0..4 {
                    if delay > 0. {
                        assert_eq!(
                            c.advance(press(first), Some(hand), threshold, 10.).triggers,
                            Some(NEUTRAL)
                        );
                    }
                    let start = hand;
                    let both = [0.53, 0.62];
                    let action = c.advance(both, Some(hand), threshold, delay);
                    assert!(action.motion.is_some());
                    for t in 0..170 {
                        let pad = if (70..90).contains(&t) {
                            press(first)
                        } else {
                            both
                        };
                        let out = c.advance(pad, Some(hand), threshold, 10.);
                        assert_eq!(out.triggers, Some(NEUTRAL));
                        if let Some(h) = out.change {
                            assert_eq!(t, 26);
                            hand = h
                        }
                    }
                    assert_ne!(start, hand);
                    assert_eq!(
                        c.advance(NEUTRAL, Some(hand), threshold, 10.).triggers,
                        Some(NEUTRAL)
                    );
                }
            }
        }
    }
}

#[test]
fn analog_hysteresis_held_throw_loss_retrieval_and_cancellation() {
    let mut c = Controls::default();
    let hand = Some(true);
    for pressure in [0., 0.15, 0.39, f32::NAN] {
        assert_eq!(
            c.advance([0., pressure], hand, 100, 140.).triggers,
            Some(NEUTRAL)
        );
        assert_eq!(c.phase, Phase::Ready);
    }
    c.advance([0., 0.40], hand, 100, 0.);
    assert_eq!(c.advance([0., 0.2], hand, 100, 99.).triggers, Some(NEUTRAL));
    assert_eq!(
        c.advance([0., 0.25], hand, 100, 1.).triggers,
        Some([0., 1.])
    );
    assert_eq!(c.advance([0., 0.9], None, 100, 40.).triggers, Some(NEUTRAL));
    c.advance(NEUTRAL, None, 100, 40.);
    assert_eq!(c.advance([1., 1.], None, 100, 40.).triggers, None);
    for ticks in [0, 1, 25, 30, 53] {
        c.advance(press(false), hand, 100, 10.);
        c.advance(NEUTRAL, hand, 100, 10.);
        for i in 0..ticks {
            c.advance(NEUTRAL, Some(i < 27), 100, 10.);
        }
        c.interrupt();
        for _ in 0..70 {
            assert_eq!(
                c.advance(press(true), hand, 100, 10.).triggers,
                Some(NEUTRAL)
            );
        }
        c.advance(NEUTRAL, hand, 100, 10.);
    }
    c.advance(press(true), hand, 200, 0.);
    assert!(c.advance(press(false), hand, 200, 35.).motion.is_some());
    assert!(c.advance(press(false), None, 200, 10.).motion.is_none());
    for _ in 0..60 {
        assert_eq!(c.advance(NEUTRAL, hand, 100, 10.).triggers, Some(NEUTRAL));
    }
    c.advance(press(true), hand, 500, 0.);
    assert_eq!(
        c.sample(None, 0, None, Some([1., 1.]), true, true, None, 0.02),
        Output::default()
    );
    assert_eq!(c.phase, Phase::Ready);
    assert_eq!(
        c.sample(None, 0, None, Some([1., 1.]), false, false, Some(100), 0.02),
        Output::default()
    );
}

#[test]
fn settings_survive_reload_and_legacy_interactions_stay_disabled() {
    use crate::hud_theme::{Setting::*, adjust, current, reset_offboard};
    const STAGE: &str = "TEST_OFFBOARD_STAGE";
    if let Ok(stage) = std::env::var(STAGE) {
        assert!(!crate::world_interactions::enabled());
        match stage.as_str() {
            "upgrade" => {
                assert_eq!(current().board_threshold(), Some(200));
                for _ in 0..8 {
                    adjust(TapHold, false).unwrap();
                }
                assert_eq!(current().board_threshold(), Some(100));
                for value in (100..=500).step_by(25) {
                    assert_eq!(current().board_threshold(), Some(value));
                    assert_eq!(current().label(TapHold), format!("{value} ms"));
                    adjust(TapHold, true).unwrap();
                }
                assert_eq!(current().board_threshold(), Some(500));
                adjust(AdvancedOffboard, true).unwrap();
                for _ in 0..6 {
                    adjust(Preset, true).unwrap();
                    assert_eq!(current().board_threshold(), None);
                }
            }
            "saved" => {
                assert_eq!(current().board_threshold(), None);
                reset_offboard(AdvancedOffboard).unwrap();
                assert_eq!(current().board_threshold(), Some(500));
                reset_offboard(TapHold).unwrap();
            }
            "restored" => assert_eq!(current().board_threshold(), Some(200)),
            _ => unreachable!(),
        }
        return;
    }
    let root = std::env::temp_dir().join(format!(
        "s2-offboard-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    for name in ["skate2-world-interactions.txt", "skate2-world-vending.txt"] {
        std::fs::write(root.join(name), "on").unwrap();
    }
    let test = std::thread::current();
    for stage in ["upgrade", "saved", "restored"] {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test.name().unwrap()])
            .envs([
                (STAGE, std::ffi::OsStr::new(stage)),
                ("SKATE2_SAVE_ROOT", root.as_os_str()),
            ])
            .output()
            .unwrap();
        assert!(
            child.status.success() && String::from_utf8_lossy(&child.stdout).contains("1 passed"),
            "{}",
            String::from_utf8_lossy(&child.stdout)
        );
    }
    for item in std::fs::read_dir(&root).unwrap() {
        std::fs::remove_file(item.unwrap().path()).unwrap();
    }
    std::fs::remove_dir(root).unwrap();
}

#[test]
#[ignore = "requires mounted owner media"]
fn skater_grips_locomotion_and_pose_transport() {
    use glam::{Quat, Vec3};
    use skate2_formats::{
        andale::AndaleDatabase,
        mount::{MountSet, MountedBig},
    };
    use skate2_net::frames::{self, FrameReceiver, FrameSender, NetFrame};
    let root = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").unwrap());
    let mut mounts = MountSet::new();
    mounts.push(MountedBig::open(root.join("data/big/anim.big"), false).unwrap());
    let db = AndaleDatabase::parse(
        &mounts
            .read_path("data/anim/SkaterPresentationDB.abin")
            .unwrap(),
    )
    .unwrap();
    let parents = &db.hierarchy.parents;
    let locomotion =
        AndaleDatabase::parse(&mounts.read_path("data/anim/OffBoard.abin").unwrap()).unwrap();
    let bank = AndaleDatabase::parse(&mounts.read_path("data/anim/OnBoard.abin").unwrap()).unwrap();
    let bind_id = bank
        .records
        .iter()
        .find(|r| {
            r.header.data_type == 3
                && r.header
                    .name
                    .decode()
                    .is_ok_and(|v| v.eq_ignore_ascii_case("rig_tpose"))
        })
        .unwrap()
        .offset;
    let bind: Vec<_> = bank
        .poses
        .iter()
        .find(|p| p.record_offset == bind_id)
        .unwrap()
        .parts
        .iter()
        .take(6)
        .flat_map(|p| p.constant_vbr_sqt().unwrap())
        .collect();
    assert_eq!(bind.len(), 26);
    let pos = |pose: &[_], bone| motion::position(pose, parents, bone);
    assert_eq!(db.hierarchy.bone_names[12], "righthand");
    assert_eq!(db.hierarchy.bone_names[16], "lefthand");
    for from in [true, false] {
        for scale in [0.85, 1., 1.18] {
            for name in [
                "ofb_idle_0_cyc",
                "ofb_step_brd_0",
                "ofb_spotturn_90_brd_l",
                "cpr_1_cyc_ofb_run_0_board",
                "ar_1_cyc_ofb_run_0_board",
            ] {
                let clip = locomotion.clips.iter().find(|c| c.name == name).unwrap();
                let mut prev_rotation: Option<Quat> = None;
                let mut prev: Option<Vec3> = None;
                let mut sender = FrameSender::default();
                let mut receiver = FrameReceiver::default();
                for tick in 0..=54 {
                    let phase = tick as f32 / 54.;
                    let grip = if from == (phase < 0.5) { 12 } else { 16 };
                    use crate::actor_animation_construction::initialization::body_dispatch::tree_commands::numeric;
                    // The off-board bank stores deltas. Use the same skater bind,
                    // mirror and trajectory-relative hierarchy as the game.
                    let at = phase * (clip.frame_count - 1.).min(32.);
                    let mut base: Vec<_> = clip
                        .parts
                        .iter()
                        .take(6)
                        .flat_map(|part| {
                            part.sample_vbr_sqt_interpolated(
                                at.floor() as usize,
                                at.ceil() as usize,
                                at.fract(),
                            )
                            .unwrap()
                        })
                        .zip(&bind)
                        .map(|(delta, b)| numeric::add_sqt(delta, *b, true))
                        .collect();
                    if grip == 16 {
                        for i in [1, 25] {
                            let q = Quat::from_array(base[i].rotation)
                                * Quat::from_rotation_y(std::f32::consts::PI);
                            base[i].rotation = [q.x, -q.y, -q.z, q.w];
                            base[i].translation[0] *= -1.;
                        }
                        for b in &mut base[2..25] {
                            b.translation[2] *= -1.;
                            b.rotation[0] *= -1.;
                            b.rotation[1] *= -1.;
                        }
                        for j in 0..4 {
                            base.swap(9 + j, 13 + j);
                            base.swap(17 + j, 21 + j);
                        }
                    }
                    for bone in &mut base[1..=25] {
                        for v in &mut bone.translation[..3] {
                            *v *= scale;
                        }
                    }
                    let mut pose = base.clone();
                    assert!((Transfer { from, phase }).apply(&mut pose, parents));
                    for i in 0..pose.len() {
                        if !matches!(i, 9..=16 | 25) {
                            assert_eq!(pose[i].translation, base[i].translation);
                            assert_eq!(pose[i].rotation, base[i].rotation);
                        }
                    }
                    let board = pos(&pose, 25);
                    let rotation = Quat::from_array(pose[25].rotation);
                    if let Some(last) = prev_rotation {
                        assert!(
                            last.angle_between(rotation).to_degrees() < 14.,
                            "deck rotation {name} {tick}"
                        );
                    }
                    prev_rotation = Some(rotation);
                    let offset = board - pos(&pose, 1);
                    if let Some(last) = prev {
                        assert!(
                            last.distance(offset) < 0.145,
                            "deck jump tick {tick} {last:?} {offset:?}"
                        );
                    }
                    prev = Some(offset);
                    assert!(
                        board.distance(pos(&pose, grip)) < 0.26,
                        "grip gap tick {tick} {:?}",
                        board.distance(pos(&pose, grip))
                    );
                    if (0.43..=0.57).contains(&phase) {
                        for wrist in [12, 16] {
                            assert!(board.distance(pos(&pose, wrist)) < 0.20);
                        }
                        assert!(pos(&pose, 12).distance(pos(&pose, 16)) > 0.12);
                    }
                    let mut bones = vec![[0.; 12]; 148];
                    for (dst, b) in bones.iter_mut().zip(&pose) {
                        dst[..4].copy_from_slice(&b.scale);
                        dst[4..8].copy_from_slice(&b.rotation);
                        dst[8..].copy_from_slice(&b.translation);
                    }
                    let frame = NetFrame {
                        tick: tick + 1,
                        header: [0; frames::HEADER_WORDS],
                        pose: Some(bones.clone()),
                        twist: [0.; 4],
                        camera: vec![],
                        audio_floats: vec![],
                        audio_words: vec![0; frames::AUDIO_WORDS],
                        hud: vec![],
                    };
                    let run = sender.encode(&[frame]).unwrap();
                    let received = receiver.decode(&run).unwrap().unwrap();
                    let decoded = receiver.complete(&received[0]).pose.unwrap();
                    for i in [12, 16, 25] {
                        for (a, b) in decoded[i].iter().zip(bones[i]) {
                            assert!((a - b).abs() < 0.001);
                        }
                    }
                }
            }
        }
    }
}
