//! Additional, bounded presentation fields negotiated by Unlimited peers.
//! The legacy snapshot follows the optional prefix unchanged.
use super::Effects;
use crate::{body_scale::Scales, ui::gameplay_modes::Weather};

const MAGIC: u32 = 0xF220_0000;
const BODY: u32 = 1 << 16;
const SKY: u32 = 1 << 17;
const ARRIVAL: u32 = 1 << 18;
const INTERACTION: u32 = 1 << 19;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub hour: Option<f32>,
    pub weather: Weather,
    pub front: [f32; 2],
}
impl Sky {
    pub fn capture(hour: Option<f32>) -> Self {
        use crate::ui::gameplay_modes as modes;
        let weather = modes::current().weather;
        let front = match weather {
            Weather::Dynamic => modes::weather_front().into(),
            Weather::PassingStorm => [modes::storm_progress(); 2],
            _ => [0.; 2],
        };
        Self {
            hour,
            weather,
            front,
        }
    }
    fn words(self) -> [u32; 2] {
        let time = self
            .hour
            .map_or(0, |h| 1 + (h.rem_euclid(24.) * 3600.).floor() as u32);
        let [a, b] = self
            .front
            .map(|x| (x.clamp(0., 1.) * 65535.).round() as u32);
        [time | (self.weather as u32) << 24, a | b << 16]
    }
    fn read([mode, front]: [u32; 2]) -> Option<Self> {
        let time = mode & 0xffffff;
        if time > 86400 {
            return None;
        }
        let weather = Weather::from_byte((mode >> 24) as u8)?;
        Some(Self {
            hour: time.checked_sub(1).map(|s| s as f32 / 3600.),
            weather,
            front: [front & 0xffff, front >> 16].map(|v| v as f32 / 65535.),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arrival {
    Dust([f32; 3], f32),
    Tunnel([f32; 3], f32),
    Launch([f32; 3], f32),
    Taxi {
        position: [f32; 3],
        forward: [f32; 3],
        distance: f32,
    },
}
impl Arrival {
    pub fn center(self) -> [f32; 3] {
        match self {
            Self::Dust(p, _)
            | Self::Tunnel(p, _)
            | Self::Launch(p, _)
            | Self::Taxi { position: p, .. } => p,
        }
    }
    pub fn near(self, root: [f32; 3]) -> bool {
        self.center()
            .into_iter()
            .zip(root)
            .all(|(p, r)| (p - r).abs() < 64.)
    }
    fn put(self, words: &mut Vec<u32>) {
        let (kind, t) = match self {
            Self::Dust(_, t) => (0, t),
            Self::Tunnel(_, t) => (1, t),
            Self::Launch(_, t) => (2, t),
            Self::Taxi { distance, .. } => (3, distance / 32.),
        };
        words.push(kind << 16 | (t.clamp(0., 1.) * 65535.).round() as u32);
        words.extend(self.center().map(f32::to_bits));
        if let Self::Taxi { forward, .. } = self {
            super::put(words, [forward[0], forward[1], forward[2], 0.], [0.; 3]);
        }
    }
    fn get(words: &mut std::slice::Iter<'_, u32>) -> Option<Self> {
        let bits = *words.next()?;
        let t = (bits & 65535) as f32 / 65535.;
        let p = [*words.next()?, *words.next()?, *words.next()?].map(f32::from_bits);
        if !p.iter().all(|x| x.abs() < 1_000_000.) {
            return None;
        }
        Some(match bits >> 16 {
            0 => Self::Dust(p, t),
            1 => Self::Tunnel(p, t),
            2 => Self::Launch(p, t),
            3 => {
                let [x, y, z, _] = super::get(words, [0.; 3])?;
                if !(0.97..1.03).contains(&(x * x + y * y + z * z)) || y.abs() > 0.8 {
                    return None;
                }
                Self::Taxi {
                    position: p,
                    forward: [x, y, z],
                    distance: t * 32.,
                }
            }
            _ => return None,
        })
    }
}
impl Effects {
    pub(crate) fn extended(&self, root: [f32; 3]) -> Vec<u32> {
        let base = self.encode(root);
        let wear = if self.deck.broken {
            0
        } else {
            (self.deck.wear.clamp(0., 1.) * 65535.).round() as u32
        };
        let scales = self.scales.filter(|s| *s != Scales::default());
        let arrival = self.arrival.filter(|a| a.near(root));
        let action=self.interaction;
        if wear == 0 && scales.is_none() && self.sky.is_none() && arrival.is_none() && action.machine==0 {
            return base;
        }
        let mut out = vec![MAGIC | wear];
        if let Some(scales) = scales {
            out[0] |= BODY;
            for [a, b] in scales.values().as_chunks::<2>().0 {
                out.push(u32::from(*a) | u32::from(*b) << 16)
            }
        }
        if let Some(sky) = self.sky {
            out[0] |= SKY;
            out.extend(sky.words())
        }
        if let Some(arrival) = arrival {
            out[0] |= ARRIVAL;
            arrival.put(&mut out)
        }
        if action.machine!=0 {
            out[0]|=INTERACTION;
            out.extend([action.machine as u32,(action.machine>>32) as u32,
                u32::from(action.tick)|(u32::from(action.left)<<16)|(u32::from(action.loose.is_some())<<17)]);
            if let Some(p)=action.loose {out.extend(p.map(f32::to_bits));}
        }
        out.extend(base);
        out
    }
    pub(crate) fn decode(data: &[u32]) -> Option<Self> {
        let mut words = data.iter();
        let flags = *words.next()?;
        if flags & 0xfff0_0000 != MAGIC {
            return Self::legacy(data);
        }
        let mut scales = None;
        if flags & BODY != 0 {
            let mut values = [0u16; 10];
            for pair in values.chunks_exact_mut(2) {
                let word = *words.next()?;
                pair[0] = word as u16;
                pair[1] = (word >> 16) as u16;
            }
            scales = Some(Scales::checked(values)?);
        }
        let sky = if flags & SKY != 0 {
            Some(Sky::read([*words.next()?, *words.next()?])?)
        } else {
            None
        };
        let arrival = if flags & ARRIVAL != 0 {
            Some(Arrival::get(&mut words)?)
        } else {
            None
        };
        let mut interaction=crate::world_interactions::Snapshot::default();
        if flags&INTERACTION!=0 {
            use crate::world_interactions::{DISCARD,LAST};
            interaction.machine=u64::from(*words.next()?) | (u64::from(*words.next()?)<<32);
            let state=*words.next()?;
            interaction.tick=state as u16;
            interaction.left=state & (1<<16)!=0;
            if interaction.machine==0 || state>>18!=0 || interaction.tick>=LAST{return None}
            if state & (1<<17)!=0 {
                let p=[*words.next()?,*words.next()?,*words.next()?].map(f32::from_bits);
                if interaction.tick<DISCARD || !p.iter().all(|x|x.is_finite() && x.abs()<1_000_000.) {return None}
                interaction.loose=Some(p);
            }
        }
        let mut fx = if words.len() == 0 {
            Self::default()
        } else {
            Self::legacy(words.as_slice())?
        };
        if !fx.deck.broken {
            fx.deck.wear = (flags & 65535) as f32 / 65535.
        }
        fx.sky = sky;
        fx.scales = scales;
        fx.arrival = arrival;
        fx.interaction=interaction;
        Some(fx)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn vending_snapshot_is_bounded_self_contained_and_optional(){
        let mut fx=super::Effects::default();
        let p=[10.,0.,5.];
        let legacy=fx.encode(p);
        fx.interaction=crate::world_interactions::Snapshot{machine:u64::MAX,tick:550,left:true,loose:Some(p)};
        assert_eq!(legacy,fx.encode(p));
        let data=fx.extended(p);
        assert_eq!(super::Effects::decode(&data).unwrap().interaction,fx.interaction);
        for n in 0..data.len(){assert!(super::Effects::decode(&data[..n]).is_none())}
        let mut bad=data;
        bad[4]=f32::NAN.to_bits();
        assert!(super::Effects::decode(&bad).is_none());
    }

    use super::*;
    #[test]
    fn snapshot_preserves_base_and_recovers_defaults() {
        let p = [12., 30., 42.];
        let mut fx = Effects::default();
        assert!(fx.extended(p).is_empty());
        fx.phone = true;
        fx.pants.drop = 1.;
        assert_eq!(fx.extended(p), fx.encode(p));
        fx.scales = Scales::checked([10200; 10]);
        fx.sky = Some(Sky {
            hour: Some(23.25),
            weather: Weather::Dynamic,
            front: [0., 1.],
        });
        fx.deck.wear = 0.72;
        fx.arrival = Some(Arrival::Taxi {
            position: p,
            forward: [0., 0., 1.],
            distance: 1.,
        });
        let packet = fx.extended(p);
        let remote = Effects::decode(&packet).unwrap();
        assert_eq!(remote.scales, fx.scales);
        assert_eq!(remote.sky, fx.sky);
        assert!(remote.phone && remote.pants.drop == 1.);
        assert!((remote.deck.wear - 0.72).abs() < 0.00002);
        assert!(matches!(remote.arrival, Some(Arrival::Taxi { .. })));
        let legacy = Effects::decode(&fx.encode(p)).unwrap();
        assert!(
            legacy.sky.is_none()
                && legacy.scales.is_none()
                && legacy.arrival.is_none()
                && legacy.phone
        );
        fx.deck.broken = true;
        assert_eq!(Effects::decode(&fx.extended(p)).unwrap().deck.wear, 0.72);
    }
    #[test]
    fn validates_extension_before_render() {
        let p = [0.; 3];
        let mut fx = Effects::default();
        fx.scales = Scales::checked([10300; 10]);
        fx.arrival = Some(Arrival::Tunnel(p, 0.7));
        fx.sky = Some(Sky {
            hour: None,
            weather: Weather::Snow,
            front: [0.; 2],
        });
        let packet = fx.extended(p);
        for n in 0..packet.len() {
            assert!(Effects::decode(&packet[..n]).is_none());
        }
        for (index, bad) in [(1, 0), (6, u32::MAX), (8, 4 << 16), (9, f32::NAN.to_bits())] {
            let mut broken = packet.clone();
            broken[index] = bad;
            assert!(Effects::decode(&broken).is_none());
        }
        assert!(
            Effects::decode(&fx.extended([80.; 3]))
                .unwrap()
                .arrival
                .is_none()
        );
        fx.arrival = Some(Arrival::Taxi {
            position: p,
            forward: [0.; 3],
            distance: 0.,
        });
        assert!(Effects::decode(&fx.extended(p)).is_none());
    }
}
