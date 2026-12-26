//! Skate 1 keeps the challenge triggers and the per-player spawn arrays
//! in mission arenas, separate from the city's global location table.
use super::SpotLocator;
use skate2_formats::{
    collision::Volume,
    mount::MountedBig,
    pegasus::{
        LOCATION_DESC_DATA_TYPE_ID, LocationDescData, ObjectId, TRIGGER_INSTANCE_DATA_TYPE_ID,
        TriggerInstanceData, TriggerInstanceType,
    },
    rw4::Arena,
};
use std::{path::Path, sync::OnceLock};

pub(crate) struct Region {
    pub guid: u64,
    pub local: u64,
    pub shape: Option<(Volume, [f32; 16])>,
    pub minimum: [f32; 4],
    pub maximum: [f32; 4],
}

#[derive(Default)]
struct Mission {
    regions: Vec<Region>,
    slots: Vec<SpotLocator>,
    start: OnceLock<Region>,
}

static MISSIONS: OnceLock<Vec<(u64, Mission)>> = OnceLock::new();

fn read(bytes: &[u8]) -> Result<Mission, Box<dyn std::error::Error>> {
    let r = Arena::split_file_resources(bytes)?;
    let arena = Arena::parse(&r)?;
    let mut mission = Mission::default();
    for e in &arena.dictionary {
        if e.type_id == LOCATION_DESC_DATA_TYPE_ID {
            let data =
                LocationDescData::parse(arena.object_bytes(&r, e).ok_or("missing locations")?)?;
            for loc in &data.locations {
                let Some(name) = loc.name.clone() else {
                    continue;
                };
                let slots = data
                    .sub_locations_for(loc)
                    .ok_or("missing player positions")?;
                mission.slots.push(SpotLocator {
                    name,
                    transform: loc.transform,
                    sub_locations: slots.iter().map(|s| s.transform).collect(),
                });
            }
        } else if e.type_id == TRIGGER_INSTANCE_DATA_TYPE_ID {
            let data =
                TriggerInstanceData::parse(arena.object_bytes(&r, e).ok_or("missing instances")?)?;
            for t in data.instances {
                if t.trigger_type != Some(TriggerInstanceType::Challenge) {
                    continue;
                }
                let mut shape = None;
                if let Some(id) = t.collision_model {
                    let model = arena.local_entry(id).ok_or("missing model")?;
                    // Skate 1's 16-byte model has the same first bounding
                    // reference but a shorter mesh tail than Skate 2's.
                    let data = arena
                        .object_bytes(&r, model)
                        .ok_or("missing collision data")?;
                    let root = ObjectId(u32::from_be_bytes(
                        data.get(..4).ok_or("short model")?.try_into()?,
                    ));
                    if root.0 != 0 {
                        let entry = arena.local_entry(root).ok_or("missing root")?;
                        let v =
                            Volume::parse(arena.object_bytes(&r, entry).ok_or("missing volume")?)?;
                        shape = Some((v, t.transform));
                    }
                }
                mission.regions.push(Region {
                    guid: t.guid,
                    local: t.local_guid,
                    shape,
                    minimum: t.bounding_box.minimum,
                    maximum: t.bounding_box.maximum,
                });
            }
        }
    }
    Ok(mission)
}

pub(crate) fn load(custom: &Path) {
    MISSIONS.get_or_init(|| {
        let sibling = |p: &Path| Some(p.parent()?.parent()?.join("Skate1/Skate_1_English.iso"));
        let roots = [
            crate::skate1_import::source(),
            std::env::var_os("SKATE1_GAME_ROOT").map(Into::into),
            sibling(custom),
            std::env::current_exe().ok().and_then(|p| sibling(&p)),
        ];
        let Some(archive) = roots
            .into_iter()
            .flatten()
            .find_map(|p| MountedBig::open(p.join("data/big/missions.big"), false).ok())
        else {
            return Vec::new();
        };
        super::venues::missions()
            .filter_map(|(key, name)| {
                let file = format!(r"data\content\missions\{name}.rx2");
                let data = archive.read_path(&file).ok()?;
                match read(&data) {
                    Ok(mission) if !mission.regions.is_empty() => Some((key, mission)),
                    result => {
                        if let Err(e) = result {
                            eprintln!("Skate 1 {name}: {e}");
                        }
                        None
                    }
                }
            })
            .collect()
    });
}

pub(crate) fn regions(key: u64) -> &'static [Region] {
    MISSIONS
        .get()
        .and_then(|items| items.iter().find(|p| p.0 == key))
        .map_or(&[], |p| p.1.regions.as_slice())
}

// PC bridge for Skate 2's wait_for_leader and prepare_follower handlers.
// Leaving this apron starts judgement before the authored spot is entered.
// A single challenge is active, so these private IDs need no city entries.
pub(super) const START_ID: u64 = 0x5331_0001_0000_0000;

pub(super) fn set_start(key: u64, locator: &SpotLocator) -> Option<()> {
    let (_, mission) = MISSIONS.get()?.iter().find(|p| p.0 == key)?;
    let pose = locator.sub_locations.first().unwrap_or(&locator.transform);
    let (x, y, z) = (pose[12], pose[13], pose[14]);
    mission.start.get_or_init(|| Region {
        guid: 0x5331_0002_0000_0000,
        local: START_ID,
        shape: None,
        minimum: [x - 1.5, y - 3., z - 1.5, 0.],
        maximum: [x + 1.5, y + 3., z + 1.5, 0.],
    });
    Some(())
}

pub(crate) fn contacts(key: u64) -> impl Iterator<Item = &'static Region> {
    MISSIONS
        .get()
        .and_then(|items| items.iter().find(|p| p.0 == key))
        .into_iter()
        .flat_map(|(_, mission)| mission.regions.iter().chain(mission.start.get()))
}

pub(super) fn apply(slots: &mut std::collections::BTreeMap<String, SpotLocator>) {
    for (_, mission) in MISSIONS.get().into_iter().flatten() {
        for loc in &mission.slots {
            if let Some(dest) = slots.get_mut(&loc.name.to_ascii_lowercase()) {
                dest.clone_from(loc);
            }
        }
    }
}
