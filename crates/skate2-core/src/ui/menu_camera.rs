//! Playback for the third menu package. The linked disc contains the
//! same alley as Skate 2 in NIS_FrontEnd. Keep this clock separate from
//! input readiness. The crossbar can accept A or B during a camera move.
use super::{
    BOOT, CameraSet, ENTER, FROM_FREESKATE, FROM_ONLINE, FROM_PARTY_PLAY, RETURN, Screen,
    TO_FREESKATE, TO_ONLINE, TO_PARTY_PLAY,
};

const CONTEXT: u32 = 0x8000_0006;
const ROUTES: [u32; 9] = [
    BOOT,
    ENTER,
    RETURN,
    TO_FREESKATE,
    FROM_FREESKATE,
    TO_PARTY_PLAY,
    FROM_PARTY_PLAY,
    TO_ONLINE,
    FROM_ONLINE,
];

pub(super) fn mounted() -> Option<CameraSet> {
    frontend(crate::skate3::linked()?.as_ref())
}

fn frontend(game: &crate::skate3::Skate3Data) -> Option<CameraSet> {
    let (directory, mut set) = game
        .scenes()
        .map_err(|e| eprintln!("Skate 3 menu cameras unavailable: {e}"))
        .ok()?;
    // Shake indices address the recorded takes in their original file order.
    set.groups.retain(|&(context, key), _| {
        context == skate2_formats::ice_camera::SHAKE_CONTEXT
            || (context == CONTEXT && ROUTES.contains(&key))
    });
    set.order.retain(|key| set.groups.contains_key(key));
    for key in ROUTES {
        let take = set.groups.get(&(CONTEXT, key))?.first()?;
        if !directory.is_valid(key) || !(take.length.is_finite() && take.length > 0.) {
            return None;
        }
        set.world_camera(key, 0.).ok()?;
        set.world_camera(key, take.length).ok()?;
    }
    Some(set)
}

#[derive(Clone, Copy)]
pub(super) struct Route {
    key: u32,
    seconds: f32,
}

impl Route {
    pub(super) fn new(startup: bool) -> Self {
        Self {
            key: if startup { BOOT } else { RETURN },
            seconds: 0.,
        }
    }

    pub(super) fn sample(self, set: &CameraSet, fraction: f32) -> (u32, f32) {
        (
            self.key,
            (self.seconds + fraction).min(set.groups[&(CONTEXT, self.key)][0].length),
        )
    }

    pub(super) fn advance(&mut self, set: &CameraSet, screen: Screen, extras: bool, dt: f32) {
        // The scene directory calls the historical "Online" shots Extras.
        // Local Skate.Reel opens in place over the crossbar instead.
        let wanted = match screen {
            Screen::FreeSkate | Screen::ToFreeSkate => Some(TO_FREESKATE),
            Screen::PartyPlay | Screen::ToPartyPlay => Some(TO_PARTY_PLAY),
            _ if extras => Some(TO_ONLINE),
            _ => None,
        };
        self.step(wanted, dt, |key| set.groups[&(CONTEXT, key)][0].length);
    }

    fn step(&mut self, wanted: Option<u32>, dt: f32, duration: impl Fn(u32) -> f32) {
        self.seconds += dt;
        // Complete contiguous takes, carrying any overshoot. If the user
        // backs out mid-shot, use only the latest destination at the join.
        loop {
            let length = duration(self.key);
            if self.seconds < length {
                break;
            }
            let next = match self.key {
                BOOT => Some(ENTER),
                TO_FREESKATE => (wanted != Some(self.key)).then_some(FROM_FREESKATE),
                TO_PARTY_PLAY => (wanted != Some(self.key)).then_some(FROM_PARTY_PLAY),
                TO_ONLINE => (wanted != Some(self.key)).then_some(FROM_ONLINE),
                _ => wanted,
            };
            let Some(next) = next else {
                self.seconds = length;
                break;
            };
            self.key = next;
            self.seconds -= length;
        }
    }
}

#[test]
#[ignore = "requires a Skate 3 disc or folder via SKATE3_DATA"]
fn mounted_frontend_takes_keep_their_shake_tracks() {
    let path = std::path::PathBuf::from(std::env::var_os("SKATE3_DATA").unwrap());
    let game = crate::skate3::Skate3Data::open(&path).unwrap();
    let set = frontend(&game).unwrap();
    assert_eq!(
        set.groups.keys().filter(|k| k.0 == CONTEXT).count(),
        ROUTES.len()
    );
    for key in ROUTES {
        let length = set.groups[&(CONTEXT, key)][0].length;
        for i in 0..=120 {
            let time = length * i as f32 / 120.;
            let (matrix, fov) = set.world_camera(key, time).unwrap();
            assert!(matrix.into_iter().all(f32::is_finite) && fov > 0. && fov.is_finite());
            set.world_playback(key, time).unwrap();
        }
    }
}

#[test]
fn routing_keeps_the_last_destination_and_subframe_time() {
    let mut shot = Route::new(true);
    shot.step(None, 2.25, |_| 1.);
    assert_eq!((shot.key, shot.seconds), (ENTER, 1.));
    shot.step(Some(TO_FREESKATE), 0.25, |_| 1.);
    assert_eq!((shot.key, shot.seconds), (TO_FREESKATE, 0.25));
    shot.step(Some(TO_PARTY_PLAY), 1., |_| 1.);
    assert_eq!((shot.key, shot.seconds), (FROM_FREESKATE, 0.25));
    shot.step(Some(TO_ONLINE), 1., |_| 1.);
    assert_eq!((shot.key, shot.seconds), (TO_ONLINE, 0.25));
    shot.step(None, 1., |_| 1.);
    assert_eq!((shot.key, shot.seconds), (FROM_ONLINE, 0.25));
}
