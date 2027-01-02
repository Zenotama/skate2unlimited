//! Optional presentation data, sampled with the skater. Never drives physics,
//! scoring, input, sound, or the local inspection camera.
#[path="shared.rs"]
mod shared;
pub use shared::{Sky,Arrival};
use crate::deck_break::Pose;
type Row = [f32; 4];

/// Render-only sample, carried by the Unlimited effects stream. A late
/// joiner needs no trigger history or copy of the owner's random roll.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct PantsPose {
    pub drop: f32,
    pub reach: f32,
    pub depth: f32,
    pub raising: bool,
}

impl PantsPose {
    fn bits(self) -> u32 {
        let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
        if self.reach == 0. && self.drop == 0. { return 0; }
        byte(self.drop) << 4 | byte(self.reach) << 12 | byte(self.depth) << 20
            | u32::from(self.raising) << 28
    }
    fn unpack(flags: u32) -> Self {
        let unit = |shift: u32| ((flags >> shift) & 255) as f32 / 255.;
        Self { drop: unit(4), reach: unit(12), depth: unit(20), raising: flags & (1 << 28) != 0 }
    }
}

#[derive(Debug, Default, Clone)]
pub struct Effects {
    pub(crate) scales: Option<crate::body_scale::Scales>,
    pub sky: Option<Sky>,
    pub arrival: Option<Arrival>,
    pub pants: PantsPose,
    pub interaction: crate::world_interactions::Snapshot,
    pub phone: bool,
    pub tap: bool,
    pub deck: Pose,
    pub injuries: [u8; 25],
    pub footwear: [[Row; 2]; 2],
    pub headwear: [[Row; 2]; 2],
    pub separated: [[Row; 3]; 6],
    pub pelvis_legs: [Row; 6],
    pub soft: [Row; 32],
    pub spray: [[Row; 2]; 32],
    pub blood: [[Row; 2]; 8],
}

// A stable cell origin keeps unchanged debris compressible as the player moves.
// Positional precision is 1/256 m. Do not saturate distant decals onto the cell edge.
fn put(words: &mut Vec<u32>, row: Row, origin: [f32; 3]) {
    let lanes: [u16; 4] = std::array::from_fn(|i| {
        let delta = row[i] - origin.get(i).copied().unwrap_or_default();
        ((delta * 256.).round() as i16) as u16
    });
    for pair in lanes.chunks_exact(2) {
        words.push(u32::from(pair[0]) | (u32::from(pair[1]) << 16));
    }
}
fn get(words: &mut std::slice::Iter<'_, u32>, origin: [f32; 3]) -> Option<Row> {
    let pair = [*words.next()?, *words.next()?];
    Some(std::array::from_fn(|i| {
        let bits = pair[i / 2] >> (16 * (i % 2));
        f32::from(bits as i16) / 256. + origin.get(i).copied().unwrap_or_default()
    }))
}
fn write_group<const N: usize>(
    out: &mut Vec<u32>,
    rows: &[[Row; N]],
    origin: [f32; 3],
    limit: usize,
) {
    let mask = out.len();
    out.push(0);
    for (i, group) in rows
        .iter()
        .enumerate()
        .filter(|(_, g)| g[0][3] > 0. && (0..3).all(|i| (g[0][i] - origin[i]).abs() < 127.))
        .take(limit)
    {
        out[mask] |= 1 << i;
        put(out, group[0], origin);
        for row in &group[1..] {
            put(out, *row, [0.; 3]);
        }
    }
}
fn read_group<const N: usize>(
    words: &mut std::slice::Iter<'_, u32>,
    rows: &mut [[Row; N]],
    origin: [f32; 3],
    limit: u32,
) -> Option<()> {
    let mask = *words.next()?;
    if mask.count_ones() > limit || mask.checked_shr(rows.len() as u32).unwrap_or(0) != 0 {
        return None;
    }
    for (i, group) in rows.iter_mut().enumerate() {
        if mask & (1 << i) != 0 {
            group[0] = get(words, origin)?;
            for row in &mut group[1..] {
                *row = get(words, [0.; 3])?;
            }
        }
    }
    Some(())
}
impl Effects {
    pub(crate) fn restrict(&mut self) {
        use crate::gore::Setting as G;
        let prefs = crate::gore::current();
        if !prefs.on(G::Blood) {
            let skull = self.injuries[23];
            self.injuries = [0; 25];
            if skull >= 7 {
                self.injuries[23] = skull;
            }
        }
        if !prefs.on(G::Head) {
            self.injuries[23] = 0;
        }
        if !prefs.on(G::Hats) {
            self.headwear[0] = Default::default();
        }
        if !prefs.on(G::Glasses) {
            self.headwear[1] = Default::default();
        }
        if !prefs.on(G::Dismember) {
            self.separated = Default::default();
        }
        if !prefs.on(G::Split) {
            self.separated[5] = Default::default();
        }
        if !prefs.on(G::Eyes) {
            self.soft[20..].fill([0.; 4]);
        }
        if !prefs.on(G::Tissue) {
            self.soft[..20].fill([0.; 4]);
        }
        if !prefs.on(G::Split) {
            self.soft[..16].fill([0.; 4]);
            if self.soft[16][3] != 3. {
                self.soft[16..20].fill([0.; 4]);
            }
        }
        if !prefs.on(G::Head) && self.soft[16][3] == 3. {
            self.soft[16..20].fill([0.; 4]);
        }

        if !prefs.on(G::Blood) {
            self.blood = Default::default();
            self.spray = Default::default();
        }
        if !prefs.on(G::Shoes) {
            self.footwear = Default::default();
        }
        if self.separated[5][0][3] <= 0. {
            self.pelvis_legs = Default::default();
        }
    }

    pub(crate) fn encode(&self, root: [f32; 3]) -> Vec<u32> {
        let flags = self.pants.bits() | u32::from(self.phone)
            | (u32::from(self.phone && self.tap) << 1)
            | (u32::from(self.deck.broken) << 2)
            | (u32::from(self.injuries != [0; 25]) << 3);
        if !root.iter().all(|x| x.is_finite() && x.abs() < 1_000_000.) {
            return Vec::new();
        }
        let origin = root.map(|v| (v / 16.).round() * 16.);
        let mut out = vec![flags];
        out.extend(origin.map(f32::to_bits));
        if self.deck.broken {
            out.push(self.deck.split.to_bits());
            out.push(self.deck.wear.to_bits());
            for p in self.deck.pieces {
                put(&mut out, p, origin);
            }
            put(&mut out, self.deck.angles, [0.; 3]);
        }
        if flags & 8 != 0 {
            for chunk in self.injuries.chunks(4) {
                let mut bytes = [0; 4];
                bytes[..chunk.len()].copy_from_slice(chunk);
                out.push(u32::from_le_bytes(bytes));
            }
        }
        let start = out.len();
        write_group(&mut out, &self.footwear, origin, 2);
        write_group(&mut out, &self.headwear, origin, 2);
        let separation_mask = out.len();
        write_group(&mut out, &self.separated, origin, 6);
        if out[separation_mask] & 32 != 0 {
            for row in self.pelvis_legs {
                put(&mut out, row, origin);
            }
        }
        write_group(&mut out, self.soft.as_chunks::<1>().0, origin, 32);
        write_group(&mut out, &self.spray, origin, 12);
        write_group(&mut out, &self.blood, origin, 8);
        if out.len() == start + 6 && flags & 12 == 0 {
            out.truncate(usize::from(flags != 0));
        }
        out
    }

    fn legacy(data: &[u32]) -> Option<Self> {
        let mut words = data.iter();
        let flags = *words.next()?;
        if flags >> 29 != 0 || flags & 3 == 2 {
            return None;
        }
        let mut fx = Self {
            pants: PantsPose::unpack(flags),
            phone: flags & 1 != 0,
            tap: flags & 2 != 0,
            ..Default::default()
        };
        if data.len() == 1 && flags & 12 == 0 {
            return Some(fx);
        }
        let mut origin = [0.; 3];
        for v in &mut origin {
            *v = f32::from_bits(*words.next()?);
            if !v.is_finite() || v.abs() > 1_000_000. {
                return None;
            }
        }
        if flags & 4 != 0 {
            let split = f32::from_bits(*words.next()?);
            let wear = f32::from_bits(*words.next()?);
            if !(-1.0..=1.).contains(&split) || !(0.0..=1.).contains(&wear) {
                return None;
            }
            fx.deck = Pose {
                broken: true,
                split,
                wear,
                pieces: [get(&mut words, origin)?, get(&mut words, origin)?],
                angles: get(&mut words, [0.; 3])?,
            };
        }
        if flags & 8 != 0 {
            for chunk in fx.injuries.chunks_mut(4) {
                chunk.copy_from_slice(&words.next()?.to_le_bytes()[..chunk.len()]);
            }
        }
        read_group(&mut words, &mut fx.footwear, origin, 2)?;
        read_group(&mut words, &mut fx.headwear, origin, 2)?;
        read_group(&mut words, &mut fx.separated, origin, 6)?;
        if fx.separated[5][0][3] > 0. {
            for row in &mut fx.pelvis_legs {
                *row = get(&mut words, origin)?;
            }
        }
        read_group(&mut words, fx.soft.as_chunks_mut::<1>().0, origin, 32)?;
        read_group(&mut words, &mut fx.spray, origin, 12)?;
        read_group(&mut words, &mut fx.blood, origin, 8)?;
        if words.next().is_some() {
            return None;
        }
        Some(fx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_and_phone_do_not_send_world_data() {
        let mut fx = Effects::default();
        assert!(fx.encode([0.; 3]).is_empty());
        fx.phone = true;
        fx.tap = true;
        assert_eq!(fx.encode([345., 8., 47.]), [3]);
        let decoded = Effects::decode(&[3]).unwrap();
        assert!(decoded.phone && decoded.tap);
        assert!(Effects::decode(&[2]).is_none());
    }

    #[test]
    fn wardrobe_pose_is_compact_and_resets_without_an_event() {
        let mut fx = Effects::default();
        for raising in [true, false] {
            fx.pants = PantsPose {drop: 0.43, reach: 1., depth: 0.71, raising};
            for phone in [false, true] {
                fx.phone = phone;
                let data = fx.encode([0.; 3]);
                assert_eq!(data.len(), 1);
                let other = Effects::decode(&data).unwrap();
                assert_eq!(other.phone, phone);
                assert_eq!(other.pants.raising, raising);
                assert!((other.pants.drop-0.43).abs() < 0.002);
                assert!((other.pants.depth-0.71).abs() < 0.002);
                assert_eq!(other.pants.reach, 1.);
            }
        }
        fx.injuries[8] = 2;
        let other = Effects::decode(&fx.encode([0.; 3])).unwrap();
        assert_eq!(other.injuries, fx.injuries);
        assert_eq!(other.pants.reach, 1.);
        fx.injuries = Default::default();
        fx.pants = PantsPose {raising: true, ..Default::default()};
        assert_eq!(fx.encode([0.; 3]), [1]);
        assert_eq!(Effects::decode(&[3]).unwrap().pants, PantsPose::default());
        assert!(Effects::decode(&[1 << 29]).is_none());
    }

    #[test]
    fn sparse_and_dense_snapshots_are_bounded_and_self_contained() {
        let root = [1000., 5., -523.];
        let pos = [1000.125, 5.25, -522.25, 1.];
        let dir = [0., 1., 0., 0.5];
        let mut fx = Effects::default();
        fx.deck = Pose {
            broken: true,
            pieces: [pos; 2],
            angles: dir,
            split: 0.12,
            wear: 0.6,
        };
        fx.injuries[24] = 4;
        fx.headwear[1] = [pos, dir];
        fx.separated[5] = [pos, dir, dir];
        fx.pelvis_legs[1] = pos;
        fx.soft[27] = pos;
        fx.spray[31] = [pos, dir];
        fx.blood[2] = [pos, dir];
        let mut data = fx.encode(root);
        let peer = Effects::decode(&data).unwrap();
        assert_eq!(peer.deck.pieces, fx.deck.pieces);
        assert_eq!(peer.deck.angles, fx.deck.angles);
        assert_eq!(peer.injuries, fx.injuries);
        assert_eq!(peer.soft, fx.soft);
        assert_eq!(peer.pelvis_legs[1], pos);
        assert_eq!(peer.separated, fx.separated);
        assert_eq!(peer.blood, fx.blood);
        assert_eq!(peer.spray, fx.spray);
        assert_eq!(peer.headwear, fx.headwear);
        for n in 0..data.len() {
            assert!(Effects::decode(&data[..n]).is_none());
        }
        data[1] = f32::NAN.to_bits();
        assert!(Effects::decode(&data).is_none());
        fx.headwear.fill([pos, dir]);
        fx.footwear.fill([pos, dir]);
        fx.separated.fill([pos, dir, dir]);
        fx.soft.fill(pos);
        fx.blood.fill([pos, dir]);
        fx.spray.fill([pos, dir]);
        let data = fx.encode(root);
        assert!(data.len() < 240);
        assert_eq!(
            Effects::decode(&data)
                .unwrap()
                .spray
                .iter()
                .filter(|s| s[0][3] > 0.)
                .count(),
            12
        );
    }
}
