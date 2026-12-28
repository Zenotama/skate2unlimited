//! Optional, silent real-disc test. The integration test includes the graph builder
//! to inspect private offsets without exposing them through the runtime API.
#[path = "../src/music/imported.rs"]
mod imported;
use skate2_audio::{
    formats::pathfinder,
    music::{IPOD_TRACK as T, path::Path, path_track::SndIo},
    rwac::{
        PluginRef,
        core::{AudioCore, PlugInConfig, PlugInKind},
        stream_pool::{GameStreamFiles, StreamFiles},
    },
};
use skate2_formats::host_path;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::Relaxed},
};
struct Watch(GameStreamFiles, AtomicUsize);
impl StreamFiles for Watch {
    fn size(&self, path: &str) -> Option<u64> {
        self.0.size(path)
    }
    fn read_at(&self, path: &str, off: u64, out: &mut [u8]) -> bool {
        let ok = self.0.read_at(path, off, out);
        if ok && path.starts_with("@unlimited") {
            self.1.fetch_add(out.len(), Relaxed);
        }
        ok
    }
}

#[test]
#[ignore = "requires all three local game roots"]
fn mounted_song_entries_start_on_their_own_banks() {
    let one = std::env::var("SKATE1_GAME_ROOT").unwrap();
    let two = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").unwrap());
    let three = std::env::var("SKATE3_GAME_ROOT").unwrap();
    imported::configure(&one, &three);
    skate2_audio::music::imported::configure(&one, &three);
    let mpf = host_path::read(&host_path::on_disk(&two.join("data/audio/music/ipod.mpf"))).unwrap();
    let mut songs = imported::songs(1);
    songs.extend(imported::songs(3));
    assert_eq!(songs.len(), 114);
    for (index, &song) in songs.iter().enumerate() {
        assert_eq!(imported::index(song), Some(53 + index as i32));
        assert!(imported::info(song).is_some());
    }
    let data = imported::extend(&mpf).unwrap();
    let map = pathfinder::MapFile::parse(data.clone()).unwrap();
    let mut entries = Vec::new();
    let mut replays = 0;
    let mut offsets = std::collections::HashSet::new();
    for n in 0..map.num_nodes() as i32 {
        let node = map.node(n).unwrap();
        if node.index() == 0 {
            match node.section() {
                1 => entries.push(n),
                2 => replays += 1,
                _ => panic!("unexpected iPod section"),
            }
        }
        for j in 0..node.num_branches() {
            let dest = node.branch(j as usize).2 as i32;
            if dest >= 0 {
                assert!(map.node(dest).is_some());
            }
        }
        if n >= 1728 && node.index() > 0 {
            let s = map.sample(node.index() as usize - 1);
            let (cache, raw, key) = imported::sample(s.offset as i32).unwrap();
            let lookup = pathfinder::find_sample_offsets(&cache, raw).unwrap();
            assert_eq!(lookup.sns_offset as i32, raw);
            assert!(lookup.snr_offset * 16 + lookup.snr_bytes <= cache.len() as u32);
            assert!(
                raw as u64 * 128 + lookup.sns_bytes as u64
                    <= host_path::file_len(&imported::source(key).unwrap()).unwrap()
            );
            offsets.insert(s.offset);
        }
    }
    assert_eq!((entries.len(), replays, offsets.len()), (166, 166, 2740));
    for (i, entry) in entries.into_iter().enumerate() {
        let id = i as i32 + 1;
        let files = Arc::new(Watch(
            GameStreamFiles::new(two.clone()),
            AtomicUsize::new(0),
        ));
        let mut core = AudioCore::new();
        core.stream_pools.set_files(files.clone());
        let bus = core
            .create_voice(
                5,
                "master",
                &[PlugInConfig {
                    kind: PlugInKind::SubMix {
                        name: "master".into(),
                    },
                    output_channels: 6,
                }],
            )
            .unwrap();
        let dry_submix = PluginRef {
            voice: bus,
            index: 0,
        };
        let mut io = SndIo {
            core: &mut core,
            dry_submix,
        };
        let mut path = Path::new();
        let map = pathfinder::MapFile::parse(data.clone()).unwrap();
        assert!(path.add_map_file(map) >= 0);
        assert!(path.create_stream_track(T, "data/audio/music/Ipod_Stream.mus", 80) >= 0);
        assert!(path.create_stream_imp(T, 3, 3.5, &mut io));
        path.stream_imp().unwrap().set_num_channels(6);
        assert_eq!(path.set_named_value(T, "ipod", id), 0);
        path.set_named_value(T, "resumenode", -1);
        path.event(T, 0x0416_d750, 0);
        let mut high = 0;
        let mut node = -1;
        for step in 0..600 {
            if step % 10 == 0 {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            node = node.max(path.flags.current_node);
            path.timer(0.005, &mut io);
            let _ = io.core.render_frame();
            let status = path.stream_imp().unwrap().path_status(|_| None, &mut io);
            if status.playing_node >= 0 {
                high = high.max(
                    status
                        .node_duration
                        .saturating_sub(status.time_left_in_node),
                );
            }
        }

        assert_eq!(node, entry + 2, "unexpected first sample for entry {id}");
        assert!(high >= 1000, "entry {id} did not advance");
        if id >= 53 {
            assert!(files.1.load(Relaxed) > 128, "no stream data for entry {id}");
        }
    }
}
