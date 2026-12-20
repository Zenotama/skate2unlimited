//! PC Edit Skater actions. Roll against the equipped record, never the slot preview.
use super::*;
use std::hash::{BuildHasher, RandomState};
use EditSkaterOption as O;

impl EditSkaterFrontend {
    pub(super) fn randomize(&mut self, category: O) -> RecordResult<bool> {
        // A fresh key per press keeps cosmetics independent of gameplay RNG.
        let roll = RandomState::new();
        let mut next = self.record.clone();
        let male = next.data.is_male;
        let mut changed = false;
        if category == O::RandomBody {
            let mut custom = CharacterCustomizations::parse_prefix(next.customizations_bytes()?)?.0;
            for option in [
                O::BodyShapeSize, O::BodyShapeThin, O::EyesRotation, O::EyesWidth, O::EyesHeight,
                O::BrowProfile, O::BrowRotation, O::BrowHeight, O::NoseLength, O::NoseWidth,
                O::NoseHeight, O::NoseCurve, O::JawDefinition, O::JawRoundness, O::MouthWidth,
                O::MouthHeight, O::MouthFullness, O::MouthSmile, O::ChinFullness,
            ] {
                if option == O::BodyShapeThin && !self.skate3_female() {
                    continue;
                }
                let zone = self.morph_zone(option)?;
                let (min, max) = self.morph_limits(zone)?;
                let value = custom.morph_bits.get_mut(zone).ok_or("CAC morph zone out of range")?;
                // Leave headroom at the extremes of the authored slider ranges.
                let fraction = (15 + roll.hash_one(zone) % 71) as f32 / 100.;
                let bits = (min + (max - min) * fraction).to_bits();
                changed |= *value != bits;
                *value = bits;
            }
            next.replace_customizations(&custom.encode()?)?;
        }
        let groups: &[&[O]] = match category {
            O::RandomBody => &[&[O::HairStyle]],
            O::RandomOutfit => &[
                &[O::TShirts, O::ButtonShirts, O::Hoodies, O::Jackets, O::Sweaters],
                &[O::Legs], &[O::Socks], &[O::Shoes],
            ],
            O::RandomBoard => &[&[O::Boards], &[O::Trucks], &[O::Wheels]],
            _ => return Ok(false),
        };
        let linked = crate::skate3::linked();
        for group in groups {
            let mut choices = Vec::new();
            for &option in *group {
                if option == O::HairStyle {
                    choices.extend(self.body_parts(option)?.into_iter().flatten());
                } else {
                    choices.extend(clothing_parts(&self.db, option, male, |part| {
                        part.model_id != crate::underwear::MODEL
                            && !crate::npc_accessories::is_skate3(part.model_id)
                            && self.beta_wardrobe.display(part).is_none_or(|row| row.selectable)
                            && linked.as_ref().and_then(|data| data.beta_part(part)).is_none_or(|row| row.selectable)
                    })?);
                }
            }
            choices.retain(|&i| {
                let part = &self.db.parts[i];
                let current = next.installed_parts[usize::from(part.slot)];
                self.available_parts[i] && self.part_status(i) == "owned"
                    && (part.model_id, part.material_id) != (current.model, current.material)
            });
            if !choices.is_empty() {
                let index = roll.hash_one(("part", group[0] as u8)) % choices.len() as u64;
                record_ops::wear_part(&mut next, &self.db, &self.db.parts[choices[index as usize]])?;
                changed = true;
            }
        }
        if category == O::RandomBody {
            // Use the editor's own bounds and keep paired limbs symmetrical.
            use crate::body_scale::{Dimension as D, Scales};
            let mut scales = Scales::default();
            for (i, dims) in [
                &[D::Height][..], &[D::Width], &[D::Depth], &[D::Head], &[D::Shoulders],
                &[D::LeftArm, D::RightArm], &[D::LeftThigh, D::RightThigh], &[D::Muscle],
            ].iter().enumerate() {
                let delta = (roll.hash_one(("scale", i)) % 61) as f32 / 100. - 0.30;
                for &dimension in *dims {
                    scales.adjust(dimension, delta);
                }
            }
            let female3 = self.skate3_female();
            let target = self.body_scales.for_appearance_mut(male, female3);
            changed |= target.values() != scales.values();
            *target = scales;
        }
        if changed {
            self.record = next;
        }
        Ok(changed)
    }
}
