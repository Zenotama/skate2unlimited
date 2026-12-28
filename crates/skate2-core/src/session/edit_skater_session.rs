//! Host ownership of the native CAC frontend/recipe/profile transaction.
//! Simulation remains paused; preview records never replace saved choices.
use crate::{
    attribute_runtime::AttributeRuntimeVault, edit_skater_character::EditSkaterCharacter,
    edit_skater_frontend::EditSkaterFrontend, edit_skater_profile::EditSkaterProfileStore,
    edit_skater_record, input_cvar_runtime::InputCvarReferences, ui::edit_skater::*,
};
use skate2_formats::{
    cac_parts::CacPartDb, mount::MountSet, recipe::CharacterCustomizations,
    skater_profile::CacRecord,
};
use std::{sync::Arc, time::Instant};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
/// What a record wears: its assembled parts and its customizations.
type Worn = ([skate2_formats::skater_profile::CacPartId; 26], CharacterCustomizations);

use crate::mounted_character_scene::PreviewCache;
#[path = "client_preview.rs"]
mod compare;
type PreviewJob = std::thread::JoinHandle<(Worn, PreviewCache, std::result::Result<EditSkaterCharacter,String>)>;

// A player owns one mounted catalogue. Live DLC swaps may replace a
// single archive without changing the number of archives or their paths.
#[derive(Clone)]
pub(crate) struct WardrobeSources {
    archives: Vec<std::sync::Weak<skate2_formats::mount::MountedBig>>,
    linked: Option<std::sync::Weak<crate::skate3::Skate3Data>>,
}

impl WardrobeSources {
    pub(crate) fn capture(mounts: &MountSet) -> Self {
        Self {
            archives: mounts.dlc_archives().iter().map(Arc::downgrade).collect(),
            linked: crate::skate3::linked().as_ref().map(Arc::downgrade),
        }
    }

    pub(crate) fn matches(&self, mounts: &MountSet) -> bool {
        let current = mounts.dlc_archives();
        self.archives.len() == current.len()
            && self.archives.iter().zip(&current).all(|(old, new)| old.as_ptr() == Arc::as_ptr(new))
            && self.linked.as_ref().map(std::sync::Weak::as_ptr)
                == crate::skate3::linked().as_ref().map(Arc::as_ptr)
    }
}

#[derive(Clone)]
pub(crate) struct Catalog {
    sources: WardrobeSources,
    db: Arc<CacPartDb>,
    beta: crate::beta_wardrobe::Wardrobe,
    skate3: bool,
}

pub(crate) struct EditSkaterSession {
    pub(crate) comparison: Option<compare::Preview>,
    cache: PreviewCache,
    job: Option<PreviewJob>,
    requested: Option<Worn>,
    pub frontend: EditSkaterFrontend,
    pub character: EditSkaterCharacter,
    pub store: EditSkaterProfileStore,
    db: Arc<CacPartDb>,
    vault: Arc<AttributeRuntimeVault>,
    cvars: InputCvarReferences,
    pub finishing: bool,
    /// `FrontEndState_CaC::mIsOriginallyMale`, `IsCurrentGenderMale` at `InitiateStartup`.
    pub(crate) originally_male: bool,
    pub(crate) original_deck: skate2_formats::skater_profile::CacPartId,
    pub(crate) saved_body_scales: crate::body_scale::Preferences,
    hierarchies: [Option<skate2_formats::andale::AndaleHierarchy>; 2],
    elapsed_millisecond_fraction:f64,
    pub(crate) turn_angle: f32,
    turn_scope: Vec<EditSkaterMenu>,
    last_turn_update: Option<Instant>,
    /// What `character` was built wearing.
    worn: Worn,
}
impl EditSkaterSession {
    // Clothing metadata is immutable until a mount changes. Prices,
    // ownership, graphics and the active mod choices still refresh on open.
    fn catalog<'a>(mounts: &MountSet, cache: &'a mut Option<Catalog>) -> Result<&'a Catalog> {
        if cache.as_ref().is_some_and(|catalog| catalog.sources.matches(mounts)) {
            return Ok(cache.as_ref().expect("matching catalogue"));
        }
        let sources = WardrobeSources::capture(mounts);
        let (db, beta_wardrobe) = crate::beta_wardrobe::clothing_catalog(mounts)?;
        // PC port: a linked Skate 3 data folder's clothing joins Slappy's (`crate::skate3`).
        let skate3_data = crate::skate3::linked();
        let skate3 = skate3_data.as_ref().and_then(|data| data.clothing_for(&db));
        let skate3_merchandise = skate3.is_some();
        let mut db = skate3.unwrap_or(db);
        crate::underwear::add_catalog_item(&mut db)?;
        crate::npc_accessories::add_catalog_items(mounts, &mut db)?;
        Ok(cache.insert(Catalog {
            sources,
            db: Arc::new(db),
            beta: beta_wardrobe,
            skate3: skate3_merchandise,
        }))
    }

    // The saved recipe is a snapshot of the switches at the last editor exit.
    // Recompose just the local outfit on spawn. Never rewrite the closet or
    // interpret another player's recipe with this machine's switches.
    pub(crate) fn refresh_outfit(
        record: &CacRecord,
        mounts: &MountSet,
        cache: &mut Option<Catalog>,
        vault: &Arc<AttributeRuntimeVault>,
        cvars: &InputCvarReferences,
    ) -> Result<Option<CacRecord>> {
        let top = record.installed_parts[23];
        if top == skate2_formats::skater_profile::CacPartId::invalid() {
            return Ok(None);
        }
        let custom = CharacterCustomizations::parse_prefix(record.customizations_bytes()?)?.0;
        let fit = crate::appearance_finish::Finish::ShirtFit.read(&custom.colours, custom.is_male).1;
        let db = Self::catalog(mounts, cache)?.db.as_ref();
        let Some(part) = db.find(23, top.model, top.material) else { return Ok(None) };
        if fit == 0 && !crate::hoodie::is_hoodie(db, part)
            && !crate::hoodie::has_fitted_lining(db, part)
        {
            return Ok(None);
        }
        Self::prepare_gameplay_record(record.clone(), db, vault, cvars).map(Some)
    }

    /// `FrontEndState_CaC::OnEnter` (`0x82659a08`): the new career's skater starts from
    /// `CACRecord::Init`, any other from the profile's record; the editor reads `cash` and the
    /// clothing unlocks. All gesture choices are available as a PC QoL exception.
    pub fn open(
        mounts: &MountSet,
        cache: &mut Option<Catalog>,
        vault: Arc<AttributeRuntimeVault>,
        cvars: InputCvarReferences,
        cash: i32,
        unlocked: &impl Fn(u32, &str) -> bool,
        new_unlock: &impl Fn(u32, &str) -> bool,
        new_career: bool,
    ) -> Result<Self> {
        let catalog = Self::catalog(mounts, cache)?;
        let db = Arc::clone(&catalog.db);
        let beta_wardrobe = catalog.beta.clone();
        let skate3_merchandise = catalog.skate3;
        edit_skater_record::log_limbs(&db);
        let store = EditSkaterProfileStore::open(EditSkaterProfileStore::default_path()?)?;
        let record = match store.load_record()? {
            Some(record) if !new_career => record,
            _ => edit_skater_record::fresh_record(&db, &vault, true)?,
        };
        let shop = crate::edit_skater_shop::EditSkaterShop::new(&db, cash, unlocked, new_unlock)?;
        let mut frontend = EditSkaterFrontend::new(
            Arc::clone(&db),
            Arc::clone(&vault),
            record,
            EditSkaterPolicy {
                unlock_all_clothing: false,
            },
            shop,
            new_career,
        )?;
        let saved_body_scales = crate::body_scale::Preferences::load();
        frontend.body_scales = saved_body_scales;
        frontend.restore_female_model_settings(store.load_other_female_outfit()?)?;
        frontend.set_beta_wardrobe(beta_wardrobe);
        frontend.controller.skate2_npc_merchandise = db.parts.iter()
            .any(|part| !crate::npc_accessories::is_skate3(part.model_id) && crate::npc_accessories::label(part.model_id).is_some());
        frontend.graphics = store.load_graphics()?;
        frontend.controller.skate3_merchandise = skate3_merchandise;
        frontend.controller.skate3_beta_merchandise = skate3_merchandise
            && crate::skate3::linked().is_some_and(|data| data.has_beta_wardrobe());
        // PC port: Skate 3's emo hair joined too, so Back Alley Pete's Hair asks which game's.
        frontend.controller.skate3_hair = !frontend.skate3_female()
            && db.skate3_parts_in_slot(2).any(|part| crate::skate3::fits_skate2_head(&db, part));
        // Only the Skate 3 catalog requires a linked game.
        frontend.controller.skate3_gestures = crate::skate3::linked().is_some();
        frontend.set_gesture_settings(store.load_gesture_settings()?)?;
        frontend.set_skate3_style(store.load_skate3_style()?)?;
        let original_deck = frontend.preview_record().installed_parts[11];
        let originally_male = frontend.preview_record().data.is_male;
        let worn = Self::worn(&db, &vault, &cvars, frontend.preview_record_mut())?;
        let mut hierarchies = std::array::from_fn(|_| None);
        let hierarchy = Self::cached_hierarchy(
            mounts,
            &mut hierarchies,
            frontend.preview_record().data.is_male,
        )?;
        let mut cache = PreviewCache::default();
        let character = crate::custom_graphics::with_preview_slots(&frontend.graphics, || {
            Self::build_character(mounts, &db, &vault, &cvars, worn.clone(), hierarchy, None, Some(&mut cache))
        })?;
        Ok(Self {
            comparison: None,
            cache, job: None, requested: None,
            frontend,
            character,
            store,
            db,
            vault,
            cvars,
            finishing: false,
            originally_male,
            original_deck,
            saved_body_scales,
            hierarchies,
            elapsed_millisecond_fraction:0.,
            turn_angle: 0.0,
            turn_scope: Vec::new(),
            last_turn_update: None,
            worn,
        })
    }
    /// What `record` wears: its parts as `assemble_parts` corrects them (binding its colours to
    /// them) and its customizations.
    fn worn(
        db: &CacPartDb,
        vault: &Arc<AttributeRuntimeVault>,
        cvars: &InputCvarReferences,
        record: &mut CacRecord,
    ) -> Result<Worn> {
        let parts = edit_skater_record::assemble_parts(
            record,
            db,
            vault,
            false,
            cvars.try_cas_correct_rostral().map_err(|e| e.to_string())?,
        )?;
        let parts = crate::edit_skater_character::wearable_parts(db, parts, record.data.is_male);
        let custom = CharacterCustomizations::parse_prefix(record.customizations_bytes()?)?.0;
        Ok((parts, custom))
    }
    fn build_character(
        mounts: &MountSet,
        db: &CacPartDb,
        vault: &Arc<AttributeRuntimeVault>,
        cvars: &InputCvarReferences,
        (parts, custom): Worn,
        hierarchy: &skate2_formats::andale::AndaleHierarchy,
        active_tattoo: Option<u8>,
        cache: Option<&mut PreviewCache>,
    ) -> Result<EditSkaterCharacter> {
        let recipe = crate::edit_skater_character::compose_recipe(db, &parts, custom)?;
        EditSkaterCharacter::load(mounts, recipe, hierarchy, Arc::clone(vault), cvars.clone(), active_tattoo, cache)
    }
    /// PC port: whether `now` differs from `then` in its colours alone, which the built skater's
    /// materials take without loading it again (`set_colours`).
    fn colours_alone(then: &Worn, now: &Worn) -> bool {
        let markings = |custom: &CharacterCustomizations| -> Vec<_> {
            custom.colours.iter().filter(|c| crate::beta_piercings::is_marker(c) || crate::hoodie::is_shirt_note(c)
                || crate::pants_fit::is_cuff_marker(c) || crate::belts::is_marker(c))
                .cloned().map(|mut colour| {
                    if crate::beta_piercings::is_marker(&colour) && crate::beta_piercings::GaugeEar::adjustment(colour.model_id).is_some() {
                        colour.base_rgb_bits = [0; 3];
                        colour.highlight_rgb_bits = [0; 3];
                    }
                    colour
                }).collect()
        };
        then.0 == now.0
            && markings(&then.1) == markings(&now.1)
            && crate::custom_graphics::print_steps(&then.1) == crate::custom_graphics::print_steps(&now.1)
            && CharacterCustomizations { colour_capacity: now.1.colour_capacity, colours: now.1.colours.clone(), ..then.1.clone() } == now.1
    }
    // Cache each rig's bones and parents for skinning and body proportions.
    fn cached_hierarchy<'a>(
        mounts: &MountSet,
        cache: &'a mut [Option<skate2_formats::andale::AndaleHierarchy>; 2],
        male: bool,
    ) -> Result<&'a skate2_formats::andale::AndaleHierarchy> {
        let entry = &mut cache[usize::from(!male)];
        if entry.is_none() {
            let path = if male {
                "data/anim/cac_edit_male.abin"
            } else {
                "data/anim/cac_edit_female.abin"
            };
            let bytes = mounts.read_path(path)?;
            let database = skate2_formats::andale::AndaleDatabase::parse(&bytes)?;
            *entry = Some(database.hierarchy);
        }
        Ok(entry.as_ref().expect("CAC hierarchy populated"))
    }
    pub fn update(
        &mut self,
        mounts: &Arc<MountSet>,
        input: EditSkaterInput,
        elapsed_seconds: f32,
    ) -> Result<()> {
        if self.finishing {
            return Ok(());
        }
        self.elapsed_millisecond_fraction+=f64::from(elapsed_seconds)*1000.;
        let elapsed_ms=self.elapsed_millisecond_fraction.floor() as u32;
        self.elapsed_millisecond_fraction-=f64::from(elapsed_ms);
        let adjusting = self.frontend.controller.menu() == EditSkaterMenu::GraphicAdjust;
        if self.comparison.is_some() {
            self.update_comparison(mounts, input, elapsed_seconds);
            return Ok(());
        }
        let effects = self.frontend.update(
            input,
            elapsed_ms,
            self.cvars
                .try_cas_preview_delay()
                .map_err(|e| e.to_string())? as u32,
        )?;
        if effects.compare {
            self.comparison = Some(compare::Preview::default());
            return Ok(());
        }
        if let Some(slot) = self.frontend.graphic_delete.take() {
            self.receive_graphic(mounts, slot, None);
        }
        // Use the original trigger turn except when the triggers edit opacity.
        let now = Instant::now();
        let turn_seconds = self.last_turn_update.replace(now)
            .map_or(0.0, |last| now.duration_since(last).as_secs_f32().min(0.05));
        let scope = self.frontend.controller.turn_scope();
        if !self.frontend.controller.visible || self.turn_scope != scope {
            self.turn_scope.clear();
            self.turn_scope.extend_from_slice(scope);
            self.turn_angle = 0.0;
        }
        let menu = self.frontend.controller.menu();
        if !matches!(menu, EditSkaterMenu::GraphicAdjust | EditSkaterMenu::TattooAdjust)
            && self.frontend.colour_picker_view().is_none() && !self.frontend.controller.busy
        {
            let axis = input.triggers[1] - input.triggers[0];
            let strength = ((axis.abs() - 0.22) / 0.78).clamp(0., 1.);
            if axis.is_finite() && strength > 0. {
                self.turn_angle = (self.turn_angle + axis.signum() * strength * 2.7 * turn_seconds)
                    % std::f32::consts::TAU;
            }
        }
        // Live edits upload a still preview. Rebind the final animated composition
        // once on exit even when the last preview already matched its placement.
        let resume = adjusting && menu != EditSkaterMenu::GraphicAdjust
            && self.frontend.graphics.iter().flatten().any(|image| image.gif.is_some());
        if effects.recipe_changed || resume {
            let underwear = self.frontend.controller.menu() == crate::ui::edit_skater::EditSkaterMenu::Underwear;
            let worn = if underwear || (self.frontend.controller.menu().is_tattoo_menu() && crate::unlimited_tattoos::installed()) {
                let mut preview = self.frontend.preview_record().clone();
                crate::unlimited_tattoos::preview_parts(&self.db, preview.data.is_male, &mut preview.installed_parts);
                if underwear {
                    preview.installed_parts[crate::pants_fit::PANTS] = crate::underwear::underwear_part();
                }
                Self::worn(&self.db, &self.vault, &self.cvars, &mut preview)?
            } else {
                Self::worn(&self.db, &self.vault, &self.cvars, self.frontend.preview_record_mut())?
            };
            // PC port: new colours alone (a colour row's, the colour picker's while its sticks move)
            // go on the built skater's materials. Building it again for each would take its
            // scene's every model and texture from the archives each frame.
            let active_tattoo = self.frontend.active_tattoo_adjustment();
            self.requested = None;
            if !resume && active_tattoo == self.character.active_tattoo && Self::colours_alone(&self.worn, &worn) {
                self.apply_colours(worn);
            } else if resume || active_tattoo.is_some() || self.frontend.controller.menu() == EditSkaterMenu::GraphicAdjust
                || worn.1.is_male != self.worn.1.is_male
            {
                // Direct decal editing requires its target texture on this very frame.
                let hierarchy = Self::cached_hierarchy(mounts, &mut self.hierarchies, worn.1.is_male)?;
                self.character = Self::build_character(mounts, &self.db, &self.vault, &self.cvars, worn.clone(), hierarchy, active_tattoo, Some(&mut self.cache))?;
                self.frontend.cache_tattoo_adjustment(std::mem::take(&mut self.character.tattoo_patches));
                self.worn = worn;
            } else {
                self.requested = Some(worn);
            }
            if self.requested.is_none() {
                self.frontend.cache_graphic_adjustment(mounts, &self.character.recipe);
            }
        } else {
            if effects.face_morph_changed {
                let custom = CharacterCustomizations::parse_prefix(self.frontend.record.customizations_bytes()?)?.0;
                self.character.set_preview_morph_weights(&custom.morph_bits)?;
                if let Some(target) = self.requested.as_mut() {
                    target.1.morph_bits.clone_from(&custom.morph_bits);
                }
                self.worn.1.morph_bits = custom.morph_bits;
            }
            if !effects.decal_updates.is_empty() {
                self.worn.1 = CharacterCustomizations::parse_prefix(self.frontend.record.customizations_bytes()?)?.0;
                self.character.decal_updates = effects.decal_updates;
            }
        }
        self.poll_preview(mounts)?;
        self.finishing = effects.finish;
        Ok(())
    }
    fn apply_colours(&mut self, worn: Worn) {
        let mut colours = worn.1.colours.iter().filter(|c| !crate::hoodie::is_shirt_note(c)).cloned().collect();
        // Even the asynchronous preview completion reapplies the raw saved colours.
        crate::edit_skater_character::filter_outer_fit(&self.db,worn.0[23],&mut colours);
        self.character.materials.set_colours(colours);
        self.worn = worn;
    }

    // One decode at a time. The newest hover replaces the queued one, and
    // stale results can never take over after Back, Undo or another selection.
    fn poll_preview(&mut self, mounts: &Arc<MountSet>) -> Result<()> {
        if self.job.as_ref().is_some_and(|job| job.is_finished()) {
            let (built, cache, character) = self.job.take().unwrap().join().map_err(|_| "editor preview worker panicked")?;
            self.cache = cache;
            if self.requested.as_ref().is_some_and(|target| Self::colours_alone(&built, target)) {
                self.character = character?;
                let target = self.requested.take().unwrap();
                self.apply_colours(target);
                self.frontend.cache_graphic_adjustment(mounts, &self.character.recipe);
            }
        }
        if self.job.is_none() && let Some(target) = self.requested.clone() {
            let hierarchy = Self::cached_hierarchy(mounts, &mut self.hierarchies, target.1.is_male)?.clone();
            let (mounts, db, vault, cvars) = (Arc::clone(mounts), Arc::clone(&self.db), Arc::clone(&self.vault), self.cvars.clone());
            let mut cache = std::mem::take(&mut self.cache);
            self.job = Some(std::thread::Builder::new().name("wardrobe-preview".into()).stack_size(8 << 20).spawn(move || {
                let result = Self::build_character(&mounts, &db, &vault, &cvars, target.clone(), &hierarchy, None, Some(&mut cache))
                    .map_err(|e| e.to_string());
                (target, cache, result)
            })?);
        }
        Ok(())
    }

    pub(crate) fn receive_graphic(&mut self, mounts: &MountSet, slot: usize, image: Option<&crate::custom_graphics::Image>) {
        let result = (|| -> Result<()> {
            self.frontend.graphics = self.store.save_graphic(slot, image, &self.frontend.record)?;
            crate::custom_graphics::publish_slots(self.frontend.graphics.clone());
            self.frontend.refresh_graphic_slot();
            // Rebuild the editor alone if it already wears that graphic.
            let wears_graphic = self.worn.1.stamps.iter().any(|stamp| crate::custom_graphics::references_slot(stamp, slot));
            let printed = crate::custom_graphics::print_steps(&self.worn.1).into_iter()
                .any(|step| step > 0 && (usize::from(step) - 1) % crate::custom_graphics::COUNT == slot);
            if wears_graphic || printed {
                let male = self.frontend.preview_record().data.is_male;
                let hierarchy = Self::cached_hierarchy(mounts, &mut self.hierarchies, male)?;
                self.character = Self::build_character(mounts, &self.db, &self.vault, &self.cvars, self.worn.clone(), hierarchy, None, Some(&mut self.cache))?;
            }
            Ok(())
        })();
        if let Err(error) = result {
            self.frontend.graphic_error = Some("#Graphic import failed".to_owned());
            eprintln!("Custom Graphics: {error}");
        }
    }

    pub fn gameplay_record(&mut self) -> Result<CacRecord> {
        Self::prepare_gameplay_record(self.frontend.record.clone(), &self.db, &self.vault, &self.cvars)
    }

    pub(crate) fn prepare_gameplay_record(
        mut record: CacRecord,
        db: &CacPartDb,
        vault: &Arc<AttributeRuntimeVault>,
        cvars: &InputCvarReferences,
    ) -> Result<CacRecord> {
        let parts = edit_skater_record::assemble_parts(
            &mut record,
            db,
            vault,
            true,
            cvars
                .try_cas_correct_rostral()
                .map_err(|e| e.to_string())?,
        )?;
        let parts = crate::edit_skater_character::wearable_parts(db, parts, record.data.is_male);
        let custom = CharacterCustomizations::parse_prefix(record.customizations_bytes()?)?.0;
        let mut recipe = crate::edit_skater_character::compose_recipe(db, &parts, custom)?;
        recipe.clone_type = 3;
        record.data.recipe = recipe.encode()?;
        // SKATE2_DIAGNOSTIC_COLOUR_FILTER: the recipe's size, which the record keeps within 8192.
        if std::env::var_os("SKATE2_DIAGNOSTIC_COLOUR_FILTER").is_some() {
            eprintln!("colour filter: the gameplay recipe is {} bytes", record.data.recipe.len());
        }
        Ok(record)
    }
}

#[cfg(test)]
mod board_part_tests {
    use super::*;
    use skate2_formats::{cac_parts::SLOT_NAMES, skater_profile::CacPartId};

    fn original_assets() -> (MountSet, Arc<AttributeRuntimeVault>, InputCvarReferences, CacPartDb) {
        use skate2_formats::mount::{MountedBig, SKATE2_ARCHIVES};
        let root = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").expect("game root"));
        let mut mounts = MountSet::new();
        for spec in SKATE2_ARCHIVES {
            let path = spec.path_under(&root);
            if path.is_file() {
                mounts.push(MountedBig::open(path, spec.use_external_header).unwrap());
            }
        }
        let vault =
            AttributeRuntimeVault::try_load_mounted(&mounts, "data/db/skater.vlt", &crate::selected_original_asset_classes::selected_classes())
                .unwrap();
        let cvars = InputCvarReferences::new_static_initialized();
        crate::input_cvar_runtime::InputCvarManager::new().try_link(&cvars).unwrap();
        let db = CacPartDb::parse(&mounts.read_path(skate2_formats::cac_parts::DATABASE_PATH).unwrap()).unwrap();
        (mounts, vault, cvars, db)
    }

    /// Every part a clothing, accessory or board list offers either sex (`LoadParts`), worn the
    /// way its thumbnail's preview wears it.
    #[test]
    #[ignore = "requires original SKATE2_GAME_ROOT assets"]
    fn every_listed_part_loads_in_the_editor() {
        use EditSkaterOption as O;
        let (mounts, vault, cvars, db) = original_assets();
        let mut hierarchies = std::array::from_fn(|_| None);
        let mut failures = Vec::new();
        let mut tried = 0;
        for male in [true, false] {
            let hierarchy = EditSkaterSession::cached_hierarchy(&mounts, &mut hierarchies, male).unwrap().clone();
            let fresh = edit_skater_record::fresh_record(&db, &vault, male).unwrap();
            for option in [
                O::Hats, O::TShirts, O::ButtonShirts, O::Hoodies, O::Jackets, O::Sweaters, O::Legs, O::Shoes, O::Socks,
                O::Glasses, O::Wrist, O::Necklaces, O::Rings, O::Boards, O::Trucks, O::Wheels,
            ] {
                for index in clothing_parts(&db, option, male, |part| part.attributes[7] == u16::MAX).unwrap() {
                    let part = &db.parts[index];
                    let mut record = fresh.clone();
                    edit_skater_record::wear_part(&mut record, &db, part).unwrap();
                    tried += 1;
                    let built = EditSkaterSession::worn(&db, &vault, &cvars, &mut record)
                        .and_then(|worn| EditSkaterSession::build_character(&mounts, &db, &vault, &cvars, worn, &hierarchy, None, None));
                    if let Err(error) = built {
                        failures.push(format!("{} {option:?} {:016x}/{:016x}: {error}", if male { "male" } else { "female" }, part.model_id, part.material_id));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{} of {tried} parts failed: {failures:#?}", failures.len());
    }

    #[test]
    #[ignore = "requires original SKATE2_GAME_ROOT assets"]
    fn every_board_truck_and_wheel_loads_in_the_editor() {
        let (mounts, vault, cvars, db) = original_assets();
        let mut hierarchies = std::array::from_fn(|_| None);
        let mut failures = Vec::new();
        for male in [true, false] {
            let hierarchy = EditSkaterSession::cached_hierarchy(&mounts, &mut hierarchies, male).unwrap().clone();
            for slot in [11_u8, 12, 13] {
                for part in db.parts_in_slot(slot) {
                    let mut record = edit_skater_record::fresh_record(&db, &vault, male).unwrap();
                    record.installed_parts[usize::from(slot)] = CacPartId { model: part.model_id, material: part.material_id };
                    let built = EditSkaterSession::worn(&db, &vault, &cvars, &mut record)
                        .and_then(|worn| EditSkaterSession::build_character(&mounts, &db, &vault, &cvars, worn, &hierarchy, None, None));
                    if let Err(error) = built {
                        failures.push(format!("{} {:016x}/{:016x}: {error}", SLOT_NAMES[usize::from(slot)], part.model_id, part.material_id));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
