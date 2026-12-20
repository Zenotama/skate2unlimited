//! Edit Skater randomization is scoped to the highlighted category.
use super::*;
use EditSkaterMenu as M;
use EditSkaterOption as O;
use std::hash::{BuildHasher, RandomState};

const TOPS: &[O] = &[
    O::TShirts,
    O::ButtonShirts,
    O::Hoodies,
    O::Jackets,
    O::Sweaters,
];

struct Roll(RandomState);

impl Roll {
    fn pick(&self, key: impl std::hash::Hash, n: usize) -> usize {
        self.0.hash_one(key) as usize % n
    }

    fn other(&self, key: impl std::hash::Hash, old: usize, n: usize) -> usize {
        (old + 1 + self.pick(key, n - 1)) % n
    }
}

impl EditSkaterFrontend {
    pub(super) fn random_target(&self) -> Option<O> {
        if !self.controller.visible
            || self.controller.busy
            || self.colour_picker.is_some()
            || self.gender_confirmation.is_some()
            || self.exit_confirmation.is_some()
            || self.shop.not_enough_cash
        {
            return None;
        }
        let row = self.controller.selected_option()?;
        let allowed = match self.controller.menu() {
            M::EditSkaterMain => matches!(row, O::BackAlleyPete | O::Clothes | O::Board),
            M::BackAlleyPete => matches!(
                row,
                O::Skin
                    | O::BodyShape
                    | O::Hair
                    | O::FacialHair
                    | O::FaceMod
                    | O::FaceDetails
                    | O::Tattoos
                    | O::Piercings
            ),
            M::Slappys => self.unified && M::Slappys.initial_options().contains(&row),
            M::Board => M::Board.initial_options().contains(&row),
            _ => false,
        };
        allowed.then_some(row)
    }

    pub(super) fn randomize(&mut self, target: O) -> RecordResult<bool> {
        let roll = Roll(RandomState::new());
        let before = self.record.clone();
        let male = self.record.data.is_male;
        let female3 = self.skate3_female();
        let old_scales = self.current_body_scales();
        let mut size = crate::board_size::current();
        let result = (|| {
            let rows = match target {
                O::BackAlleyPete => &[
                    O::Skin,
                    O::BodyShape,
                    O::Hair,
                    O::FacialHair,
                    O::FaceMod,
                    O::FaceDetails,
                    O::Tattoos,
                    O::Piercings,
                ][..],
                O::Clothes => M::Slappys.initial_options(),
                O::Board => M::Board.initial_options(),
                _ => std::slice::from_ref(&target),
            };
            let mut changed = false;
            for &row in rows {
                if target == O::Clothes && TOPS.contains(&row) {
                    // Tops share slot 23. Sample their union once.
                    if row == TOPS[0] {
                        changed |= self.roll_part(&roll, TOPS)?;
                    }
                } else if matches!(row, O::BoardLength | O::BoardWidth) {
                    let step = &mut size[usize::from(row == O::BoardWidth)];
                    *step = roll.other(
                        row as u8,
                        *step as usize,
                        crate::board_size::LAST as usize + 1,
                    ) as u8;
                    changed = true;
                } else {
                    changed |= self.roll_row(&roll, row)?;
                }
            }
            if size != crate::board_size::current() {
                crate::board_size::restore(size)?;
            }
            Ok(changed)
        })();
        if result.is_err() {
            self.record = before;
            *self.body_scales.for_appearance_mut(male, female3) = old_scales;
        }
        result
    }

    fn roll_part(&mut self, roll: &Roll, group: &[O]) -> RecordResult<bool> {
        let mut choices = Vec::new();
        let linked = crate::skate3::linked();
        for &option in group {
            if option == O::FacialHairStyle {
                choices.extend(self.body_parts(option)?.into_iter().flatten());
            } else {
                choices.extend(clothing_parts(
                    &self.db,
                    option,
                    self.record.data.is_male,
                    |part| {
                        part.model_id != crate::underwear::MODEL
                            && !crate::npc_accessories::is_skate3(part.model_id)
                            && self
                                .beta_wardrobe
                                .display(part)
                                .is_none_or(|row| row.selectable)
                            && linked
                                .as_ref()
                                .and_then(|data| data.beta_part(part))
                                .is_none_or(|row| row.selectable)
                    },
                )?);
            }
        }
        choices.retain(|&i| {
            let part = &self.db.parts[i];
            self.available_parts[i]
                && (group[0] == O::FacialHairStyle || self.part_status(i) == "owned")
                && hair_choices::id(part) != self.record.installed_parts[usize::from(part.slot)]
        });
        if choices.is_empty() {
            return Ok(false);
        }
        let index = choices[roll.pick(("part", group[0] as u8), choices.len())];
        record_ops::wear_part(&mut self.record, &self.db, &self.db.parts[index])?;
        Ok(true)
    }

    fn roll_colour(&mut self, roll: &Roll, option: O) -> RecordResult<bool> {
        let slot = self.colour_slot(option)?;
        let colours = self.colours(option)?;
        if colours.len() < 2 {
            return Ok(false);
        }
        let at = self.colour_position(slot, &colours)?;
        let key = colours[roll.other(("colour", slot), at, colours.len())];
        let colour = self.vault.instance(record_ops::COLOUR_CLASS, key);
        let base = [word(&colour, 32)?, word(&colour, 36)?, word(&colour, 40)?];
        let highlight = [word(&colour, 0)?, word(&colour, 4)?, word(&colour, 8)?];
        self.set_zone_colour(slot, key, base, highlight)?;
        Ok(true)
    }

    fn roll_row(&mut self, draw: &Roll, row: O) -> RecordResult<bool> {
        let roll = &draw.0;
        let male = self.record.data.is_male;
        if clothing_slot(row).is_some() {
            return self.roll_part(draw, &[row]);
        }
        match row {
            O::Skin => return self.roll_colour(draw, O::SkinColourDarkness),
            O::Hair => {
                let mut choices = Vec::new();
                for skate3 in [false, true] {
                    if self.skate3_female() && !skate3 {
                        continue;
                    }
                    let catalog = HairCatalog {
                        skate3,
                        ..self.hair_catalog()
                    };
                    choices.extend(
                        catalog
                            .parts(HairVariant::Normal)
                            .filter(|part| {
                                self.db
                                    .attribute(part, 15)
                                    .is_ok_and(|g| g != if male { "female" } else { "male" })
                            })
                            .map(hair_choices::id)
                            .filter(|id| *id != self.record.installed_parts[2]),
                    );
                }
                if !choices.is_empty() {
                    self.set_hair(Some(choices[draw.pick("hair", choices.len())]));
                }
                return Ok(self.roll_colour(draw, O::HairColour)? || !choices.is_empty());
            }
            O::FacialHair if male => {
                let worn = self.roll_part(draw, &[O::FacialHairStyle])?;
                return Ok(self.roll_colour(draw, O::FacialHairColour)? || worn);
            }
            O::Piercings if self.beta_wardrobe.available() => {
                let mut choices = Vec::new();
                for i in self.db.slot_range(beta_piercings::SLOT) {
                    let p = &self.db.parts[i];
                    if let Some(loc) = Placement::authored(&self.db, p)
                        && self.beta_wardrobe.display(p).is_some_and(|d| d.selectable)
                        && self.db.attribute(p, 15)? == if male { "male" } else { "female" }
                        && loc.installed(&self.db, &self.record)? != hair_choices::id(p)
                    {
                        choices.push((loc, hair_choices::id(p)));
                    }
                }
                if choices.is_empty() {
                    return Ok(false);
                }
                let (loc, id) = choices[draw.pick("piercing", choices.len())];
                loc.apply(&self.db, &mut self.record, Some(id))?;
                return Ok(true);
            }
            O::Accessories => {
                let mut changed = false;
                for part in [
                    O::Glasses,
                    O::Wrist,
                    O::Necklaces,
                    O::Rings,
                    O::Backpacks,
                    O::WalletChains,
                ] {
                    changed |= self.roll_part(draw, &[part])?;
                }
                if !male {
                    return Ok(changed);
                }
            }
            O::EditTrucks | O::EditWheels => {
                let bits = &mut self.record.data.tuning_bits[usize::from(row == O::EditWheels)];
                let old = (f32::from_bits(*bits) * 10.).round() as usize;
                *bits = (draw.other(row as u8, old, 11) as f32 / 10.).to_bits();
                return Ok(true);
            }
            _ => {}
        }
        let mut custom =
            CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
        let mut changed = false;
        match row {
            O::BodyShape | O::FaceMod => {
                for option in [
                    O::BodyShapeSize,
                    O::BodyShapeThin,
                    O::EyesRotation,
                    O::EyesWidth,
                    O::EyesHeight,
                    O::BrowProfile,
                    O::BrowRotation,
                    O::BrowHeight,
                    O::NoseLength,
                    O::NoseWidth,
                    O::NoseHeight,
                    O::NoseCurve,
                    O::JawDefinition,
                    O::JawRoundness,
                    O::MouthWidth,
                    O::MouthHeight,
                    O::MouthFullness,
                    O::MouthSmile,
                    O::ChinFullness,
                ] {
                    if (option == O::BodyShapeSize || option == O::BodyShapeThin)
                        != (row == O::BodyShape)
                    {
                        continue;
                    }
                    if option == O::BodyShapeThin && !self.skate3_female() {
                        continue;
                    }
                    let zone = self.morph_zone(option)?;
                    let (min, max) = self.morph_limits(zone)?;
                    let value = custom
                        .morph_bits
                        .get_mut(zone)
                        .ok_or("CAC morph zone out of range")?;
                    // Leave headroom at the extremes of the authored slider ranges.
                    let fraction = (15 + roll.hash_one(zone) % 71) as f32 / 100.;
                    let bits = (min + (max - min) * fraction).to_bits();
                    changed |= *value != bits;
                    *value = bits;
                }
            }
            O::FaceDetails => {
                for &option in M::FaceDetails.initial_options() {
                    if let Some(finish) = Finish::for_row(option) {
                        let strength = match finish {
                            Finish::Freckles => draw.pick("freckles", 2),
                            Finish::FacePaint | Finish::SecondIris => {
                                4 * draw.pick(option as u8, 2)
                            }
                            _ => draw.pick(option as u8, 5),
                        };
                        finish.write(&mut custom, finish.default_colour(), strength as u8);
                    }
                }
                changed = true;
            }
            O::Tattoos if tattoos::installed() => {
                let items: Vec<_> = (0..tattoos::SOURCES.len())
                    .flat_map(|source| tattoos::gallery(&self.db, &self.graphics, source))
                    .collect();
                if items.is_empty() {
                    return Ok(false);
                }
                let zone = draw.pick("region", tattoos::LAYER as usize) as u8;
                let artwork = items[draw.pick("tattoo", items.len())].artwork;
                tattoos::set_design(
                    &mut custom,
                    zone,
                    Some(tattoos::Design {
                        artwork,
                        placement: Default::default(),
                    }),
                );
                changed = true;
            }
            O::Accessories => {
                let mut belt = crate::belts::Belt::read(&custom.colours, male);
                belt.cut = draw.pick("cut", crate::belts::CUTS.len()) as u8;
                belt.strap =
                    draw.other("strap", belt.strap as usize, crate::belts::STRAPS.len()) as u8;
                belt.write(&mut custom);
                changed = true;
            }
            O::Underwear if male => {
                let old = crate::pants_fit::underwear(&custom.colours, male);
                crate::pants_fit::write_underwear(
                    &mut custom,
                    draw.other("pants", old as usize, crate::pants_fit::STYLES.len()) as u8,
                );
                changed = true;
            }
            O::Grips | O::DeckShape | O::DeckWear => {
                let (finish, n) = match row {
                    O::Grips => (Finish::GripStyle, GRIP_STYLES.len()),
                    O::DeckShape => (Finish::DeckShape, 5),
                    _ => (Finish::DeckWear, 6),
                };
                let (rgb, old) = finish.read(&custom.colours, male);
                finish.write(
                    &mut custom,
                    rgb,
                    draw.other(row as u8, old as usize, n) as u8,
                );
                changed = true;
            }
            _ => {}
        }
        if changed {
            self.record.replace_customizations(&custom.encode()?)?;
        }
        if row == O::FaceMod {
            changed |= self.roll_colour(draw, O::EyesColour)?;
        }
        if row == O::BodyShape {
            // Use the editor's own bounds and keep paired limbs symmetrical.
            use crate::body_scale::{Dimension as D, Scales};
            let mut scales = Scales::default();
            for (i, dims) in [
                &[D::Height][..],
                &[D::Width],
                &[D::Depth],
                &[D::Head],
                &[D::Shoulders],
                &[D::LeftArm, D::RightArm],
                &[D::LeftThigh, D::RightThigh],
                &[D::Muscle],
            ]
            .iter()
            .enumerate()
            {
                let delta = (roll.hash_one(("scale", i)) % 61) as f32 / 100. - 0.30;
                for &dimension in *dims {
                    scales.adjust(dimension, delta);
                }
            }
            let female3 = self.skate3_female();
            let target = self.body_scales.for_appearance_mut(male, female3);

            *target = scales;
        }
        Ok(changed)
    }
}
