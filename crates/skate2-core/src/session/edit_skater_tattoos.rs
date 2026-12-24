//! Tattoo galleries and the native Edit Skater transaction for an individual slot.
use std::time::{Duration, Instant};

use super::{
    CharacterCustomizations, EditSkaterAction, EditSkaterEffects, EditSkaterFrontend,
    EditSkaterInput, EditSkaterMenu as Menu, EditSkaterOption as Row, EditSkaterRow, FeSoundRequest,
    RecordResult, STAMP_ZONE, StampChoice, word,
};
use crate::ui::edit_skater::TattooPreviewCamera;
use crate::unlimited_tattoos::{self as tattoos, Design, placement::Drag};

#[derive(Default)]
pub(super) struct Editor {
    pub(super) zone: u8,
    camera: Option<TattooPreviewCamera>,
    source: usize,
    designs: Vec<tattoos::Choice>,
    adjustment: Option<Adjustment>,
}

struct Adjustment {
    worn: Design,
    drag: Drag,
    input_at: Instant,
    rendered_at: Instant,
    patches: Vec<tattoos::LivePatch>,
}

impl EditSkaterFrontend {
    pub(super) fn refresh_body_mods(&mut self) {
        let mut rows = Menu::BackAlleyPete.initial_options().to_vec();
        rows.retain(|row| *row != Row::FacialHair || self.record.data.is_male);
        if !self.record.data.is_male && self.female_model_available {
            rows.insert(1, Row::FemaleModel);
        }
        self.controller.skate3_hair = !self.skate3_female()
            && self.db.skate3_parts_in_slot(2).any(|part| crate::skate3::fits_skate2_head(&self.db, part));
        rows.push(Row::FaceDetails);
        if tattoos::installed() {
            rows.push(Row::Tattoos);
        }
        if self.beta_wardrobe.available() {
            rows.push(Row::Piercings);
        }
        self.controller.set_options(rows);
    }

    pub(super) fn tattoo_camera(&self) -> Option<TattooPreviewCamera> {
        match self.controller.menu() {
            Menu::TattooSources | Menu::TattooThumbnails | Menu::TattooAdjust => self.tattoos.camera,
            _ => None,
        }
    }

    pub(super) fn enter_tattoo_region(&mut self, row: usize, effects: &mut EditSkaterEffects) -> RecordResult<()> {
        self.tattoos.camera = match row {
            2 | 3 => Some(TattooPreviewCamera::Legs),
            6 => Some(TattooPreviewCamera::Face),
            7 => Some(TattooPreviewCamera::Neck),
            8..=11 => Some(TattooPreviewCamera::Hands),
            _ => None,
        };
        if let Some(&key) = self.stamp_zones.get(row) {
            let instance = self.vault.instance(STAMP_ZONE, key);
            self.stamp_zone = Some(key);
            self.tattoos.zone = u8::try_from(word(&instance, 28)?)?;
            self.camera = word_camera(&instance, self.tattoos.zone)?;
        } else {
            let index = row.checked_sub(self.stamp_zones.len()).ok_or("missing tattoo region")?;
            self.tattoos.zone = u8::try_from(tattoos::NATIVE_ZONES + index)?;
            self.camera = match index {
                0 => 0x613e_62f9_184d_d337,
                1 => 0x3d35_b410_f999_f142,
                _ => 0x1b01_2076_1b96_12cb,
            };
        }
        let worn_source = self.selected_tattoo_artwork()?.and_then(|artwork| {
            (0..tattoos::SOURCES.len()).find(|&source| {
                tattoos::gallery(&self.db, &self.graphics, source).iter().any(|design| design.artwork == artwork)
            })
        });
        let next = self.controller.push(Menu::TattooSources);
        self.action(next, effects)?;
        self.controller.select_dynamic_row(worn_source.unwrap_or(0));
        Ok(())
    }

    pub(super) fn tattoo_sources_view() -> Vec<EditSkaterRow> {
        tattoos::SOURCES.into_iter().map(|title| EditSkaterRow {
            title: title.into(), kind: "list".into(), ..Default::default()
        }).collect()
    }

    fn selected_tattoo_artwork(&self) -> RecordResult<Option<u64>> {
        let custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
        Ok(tattoos::worn_logo(&custom, self.tattoos.zone).map(|design| design.artwork).or_else(|| {
            custom.embedded.iter().find(|&&[zone, cell]| zone == self.tattoos.zone && cell < 8)
                .map(|cell| tattoos::STOCK_BASE + u64::from(cell[1]))
        }))
    }

    pub(super) fn load_tattoo_designs(&mut self) -> RecordResult<()> {
        let designs = tattoos::gallery(&self.db, &self.graphics, self.tattoos.source);
        let artwork = self.selected_tattoo_artwork()?;
        let selection = artwork.and_then(|id| designs.iter().position(|design| design.artwork == id))
            .map_or(0, |index| index + 1);
        self.stamps.clear();
        self.stamps.push(None);
        self.stamps.extend(designs.iter().map(|design| Some(StampChoice {
            index: None,
            path: String::new(),
            description: tattoos::SOURCES[self.tattoos.source].into(),
            material: 0,
            thumbnail: design.thumbnail.clone(),
        })));
        self.tattoos.designs = designs;
        self.controller.set_part_count(self.stamps.len(), Some(selection));
        Ok(())
    }

    pub(super) fn choose_tattoo_source(&mut self, source: usize, effects: &mut EditSkaterEffects) -> RecordResult<()> {
        self.tattoos.source = source;
        let next = self.controller.push(Menu::TattooThumbnails);
        self.action(next, effects)
    }

    pub(super) fn choose_tattoo(&mut self, row: usize, effects: &mut EditSkaterEffects) -> RecordResult<()> {
        let mut custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
        let placement = tattoos::worn_logo(&custom, self.tattoos.zone).map_or_else(Default::default, |design| design.placement);
        let design = row.checked_sub(1).and_then(|index| self.tattoos.designs.get(index))
            .map(|choice| Design { artwork: choice.artwork, placement });
        tattoos::set_design(&mut custom, self.tattoos.zone, design);
        self.record.replace_customizations(&custom.encode()?)?;
        effects.recipe_changed = true;
        if let Some(worn) = design {
            let now = Instant::now();
            self.tattoos.adjustment = Some(Adjustment {
                worn, drag: Drag::new(placement), input_at: now, rendered_at: now, patches: Vec::new(),
            });
            let next = self.controller.push(Menu::TattooAdjust);
            self.action(next, effects)?;
        }
        Ok(())
    }

    pub(crate) fn active_tattoo_adjustment(&self) -> Option<u8> {
        (self.controller.menu() == Menu::TattooAdjust).then_some(self.tattoos.zone)
    }

    pub(crate) fn cache_tattoo_adjustment(&mut self, patches: Vec<tattoos::LivePatch>) {
        if let Some(adjustment) = self.tattoos.adjustment.as_mut() {
            adjustment.patches = patches;
        }
    }

    pub(super) fn tattoo_gallery_title(&self) -> &str {
        match self.controller.menu() {
            Menu::TattooSources => if self.tattoos.zone>=tattoos::LAYER {"#Tattoos / Layer 2"}else{"#Tattoos / Layer 1"},
            Menu::TattooThumbnails => tattoos::SOURCES[self.tattoos.source],
            _ => self.controller.menu().title(),
        }
    }

    pub(super) fn adjust_tattoo(&mut self, input: EditSkaterInput, effects: &mut EditSkaterEffects) -> RecordResult<()> {
        if !self.controller.visible || self.controller.busy {
            return Ok(());
        }
        let Some(mut adjust) = self.tattoos.adjustment.take() else { return Ok(()) };
        let now = Instant::now();
        let steps = 60.0 * now.duration_since(adjust.input_at).as_secs_f32().min(0.05);
        adjust.input_at = now;
        let finish = input.select || input.start;
        let placement = if input.option {
            let placement = Default::default();
            adjust.drag = Drag::new(placement);
            placement
        } else {
            let angle = i32::from(input.bumpers[0]) - i32::from(input.bumpers[1]);
            let aspect = adjust.patches.first().map_or(1.0, tattoos::LivePatch::aspect);
            let [x, y] = input.right_stick;
            let mut p=adjust.drag.step([x, y, input.left_stick_y], angle, aspect, steps);
            let prev=adjust.worn.placement;
            p.ink=(prev.ink+i16::from(input.dpad[3])-i16::from(input.dpad[2])).rem_euclid(6);
            p.mirror=prev.mirror^input.misc;
            p.opacity=prev.opacity;
            if now.duration_since(adjust.rendered_at)>=Duration::from_millis(32){
                p.opacity=(p.opacity+((input.triggers[1]-input.triggers[0])*3.).round() as i16).clamp(0,100);
            }
            p
        };
        if placement != adjust.worn.placement
            && (input.misc || input.dpad.contains(&true) || input.option || finish || input.back || now.duration_since(adjust.rendered_at) >= Duration::from_millis(16))
        {
            adjust.worn.placement = placement;
            adjust.rendered_at = now;
            let mut custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
            tattoos::set_design(&mut custom, self.tattoos.zone, Some(adjust.worn));
            self.record.replace_customizations(&custom.encode()?)?;
            // No drawable surface (e.g. hidden by a custom head) cannot be
            // repaired by rebuilding the same recipe on every stick tick.
            if !finish && !input.back && !adjust.patches.is_empty() {
                effects.decal_updates = adjust.patches.iter().map(|patch| patch.update(placement)).collect();
            }
        }
        // Return to the ordinary compositing order and make the last saved pose
        // visible after leaving the active preview.
        effects.recipe_changed |= finish || input.back;
        if finish {
            self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_A_BUTTON"));
            let next = self.controller.finish_tattoo();
            self.action(next, effects)?;
        } else if input.back {
            let actions = self.controller.update(EditSkaterInput { back: true, ..Default::default() });
            self.sounds.extend(self.controller.take_sounds().into_iter().map(FeSoundRequest::Play));
            for action in actions {
                self.action(action, effects)?;
            }
        } else {
            self.tattoos.adjustment = Some(adjust);
        }
        Ok(())
    }
}

fn word_camera(instance: &crate::attribute_runtime::AttributeRuntimeInstance, zone: u8) -> RecordResult<u64> {
    if zone == 2 {
        Ok(0x1cdb_c33d_837b_77bf)
    } else {
        super::qword(instance, 0)
    }
}
