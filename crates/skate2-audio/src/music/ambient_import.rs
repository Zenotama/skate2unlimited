//! World projects use a different entry graph from the song catalogue.
//! Take a single neutral pass per cue. Keep all compressed audio on the disc.
use super::{Arc, OnceLock, Path, PathBuf, Read, host_path, put, version, word};
use crate::formats::pathfinder::MapFile;

pub(super) struct World {
    game: u32,
    pub tag: u8,
    pub key: &'static str,
    pub header: Arc<[u8]>,
    pub path: PathBuf,
    // Original 8-byte offset/duration rows, in playback order.
    runs: Vec<Vec<[u8; 8]>>,
}
static WORLDS: OnceLock<Vec<World>> = OnceLock::new();
pub(super) fn banks() -> &'static [World] {
    WORLDS.get().map_or(&[], Vec::as_slice)
}
pub(super) fn configure(one: &str, three: &str) {
    WORLDS.get_or_init(|| {
        [(one, 1), (three, 3)]
            .into_iter()
            .filter_map(|(root, game)| mount(root, game))
            .collect()
    });
}
fn mount(root: &str, game: u32) -> Option<World> {
    if root.trim().is_empty() {
        return None;
    }
    let dir = Path::new(root).join("data/audio/music");
    let path = host_path::on_disk(&dir.join("World_Stream.mus"));
    let graph = host_path::on_disk(&dir.join("world.mpf"));
    let (len, hash, key) = if game == 1 {
        (32216, 0xc34b9911, "@unlimited-world1")
    } else {
        (198860, 0x6e6d29d6, "@unlimited-world3")
    };
    if host_path::file_len(&graph).ok()? != len {
        return None;
    }
    let data: Arc<[u8]> = host_path::read(&graph).ok()?.into();
    if version(&data) != hash {
        return None;
    }
    let map = MapFile::parse(data.clone()).ok()?;
    let track = map.track_info(0)?;
    let mut header = vec![0; track.max_aram as usize];
    host_path::open(&path).ok()?.read_exact(&mut header).ok()?;
    if word(&header, 0)? as u32 != track.mus_checksum {
        return None;
    }
    let samples = word(&data, 52)?;
    let mut runs = Vec::new();
    for start in 0..i32::from(map.num_nodes()) {
        let entry = map.node(start)?;
        if entry.section() != 1 || entry.track() != 0 || entry.index() != 0 {
            continue;
        }
        let mut visited = std::collections::BTreeSet::new();
        let mut id = start;
        let mut rows = Vec::new();
        while id >= 0 && visited.insert(id) {
            let n = map.node(id)?;
            if n.section() != 1 || n.track() != 0 || (id != start && n.index() == 0) {
                break;
            }
            if n.index() > 0 {
                let at = samples + 8 * (n.index() as usize - 1);
                let row: [u8; 8] = data.get(at..at + 8)?.try_into().ok()?;
                if row[0] != 0 {
                    return None;
                }
                rows.push(row);
            }
            let next = (0..n.num_branches())
                .map(|i| n.branch(i as usize))
                .min_by_key(|&(lo, hi, _)| i32::from(lo).max(-i32::from(hi)).max(0));
            id = next.map_or(-1, |(_, _, target)| i32::from(target));
        }
        if !rows.is_empty() {
            runs.push(rows);
        }
    }
    Some(World {
        game,
        tag: game as u8 + 4,
        key,
        header: header.into(),
        path,
        runs,
    })
}
fn first(game: u32) -> u32 {
    0x5b00_0001 | game << 16
}
pub fn cues(game: u32) -> Vec<u32> {
    banks()
        .iter()
        .find(|b| b.game == game)
        .map_or_else(Vec::new, |b| {
            (0..b.runs.len()).map(|i| first(game) + i as u32).collect()
        })
}
pub(super) fn index(id: u32) -> Option<i32> {
    if id >> 24 != 0x5b {
        return None;
    }
    let mut base = 53
        + super::banks()
            .iter()
            .map(|b| b.disc.names.len())
            .sum::<usize>();
    for b in banks() {
        let i = id.wrapping_sub(first(b.game)) as usize;
        if i < b.runs.len() {
            return Some((base + i) as i32);
        }
        base += b.runs.len();
    }
    None
}

// Give each World cue an entry and stop matching the iPod event's
// section search. Both sections share one sequence of sample nodes.
pub(super) fn append(
    out: &mut Vec<u8>,
    table: &mut Vec<usize>,
    samples: &mut Vec<u8>,
    mut part: usize,
) -> Option<()> {
    for b in banks() {
        for run in &b.runs {
            let entry = table.len();
            for section in [1, 2] {
                for (sample, branch) in [(0, Some(entry + 4)), (65535, None)] {
                    let mut node = vec![0; if branch.is_some() { 20 } else { 16 }];
                    put(&mut node, 0, sample)?;
                    put(&mut node, 2, section << 5)?;
                    put(&mut node, 6, if branch.is_some() { 0x8101 } else { 0x101 })?;
                    put(&mut node, 8, part)?;
                    if let Some(dest) = branch {
                        put(&mut node, 16, 127)?;
                        put(&mut node, 18, dest)?;
                    }
                    table.push(out.len());
                    out.extend(node);
                    part += 1;
                }
            }
            for (i, row) in run.iter().enumerate() {
                let mut node = [0; 20];
                put(&mut node, 0, 1 + samples.len() / 8)?;
                put(&mut node, 2, 32)?;
                put(&mut node, 6, 0x8401)?;
                put(&mut node, 8, entry)?;
                put(&mut node, 10, 64)?;
                put(&mut node, 16, 127)?;
                put(
                    &mut node,
                    18,
                    if i + 1 == run.len() {
                        entry + 1
                    } else {
                        table.len() + 1
                    },
                )?;
                table.push(out.len());
                out.extend(node);
                samples.push(b.tag);
                samples.extend_from_slice(&row[1..]);
            }
        }
    }
    Some(())
}

#[test]
#[ignore = "requires the three locally mounted game roots"]
fn world_cues_have_independent_entries_and_resolvable_samples() {
    let root = |game| std::env::var(format!("SKATE{game}_TEST_ROOT")).unwrap();
    super::configure(&root(1), &root(3));
    let native = host_path::read(&Path::new(&root(2)).join("data/audio/music/ipod.mpf")).unwrap();
    let merged = super::extend(&native).expect("merged project");
    let map = MapFile::parse(merged.clone()).unwrap();
    let samples = word(&merged, 52).unwrap();
    for (game, songs, count, base) in [(1,68,4,167), (3,46,25,171)] {
        assert_eq!(super::songs(game).len(), songs);
        assert_eq!(cues(game).len(), count);
        for (i, id) in cues(game).iter().enumerate() {
            let track = base + i;
            assert_eq!(super::index(*id), Some(track as i32));
            for section in [1,2] {
                let entry = (0..i32::from(map.num_nodes()))
                    .filter_map(|i| map.node(i))
                    .filter(|n| n.index() == 0 && n.section() == section)
                    .nth(track - 1).expect("entry");
                let first = map.node(i32::from(entry.branch(0).2)).unwrap();
                let at = samples + (first.index() as usize - 1)*8;
                let offset = word(&merged,at).unwrap() as i32;
                let (_,_,key) = super::sample(offset).unwrap();
                assert_eq!(key, format!("@unlimited-world{game}"));
            }
        }
    }
}
