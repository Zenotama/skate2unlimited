//! Graphic location, source and adjustment together with their native CAS record.
use std::time::{Duration, Instant};

use super::{
    CacPartId, CharacterCustomizations, EditSkaterEffects, EditSkaterFrontend, EditSkaterInput,
    EditSkaterMenu as Menu, EditSkaterOption as Row, FeSoundRequest, RecordResult, StampChoice,
    clothing_slot,
};
use crate::custom_graphics::{self, garment::{self, Graphic, Logo}, placement::{self, Placement}};
use skate2_formats::recipe::customizations::TextureStamp;

#[derive(Clone, Copy)]
pub(super) struct Target {
    part: CacPartId,
    key: u8,
    full_torso: bool,
    native_deck: bool,
}

pub(super) struct Adjustment {
    current: Placement,
    pos: [f32; 2],
    inverse_scale: f32,
    angle: f32,
    input_at: Instant,
    rendered_at: Instant,
    live: Option<(u64, placement::LiveArtwork)>,
}

impl Adjustment {
    fn new(placement: Placement, key: u8) -> Self {
        let now = Instant::now();
        Self {
            current: placement,
            pos: [f32::from(placement.x), f32::from(placement.y)],
            inverse_scale: placement::inverse_default(key, placement.location) * 100.0 / f32::from(placement.scale),
            angle: f32::from(placement.rotation),
            input_at: now,
            rendered_at: now,
            live: None,
        }
    }
}

fn defaults(target: Target, location: u8) -> Placement {
    Placement { location, rotation: if target.key == 2 { 90 } else { 0 }, ..Placement::default() }
}

impl EditSkaterFrontend {
    pub(super) fn open_logo_options(&mut self, effects: &mut EditSkaterEffects) -> RecordResult<()> {
        let slot = clothing_slot(self.controller.category.ok_or("graphic category empty")?).ok_or("graphic has no garment")?;
        let key = match slot {
            18 => 0,
            23 => 1,
            11 => 2,
            _ => return Err("unsupported graphic slot".into()),
        };
        let zones = self.zones_for_slot(slot, false)?;
        let Some(&zone) = zones.first() else { return Ok(()) };
        self.stamp_zone = Some(zone);
        let part = self.record.installed_parts[usize::from(slot)];
        let model = self.db.master.components.iter().flat_map(|c| &c.models).find(|model| model.asset_id == part.model);
        let native_deck = key == 2 && model.is_some_and(|m| m.lods.iter().any(|lod| placement::uses_native_deck(part.model, lod.arena_asset_id)));
        let full_torso = key == 1 && placement::locations(part.model).is_some();
        self.logo_target = Some(Target { part, key, full_torso, native_deck });
        self.logo_zone = 0;
        if full_torso {
            let next = self.controller.push(Menu::LogoLocation);
            self.controller.select_option(Row::LogoFront);
            self.action(next, effects)
        } else {
            self.open_logo_sources(effects)
        }
    }

    pub(super) fn open_logo_sources(&mut self, effects: &mut EditSkaterEffects) -> RecordResult<()> {
        self.logo_source = match self.worn_graphic()? {
            Some(Logo::Skate3(_)) => Row::LogoSkate3,
            Some(Logo::Local(_)) => Row::LogoLocal,
            _ => Row::LogoStock,
        };
        let next = self.controller.push(Menu::LogoSources);
        self.action(next, effects)
    }

    pub(super) fn graphic_uses_locations(&self) -> bool {
        self.logo_target.is_some_and(|target| target.full_torso)
    }

    fn worn_graphic(&self) -> RecordResult<Option<Logo>> {
        let Some(target) = self.logo_target else { return Ok(None) };
        let custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
        let stamp = custom.stamps.iter().find(|stamp| stamp.key == target.key);
        Ok(if target.full_torso {
            garment::read(stamp)[usize::from(self.logo_zone)].map(|graphic| graphic.logo)
        } else {
            stamp.map(Logo::from_stamp)
        })
    }

    pub(super) fn select_worn_graphic(&mut self) -> RecordResult<()> {
        let worn = self.worn_graphic()?.and_then(|logo| {
            self.stamps.iter().position(|choice| choice.as_ref().is_some_and(|item| {
                Logo::from_artwork(&item.path, item.material) == logo
            }))
        });
        self.controller.set_part_count(self.stamps.len(), Some(worn.unwrap_or(0)));
        Ok(())
    }

    pub(super) fn logo_sources(&mut self) {
        let mut options = vec![Row::LogoStock];
        if !custom_graphics::skate3_logos().is_empty() {
            options.push(Row::LogoSkate3);
        }
        if self.graphics.iter().any(Option::is_some) {
            options.push(Row::LogoLocal);
        }
        if !options.contains(&self.logo_source) {
            self.logo_source = Row::LogoStock;
        }
        self.controller.set_options(options);
        self.controller.select_option(self.logo_source);
    }

    pub(super) fn logo_choice_list(&self) -> Vec<Option<StampChoice>> {
        let mut rows = vec![None];
        match self.logo_source {
            Row::LogoSkate3 => rows.extend(custom_graphics::skate3_logos().iter().map(|logo| Some(StampChoice {
                index: None,
                path: custom_graphics::skate3_path(logo),
                description: "ID_CUSTOM_LOGO".into(),
                material: custom_graphics::MATERIALS[0],
                thumbnail: format!("fe\\cas\\customgraphics\\{logo}"),
            }))),
            Row::LogoLocal => rows.extend(self.graphics.iter().enumerate().filter(|(_, image)| image.is_some()).map(|(i, _)| Some(StampChoice {
                index: None,
                path: custom_graphics::local_path(i),
                description: format!("#Graphic {}", i + 1),
                material: custom_graphics::MATERIALS[i],
                thumbnail: format!("fe\\cas\\logos\\usergen_logo_{}", i % 4 + 1),
            }))),
            _ => return Vec::new(),
        }
        rows
    }

    pub(super) fn choose_logo(&mut self, row: usize, effects: &mut EditSkaterEffects) -> RecordResult<()> {
        let Some(target) = self.logo_target else {
            self.select_stamp(row)?;
            effects.recipe_changed = true;
            return Ok(());
        };
        let choice = self.stamps.get(row).cloned().ok_or("graphic is missing")?;
        let mut data = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
        let old = data.stamps.iter().find(|stamp| stamp.key == target.key);
        let mut all = if target.full_torso { garment::read(old) } else { [None; 8] };
        let location = self.logo_zone;
        let placement = if target.full_torso {
            all[usize::from(location)].map(|item| item.placement)
        } else {
            old.and_then(|stamp| Placement::read(&stamp.path))
        }.unwrap_or_else(|| defaults(target, location));
        let replacement = choice.map(|item| {
            let mut path = item.path;
            placement.write(&mut path);
            TextureStamp {
                path, model_id: target.part.model, material_id: target.part.material,
                stamp_material_id: item.material, user_generated: false, key: target.key,
            }
        });
        let has_logo = replacement.is_some();
        let replacement = if target.full_torso {
            all[usize::from(location)] = replacement.as_ref().map(|stamp| Graphic { logo: Logo::from_stamp(stamp), placement });
            self.garment_stamp(target, &all)
        } else {
            replacement
        };
        data.stamps.retain(|stamp| stamp.key != target.key);
        data.stamps.extend(replacement);
        self.record.replace_customizations(&data.encode()?)?;
        effects.recipe_changed = true;
        if has_logo {
            self.graphic_adjustment = Some(Adjustment::new(placement, target.key));
            let next = self.controller.push(Menu::GraphicAdjust);
            self.action(next, effects)?;
        }
        Ok(())
    }

    fn garment_stamp(&self, target: Target, all: &garment::Graphics) -> Option<TextureStamp> {
        all.iter().flatten().next().map(|graphic| TextureStamp {
            path: garment::encode(all),
            model_id: target.part.model,
            material_id: target.part.material,
            stamp_material_id: match graphic.logo {
                Logo::Skate2(material) => material,
                Logo::Local(index) => custom_graphics::MATERIALS[index],
                Logo::Skate3(_) => custom_graphics::MATERIALS[0],
            },
            user_generated: false,
            key: target.key,
        })
    }

    pub(super) fn adjust_graphic(&mut self, input: EditSkaterInput, effects: &mut EditSkaterEffects) -> RecordResult<()> {
        if !self.controller.visible || self.controller.busy {
            return Ok(());
        }
        let Some(target) = self.logo_target else { return Ok(()) };
        let Some(mut adjustment) = self.graphic_adjustment.take() else { return Ok(()) };
        let location = adjustment.current.location;
        let reset = input.option;
        if reset {
            let live = adjustment.live.take();
            adjustment = Adjustment::new(defaults(target, location), target.key);
            adjustment.live = live;
        }
        let now = Instant::now();
        let steps = if reset { 0.0 } else { 60.0 * now.duration_since(adjustment.input_at).as_secs_f32().min(0.05) };
        adjustment.input_at = now;
        let axis = |value: f32| if value.is_finite() && value.abs() > 0.01 { value.clamp(-1., 1.) } else { 0. };
        let [right, up] = input.right_stick.map(axis);
        let [du, dv] = if target.key == 2 && !target.native_deck { [up, -right] } else { [right, up] };
        let [x, y] = &mut adjustment.pos;
        *x = (*x + du * (5.0 * steps)).clamp(-500.0, 500.0);
        *y = (*y + dv * (5.0 * steps)).clamp(-500.0, 500.0);
        let inverse_default = placement::inverse_default(target.key, location);
        let maximum = if target.native_deck { f32::from(placement::MAX_DECK_SCALE) / 100.0 } else { 5.0 };
        adjustment.inverse_scale = (adjustment.inverse_scale - axis(input.left_stick_y) * (0.1 * steps))
            .clamp(inverse_default / maximum, 15.0);
        let rotation = f32::from(u8::from(input.bumpers[0])) - f32::from(u8::from(input.bumpers[1]));
        adjustment.angle = (adjustment.angle + rotation * (0.01_f32.to_degrees() * steps)).rem_euclid(360.);
        let mut placement = Placement {
            location, x: x.round() as i16, y: y.round() as i16,
            scale: (inverse_default * 100.0 / adjustment.inverse_scale).round() as i16,
            rotation: (adjustment.angle.round() as i16).rem_euclid(360),
            ..adjustment.current
        };
        let [up,down,left,right]=input.dpad;
        let edit=!reset && (input.misc||input.dpad.contains(&true)||input.triggers.iter().any(|&v|v>0.25));
        if edit{
            placement.width=(placement.width+5*(i16::from(right)-i16::from(left))).clamp(20,250);
            placement.height=(placement.height+5*(i16::from(up)-i16::from(down))).clamp(20,250);
            placement.mirror^=input.misc;
            if now.duration_since(adjustment.rendered_at)>=Duration::from_millis(32){
                placement.opacity=(placement.opacity+((input.triggers[1]-input.triggers[0])*3.).round() as i16).clamp(0,100);
            }
        }
        if !reset && let Some((_, art)) = &adjustment.live {
            let requested = placement;
            art.artwork.constrain(&mut placement);
            if requested.x != placement.x { *x = f32::from(placement.x); }
            if requested.y != placement.y { *y = f32::from(placement.y); }
            if requested.scale != placement.scale {
                adjustment.inverse_scale = inverse_default * 100. / f32::from(placement.scale);
            }
        }
        let accept = input.select || input.start;
        if (reset || adjustment.current != placement)
            && (edit || reset || accept || input.back || now.duration_since(adjustment.rendered_at) >= Duration::from_millis(16))
        {
            self.write_graphic_placement(target, placement)?;
            adjustment.current = placement;
            adjustment.rendered_at = now;
            if let Some((asset, live)) = &adjustment.live {
                let (image, origin, minimum) = live.preview(placement);
                effects.decal_updates.push(crate::custom_graphics::DecalUpdate {
                    asset: *asset, origin, levels: crate::custom_graphics::mip_levels(image, minimum),
                });
            } else {
                effects.recipe_changed = true;
            }
        }
        if accept || input.back {
            let next = if accept {
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_A_BUTTON"));
                self.controller.finish_graphic()
            } else {
                let a = self.controller.update(EditSkaterInput { back: true, ..Default::default() });
                self.take_controller_sounds();
                a.into_iter().next().unwrap_or(crate::ui::edit_skater::EditSkaterAction::EnterMenu(Menu::GraphicThumbnails))
            };
            self.action(next, effects)?;
        } else {
            self.graphic_adjustment = Some(adjustment);
        }
        Ok(())
    }

    pub(crate) fn cache_graphic_adjustment(&mut self, mounts: &skate2_formats::mount::MountSet, recipe: &skate2_formats::recipe::CharacterRecipe) {
        let (Some(adjustment), Some(target)) = (self.graphic_adjustment.as_mut(), self.logo_target) else { return };
        if adjustment.live.is_some() {
            return;
        }
        let Some((_, decals)) = placement::prepare(recipe, mounts, &self.graphics) else { return };
        if let Some(decal) = decals.into_iter().find(|decal| decal.key == target.key) {
            let asset = decal.alias;
            adjustment.live = decal.into_live(adjustment.current.location).map(|art| (asset, art));
        }
    }

    fn take_controller_sounds(&mut self) {
        self.sounds.extend(self.controller.take_sounds().into_iter().map(FeSoundRequest::Play));
    }

    fn write_graphic_placement(&mut self, target: Target, placement: Placement) -> RecordResult<()> {
        let mut custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
        if let Some(stamp) = custom.stamps.iter_mut().find(|stamp| stamp.key == target.key) {
            if target.full_torso {
                let mut graphics = garment::read(Some(stamp));
                if let Some(current) = graphics[usize::from(placement.location)].as_mut() {
                    current.placement = placement;
                    stamp.path = garment::encode(&graphics);
                }
            } else {
                placement.write(&mut stamp.path);
            }
        }
        self.record.replace_customizations(&custom.encode()?)?;
        Ok(())
    }
}
