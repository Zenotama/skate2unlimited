//! Paired collision surveys, sampled only when the Time Travel action is requested.
use skate2_formats::mount::MountedBig;
use std::{collections::BTreeMap, sync::OnceLock};

type Floors = BTreeMap<(i16, i16), Vec<[f32; 4]>>;
const ASSET: &str = r"data\skate1\time_travel.bin";
const LANDMARK_ASSET: &str = r"data\skate1\time_travel_landmarks.bin";
static FLOORS: OnceLock<Floors> = OnceLock::new();
static LANDMARKS: OnceLock<Vec<Landmark>> = OnceLock::new();
// Reuse the original two-city clearance checks, with the native stream as the file provider.
#[allow(dead_code)]
#[path = "../skate1_import/skate2_beta_world.rs"]
mod skate2_beta_world;
#[allow(dead_code)]
#[path = "../skate1_import/travel.rs"]
mod travel;
type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

/// Run on the link worker after indexing. Never hold up a frame on a collision read.
pub fn prepare_native(mounts: &skate2_formats::mount::MountSet) -> Result<()> {
    if FLOORS.get().is_some() && LANDMARKS.get().is_some() {
        return Ok(());
    }
    let [(_, floors), (_, landmarks)] = travel::native(mounts)?;
    let floors = parse(&floors).ok_or("invalid native floor survey")?;
    let landmarks = parse_landmarks(&landmarks).ok_or("invalid native landmark survey")?;
    eprintln!("Skate 1 Time Travel: {} shared cells, {} landmarks", floors.len(), landmarks.len());
    let _ = LANDMARKS.set(landmarks);
    let _ = FLOORS.set(floors);
    Ok(())
}

fn take<const N: usize>(bytes: &mut &[u8]) -> Option<[u8; N]> {
    let (head, rest) = bytes.split_at_checked(N)?;
    *bytes = rest;
    head.try_into().ok()
}

fn parse(mut bytes: &[u8]) -> Option<Floors> {
    if &take::<4>(&mut bytes)? != b"STT1" {
        return None;
    }
    let count = u32::from_le_bytes(take(&mut bytes)?);
    if count == 0 || count as usize > bytes.len() / 22 {
        return None;
    }
    let mut result = BTreeMap::new();
    for _ in 0..count {
        let cell = (
            i16::from_le_bytes(take(&mut bytes)?),
            i16::from_le_bytes(take(&mut bytes)?),
        );
        let layers = u16::from_le_bytes(take(&mut bytes)?);
        if layers == 0 || layers > 32 {
            return None;
        }
        let mut floor = Vec::with_capacity(layers as usize);
        for _ in 0..layers {
            let row = [
                f32::from_le_bytes(take(&mut bytes)?),
                f32::from_le_bytes(take(&mut bytes)?),
                f32::from_le_bytes(take(&mut bytes)?),
                f32::from_le_bytes(take(&mut bytes)?),
            ];
            if !row.iter().all(|y| y.is_finite()) || row[0] > row[1] || row[2] > row[3] {
                return None;
            }
            floor.push(row);
        }
        if result.insert(cell, floor).is_some() {
            return None;
        }
    }
    bytes.is_empty().then_some(result)
}

struct Landmark {
    origins: [[f32; 3]; 2],
    cos: f32,
    sin: f32,
    floors: Floors,
}

fn parse_landmarks(mut bytes: &[u8]) -> Option<Vec<Landmark>> {
    if &take::<4>(&mut bytes)? != b"STL1" {
        return None;
    }
    let count = u32::from_le_bytes(take(&mut bytes)?) as usize;
    if !(1..=16).contains(&count) {
        return None;
    }
    let mut landmarks = Vec::with_capacity(count);
    for _ in 0..count {
        let mut values = [0.; 8];
        for value in &mut values {
            *value = f32::from_le_bytes(take(&mut bytes)?);
        }
        let [x1, y1, z1, x2, y2, z2, cos, sin] = values;
        if !values.iter().all(|v| v.is_finite() && v.abs() < 4096.)
            || (cos.hypot(sin) - 1.).abs() > 0.0001
        {
            return None;
        }
        let length = u32::from_le_bytes(take(&mut bytes)?) as usize;
        let (table, rest) = bytes.split_at_checked(length)?;
        bytes = rest;
        landmarks.push(Landmark {
            origins: [[x1, y1, z1], [x2, y2, z2]],
            cos,
            sin,
            floors: parse(table)?,
        });
    }
    bytes.is_empty().then_some(landmarks)
}

pub(super) fn mount(archive: &MountedBig) {
    if let Ok(bytes) = archive.read_path(ASSET) {
        match parse(&bytes) {
            Some(floors) => {
                let _ = FLOORS.set(floors);
            }
            None => eprintln!("Skate 1 San Vanelona: invalid Time Travel collision survey"),
        }
    }
    if let Ok(bytes) = archive.read_path(LANDMARK_ASSET) {
        match parse_landmarks(&bytes) {
            Some(landmarks) => {
                let _ = LANDMARKS.set(landmarks);
            }
            None => eprintln!("Skate 1 San Vanelona: invalid Time Travel landmark survey"),
        }
    }
}

fn paired_floor(table: &Floors, [x, y, z]: [f32; 3], city: usize) -> Option<f32> {
    let cell = ((x / 2.).floor() as i16, (z / 2.).floor() as i16);
    let source = city * 2;
    let destination = (1 - city) * 2;
    // Overlapping tolerance bands on steps must pick the nearest deck
    // surface rather than whichever triangle the survey encountered first.
    table.get(&cell)?.iter()
        .filter(|floor| y >= floor[source] - 0.15 && y <= floor[source + 1] + 0.43)
        .min_by(|a,b| (a[source+1]-y).abs().total_cmp(&(b[source+1]-y).abs()))
        .map(|floor| floor[destination + 1] + 0.025)
}

impl Landmark {
    fn rotate(&self, [x, z]: [f32; 2], sin: f32) -> [f32; 2] {
        [self.cos * x - sin * z, self.cos * z + sin * x]
    }

    fn landing(&self, [x, y, z, fx, fz]: [f32; 5], city: usize) -> Option<[f32; 5]> {
        let [sx, sy, sz] = self.origins[city];
        let [dx, dy, dz] = self.origins[1 - city];
        let offset = [x - sx, z - sz];
        let (local, destination, facing) = if city == 0 {
            (
                offset,
                self.rotate(offset, self.sin),
                self.rotate([fx, fz], self.sin),
            )
        } else {
            let local = self.rotate(offset, -self.sin);
            (local, local, self.rotate([fx, fz], -self.sin))
        };
        let height = paired_floor(&self.floors, [local[0], y - sy, local[1]], city)?;
        Some([
            dx + destination[0],
            dy + height,
            dz + destination[1],
            facing[0],
            facing[1],
        ])
    }
}

/// The offline landmark survey includes every near mesh in the archive. At
/// Mini Mega this includes the invisible score and trigger volumes for the
/// spot battle. Only the live pool describes physical ground.
/// Preserve the exact destination when supported. Otherwise use the closest
/// paired footprint in this landmark with actual ground under the board.
pub(crate) fn supported_city_landing(
    ground: &crate::static_ground_pool::StaticGroundPool,
    target: [f32; 3],
) -> Result<Option<[f32; 3]>, skate2_formats::collision::CollisionError> {
    let [x, y, z] = target;
    let Some(landmarks) = LANDMARKS.get() else { return Ok(None) };
    for landmark in landmarks {
        let [ox, oy, oz] = landmark.origins[0];
        let ix = ((x - ox) / 2.).floor() as i16;
        let iz = ((z - oz) / 2.).floor() as i16;
        // Only a landing supplied by this landmark, in its Skate 1 frame.
        if !landmark.floors.get(&(ix, iz)).is_some_and(|layers| {
            layers.iter().any(|row| (oy + (row[1] + 0.025) - y).abs() < 0.001)
        }) {
            continue;
        }
        let supported = |[px, py, pz]: [f32; 3]| {
            ground.trajectory_sweep_sphere_segment(
                [px, py + 0.15, pz], [px, py - 0.45, pz], 0.,
            ).map(|hit| hit.is_some_and(|h| h.normal[1] >= 0.91))
        };
        if clear_footprint(ground, target)? {
            return Ok(None);
        }
        // Old surveys can pair the ceiling of a challenge trigger with the
        // other city's street. Recover the actual floor below it at the same
        // XZ, provided there is room for a skater and support on both axles.
        // Never create a collision plane across a gap or over a ramp.
        let offsets = [[0., 0.], [0.45, 0.], [-0.45, 0.], [0., 0.45], [0., -0.45]];
        if let Some(hit) = ground.trajectory_sweep_sphere_segment(
            [x, y + 0.15, z], [x, y - 16., z], 0.,
        )? && hit.normal[1] >= 0.95 {
            let floor = hit.position[1] + 0.025;
            let mut clear = true;
            for [dx, dz] in offsets {
                let (px, pz) = (x + dx, z + dz);
                if !supported([px, floor, pz])? || ground.trajectory_sweep_sphere_segment(
                    [px, floor + 2.1, pz], [px, floor + 0.20, pz], 0.,
                )?.is_some() {
                    clear = false;
                    break;
                }
            }
            if clear { return Ok(Some([x, floor, z])); }
        }
        // Local search only. Choose by 3D distance so stacked floors don't
        // take priority just because they are directly underneath the target.
        let mut nearby = Vec::new();
        for i in ix-10..=ix+10 {
            for j in iz-10..=iz+10 {
                let Some(layers) = landmark.floors.get(&(i, j)) else { continue };
                let px = ox + f32::from(i) * 2. + 1.;
                let pz = oz + f32::from(j) * 2. + 1.;
                for layer in layers {
                    let py = oy + (layer[1] + 0.025);
                    let d2 = (px-x).powi(2) + (py-y).powi(2) + (pz-z).powi(2);
                    if d2 <= 20. * 20. {
                        nearby.push((d2, [px, py, pz]));
                    }
                }
            }
        }
        nearby.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, p) in nearby {
            if clear_footprint(ground, p)? { return Ok(Some(p)); }
        }
    }
    Ok(None)
}

pub(crate) fn landing(pose: [f32; 5], skate1: bool) -> Option<[f32; 5]> {
    if !pose.iter().all(|v| v.is_finite() && v.abs() < 4096.) {
        return None;
    }
    let [x, y, z, fx, fz] = pose;
    let city = usize::from(!skate1);
    // Keep the original same-position landing wherever the original survey allows it.
    if let Some(height) = FLOORS
        .get()
        .and_then(|table| paired_floor(table, [x, y, z], city))
    {
        return Some([x, y.max(height), z, fx, fz]);
    }
    LANDMARKS.get().and_then(|landmarks| {
        landmarks
            .iter()
            .find_map(|landmark| landmark.landing(pose, city))
    })
}

fn clear_footprint(
    ground: &crate::static_ground_pool::StaticGroundPool, [x,y,z]: [f32;3],
) -> Result<bool, skate2_formats::collision::CollisionError> {
    for [dx,dz] in [[0.,0.],[0.4,0.],[-0.4,0.],[0.,0.4],[0.,-0.4]] {
        let (a,b) = (x+dx,z+dz);
        let Some(hit) = ground.trajectory_sweep_sphere_segment([a,y+0.25,b], [a,y-0.35,b], 0.)?
            else { return Ok(false) };
        if hit.normal[1] < 0.89 || ground.trajectory_sweep_sphere_segment(
            [a,hit.position[1]+0.2,b], [a,hit.position[1]+2.1,b], 0.)?.is_some() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// PC linked maps have both floor-height and raised player locators.
/// Test the centre and both axles against resident collision. Keep a raised
/// locator and never pull it down to a lower deck of a bridge.
pub(crate) fn board_landing(
    ground: &crate::static_ground_pool::StaticGroundPool, mut p: [f32; 3], forward: [f32; 2],
) -> Result<[f32; 3], skate2_formats::collision::CollisionError> {
    let y = p[1];
    for distance in [0., -0.19, 0.19] {
        let x = p[0] + distance * forward[0];
        let z = p[2] + distance * forward[1];
        if let Some(hit) = ground.trajectory_sweep_sphere_segment([x,y+0.28,z],[x,y-0.18,z],0.)?
            && hit.normal[1] >= 0.80 {
            // Same board clearance as SkaterManager::AdjustSpawnPosition.
            p[1] = p[1].max(hit.position[1] + 0.15);
        }
    }
    Ok(p)
}

/// A bounded search in the resident world. Never choose a street many
/// metres below a bridge just because its horizontal coordinates match.
pub(crate) fn local_landing(
    ground: &crate::static_ground_pool::StaticGroundPool, target: [f32; 3],
) -> Result<Option<[f32;3]>, skate2_formats::collision::CollisionError> {
    if clear_footprint(ground, target)? { return Ok(None); }
    let [x,y,z] = target;
    let mut best = None;
    let mut cost = f32::INFINITY;
    for ring in 0_i32..=4 {
        let radius = ring as f32 * 0.8;
        if radius * radius >= cost { break; }
        for i in 0..if ring == 0 { 1 } else { 8 } {
            let (s,c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            let (a,b) = (x+c*radius,z+s*radius);
            let Some(hit) = ground.trajectory_sweep_sphere_segment([a,y+0.65,b],[a,y-1.5,b],0.)?
                else { continue };
            let p = [a,hit.position[1]+0.025,b];
            let d = radius*radius + (p[1]-y).powi(2);
            if hit.normal[1] >= 0.89 && d < cost && clear_footprint(ground,p)? {
                best = Some(p);
                cost = d;
            }
        }
    }
    Ok(best)
}

#[cfg(test)]
mod checks {
    use super::*;
    #[test]
    fn overlapping_steps_choose_nearest_in_each_direction() {
        let floors = Floors::from([((0,0), vec![[0.,0.,8.,8.],[0.3,0.3,8.3,8.3]])]);
        assert_eq!(paired_floor(&floors,[0.,0.32,0.],0),Some(8.3+0.025));
        assert_eq!(paired_floor(&floors,[0.,8.32,0.],1),Some(0.3+0.025));
        assert_eq!(paired_floor(&floors,[0.,4.,0.],1),None);
    }
}
