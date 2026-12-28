//! Unlimited body jewelry. A site and its controls share the same list.
use super::*;
use EditSkaterOption as O;
use beta_piercings::{Finish as Metal, Gauge, GaugeEar, SLOT};

fn shape(model: &str) -> &'static str {
    match model.rsplit('_').next().unwrap_or_default() {
        "plug" => "#Plug",
        "horshoe" | "horseshoe" => "#Horseshoe",
        "ring" => "#Ring",
        "pincher" => "#Pincher",
        "hoop" => "#Hoop",
        "studs" => "#Studs",
        _ => "#Stud",
    }
}

impl EditSkaterFrontend {
    pub(super) fn adjust_skull(&mut self, axis: usize, delta: f32) -> RecordResult<(bool, bool)> {
        let mut custom = self.jewelry_custom()?;
        let (mut axes, _) = Finish::HeadShape.read(&custom.colours, custom.is_male);
        let old = axes[axis];
        let next = (old + delta).clamp(0., 1.);
        if next != old {
            axes[axis] = next;
            Finish::HeadShape.write(&mut custom, axes, 1);
            self.record.replace_customizations(&custom.encode()?)?;
        }
        Ok((next != old, next == 0. || next == 1.))
    }

    pub(super) fn adjust_ear_angle(&mut self, delta: f32) -> RecordResult<(bool, bool)> {
        let mut custom = self.jewelry_custom()?;
        let current = Finish::EarAngle.read(&custom.colours, custom.is_male).0[0];
        let next = (current + delta).clamp(0., 1.);
        if next != current {
            Finish::EarAngle.write(&mut custom, [next, 0., 0.], 1);
            self.record.replace_customizations(&custom.encode()?)?;
        }
        Ok((next != current, next == 0. || next == 1.))
    }

    fn jewelry_site(&self) -> RecordResult<Placement> {
        self.controller
            .category
            .and_then(Placement::from_option)
            .ok_or_else(|| "Missing jewelry site".into())
    }

    pub(super) fn jewelry_custom(&self) -> RecordResult<CharacterCustomizations> {
        Ok(CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0)
    }

    fn edit_jewelry(
        &mut self,
        change: impl FnOnce(&mut skate2_formats::recipe::customizations::Colour),
    ) -> RecordResult<bool> {
        let site = self.jewelry_site()?;
        let mut custom = self.jewelry_custom()?;
        let key = site.key(custom.is_male);
        if !custom.colours.iter().any(|c| c.key == key) {
            let worn = site.installed(&self.db, &self.record)?;
            if worn == CacPartId::invalid() {
                return Ok(false);
            }
            site.apply(&self.db, &mut self.record, Some(worn))?;
            custom = self.jewelry_custom()?;
        }
        let marker = custom
            .colours
            .iter_mut()
            .find(|c| c.key == key)
            .ok_or("Missing jewelry")?;
        let before = marker.clone();
        if marker.base_rgb_bits[1] == 0 {
            if GaugeEar::adjustment(marker.model_id).is_none() {
                marker.base_rgb_bits[0] = 0.5_f32.to_bits();
            }
            Metal::default().write(marker);
        }
        change(marker);
        if *marker == before {
            return Ok(false);
        }
        self.record.replace_customizations(&custom.encode()?)?;
        Ok(true)
    }

    pub(super) fn jewelry_finish(&self) -> RecordResult<Metal> {
        let site = self.jewelry_site()?;
        let custom = self.jewelry_custom()?;
        Ok(custom
            .colours
            .iter()
            .find(|c| c.key == site.key(custom.is_male))
            .map(Metal::read)
            .unwrap_or_default())
    }

    pub(super) fn set_jewelry_rgb(&mut self, rgb: [f32; 3]) -> RecordResult<()> {
        self.edit_jewelry(|c| Metal { rgb, material: 3 }.write(c))?;
        Ok(())
    }

    pub(super) fn resize_jewelry(
        &mut self,
        delta: f32,
        toggle: bool,
    ) -> RecordResult<(bool, bool)> {
        let mut limit = false;
        let changed = self.edit_jewelry(|marker| {
            let mut gauge = Gauge::from_marker(marker);
            limit = gauge.adjust(marker.model_id, delta);
            marker.base_rgb_bits[0] = gauge.stretch.to_bits();
            if toggle {
                marker.highlight_rgb_bits[0] = u32::from(!gauge.tunnel);
            }
        })?;
        Ok((changed, limit))
    }

    pub(super) fn adjust_jewelry(&mut self, o: O, forward: bool) -> RecordResult<bool> {
        match o {
            O::JewelryMaterial => {
                return self.edit_jewelry(|marker| {
                    let mut finish = Metal::read(marker);
                    finish.material = (finish.material + if forward { 1 } else { 3 }) % 4;
                    finish.write(marker);
                });
            }
            O::JewelryColor => return Ok(false),
            O::GaugeStyle => return Ok(self.resize_jewelry(0., true)?.0),
            O::GaugeSize => {
                return Ok(self
                    .resize_jewelry(if forward { 0.05 } else { -0.05 }, false)?
                    .0);
            }
            _ => {}
        }
        let site = Placement::from_option(o).ok_or("Unknown jewelry site")?;
        let gender = if self.record.data.is_male {
            "male"
        } else {
            "female"
        };
        let worn = site.installed(&self.db, &self.record)?;
        let mut choices = Vec::new();
        for part in self.db.parts_in_slot(SLOT) {
            if self
                .beta_wardrobe
                .display(part)
                .is_some_and(|entry| entry.selectable)
                && Placement::authored(&self.db, part) == Some(site)
                && self.db.attribute(part, 15)? == gender
            {
                let id = CacPartId {
                    model: part.model_id,
                    material: part.material_id,
                };
                let order = match shape(self.db.attribute(part, 38)?) {
                    "#Plug" => 0,
                    "#Horseshoe" => 1,
                    "#Hoop" | "#Ring" => 3,
                    "#Pincher" => 4,
                    _ => 2,
                };
                choices.push((order, id));
            }
        }
        // Multiple authored finishes of a shape share one hardware row.
        choices.sort_by_key(|(order, id)| (*order, *id != worn));
        choices.dedup_by_key(|(order, _)| *order);
        let len = choices.len() + 1;
        let current = choices
            .iter()
            .position(|(_, id)| *id == worn)
            .map_or(0, |i| i + 1);
        let next = (current + if forward { 1 } else { len - 1 }) % len;
        let choice = next.checked_sub(1).map(|i| choices[i].1);
        site.apply(&self.db, &mut self.record, choice)?;
        self.preview = None;
        Ok(true)
    }

    pub(super) fn refresh_jewelry(&mut self) -> RecordResult<()> {
        let Some(selected) = self.controller.selected_option() else {
            return Ok(());
        };
        if Placement::from_option(selected).is_some() {
            self.controller.category = Some(selected);
        }
        let site = self.jewelry_site()?;
        let mut rows = Vec::new();
        for &option in self.controller.menu().initial_options() {
            rows.push(option);
            if Some(option) != self.controller.category {
                continue;
            }
            let id = site.installed(&self.db, &self.record)?;
            if id == CacPartId::invalid() {
                continue;
            }
            // Upgrade old single-slot saves only on the first actual edit.
            rows.push(O::JewelryMaterial);
            if self.jewelry_finish()?.material == 3 {
                rows.push(O::JewelryColor);
            }
            rows.push(O::GaugeSize);
            if GaugeEar::from_model(id.model).is_some() {
                rows.push(O::GaugeStyle);
            }
        }
        self.controller.set_options(rows);
        self.controller.select_option(selected);
        Ok(())
    }

    pub(super) fn jewelry_row(
        &self,
        o: O,
        row: &mut EditSkaterRow,
        custom: &CharacterCustomizations,
    ) -> RecordResult<()> {
        row.kind = "selector".into();
        if let Some(site) = Placement::from_option(o) {
            let id = site
                .saved(&self.db, custom)
                .unwrap_or(self.record.installed_parts[usize::from(SLOT)]);
            let part = self
                .db
                .find(SLOT, id.model, id.material)
                .filter(|p| Placement::authored(&self.db, p) == Some(site));
            row.subtitle = match part {
                Some(p) => shape(self.db.attribute(p, 38)?),
                None => "#None",
            }
            .into();
            return Ok(());
        }
        let key = self.jewelry_site()?.key(custom.is_male);
        let marker = custom.colours.iter().find(|c| c.key == key);
        let finish = marker.map(Metal::read).unwrap_or_default();
        let gauge = marker.map(Gauge::from_marker).unwrap_or_default();
        match o {
            O::JewelryMaterial => row.subtitle = Metal::NAMES[finish.material].into(),
            O::JewelryColor => {
                let [r, g, b] = finish.rgb.map(|v| (v * 255.).round() as u8);
                row.subtitle = format!("#{r:02X}{g:02X}{b:02X}");
            }
            O::GaugeStyle => row.subtitle = if gauge.tunnel { "#Tunnel" } else { "#Plug" }.into(),
            O::GaugeSize => {
                row.kind = "morph".into();
                if marker.is_some_and(|m| GaugeEar::from_model(m.model_id).is_some()) {
                    row.title = format!("#Size ({:.1} mm)", 9.1 * (1. + 1.65 * gauge.stretch));
                }
                row.value = if marker.is_some_and(|c| {
                    c.base_rgb_bits[1] == 0 && GaugeEar::adjustment(c.model_id).is_none()
                }) {
                    50
                } else {
                    gauge.slider(marker.map_or(0, |m| m.model_id))
                };
            }
            _ => {}
        }
        Ok(())
    }
}
