//! Local snow coverage and persistent wheel/body impressions.
use crate::weather_world::World;
use skate2_core::{SelectedPedestrianVisual, SnowContacts, SnowSole};
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex, Weak,
        mpsc::{self, Receiver},
    },
    time::Instant,
};

pub(crate) const COVER_SIZE: u32 = 225;
pub(crate) const COVER_STEP: f32 = 0.75;
// Leave enough samples across a shoe for the arch and heel to survive filtering.
pub(crate) const TILE_SIZE: u32 = 384;
pub(crate) const TILE_COUNT: u32 = 64;
const TILE_METRES: f32 = 4.0;
const TRACK_LIFE: f32 = 38.0;

#[derive(Clone)]
struct Input {
    tick: u32,
    contacts: SnowContacts,
    anchor: [f32; 3],
    pedestrians: Vec<(u32, [Option<SnowSole>; 2])>,
    vehicles: Vec<(u32, [[f32; 3]; 4], f32)>,
}
static INPUT: Mutex<Option<Input>> = Mutex::new(None);

pub(crate) fn publish(
    contacts: SnowContacts,
    tick: u32,
    replay: bool,
    anchor: [f32; 3],
    pedestrians: &[SelectedPedestrianVisual],
) {
    let next = (!replay && anchor.iter().all(|v| v.is_finite())).then(|| Input {
        tick,
        contacts,
        anchor,
        pedestrians: pedestrians.iter().filter_map(|pedestrian| {
            if horizontal_distance(anchor, pedestrian.position) > 20.0 { return None; }
            Some((pedestrian.entity_id, pedestrian.planted_feet()))
        }).collect(),
        vehicles: Vec::new(),
    });
    if let Ok(mut input) = INPUT.lock() {
        *input = next;
    }
}

pub(crate) fn publish_vehicle_wheels(
    tick: u32,
    vehicles: impl Iterator<Item = (u32, [[f32; 3]; 4], f32)>,
) {
    if let Ok(mut input) = INPUT.lock()
        && let Some(input) = input.as_mut().filter(|input| input.tick == tick)
    {
        input.vehicles = vehicles.filter(|(_, wheels, _)| horizontal_distance(input.anchor, wheels[0]) < 22.0)
            .collect();
    }
}

pub(crate) struct Cover {
    key: [i32; 2],
    source: Weak<World>,
    pub(crate) origin: [f32; 2],
    pub(crate) cells: Vec<[f32; 2]>,
}

impl Cover {
    fn ground(&self, point: [f32; 3]) -> Option<f32> {
        let x = ((point[0] - self.origin[0]) / COVER_STEP).round() as i32;
        let z = ((point[2] - self.origin[1]) / COVER_STEP).round() as i32;
        let size = COVER_SIZE as i32;
        if !(0..size).contains(&x) || !(0..size).contains(&z) {
            return None;
        }
        let [ground, roof] = self.cells[(x + z * size) as usize];
        (ground > -1.0e5 && roof <= ground + 0.16).then_some(ground)
    }
}

pub(crate) struct Tile {
    pub(crate) key: Option<[i32; 2]>,
    pub(crate) samples: Vec<[f32; 2]>,
    /// Inclusive bounds of edited texels in XZ.
    pub(crate) dirty: Option<[[u32; 2]; 2]>,
}

impl Tile {
    fn empty() -> Self {
        Self {
            key: None,
            samples: Vec::new(),
            dirty: None,
        }
    }

    fn select(&mut self, key: [i32; 2]) {
        if self.key != Some(key) {
            self.key = Some(key);
            self.samples
                .resize((TILE_SIZE * TILE_SIZE) as usize, [0.0; 2]);
            self.samples.fill([0.0; 2]);
            self.dirty = Some([[0; 2], [TILE_SIZE - 1; 2]]);
        }
    }
}

pub(crate) struct Field {
    location: String,
    clock: f32,
    last_draw: Instant,
    previous: Option<Input>,
    last_bail: Option<[[f32; 3]; 4]>,
    planted: BTreeMap<Option<u32>, [bool; 2]>,
    cover: Option<Cover>,
    pending: Option<Receiver<Cover>>,
    pub(crate) cover_dirty: bool,
    pub(crate) tile_keys_dirty: bool,
    pub(crate) tiles: Vec<Tile>,
}

impl Field {
    pub(crate) fn new() -> Self {
        Self {
            location: String::new(),
            clock: 0.0,
            last_draw: Instant::now(),
            previous: None,
            last_bail: None,
            planted: BTreeMap::new(),
            cover: None,
            pending: None,
            cover_dirty: false,
            tile_keys_dirty: true,
            tiles: (0..TILE_COUNT).map(|_| Tile::empty()).collect(),
        }
    }

    pub(crate) fn update(&mut self, location: &str, world: Option<&Arc<World>>, camera: [f32; 3]) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_draw).as_secs_f32().min(0.10);
        self.last_draw = now;
        let input = INPUT.lock().ok().and_then(|input| input.clone());
        if self.location != location {
            self.location = location.to_owned();
            self.clock = 0.0;
            self.cover = None;
            self.pending = None;
            self.previous = None;
            self.last_bail = None;
            self.planted.clear();
            for tile in &mut self.tiles {
                tile.key = None;
                tile.dirty = None;
            }
            self.tile_keys_dirty = true;
        }
        self.clock += elapsed;
        let anchor = input.as_ref().map_or(camera, |input| input.anchor);
        self.update_cover(world, anchor);
        let Some(input) = input else {
            self.previous = None;
            self.last_bail = None;
            self.planted.clear();
            return;
        };
        if self.previous.as_ref().is_some_and(|old| input.tick == old.tick) {
            return;
        }
        let previous = self.previous.take().filter(|old| (1..=12).contains(&input.tick.wrapping_sub(old.tick)));
        if let Some(old) = previous.as_ref() {
            for (from, to) in old.contacts.wheels.into_iter().zip(input.contacts.wheels) {
                if let (Some(from), Some(to)) = (from, to) {
                    let distance = horizontal_distance(from, to);
                    if (0.003..1.8).contains(&distance) && (from[1] - to[1]).abs() < 0.65 {
                        self.stroke(from, to, 0.031, 0.86);
                    }
                }
            }
            for &(id, wheels, radius) in &input.vehicles {
                if let Some((_, prior, _)) = old.vehicles.iter().find(|(other, _, _)| *other == id) {
                    for (from, to) in prior.iter().copied().zip(wheels) {
                        if (0.009..3.0).contains(&horizontal_distance(from, to))
                            && let Some([from, to]) = self.wheel_ground(from, to, radius)
                        {
                            self.stroke(from, to, 0.092, 0.93);
                        }
                    }
                }
            }
        } else {
            self.planted.clear();
        }
        self.planted.retain(|id, _| id.is_none_or(|id| input.pedestrians.iter().any(|(other, _)| *other == id)));
        self.footprints(None, input.contacts.walking_feet);
        for (id, feet) in &input.pedestrians {
            self.footprints(Some(*id), *feet);
        }
        self.bail(input.contacts.bail);
        self.previous = Some(input);
    }

    pub(crate) fn clock(&self) -> f32 {
        self.clock
    }
    pub(crate) fn cover(&self) -> Option<&Cover> {
        self.cover.as_ref()
    }

    fn wheel_ground(&self, from: [f32; 3], to: [f32; 3], radius: f32) -> Option<[[f32; 3]; 2]> {
        let cover = self.cover.as_ref()?;
        let contact = |[x, y, z]: [f32; 3]| {
            let height = cover.ground([x, y, z])?;
            ((y - radius - height).abs() < 0.40).then_some([x, height, z])
        };
        Some([contact(from)?, contact(to)?])
    }

    fn footprints(&mut self, id: Option<u32>, feet: [Option<SnowSole>; 2]) {
        let Some(cover) = &self.cover else { return };
        let previous = self.planted.entry(id).or_default();
        let fresh: [Option<(SnowSole, f32)>; 2] = std::array::from_fn(|index| {
            let Some(foot) = feet[index] else {
                previous[index] = false;
                return None;
            };
            if previous[index] {
                return None;
            }
            let ground = cover.ground(foot.center)?;
            if !(-0.16..=0.22).contains(&(foot.center[1] - ground)) {
                return None;
            }
            previous[index] = true;
            Some((foot, ground))
        });
        for (index, step) in fresh.into_iter().enumerate() {
            if let Some((sole, ground)) = step {
                static TRACE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
                    std::env::var_os("SKATE2_DIAGNOSTIC_SNOW_STEPS").is_some()
                });
                if *TRACE {
                    eprintln!("snow footprint: actor={id:?} foot={index} sole={sole:?} ground={ground:.3}");
                }
                self.stamp_sole(sole, ground, index == 0);
            }
        }
    }

    fn stamp_sole(&mut self, sole: SnowSole, ground: f32, left: bool) {
        let [x, _, z] = sole.center;
        let [forward_x, forward_z] = sole.forward;
        let scale = TILE_SIZE as f32 / TILE_METRES;
        let radius = 0.5 * sole.length.hypot(sole.width);
        let lateral_sign = if left { 1. } else { -1. };
        let edge = 1. / (sole.width * scale);
        for iz in ((z - radius) * scale).floor() as i32..((z + radius) * scale).ceil() as i32 {
            for ix in ((x - radius) * scale).floor() as i32..((x + radius) * scale).ceil() as i32 {
                let dx = (ix as f32 + 0.5) / scale - x;
                let dz = (iz as f32 + 0.5) / scale - z;
                let along = 2. * (dx * forward_x + dz * forward_z) / sole.length;
                let across = 2. * (dx * forward_z - dz * forward_x) / sole.width * lateral_sign;
                let amount = sole_compaction(along, across, edge);
                if amount > 0. {
                    self.compact_texel(ix, iz, ground, amount);
                }
            }
        }
    }

    fn update_cover(&mut self, world: Option<&Arc<World>>, anchor: [f32; 3]) {
        if let Some(pending) = &self.pending {
            match pending.try_recv() {
                Ok(cover) => {
                    self.cover = Some(cover);
                    self.cover_dirty = true;
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(mpsc::TryRecvError::Empty) => return,
            }
        }
        let key = [
            (anchor[0] / 32.0).floor() as i32,
            (anchor[2] / 32.0).floor() as i32,
        ];
        let Some(world) = world else { return };
        if self.cover.as_ref().is_some_and(|cover| {
            cover.key == key && std::ptr::eq(cover.source.as_ptr(), Arc::as_ptr(world))
        }) {
            return;
        }
        let world = Arc::clone(world);
        let (send, receive) = mpsc::channel();
        if std::thread::Builder::new()
            .name("snow cover preparation".into())
            .spawn(move || {
                let center = (COVER_SIZE - 1) as f32 * COVER_STEP * 0.5;
                let origin = key.map(|coordinate| coordinate as f32 * 32.0 + 16.0 - center);
                let cells = world.snow_columns(origin, COVER_STEP, COVER_SIZE as usize);
                let _ = send.send(Cover {
                    key,
                    source: Arc::downgrade(&world),
                    origin,
                    cells,
                });
            })
            .is_ok()
        {
            self.pending = Some(receive);
        }
    }

    fn bail(&mut self, contacts: Option<[[f32; 3]; 4]>) {
        let Some(body) = contacts else {
            self.last_bail = None;
            return;
        };
        let Some(cover) = &self.cover else { return };
        let [hips, head, left, right] = body;
        let shoulders = std::array::from_fn(|i| hips[i] * 0.30 + head[i] * 0.70);
        let previous = self.last_bail;
        let impacts = [
            (hips, 0.30, 0.62),
            (shoulders, 0.29, 0.59),
            (head, 0.15, 0.37),
            (left, 0.13, 0.27),
            (right, 0.13, 0.27),
        ]
        .map(|(point, radius, clearance)| {
            let ground = cover.ground(point)?;
            ((point[1] - ground).abs() <= clearance)
                .then_some(([point[0], ground, point[2]], radius))
        });
        if impacts.iter().all(Option::is_none) {
            return;
        }
        if previous.is_some_and(|old| {
            body.into_iter().zip(old).all(|(now, then)| {
                horizontal_distance(now, then) < 0.06 && (now[1] - then[1]).abs() < 0.07
            })
        }) {
            return;
        }
        for (at, radius) in impacts.into_iter().flatten() {
            self.stroke(at, at, radius, 1.0);
        }
        if let [Some((from, _)), Some((to, _)), ..] = impacts
            && horizontal_distance(from, to) < 0.85
        {
            self.stroke(from, to, 0.24, 0.86);
        }
        self.last_bail = Some(body);
    }

    fn stroke(&mut self, from: [f32; 3], to: [f32; 3], radius: f32, strength: f32) {
        let scale = TILE_SIZE as f32 / TILE_METRES;
        let x = ((from[0].min(to[0]) - radius) * scale).floor() as i32;
        let z = ((from[2].min(to[2]) - radius) * scale).floor() as i32;
        let x_end = ((from[0].max(to[0]) + radius) * scale).ceil() as i32;
        let z_end = ((from[2].max(to[2]) + radius) * scale).ceil() as i32;
        let dx = to[0] - from[0];
        let dz = to[2] - from[2];
        let length_squared = dx * dx + dz * dz;
        for iz in z..z_end {
            for ix in x..x_end {
                let px = (ix as f32 + 0.5) / scale - from[0];
                let pz = (iz as f32 + 0.5) / scale - from[2];
                let t = if length_squared > 0.0 {
                    ((px * dx + pz * dz) / length_squared).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let distance = (px - t * dx).hypot(pz - t * dz);
                if distance >= radius {
                    continue;
                }
                let amount = (1.0 - distance / radius).sqrt() * strength;
                let height = from[1] + (to[1] - from[1]) * t;
                self.compact_texel(ix, iz, height, amount);
            }
        }
    }

    fn compact_texel(&mut self, ix: i32, iz: i32, height: f32, amount: f32) {
        let size = TILE_SIZE as i32;
        let key = [ix.div_euclid(size), iz.div_euclid(size)];
        let layer = (key[0].rem_euclid(8) + key[1].rem_euclid(8) * 8) as usize;
        let tile = &mut self.tiles[layer];
        if tile.key != Some(key) {
            tile.select(key);
            self.tile_keys_dirty = true;
        }
        let x = ix.rem_euclid(size) as u32;
        let z = iz.rem_euclid(size) as u32;
        let sample = &mut tile.samples[(x + z * TILE_SIZE) as usize];
        let expiry = self.clock + amount * TRACK_LIFE;
        if expiry <= sample[1] && (height - sample[0]).abs() < 0.28 {
            return;
        }
        *sample = [height, expiry];
        let bounds = tile.dirty.get_or_insert([[x, z]; 2]);
        bounds[0] = [bounds[0][0].min(x), bounds[0][1].min(z)];
        bounds[1] = [bounds[1][0].max(x), bounds[1][1].max(z)];
    }
}

// Sole silhouette with an inset arch on the inside, a squared-off heel and an
// asymmetric rounded toe. The chevrons compress the tread less than the lugs.
fn sole_compaction(along: f32, across: f32, edge: f32) -> f32 {
    let arch = 0.25 * (1. - ((along + 0.18) / 0.37).powi(2)).max(0.);
    let shift = -arch * 0.35 + 0.12 * along.max(0.);
    let width = if along < -0.38 { 0.75 } else {
        0.78 + 0.22 * (1. - ((along - 0.43) / 0.75).powi(2)).max(0.)
    };
    let half_width = width - arch;
    let toe = ((along - 0.51) / 0.49).max(0.);
    let heel = ((-along - 0.69) / 0.31).max(0.);
    let side = ((across - shift) / half_width).abs();
    let rim = 1. - (side.powi(2) + toe.powi(2) + heel.powi(4)).sqrt();
    let mask = (rim / edge).clamp(0., 1.);
    let groove = (along * 2.9 + side * 0.31).rem_euclid(1.);
    mask * (0.55 + 0.40 * ((groove - 0.5).abs() * 4.).clamp(0., 1.))
}

fn horizontal_distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}
