//! Read-only lane samples for the travel camera, one metre apart.
//! Query just the pickup neighbourhood. The road manager owns all curves.
use super::{RainMan, spatial::RainItemKind};
use crate::reckoning_numeric::HostReckoningNumeric;

impl RainMan {
    pub(crate) fn pickup_lane(&self, [x, y, z]: [f32; 3]) -> Option<Vec<[f32; 3]>> {
        let mut seen = std::collections::BTreeSet::new();
        let mut best = None;
        let mut cost = f32::INFINITY;
        for a in -3..=3 {
            for b in -3..=3 {
                let Some(hit) = self
                    .road_data([x + a as f32 * 1.8, z + b as f32 * 1.8])
                    .ok()
                    .flatten()
                else {
                    continue;
                };
                if hit.kind != RainItemKind::Road || !seen.insert((hit.id, hit.part / 2)) {
                    continue;
                }
                let Some(road) = self.roads.get(&hit.id) else {
                    continue;
                };
                let Some(segment) = road.segments.get(hit.part as usize / 2) else {
                    continue;
                };
                let id = road.record.id(0x98).ok()?;
                let Some(corridor) = self.super_roads.get(&id) else {
                    continue;
                };
                let end = segment.record.scalar(0xd0).ok()?
                    + (road.record.scalar(0x90).ok()? - road.record.scalar(0x8c).ok()?);
                let len = segment.curve.length;
                let steps = (len * 2.).ceil().clamp(1., 240.) as u32;
                for lane in 0..corridor.data.lanes {
                    for i in 0..steps {
                        let d = end - len * (1. - i as f32 / steps as f32);
                        let Ok(m) = corridor.evaluate_transform(
                            d,
                            lane,
                            0.,
                            self,
                            &mut HostReckoningNumeric,
                        ) else {
                            continue;
                        };
                        let [px, py, pz, _] = m[3];
                        let distance = (px - x).hypot(pz - z);
                        let dy = (py - y + 0.95).abs();
                        let score = distance + dy * 3.;
                        if (2.05..=6.2).contains(&distance) && dy < 0.94 && score < cost {
                            cost = score;
                            best = Some((corridor, d, lane));
                        }
                    }
                }
            }
        }
        let (road, at, lane) = best?;
        let mut points = Vec::new();
        for i in -32..=32 {
            let d = at + i as f32;
            road.find_road::<()>(d, self).ok()??;
            let m = road
                .evaluate_transform(d, lane, 0., self, &mut HostReckoningNumeric)
                .ok()?;
            let [px, py, pz, _] = m[3];
            if ![px, py, pz].iter().all(|n| n.is_finite()) {
                return None;
            }
            points.push([px, py, pz]);
        }
        Some(points)
    }
}
