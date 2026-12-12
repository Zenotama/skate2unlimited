//! Presentation and texture tiles selected by the San Vanelona ASI.

use skate2_formats::stream::{CollectionSpace, FocusCollection};
use std::collections::BTreeMap;

/// The ASI's `skate1_city_select_tiles` keeps a 3 by 3 high-detail grid
/// and one lower-detail ring. An available alternate LOD fills a missing tile.
#[must_use]
pub fn focus_collections(space: &CollectionSpace, focus: [f32; 3]) -> Vec<FocusCollection> {
    let center = [focus[0], focus[2]].map(|value| (value / 200.0).floor() * 200.0 + 100.0);
    let mut tiles = BTreeMap::new();
    for (index, entry) in space.collections.iter().enumerate() {
        let tile = space.focus_collection(index, focus);
        let [x, _, z] = tile.position;
        let distance = (x - center[0]).abs().max((z - center[1]).abs());
        if distance > 400.0 {
            continue;
        }
        let rank = (entry.lod != u8::from(distance > 200.0), entry.lod);
        let selected = tiles.entry((x as i32, z as i32)).or_insert((rank, tile));
        if rank < selected.0 {
            *selected = (rank, tile);
        }
    }
    let mut selected: Vec<_> = tiles.into_values().map(|(_, tile)| tile).collect();
    selected.sort_by(|a, b| a.distance_xz.total_cmp(&b.distance_xz));
    selected
}
