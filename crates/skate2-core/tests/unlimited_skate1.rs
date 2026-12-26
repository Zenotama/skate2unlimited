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
    let mut db = AttribDb::load_career(&mounts).unwrap();
    assert_eq!(data.graft_online_challenges(&mut db), 35);
    assert_eq!(data.online_spots(OWN_THE_SPOT).len(), 26);
    assert_eq!(data.online_spots(SKATE).len(), 9);
    assert_eq!(data.online_spots(ONLINE_FREE_SKATE).len(), 23);

    skate1::set_linked(Some(Arc::clone(&data)));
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
