use skate2_audio::{
    rwac::{
        AudioCore, PluginRef,
        core::{PlugInConfig, PlugInKind},
    },
    splicer::*,
};
use skate2_formats::mount::MountedBig;

#[test]
fn incomplete_pause_archive_is_optional() {
    let mut s = SpliceManager::new();
    for bytes in [b"".as_slice(), b"ABKC", &[0; 128]] {
        assert!(s.load_pause_samples(bytes.into()).is_none());
        assert!(s.bank(MENU_ONE).is_none());
    }
}

#[test]
#[ignore = "requires SKATE1_GAME_ROOT, SKATE2_GAME_ROOT and SKATE3_DATA"]
fn menu_cues_reach_the_mixer() {
    let mut s = SpliceManager::new();
    let read = |env: &str, path: &str, name: &str| {
        let root = std::path::PathBuf::from(std::env::var_os(env).expect(env));
        MountedBig::open(root.join(path), false)
            .unwrap()
            .read_path(name)
            .unwrap()
            .into()
    };
    s.load_bank(
        read(
            "SKATE2_GAME_ROOT",
            "data/audio/splicerfe.big",
            "sk8_menu.bnk",
        ),
        skate2_audio::system::SPLICE_MENU,
    )
    .unwrap();
    s.load_pause_samples(read(
        "SKATE1_GAME_ROOT",
        "data/audio/fe.big",
        "PAUSE_MENU.abk",
    ))
    .unwrap();
    s.load_bank(
        read(
            "SKATE3_DATA",
            "data/audio/audiofiles.big",
            r"data\audio\sk8_menu.bnk",
        ),
        MENU_THREE,
    )
    .unwrap();
    for (bank, indices) in [
        (MENU_ONE, &[0, 1, 2, 3, 4, 5, 6][..]),
        (
            MENU_THREE,
            &[202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 215, 263][..],
        ),
    ] {
        for &index in indices {
            let mut core = AudioCore::new();
            let master = core
                .create_voice(
                    255,
                    "Mastering",
                    &[
                        PlugInConfig {
                            kind: PlugInKind::SubMix {
                                name: "Master".into(),
                            },
                            output_channels: 6,
                        },
                        PlugInConfig {
                            kind: PlugInKind::Dac,
                            output_channels: 6,
                        },
                    ],
                )
                .unwrap();
            let id = s
                .create_splice(
                    &mut core,
                    bank,
                    index,
                    PluginRef {
                        voice: master,
                        index: 0,
                    },
                )
                .unwrap();
            let mut u = SpliceUpdateParams {
                vol: 1.,
                pitch: 1.,
                az: 0.,
                delta: 0.,
                spread: 1.,
                time_stretch: 1.,
            };
            s.play_splice(&mut core, id, SplicePlayParams::default(), &u);
            let mut peak = 0f32;
            u.delta = 1. / 60.;
            for _ in 0..32 {
                s.update_splice(&mut core, id, &mut u);
                s.update(&mut core);
                for _ in 0..3 {
                    for &x in core.render_frame() {
                        peak = peak.max(x.abs());
                    }
                }
            }
            // core_fade and core_popup deliberately route to sample zero
            // with zero volume. Do not substitute an unrelated effect.
            if bank == MENU_THREE && matches!(index, 211 | 215) {
                let data = s.bank(bank).unwrap();
                let cluster = &data.clusters[index as usize - data.splices.len()];
                let splice = &data.splices[cluster.splice_indices[0] as usize];
                let sample = &splice.clusters[0].refs[0];
                assert_eq!((sample.sample_index, sample.volume, peak), (0, 0., 0.));
            } else {
                assert!(peak.is_finite() && peak > 0.001, "silent menu cue {bank}/{index}");
            }
            s.release_splice(&mut core, id);
        }
    }
}
