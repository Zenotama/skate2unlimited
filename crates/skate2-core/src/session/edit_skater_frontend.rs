//! Native FrontEndState_CaC backend binding. Preview owns a temporary record;
//! only explicit selection changes the profile record.
use super::edit_skater_record::{self as record_ops, MORPH_CLASS, RecordResult};
use super::edit_skater_shop::{self as shop, EditSkaterShop, ReceiptState, ShopSelection};
use crate::{
    attribute_runtime::{AttributeRuntimeInstance, AttributeRuntimeVault},
    beta_piercings::{self, Placement},
    hair_choices::{self, HairCatalog, Variant as HairVariant},
    ui::{edit_skater::*, FeSoundRequest},
};
use skate2_formats::{
    cac_parts::CacPartDb, recipe::customizations::CharacterCustomizations,
    skater_profile::{CacPartId, CacRecord, GestureSet, PcGestureSettings, PcSkate3Style},
};
use std::sync::Arc;

#[path = "edit_skater_colour_picker.rs"]
mod custom_colour;
#[path = "edit_skater_outfits.rs"]
mod outfits;
use custom_colour::ColourPicker;
use crate::appearance_finish::{Finish, GRIP_STYLES};
#[path = "edit_skater_colour_filter.rs"]
mod colour_filter;
#[path = "edit_skater_graphic_adjust.rs"]
mod graphic_adjust;
#[path = "edit_skater_tattoos.rs"]
mod tattoo_editor;
use crate::unlimited_tattoos as tattoos;

#[derive(Default, Debug)]
pub(crate) struct EditSkaterEffects {
    pub recipe_changed: bool,
    pub face_morph_changed: bool,
    pub finish: bool,
    pub gesture: Option<u32>,
    pub decal_updates: Vec<crate::custom_graphics::DecalUpdate>,
}
pub(crate) struct EditSkaterFrontend {
    pub controller: EditSkaterController,
    pub record: CacRecord,
    source: usize,
    unified: bool,
    pub(crate) other_female_outfit: Option<Vec<u8>>,
    female_model_available: bool,
    pub(crate) gesture_settings: PcGestureSettings,
    pub(crate) skate3_style: PcSkate3Style,
    pub(crate) push_styles: [u8; 2],
    pub(crate) push_style_changed: bool,
    pub(crate) trick_styles: crate::unlimited_animations::trick_styles::Choices,
    pub(crate) tricks_changed: bool,
    favorites: std::collections::BTreeSet<(u8,u64,u64)>,
    favorite_down: bool,
    confirm_save: bool,
    confirm_reset: bool,
    outfit: u8,
    outfit_status: Option<&'static str>,
    pub(crate) graphics: crate::custom_graphics::Slots,
    pub(crate) graphic_request: Option<usize>,
    pub(crate) graphic_delete: Option<usize>,
    pub(crate) graphic_importing: bool,
    pub(crate) graphic_pending: bool,
    pub(crate) graphic_error: Option<String>,
    graphic_slot: usize,
    logo_source: EditSkaterOption,
    logo_zone: u8,
    logo_target: Option<graphic_adjust::Target>,
    graphic_adjustment: Option<graphic_adjust::Adjustment>,
    tattoos: tattoo_editor::Editor,
    db: Arc<CacPartDb>,
    vault: Arc<AttributeRuntimeVault>,
    policy: EditSkaterPolicy,
    preview: Option<CacRecord>,
    preset_preview: Option<outfits::Extra>,
    undo: CacRecord,
    parts: Vec<Option<usize>>,
    // Immutable catalog presentation only; installed choices and selection
    // remain live. Avoid GetAllPartsInWearStyleGroup for every rendered frame.
    part_rows: std::cell::RefCell<std::collections::BTreeMap<(bool, usize), EditSkaterRow>>,
    /// `mBrandFilterList`: the `sponsor` class's leaf collections, which the constructor takes
    /// from `GetLeafCollections` (`0x82680004`).
    brand_filters: Vec<u64>,
    /// The wear styles menu's `mPartList`: `mCurrentPart`'s alternates, itself first.
    wear_styles: Vec<usize>,
    /// `mCurrentWearStyleIndex`: the wear style worn, in `wear_styles`.
    wear_style_index: usize,
    /// `mCurrentPart`: the part selected or cycled to, whose wear styles menu shows.
    current_part: Option<usize>,
    stamp_zones: Vec<u64>,
    stamp_zone: Option<u64>,
    stamps: Vec<Option<StampChoice>>,
    available_parts: Vec<bool>,
    beta_wardrobe: crate::beta_wardrobe::Wardrobe,
    hair_variant: HairVariant,
    available_gestures: Vec<u32>,
    camera: u64,
    body: u64,
    gender_confirmation: Option<usize>,
    exit_confirmation: Option<usize>,
    sounds: Vec<FeSoundRequest>,
    /// `+0x12EE`: the morph slider's looping cas_slider is playing.
    slider: bool,
    baked_morph_pending: bool,
    pub(crate) body_scales: crate::body_scale::Preferences,
    scales_before_edit: crate::body_scale::Scales,
    /// The shop and its receipt (`mpReceiptState`).
    pub(crate) shop: EditSkaterShop,
    /// PC port: the open colour picker (`edit_skater_colour_picker.rs`).
    colour_picker: Option<ColourPicker>,
    /// PC port: Apply Color (Y) opened the wear styles menu, whose colour row is then the colour
    /// filter's (`edit_skater_colour_filter.rs`); on a deck, Edit Griptape opened it.
    colour_filter: bool,
}
const MAIN: u64 = 0xad45_4a0e_cd0e_2edf;
const SHOP: u64 = 0xb5c3_cac4_b3dc_0165;
/// PC port: the image a linked Skate 3 data folder's part without a thumbnail shows.
const GENERIC_THUMBNAIL: &str = "fe\\cas\\general\\remove";
const FAVORITES: usize = 7;
const SOURCES: [&str; 8] = ["All games", "Skate 2", "Skate 2 Beta", "Skate 3", "Skate 3 Beta", "Skate 2 NPC", "Skate 1", "Favorites"];
const PETE: u64 = 0xe986_20ed_39c8_3b7a;
const STAMP_ZONE: u64 = 0xbd77_229e_4122_863e;
const STAMP: u64 = 0x0d71_da87_70e0_9cbc;
const SPONSOR: u64 = 0x548b_58b0_c27c_9564;
// RawPartDataV6: fields begin at byte28. These are serialized field indices,
// not eCACPartAttribute enum values (which include non-string attributes).
const PART_EYE_COLOUR: usize = (48 - 28) / 2;
const PART_DECK_COLOUR: usize = (38 - 28) / 2;
const PART_STYLE_SUBCATEGORY: usize = (104 - 28) / 2;
/// `PARTSLOT::SKATE_DECK`.
const SKATE_DECK: u8 = 11;
/// The zone whose colours the bottom zone offers: `top`'s, the clothing colours.
const TOP_COLOUR: usize = 9;

/// The colour zone of a clothing part slot. A linked Skate 3 data folder's parts can be
/// colourizable in a slot that has none: they offer no colour.
fn clothing_colour_zone(slot: u8) -> Option<usize> {
    Some(match slot {
        18 => 0,
        2 => 1,
        0 | 1 | 3 => 2,
        9 => 6,
        23 => TOP_COLOUR,
        17 => 10,
        11 => 11,
        15 => record_ops::BOTTOM_COLOUR,
        _ => return None,
    })
}

/// Whether the clothing category's parts have a colour zone.
fn category_has_colour(category: Option<EditSkaterOption>) -> bool {
    category.and_then(clothing_slot).and_then(clothing_colour_zone).is_some()
}

#[cfg(test)]
mod parity_tests {
    use super::*;
    #[test]
    fn a_clothing_slot_takes_its_colour_zone_and_legs_the_bottom_zone() {
        assert_eq!(clothing_colour_zone(23), Some(TOP_COLOUR));
        assert_eq!(clothing_colour_zone(15), Some(record_ops::BOTTOM_COLOUR));
        assert_eq!(clothing_colour_zone(5), None, "shoes have no zone, so no colour row");
        assert!(category_has_colour(Some(EditSkaterOption::Legs)));
        assert!(!category_has_colour(Some(EditSkaterOption::Shoes)));
    }
    #[test]
    #[ignore = "requires original SKATE2_GAME_ROOT assets"]
    fn original_editor_colour_materials_and_morphs() {
        use skate2_formats::mount::{MountSet, MountedBig, SKATE2_ARCHIVES};
        let root = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").expect("game root"));
        let mut mounts = MountSet::new();
        for spec in SKATE2_ARCHIVES {
            let path = spec.path_under(&root);
            if skate2_formats::host_path::is_file(&path) { mounts.push(MountedBig::open(path, spec.use_external_header).unwrap()); }
        }
        let db = Arc::new(CacPartDb::parse(&mounts.read_path(skate2_formats::cac_parts::DATABASE_PATH).unwrap()).unwrap());
        let vault = AttributeRuntimeVault::try_load_mounted(&mounts, "data/db/skater.vlt",
            &[record_ops::COLOUR_CLASS, record_ops::COLOUR_ZONE_CLASS, MORPH_CLASS, SPONSOR]).unwrap();
        for male in [true, false] {
            let record = record_ops::fresh_record(&db, &vault, male).unwrap();
            let shop = EditSkaterShop::new(&db, 0, &|_, _| true, &|_, _| false).unwrap();
            let mut frontend = EditSkaterFrontend::new(db.clone(), vault.clone(), record,
                EditSkaterPolicy { unlock_all_clothing: true }, shop, false).unwrap();
            for option in [EditSkaterOption::EyesColour, EditSkaterOption::WearStylesColour] {
                frontend.controller.category = Some(EditSkaterOption::Boards);
                let slot = frontend.colour_slot(option).unwrap();
                let part_slot = if slot == 6 { 9 } else { 11 };
                let colours = frontend.colours(option).unwrap();
                assert!(colours.len() > 1);
                for _ in 0..colours.len() { frontend.adjust_colour(option, false).unwrap(); }
                let mut materials = std::collections::BTreeSet::new();
                for (i, key) in colours.iter().enumerate() {
                    assert_eq!(frontend.record.colour_ids[slot], *key);
                    let id = frontend.record.installed_parts[part_slot];
                    let part = db.find(part_slot as u8, id.model, id.material).unwrap();
                    let name = text(&vault.instance(record_ops::COLOUR_CLASS, *key), 52).unwrap();
                    assert_eq!(db.string(part.attributes[if slot == 6 { PART_EYE_COLOUR } else { PART_DECK_COLOUR }]).unwrap(), name);
                    // Verify selection survives assembly and reaches recipe material IDs.
                    let ids = record_ops::assemble_parts(&mut frontend.record, &db, &vault, false, true).unwrap();
                    let custom = CharacterCustomizations::parse_prefix(frontend.record.customizations_bytes().unwrap()).unwrap().0;
                    let recipe = crate::edit_skater_character::compose_recipe(&db, &ids, custom).unwrap();
                    let component = recipe.components.iter().find(|c| c.name == skate2_formats::cac_parts::SLOT_NAMES[part_slot]).unwrap();
                    assert!(component.models.iter().flat_map(|m|&m.lods).flat_map(|l|&l.material_instances)
                        .flat_map(|i|&i.materials).any(|m|m.asset_id == ids[part_slot].material));
                    materials.insert(id.material);
                    frontend.adjust_colour(option, true).unwrap();
                    assert_eq!(frontend.record.colour_ids[slot], colours[(i+1).min(colours.len()-1)]);
                }
                assert!(materials.len() > 1, "{option:?}: HUD changed but material did not");
            }
        }
    }
    #[test]
    #[ignore = "requires original SKATE2_GAME_ROOT assets"]
    fn reset_restores_the_factory_look_without_emptying_the_closet() {
        use skate2_formats::mount::{MountSet, MountedBig, SKATE2_ARCHIVES};
        let root = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").expect("game root"));
        let mut mounts = MountSet::new();
        for spec in SKATE2_ARCHIVES {
            let path = spec.path_under(&root);
            if skate2_formats::host_path::is_file(&path) { mounts.push(MountedBig::open(path, spec.use_external_header).unwrap()); }
        }
        let db = Arc::new(CacPartDb::parse(&mounts.read_path(skate2_formats::cac_parts::DATABASE_PATH).unwrap()).unwrap());
        let vault = AttributeRuntimeVault::try_load_mounted(&mounts, "data/db/skater.vlt",
            &[record_ops::COLOUR_CLASS, record_ops::COLOUR_ZONE_CLASS, MORPH_CLASS, SPONSOR]).unwrap();
        for male in [true, false] {
            let record = record_ops::fresh_record(&db, &vault, male).unwrap();
            let shop = EditSkaterShop::new(&db, 0, &|_, _| true, &|_, _| false).unwrap();
            let mut frontend = EditSkaterFrontend::new(db.clone(), vault.clone(), record,
                EditSkaterPolicy { unlock_all_clothing: true }, shop, false).unwrap();
            let expected = frontend.record.installed_parts;
            let owned = frontend.record.owned_parts.clone();
            frontend.record.installed_parts[11] = CacPartId::invalid();
            frontend.restore_defaults().unwrap();
            assert_eq!(frontend.record.installed_parts, expected);
            assert_eq!(frontend.record.owned_parts, owned);
            assert_eq!(frontend.record.data.is_male, male);
            assert!(frontend.shop.receipt().is_empty());
        }
    }
    /// PC port: the colour picker opens on a hair colour (a row of tints; an eye colour is a part)
    /// and the skater wears the colour it picks, which stands for the nearest of the row's own
    /// colours; the row keeps its own colours, lit on that one. B puts the old colour back; after
    /// A, Left wears one of the row's own colours again.
    #[test]
    #[ignore = "requires original SKATE2_GAME_ROOT assets"]
    fn the_colour_picker_wears_its_colour_and_b_puts_the_old_one_back() {
        use skate2_formats::mount::{MountSet, MountedBig, SKATE2_ARCHIVES};
        let root = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").expect("game root"));
        let mut mounts = MountSet::new();
        for spec in SKATE2_ARCHIVES {
            let path = spec.path_under(&root);
            if skate2_formats::host_path::is_file(&path) { mounts.push(MountedBig::open(path, spec.use_external_header).unwrap()); }
        }
        let db = Arc::new(CacPartDb::parse(&mounts.read_path(skate2_formats::cac_parts::DATABASE_PATH).unwrap()).unwrap());
        let vault = AttributeRuntimeVault::try_load_mounted(&mounts, "data/db/skater.vlt",
            &[record_ops::COLOUR_CLASS, record_ops::COLOUR_ZONE_CLASS, MORPH_CLASS, SPONSOR]).unwrap();
        let record = record_ops::fresh_record(&db, &vault, true).unwrap();
        let shop = EditSkaterShop::new(&db, 0, &|_, _| true, &|_, _| false).unwrap();
        let mut frontend = EditSkaterFrontend::new(db.clone(), vault.clone(), record,
            EditSkaterPolicy { unlock_all_clothing: true }, shop, false).unwrap();
        let option = EditSkaterOption::HairColour;
        assert!(frontend.colour_pickable(option).unwrap());
        assert!(frontend.colour_pickable(EditSkaterOption::EyesColour).unwrap());
        let slot = frontend.colour_slot(option).unwrap();
        let own = frontend.colours(option).unwrap();
        let tints: Vec<_> = own
            .iter()
            .map(|&key| {
                let c = frontend.vault.instance(record_ops::COLOUR_CLASS, key);
                let words = |at: usize| [word(&c, at).unwrap(), word(&c, at + 4).unwrap(), word(&c, at + 8).unwrap()];
                (words(32), words(0))
            })
            .collect();
        let worn = |frontend: &EditSkaterFrontend| {
            let custom = CharacterCustomizations::parse_prefix(frontend.record.customizations_bytes().unwrap()).unwrap().0;
            let c = custom.colours.iter().find(|c| c.key == slot as i32).unwrap();
            (c.base_rgb_bits, c.highlight_rgb_bits)
        };
        let lit = |frontend: &EditSkaterFrontend| frontend.colour_position(slot, &own).unwrap();
        let before = frontend.record.clone();
        let mut e = EditSkaterEffects::default();
        let step = |frontend: &mut EditSkaterFrontend, input: EditSkaterInput, e: &mut EditSkaterEffects| {
            frontend.colour_picker_input(input, 16, e).unwrap();
        };
        frontend.open_colour_picker(option).unwrap();
        let start = frontend.colour_picker_view().unwrap().colour;
        for _ in 0..10 {
            step(&mut frontend, EditSkaterInput { morph_axis: 1.0, ..Default::default() }, &mut e);
            step(&mut frontend, EditSkaterInput { triggers: [0.0, 1.0], ..Default::default() }, &mut e);
        }
        assert!(e.recipe_changed);
        assert_ne!(frontend.colour_picker_view().unwrap().colour, start);
        assert!(!tints.contains(&worn(&frontend)), "the skater wears the picked colour");
        assert_eq!(frontend.colours(option).unwrap(), own, "the row keeps its own colours");
        assert!(own.contains(&frontend.record.colour_ids[1]), "the hair colour stands for one of the row's own");
        assert_eq!(own[lit(&frontend)], frontend.record.colour_ids[1], "the row is lit on it");
        assert_eq!(frontend.record.colour_ids[8], frontend.record.colour_ids[1]);
        step(&mut frontend, EditSkaterInput { back: true, ..Default::default() }, &mut e);
        assert!(frontend.colour_picker_view().is_none());
        assert_eq!(frontend.record.customizations_bytes().unwrap(), before.customizations_bytes().unwrap());
        assert_eq!(frontend.record.colour_ids, before.colour_ids);
        frontend.open_colour_picker(option).unwrap();
        for _ in 0..10 {
            step(&mut frontend, EditSkaterInput { morph_axis: -1.0, ..Default::default() }, &mut e);
        }
        step(&mut frontend, EditSkaterInput { select: true, ..Default::default() }, &mut e);
        assert!(frontend.colour_picker_view().is_none());
        assert!(!tints.contains(&worn(&frontend)), "A keeps the picked colour on the skater");
        let at = lit(&frontend);
        frontend.adjust_colour(option, false).unwrap();
        assert_eq!(worn(&frontend), tints[at.saturating_sub(1)], "Left wears the row's colour before the lit one");
    }
    /// PC port: Apply Color (Y) on a T-shirt with no colour of its own wears it and opens its wear
    /// styles menu on the clothing colours, standing on white (no filter). A colour goes on that
    /// shirt alone: another shirt's preview shows none, the shirt's own shows it again, and wearing
    /// another shirt leaves it behind. White and the colour picker's B take it off; the picker's A
    /// keeps the colour picked.
    #[test]
    #[ignore = "requires original SKATE2_GAME_ROOT assets"]
    fn apply_color_filters_the_shirt_it_was_picked_for() {
        use skate2_formats::mount::{MountSet, MountedBig, SKATE2_ARCHIVES};
        use skate2_formats::skater_profile::CacPartId;
        let root = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").expect("game root"));
        let mut mounts = MountSet::new();
        for spec in SKATE2_ARCHIVES {
            let path = spec.path_under(&root);
            if skate2_formats::host_path::is_file(&path) { mounts.push(MountedBig::open(path, spec.use_external_header).unwrap()); }
        }
        let db = Arc::new(CacPartDb::parse(&mounts.read_path(skate2_formats::cac_parts::DATABASE_PATH).unwrap()).unwrap());
        let vault = AttributeRuntimeVault::try_load_mounted(&mounts, "data/db/skater.vlt",
            &[record_ops::COLOUR_CLASS, record_ops::COLOUR_ZONE_CLASS, MORPH_CLASS, SPONSOR]).unwrap();
        let record = record_ops::fresh_record(&db, &vault, true).unwrap();
        let shop = EditSkaterShop::new(&db, 0, &|_, _| true, &|_, _| false).unwrap();
        let mut frontend = EditSkaterFrontend::new(db.clone(), vault.clone(), record,
            EditSkaterPolicy { unlock_all_clothing: true }, shop, false).unwrap();
        let mut e = EditSkaterEffects::default();
        let run = |frontend: &mut EditSkaterFrontend, input: EditSkaterInput, e: &mut EditSkaterEffects| {
            for a in frontend.controller.update(input) {
                frontend.action(a, e).unwrap();
            }
        };
        let filter = |record: &CacRecord| {
            let custom = CharacterCustomizations::parse_prefix(record.customizations_bytes().unwrap()).unwrap().0;
            record_ops::filter(&custom, record_ops::TOP_FILTER).map(|c| (c.base_rgb_bits, CacPartId { model: c.model_id, material: c.material_id }))
        };
        let assembled = |record: &CacRecord| {
            let mut record = record.clone();
            record_ops::assemble_parts(&mut record, &db, &vault, false, true).unwrap();
            filter(&record)
        };
        let id = |row: usize, frontend: &EditSkaterFrontend| {
            let part = &db.parts[frontend.parts[row].unwrap()];
            CacPartId { model: part.model_id, material: part.material_id }
        };
        frontend.controller.category = Some(EditSkaterOption::TShirts);
        let a = frontend.controller.push(EditSkaterMenu::PartThumbnails);
        frontend.action(a, &mut e).unwrap();
        frontend.action(EditSkaterAction::LoadParts(EditSkaterOption::TShirts), &mut e).unwrap();
        let plain: Vec<usize> = (0..frontend.parts.len())
            .filter(|&row| frontend.parts[row].is_some_and(|i| !flag(db.parts[i].colourizable) && !flag(db.parts[i].logoable)))
            .collect();
        assert!(plain.len() >= 2, "plain T-shirts");
        let (tee, other) = (plain[0], plain[1]);
        let other_id = id(other, &frontend);
        frontend.action(EditSkaterAction::ApplyColour(tee), &mut e).unwrap();
        assert_eq!(frontend.controller.menu(), EditSkaterMenu::WearStyles);
        assert_eq!(frontend.controller.options().first(), Some(&EditSkaterOption::WearStylesFilter));
        assert_eq!(frontend.record.installed_parts[23], id(tee, &frontend), "Apply Color wears the shirt");
        let option = EditSkaterOption::WearStylesFilter;
        let slot = frontend.colour_slot(option).unwrap();
        let filters = frontend.filter_colours(slot).unwrap();
        let white = filters.iter().position(|(_, colour)| *colour == [1.0; 3]).expect("a white");
        assert_eq!(frontend.colour_position(slot, &[]).unwrap(), white, "no filter stands on white");
        assert!(frontend.colour_pickable(option).unwrap());
        // The colour after white (or before, at the row's end).
        let forward = white + 1 < filters.len();
        frontend.adjust_colour(option, forward).unwrap();
        let picked = if forward { white + 1 } else { white - 1 };
        let (tint, bound) = filter(&frontend.record).expect("a filter");
        assert_eq!(bound, id(tee, &frontend));
        assert_eq!(tint, filters[picked].1.map(|c| (c * c).to_bits()), "the tint is the colour on screen squared");
        assert_eq!(frontend.colour_position(slot, &[]).unwrap(), picked);
        assert_eq!(assembled(&frontend.record), filter(&frontend.record), "assembly keeps the worn shirt's filter");
        // Back to the shirts: another's preview has none; the shirt's own has it.
        run(&mut frontend, EditSkaterInput { back: true, ..Default::default() }, &mut e);
        assert_eq!(frontend.controller.menu(), EditSkaterMenu::PartThumbnails);
        frontend.action(EditSkaterAction::PreviewPart(other), &mut e).unwrap();
        assert_eq!(assembled(frontend.preview_record()), None, "another shirt's preview has no filter");
        assert!(filter(&frontend.record).is_some(), "the worn shirt keeps it");
        frontend.action(EditSkaterAction::PreviewPart(tee), &mut e).unwrap();
        assert_eq!(assembled(frontend.preview_record()), filter(&frontend.record));
        frontend.action(EditSkaterAction::ClearPreview, &mut e).unwrap();
        // Wearing another shirt leaves it behind, for good.
        frontend.action(EditSkaterAction::SelectPart(other), &mut e).unwrap();
        assert_eq!(filter(&frontend.record), None);
        frontend.action(EditSkaterAction::ApplyColour(tee), &mut e).unwrap();
        assert_eq!(frontend.colour_position(slot, &[]).unwrap(), white, "the shirt is back without it");
        // White takes it off.
        frontend.adjust_colour(option, forward).unwrap();
        frontend.adjust_colour(option, !forward).unwrap();
        assert_eq!(filter(&frontend.record), None, "white is no filter");
        // The picker: B puts it back as it was, A keeps what it picked.
        frontend.open_colour_picker(option).unwrap();
        for _ in 0..10 {
            frontend.colour_picker_input(EditSkaterInput { morph_axis: 1.0, ..Default::default() }, 16, &mut e).unwrap();
        }
        assert!(filter(&frontend.record).is_some(), "the picked colour is on");
        frontend.colour_picker_input(EditSkaterInput { back: true, ..Default::default() }, 16, &mut e).unwrap();
        assert_eq!(filter(&frontend.record), None, "B takes it off again");
        frontend.open_colour_picker(option).unwrap();
        for _ in 0..10 {
            frontend.colour_picker_input(EditSkaterInput { morph_axis: 1.0, ..Default::default() }, 16, &mut e).unwrap();
        }
        frontend.colour_picker_input(EditSkaterInput { select: true, ..Default::default() }, 16, &mut e).unwrap();
        let (_, bound) = filter(&frontend.record).expect("A keeps the picked colour");
        assert_eq!(bound, id(tee, &frontend));
        // The legs take theirs in the bottom filter.
        run(&mut frontend, EditSkaterInput { back: true, ..Default::default() }, &mut e);
        frontend.controller.category = Some(EditSkaterOption::Legs);
        frontend.action(EditSkaterAction::LoadParts(EditSkaterOption::Legs), &mut e).unwrap();
        let pants = (0..frontend.parts.len()).find(|&row| frontend.parts[row].is_some_and(|i| !flag(db.parts[i].colourizable))).expect("plain pants");
        frontend.action(EditSkaterAction::ApplyColour(pants), &mut e).unwrap();
        assert_eq!(frontend.colour_slot(EditSkaterOption::WearStylesFilter).unwrap(), record_ops::BOTTOM_FILTER);
        frontend.adjust_colour(option, forward).unwrap();
        let custom = CharacterCustomizations::parse_prefix(frontend.record.customizations_bytes().unwrap()).unwrap().0;
        assert!(record_ops::filter(&custom, record_ops::BOTTOM_FILTER).is_some());
        assert!(record_ops::filter(&custom, record_ops::TOP_FILTER).is_some(), "the shirt keeps its own");
        // The cart giving the slot back the undo point's shirt gives back its filter.
        let a = frontend.controller.push(EditSkaterMenu::EditSkaterMain);
        frontend.action(a, &mut e).unwrap();
        let undone = filter(&frontend.record);
        let worn = frontend.record.installed_parts[23];
        frontend.record.installed_parts[23] = other_id;
        frontend.drop_unworn_filters().unwrap();
        assert_eq!(filter(&frontend.record), None, "another shirt in the tee's place");
        frontend.restore_undo_filters().unwrap();
        assert_eq!(filter(&frontend.record), None, "not the undo point's shirt");
        frontend.record.installed_parts[23] = worn;
        frontend.restore_undo_filters().unwrap();
        assert_eq!(filter(&frontend.record), undone, "the undo point's shirt has its filter back");
    }
    /// `GetSponsorLogoFileName`: a part whose brand a `sponsor` names shows that sponsor's logo,
    /// an image `screens.big` holds.
    #[test]
    #[ignore = "requires original SKATE2_GAME_ROOT assets"]
    fn original_part_brands_show_their_sponsor_logos() {
        use skate2_formats::mount::{MountSet, MountedBig, SKATE2_ARCHIVES};
        let root = std::path::PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").expect("game root"));
        let mut mounts = MountSet::new();
        for spec in SKATE2_ARCHIVES {
            let path = spec.path_under(&root);
            if skate2_formats::host_path::is_file(&path) { mounts.push(MountedBig::open(path, spec.use_external_header).unwrap()); }
        }
        let screens = MountedBig::open(root.join("data/fe/screens.big"), false).unwrap();
        let db = Arc::new(CacPartDb::parse(&mounts.read_path(skate2_formats::cac_parts::DATABASE_PATH).unwrap()).unwrap());
        let vault = AttributeRuntimeVault::try_load_mounted(&mounts, "data/db/skater.vlt",
            &[record_ops::COLOUR_CLASS, record_ops::COLOUR_ZONE_CLASS, MORPH_CLASS, SPONSOR]).unwrap();
        let record = record_ops::fresh_record(&db, &vault, true).unwrap();
        let shop = EditSkaterShop::new(&db, 0, &|_, _| true, &|_, _| false).unwrap();
        let frontend = EditSkaterFrontend::new(db.clone(), vault, record,
            EditSkaterPolicy { unlock_all_clothing: true }, shop, false).unwrap();
        let mut logos = std::collections::BTreeSet::new();
        for index in 0..db.parts.len() {
            let Some(logo) = frontend.sponsor_logo(index).unwrap() else { continue };
            assert!(screens.read_path(&format!("data\\{logo}.rx2")).is_ok(), "{logo}");
            logos.insert(logo);
        }
        assert!(!logos.is_empty());
        assert_eq!(frontend.brand_key("not a brand").unwrap(), 0);
    }

    /// A new Skate 3 skater's trucks read Medium at seven bars; ten steps loosen them to Loose at
    /// none, and the slider stops at both ends.
    #[test]
    fn skate3_truck_slider_steps_from_its_default() {
        let mut bits = PcSkate3Style::default().tuning_bits[0];
        assert_eq!(tuning_row(bits, false), (7, "ID_CAC_EDIT_TRUCKS_MEDIUM".to_owned()));
        for _ in 0..10 {
            bits = step_tuning(bits, false);
        }
        assert_eq!(tuning_row(bits, false), (0, "ID_CAC_EDIT_TRUCKS_LOOSE".to_owned()));
        for _ in 0..12 {
            bits = step_tuning(bits, true);
        }
        assert_eq!(tuning_row(bits, true), (10, "ID_CAC_EDIT_WHEELS_HARD".to_owned()));
    }
}
#[derive(Clone)]
struct StampChoice {
    index: Option<u8>,
    path: String,
    description: String,
    material: u64,
    thumbnail: String,
}
fn word(i: &AttributeRuntimeInstance, offset: usize) -> RecordResult<u32> {
    let b = i
        .try_cached_layout_field(offset, 4)?
        .ok_or("CAC layout field missing")?;
    Ok(u32::from_be_bytes(b.bytes().try_into().unwrap()))
}
fn qword(i: &AttributeRuntimeInstance, offset: usize) -> RecordResult<u64> {
    let b = i
        .try_cached_layout_field(offset, 8)?
        .ok_or("CAC qword absent")?;
    Ok(u64::from_be_bytes(b.bytes().try_into().unwrap()))
}
fn text(i: &AttributeRuntimeInstance, offset: u32) -> RecordResult<String> {
    let b = i.try_cached_layout_text(offset)?.ok_or("CAC text absent")?;
    Ok(std::str::from_utf8(b.bytes())?
        .trim_end_matches('\0')
        .to_owned())
}
fn cycle(index: usize, n: usize, forward: bool) -> usize {
    if n == 0 {
        0
    } else if forward {
        (index + 1) % n
    } else {
        (index + n - 1) % n
    }
}
/// A truck or wheel slider's step, 0.1 within `0..=1`.
fn step_tuning(bits: u32, forward: bool) -> u32 {
    (f32::from_bits(bits) + if forward { 0.1 } else { -0.1 }).clamp(0.0, 1.0).to_bits()
}
/// A truck or wheel slider's bars and label (`GetStringValue`'s 0.35 and 0.75 thresholds, the
/// same in Skate 3's `0x82600160`).
fn tuning_row(bits: u32, wheel: bool) -> (i32, String) {
    let v = f32::from_bits(bits);
    let label = match (wheel, v) {
        (true, v) if v < 0.35 => "ID_CAC_EDIT_WHEELS_SOFT",
        (true, v) if v <= 0.75 => "ID_CAC_EDIT_WHEELS_MEDIUM",
        (true, _) => "ID_CAC_EDIT_WHEELS_HARD",
        (false, v) if v < 0.35 => "ID_CAC_EDIT_TRUCKS_LOOSE",
        (false, v) if v <= 0.75 => "ID_CAC_EDIT_TRUCKS_MEDIUM",
        (false, _) => "ID_CAC_EDIT_TRUCKS_TIGHT",
    };
    ((v * 10.0 + 0.5).floor() as i32, label.into())
}
fn gesture_slot(o: EditSkaterOption) -> Option<usize> {
    use EditSkaterOption as O;
    match o {
        O::EditGestureUp => Some(0),
        O::EditGestureDown => Some(1),
        O::EditGestureLeft => Some(2),
        O::EditGestureRight => Some(3),
        _ => None,
    }
}
impl EditSkaterFrontend {
    pub(crate) fn new(
        db: Arc<CacPartDb>,
        vault: Arc<AttributeRuntimeVault>,
        record: CacRecord,
        policy: EditSkaterPolicy,
        shop: EditSkaterShop,
        new_career: bool,
    ) -> RecordResult<Self> {
        // Intentional PC QoL exception (2026-10-12): all 35 gestures are
        // always available. Keep SetScreenState(10)'s native catalog order
        // (0x82685154..0x82685f30), bypassing its category 14 unlock checks.
        let available_gestures = (0..GESTURE_UNLOCK_NAMES.len() as u32).collect();
        let mut s = Self {
            controller: EditSkaterController::default(),
            undo: record.clone(),
            record,
            other_female_outfit: None,
            female_model_available: crate::female_model::available(&db),
            gesture_settings: PcGestureSettings::default(),
            skate3_style: PcSkate3Style::default(),
            push_styles: crate::unlimited_animations::push_styles(),
            push_style_changed: false,
            trick_styles: crate::unlimited_animations::trick_styles::load(),
            tricks_changed: false,
            favorites: outfits::favorites(),
            favorite_down: false,
            confirm_save: false,
            confirm_reset: false,
            outfit: 0,
            outfit_status: None,
            graphics: Default::default(),
            graphic_request: None,
            graphic_delete: None,
            graphic_importing: false,
            graphic_pending: false,
            graphic_error: None,
            graphic_slot: 0,
            logo_source: EditSkaterOption::LogoStock,
            logo_zone: 0,
            logo_target: None,
            graphic_adjustment: None,
            tattoos: Default::default(),
            preview: None,
            preset_preview: None,
            available_parts: db
                .parts
                .iter()
                .map(|p| p.attributes[7] == u16::MAX)
                .collect(),
            db,
            brand_filters: vault.leaf_collections_sorted(SPONSOR)?,
            vault,
            policy,
            parts: Vec::new(),
            part_rows: Default::default(),
            source: 0, unified: false,
            beta_wardrobe: Default::default(),
            hair_variant: HairVariant::Normal,
            wear_styles: Vec::new(),
            wear_style_index: 0,
            current_part: None,
            stamp_zones: Vec::new(),
            stamp_zone: None,
            stamps: Vec::new(),
            available_gestures,
            camera: MAIN,
            body: MAIN,
            gender_confirmation: None,
            exit_confirmation: None,
            sounds: Vec::new(),
            slider: false,
            baked_morph_pending: false,
            body_scales: crate::body_scale::Preferences::default(),
            scales_before_edit: crate::body_scale::Scales::default(),
            shop,
            colour_picker: None,
            colour_filter: false,
        };
        let a = s.controller.open(new_career);
        s.action(a, &mut EditSkaterEffects::default())?;
        Ok(s)
    }
    pub(crate) fn restore_female_model_settings(&mut self, other: Option<Vec<u8>>) -> RecordResult<()> {
        self.other_female_outfit = other;
        self.ensure_female_model_available()?;
        if self.controller.menu() == EditSkaterMenu::BackAlleyPete {
            self.refresh_body_mods();
        }
        Ok(())
    }

    fn ensure_female_model_available(&mut self) -> RecordResult<()> {
        if self.skate3_female() && !self.female_model_available {
            crate::female_model::swap(&mut self.record, &mut self.other_female_outfit, &self.db, &self.vault)?;
            self.undo = self.record.clone();
        }
        Ok(())
    }

    pub(crate) fn skate3_female(&self) -> bool {
        crate::female_model::wearing(&self.record)
    }

    pub(crate) fn current_body_scales(&self) -> crate::body_scale::Scales {
        self.body_scales.for_appearance(self.record.data.is_male, self.skate3_female())
    }

    /// DLC availability is separate from the temporary clothing unlock policy.
    pub(crate) fn set_beta_wardrobe(&mut self, wardrobe: crate::beta_wardrobe::Wardrobe) {
        self.controller.skate1_merchandise = wardrobe.has_skate1() && self.record.data.is_male;
        self.controller.skate2_beta_merchandise = wardrobe.available();
        self.beta_wardrobe = wardrobe;
    }

    pub(crate) fn set_available_parts(&mut self, available: Vec<bool>) -> RecordResult<()> {
        if available.len() != self.db.parts.len() {
            return Err("CAC availability/catalog length mismatch".into());
        }
        self.available_parts = available;
        Ok(())
    }
    pub(crate) fn preview_record(&self) -> &CacRecord {
        self.preview.as_ref().unwrap_or(&self.record)
    }
    pub(crate) fn preview_record_mut(&mut self) -> &mut CacRecord {
        self.preview.as_mut().unwrap_or(&mut self.record)
    }
    pub(crate) fn camera_key(&self) -> u64 {
        if self.controller.turn_scope().contains(&EditSkaterMenu::Piercings) {
            return 0x613e_62f9_184d_d337;
        }
        use EditSkaterOption as O;
        if matches!(self.controller.menu(), EditSkaterMenu::Slappys | EditSkaterMenu::Accessories | EditSkaterMenu::BackAlleyPete | EditSkaterMenu::FaceMod)
            && let Some(option) = self.controller.selected_option()
        {
            return match option {
                O::Necklaces => 0x1cdb_c33d_837b_77bf,
                O::Rings | O::WalletChains | O::Underwear => 0x1b01_2076_1b96_12cb,
                O::Backpacks => 0x1cdb_c33d_837b_77bf,
                O::Piercings => 0x613e_62f9_184d_d337,
                _ => option.camera_key().unwrap_or(self.camera),
            };
        }
        self.camera
    }
    /// PC port: Edit Griptape's menu is up, where the deck shows its top face
    /// (`EditSkaterAnimation::set_board_grip_view`).
    pub(crate) fn board_grip_view(&self) -> bool {
        self.colour_filter
            && self.controller.menu() == EditSkaterMenu::WearStyles
            && self.current_part.is_some_and(|part| self.db.parts[part].slot == SKATE_DECK)
    }
    pub(crate) fn skate3_gesture_preview(&self)->Option<u32> {
        if self.gesture_settings.selected!=GestureSet::Skate3 {return None;}
        self.controller.selected_option().and_then(gesture_slot)
            .map(|slot|self.available_gestures[self.gesture_index(slot)])
    }
    pub(crate) fn body_key(&self) -> u64 {
        self.body
    }
    /// GetStringValue 0x826775f0, PlayGestureAnimation 0x82649a98 and
    /// ReceiveInput 0x8268dd2c..0x8268e088 use index zero when the equipped
    /// gesture is absent from the available list, without rewriting the slot.
    // Stored order is up, down, left, right. Both catalogs use different IDs.
    fn gesture_presets(&self)->[(&'static str,[u32;4]);3] {
        match self.gesture_settings.selected {
            GestureSet::SaintsRow2 => [("",[0;4]);3],
            GestureSet::Skate2=>[("#Celebrate",[4,8,13,14]),("#Showboat",[16,17,18,15]),("#Reactions",[1,3,7,5])],
            GestureSet::Skate3=>[("#Celebrate",[18,19,21,24]),("#Showboat",[0,1,10,29]),("#Reactions",[7,34,25,12])],
        }
    }
    fn preset_index(&self)->Option<usize>{
        let slots=match self.gesture_settings.selected {
            GestureSet::SaintsRow2=>return None,
            GestureSet::Skate2=>self.record.data.gestures,
            GestureSet::Skate3=>self.gesture_settings.skate3,
        };
        self.gesture_presets().iter().position(|(_,ids)|*ids==slots)
    }

    fn gesture_index(&self, slot: usize) -> usize {
        let selected = match self.gesture_settings.selected {
            GestureSet::SaintsRow2 => return 0,
            GestureSet::Skate2 => self.record.data.gestures[slot],
            GestureSet::Skate3 => self.gesture_settings.skate3[slot],
        };
        self.available_gestures
            .iter()
            .position(|&gesture| gesture == selected)
            .unwrap_or(0)
    }
    pub(crate) fn set_skate3_style(&mut self, settings: PcSkate3Style) -> RecordResult<()> {
        settings.validate().map_err(|e| e.to_string())?;
        self.skate3_style = settings;
        crate::diagnostics::test_log::event("skate3_style", format_args!("style={} posture={} trucks={} wheels={}", settings.style, settings.posture, settings.truck_tightness(), settings.wheel_hardness()));
        Ok(())
    }
    pub(crate) fn set_gesture_settings(&mut self, settings: PcGestureSettings) -> RecordResult<()> {
        settings.validate()?;
        let mut settings=settings;
        let custom=CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
        if crate::stilwater::pack().is_some() && Finish::RowSocial.read(&custom.colours,custom.is_male).1!=0 {
            settings.selected=GestureSet::SaintsRow2;
        } else if settings.selected==GestureSet::SaintsRow2 {
            settings.selected=GestureSet::Skate2;
        }
        crate::diagnostics::test_log::event("gesture_set", format_args!("selected={:?} skate2_up_down_left_right={:?} skate3_up_down_left_right={:?}", settings.selected, self.record.data.gestures, settings.skate3));
        self.gesture_settings = settings;
        let count = match settings.selected {
            GestureSet::SaintsRow2 => crate::stilwater::SOCIAL.len(),
            GestureSet::Skate2 => GESTURE_UNLOCK_NAMES.len(),
            GestureSet::Skate3 => SKATE3_GESTURE_HAL.len(),
        };
        self.available_gestures = (0..u32::try_from(count)?).collect();
        // The body follows the gestures only in the style menu, as `update` keeps it; another
        // menu keeps its own (a new career opens on Back Alley Pete's table).
        if matches!(self.controller.menu(), EditSkaterMenu::EditSkaterStyle | EditSkaterMenu::Gestures) {
            self.gesture_presentation();
        }
        Ok(())
    }
    // Dimensions live outside the clothing record. Keep both overrides local
    // to the editor palette. Saving and finishing read only the equipped data.
    pub(crate) fn preview_dimensions(&self) -> (crate::body_scale::Scales, [u8; 2]) {
        let mut body = self.current_body_scales();
        let mut board = crate::board_size::current();
        if self.preview.is_some() {
            if let Some(extra) = self.preset_preview.as_ref() {
                body = extra.scales;
                board = extra.size;
            }
        }
        (body, board)
    }

    fn preview_outfit(&mut self) -> bool {
        let path = self.outfit_path();
        let mut preview = self.record.clone();
        self.preview = None;
        self.preset_preview = None;
        self.outfit_status = Some(if !path.is_file() {
            "Empty"
        } else {
            match outfits::load(&path, &mut preview, &self.db, &self.vault, &self.available_parts, self.policy.unlock_all_clothing, self.female_model_available) {
                Ok(extra) => {
                    self.preset_preview = Some(extra);
                    self.preview = Some(preview);
                    "Preview"
                }
                Err(error) => outfits::load_status(error.as_ref()),
            }
        });
        true
    }

    fn layering(&self) -> bool {
        let outer = self.record.installed_parts[23];
        self.controller.category == Some(EditSkaterOption::TShirts)
            && self.db.find(23, outer.model, outer.material).is_some_and(|p| crate::hoodie::has_fitted_lining(&self.db, p))
    }

    fn layer_tee(&mut self, index: Option<usize>, preview: bool) -> RecordResult<()> {
        let mut next = self.record.clone();
        let mut custom = CharacterCustomizations::parse_prefix(next.customizations_bytes()?)?.0;
        let id = index.map(|i| {
            let p = &self.db.parts[i];
            CacPartId { model: p.model_id, material: p.material_id }
        }).unwrap_or_else(CacPartId::invalid);
        crate::hoodie::pin(&mut custom, Some(id));
        next.replace_customizations(&custom.encode()?)?;
        if preview {
            self.preview = Some(next);
        } else {
            self.record = next;
            self.preview = None;
        }
        Ok(())
    }

    /// `SetScreenState(24)` (`0x82684b40`), entering the wear styles menu or coming back to it:
    /// `mCurrentPart`'s colour when it is colourizable; unless it is a deck, its wear styles
    /// (`GetWearStyleAlternates`, which lists the part first, where `GetPartIndex` finds it) when
    /// it has others; its graphic when it is logoable.
    fn wear_styles_menu(&mut self) -> RecordResult<()> {
        use EditSkaterOption as O;
        let index = self.current_part.ok_or("CAC wear styles part absent")?;
        let part = &self.db.parts[index];
        let mut options = Vec::new();
        if self.colour_filter && part.slot == SKATE_DECK {
            // PC port: Edit Griptape's menu holds the griptape's colour alone, the deck turned
            // its top face to the camera (`board_grip_view`).
            self.wear_styles = Vec::new();
            self.controller.set_options(vec![O::WearStylesFilter, O::GripPattern, O::PlyColour, O::BoltColour, O::BoltHead, O::FrontLeftWheel, O::FrontRightWheel, O::RearLeftWheel, O::RearRightWheel, O::GripArt, O::WheelArt, O::TruckArt]);
            return Ok(());
        }
        if flag(part.colourizable) && category_has_colour(self.controller.category) {
            options.push(O::WearStylesColour);
        } else if self.colour_filter && record_ops::part_filter(part.slot).is_some() {
            // PC port: Apply Color's colour filter, in the colour row's place.
            options.push(O::WearStylesFilter);
        }
        self.wear_styles = Vec::new();
        if part.slot != SKATE_DECK {
            self.wear_styles = self.wear_style_alternates(index);
            if self.wear_styles.len() > 1 {
                self.wear_style_index = 0;
                options.push(O::WearStylesStyle);
            }
        }
        if part.slot == 18 { options.push(O::HatArt); }
        if part.slot == 25 { options.push(O::ChainLayer); }
        if part.slot == 23 && !crate::beta_wardrobe::imported(part.model_id, 23) && crate::hoodie::is_shirt(&self.db, part) {
            options.push(O::ShirtFit);
        }
        if part.slot == 23 && (crate::hoodie::has_fitted_lining(&self.db, part)
            || self.wear_styles.iter().any(|&i| crate::hoodie::has_fitted_lining(&self.db, &self.db.parts[i])))
        {
            Self::outer_rows(&self.db, index, &mut options);
        }
        if flag(part.logoable) {
            options.push(O::WearStylesGraphic);
        }
        if self.record.data.is_male && part.slot as usize == crate::pants_fit::PANTS && crate::pants_fit::Fit::of(part.model_id).is_some() {
            options.push(O::WaistHeight);
            if crate::pants_cuffs::supported(part.model_id) {
                options.extend([O::LeftCuff, O::RightCuff]);
            }
        }
        self.controller.set_options(options);
        Ok(())
    }
    fn outer_rows(db: &skate2_formats::cac_parts::CacPartDb,index:usize,rows:&mut Vec<EditSkaterOption>) {
        use EditSkaterOption as O;
        let part = &db.parts[index];
        if crate::hoodie::supports_sleeves(db, part) {
            rows.extend([O::LeftSleeve, O::RightSleeve]);
        }
    }
    fn gesture_presentation(&mut self) {
        if self.controller.menu()==EditSkaterMenu::Gestures {
            use EditSkaterOption as O;
            let mut rows = EditSkaterMenu::Gestures.initial_options().to_vec();
            if self.gesture_settings.selected==GestureSet::SaintsRow2 { rows.retain(|r| *r!=O::GesturePreset); }
            if self.controller.skate3_gestures || crate::stilwater::pack().is_some() { rows.insert(0,O::GestureSet); }
            self.controller.set_options(rows);
        }
        if self.gesture_settings.selected != GestureSet::Skate2 {
            // The room composes the embedded S3 gesture over this native
            // CAS base, using the explicit catalog-aware preview selection.
            self.body = MAIN;
            return;
        }
        self.body = self
            .controller
            .selected_option()
            .and_then(gesture_slot)
            .map(|slot| GESTURE_BODY[self.available_gestures[self.gesture_index(slot)] as usize])
            .unwrap_or(MAIN);
    }
    pub(crate) fn update(
        &mut self,
        input: EditSkaterInput,
        elapsed_ms: u32,
        preview_delay_ms: u32,
    ) -> RecordResult<EditSkaterEffects> {
        let mut e = EditSkaterEffects::default();
        let favorite = input.bumpers[1] && !self.favorite_down;
        self.favorite_down = input.bumpers[1];
        if input.up || input.down || input.left || input.right || input.start || input.back {
            self.confirm_save = false;
            self.confirm_reset = false;
        }
        if self.graphic_pending {
            return Ok(e);
        }
        if self.controller.menu() == EditSkaterMenu::GraphicAdjust {
            self.adjust_graphic(input, &mut e)?;
            return Ok(e);
        }
        if self.controller.menu() == EditSkaterMenu::TattooAdjust {
            self.adjust_tattoo(input, &mut e)?;
            return Ok(e);
        }
        if self.shop.not_enough_cash {
            // The one-option sk8popup takes A (core_a_button); NotEnoughCashCallback
            // 0x82659e78 then opens the receipt in mode 1 when it holds a part.
            if input.select {
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_A_BUTTON"));
                self.shop.not_enough_cash = false;
                if !self.shop.receipt().is_empty() {
                    self.shop.open_receipt(1);
                }
            }
            return Ok(e);
        }
        if self.shop.screen.is_some() {
            self.receipt_input(input, &mut e)?;
            return Ok(e);
        }
        if let Some(mut selected) = self.exit_confirmation {
            // Finish's sPopupInfo is not cancellable either: Up and Down move the wrapping
            // picker; A answers LeavingCACConfirmationCallback 0x826899d0, Yes with Shutdown,
            // No with SetScreenState(9) (the new career's mSubState 1 becomes 2, which leaves
            // its B and Start rules as they were).
            if input.up {
                selected = 1 - selected;
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_NAV_UP"));
            }
            if input.down {
                selected = 1 - selected;
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_NAV_DOWN"));
            }
            self.exit_confirmation = Some(selected);
            if input.select {
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_A_BUTTON"));
                self.exit_confirmation = None;
                if selected == 0 {
                    self.preview = None;
                    self.controller.close();
                    e.finish = true;
                } else {
                    let a = self.controller.push(EditSkaterMenu::EditSkaterMain);
                    self.action(a, &mut e)?;
                }
            }
            return Ok(e);
        }
        if let Some(mut selected) = self.gender_confirmation {
            // The GenderSwitch sPopupInfo is not cancellable, so sk8popup hands every key to
            // its wrapping menu_picker: Up and Down move and sound, A sounds and selects.
            if input.up {
                selected = 1 - selected;
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_NAV_UP"));
            }
            if input.down {
                selected = 1 - selected;
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_NAV_DOWN"));
            }
            self.gender_confirmation = Some(selected);
            if input.select {
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_A_BUTTON"));
                self.gender_confirmation = None;
                if selected == 0 {
                    self.switch_gender()?;
                    e.recipe_changed = true;
                }
            }
            return Ok(e);
        }
        // PC port: the colour picker takes every key while it is open.
        if self.colour_picker.is_some() {
            if self.controller.visible && !self.controller.busy {
                self.colour_picker_input(input, elapsed_ms, &mut e)?;
            }
            return Ok(e);
        }

        if input.misc && !self.controller.busy && self.controller.menu()==EditSkaterMenu::LogoSources && self.graphic_uses_locations() {
            self.logo_zone ^= 4;
            self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_NAV_RIGHT"));
            return Ok(e);
        }
        if input.misc && !self.controller.busy && self.controller.menu()==EditSkaterMenu::TattooSources {
            self.tattoos.zone=(self.tattoos.zone+tattoos::LAYER)%(2*tattoos::LAYER);
            self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_NAV_RIGHT"));
            return Ok(e);
        }
        if favorite && self.can_filter() && self.controller.visible && !self.controller.busy
            && let Some(i) = self.parts.get(self.controller.selected()).copied().flatten()
        {
            let p = &self.db.parts[i];
            let key = (p.slot, p.model_id, p.material_id);
            let mut updated = self.favorites.clone();
            if !updated.remove(&key) { updated.insert(key); }
            if let Err(error) = outfits::save_favorites(&updated) {
                eprintln!("Cannot save favorites {error}");
                return Ok(e);
            }
            self.favorites = updated;
            if self.source == FAVORITES {
                let cursor = self.controller.selected();
                let category = self.controller.category.unwrap();
                self.action(EditSkaterAction::LoadParts(category), &mut e)?;
                if self.parts.iter().all(Option::is_none) {
                    self.source = 0;
                    self.action(EditSkaterAction::LoadParts(category), &mut e)?;
                }
                let selected = self.parts.iter().position(|p| *p == Some(i)).unwrap_or(cursor);
                self.controller.set_part_count(self.parts.len(), Some(selected));
                self.preview = None;
                e.recipe_changed = true;
            }
            self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_A_BUTTON"));
            return Ok(e);
        }
        if input.misc && self.can_filter() && !self.controller.busy {
            let category = self.controller.category.unwrap();
            for _ in 0..SOURCES.len() {
                self.source = (self.source + 1) % SOURCES.len();
                self.action(EditSkaterAction::LoadParts(category), &mut e)?;
                if self.parts.iter().flatten().any(|&i| self.db.parts[i].model_id != crate::underwear::MODEL) { break; }
            }
            self.preview = None;
            e.recipe_changed = true;
            self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_NAV_RIGHT"));
            return Ok(e);
        }
        let previous_option = self.controller.selected_option();
        let previous_menu = self.controller.menu();
        let accepting = self.controller.visible && !self.controller.busy;
        self.controller.receipt_pending = !self.shop.receipt().is_empty();
        let actions = self.controller.update(input);
        self.sounds
            .extend(self.controller.take_sounds().into_iter().map(FeSoundRequest::Play));
        for action in actions {
            self.action(action, &mut e)?;
        }
        if previous_menu == self.controller.menu()
            && matches!(previous_menu, EditSkaterMenu::Outfits)
            && previous_option != self.controller.selected_option()
        {
            // Show what Save Current will actually write. Returning to the slot
            // or highlighting Load previews it again without committing it.
            if !matches!(self.controller.selected_option(),
                Some(EditSkaterOption::OutfitSlot | EditSkaterOption::OutfitLoad)) {
                self.preset_preview = None;
                self.outfit_status = None;
                e.recipe_changed |= self.preview.take().is_some();
            } else {
                e.recipe_changed |= self.preview_outfit();
            }
        }
        if (tattoos::installed() && self.controller.menu().is_tattoo_menu() != previous_menu.is_tattoo_menu())
            || (self.controller.menu() == EditSkaterMenu::Underwear) != (previous_menu == EditSkaterMenu::Underwear)
        {
            e.recipe_changed = true;
        }
        // createskater SetSelection, behind every style and morph Up/Down, calls
        // Game.OnMenuHilight; Push/PopScreenState call SetScreenState. Both stop the slider.
        if self.controller.menu() != previous_menu
            || accepting
                && matches!(previous_menu.movie_mode(), "style" | "morph")
                && (input.up || input.down)
        {
            self.stop_slider();
        }
        if matches!(self.controller.menu(), EditSkaterMenu::EditSkaterStyle | EditSkaterMenu::Gestures)
            && self.controller.selected_option() != previous_option
        {
            self.gesture_presentation();
        }
        if let Some(a) = self
            .controller
            .advance_preview(elapsed_ms, preview_delay_ms)
        {
            self.action(a, &mut e)?;
        }
        let mut adjusting_baked_morph = false;
        if self.controller.visible && !self.controller.busy {
            if let Some(o) = self
                .controller
                .selected_option()
                .filter(|o| o.definition().kind == "morph")
            {
                let settings = self
                    .vault
                    .instance(0xbb85_2b43_8bf5_78ed, 0xd7ed_bd36_2d7d_2152);
                let threshold = f32::from_bits(
                    settings
                        .try_scalar_word(0x2a50_1f56_1e08_8458, 0)?
                        .unwrap_or(0),
                );
                let step = f32::from_bits(
                    settings
                        .try_scalar_word(0x2d44_97b7_0742_fd97, 0)?
                        .unwrap_or(0),
                );
                let direction = if input.morph_axis > threshold
                    || input.morph_axis_secondary > threshold
                {
                    1.0
                } else if input.morph_axis < -threshold || input.morph_axis_secondary < -threshold {
                    -1.0
                } else {
                    0.0
                };
                // OnUpdate82670400 loops cas_slider while the stick moves the morph, and stops
                // it at a clamped bound or once the stick is back inside the threshold.
                if direction != 0.0 {
                    let normalized_delta = step * direction;
                    let (changed, clamped) = if let Some(dimension) = o.body_scale() {
                        let skate3_female = self.skate3_female();
                        self.body_scales.for_appearance_mut(self.record.data.is_male, skate3_female)
                            .adjust(dimension, normalized_delta)
                    } else if o == EditSkaterOption::GaugeSize {
                        self.adjust_gauge(normalized_delta, false)?
                    } else if o == EditSkaterOption::WaistHeight {
                        self.adjust_waist(normalized_delta)?
                    } else {
                        self.adjust_morph(o, normalized_delta)?
                    };
                    if clamped {
                        self.stop_slider();
                    } else if !self.slider {
                        self.slider = true;
                        self.sounds.push(FeSoundRequest::Loop("FE_SOUND_CAS_SLIDER"));
                    }
                    if matches!(o, EditSkaterOption::BodyShapeSize | EditSkaterOption::BodyShapeThin) {
                        // Body morphs also alter the fitted clothing and still use the recipe preview.
                        adjusting_baked_morph = !clamped
                            && self.gender_confirmation.is_none() && self.exit_confirmation.is_none();
                        self.baked_morph_pending |= changed;
                    } else if matches!(o, EditSkaterOption::GaugeSize | EditSkaterOption::WaistHeight) {
                        e.recipe_changed |= changed;
                    } else if o.body_scale().is_none() {
                        e.face_morph_changed |= changed;
                    }
                } else {
                    self.stop_slider();
                }
            }
        }
        if (!adjusting_baked_morph || e.recipe_changed) && std::mem::take(&mut self.baked_morph_pending) {
            e.recipe_changed = true;
        }
        Ok(e)
    }
    /// The `+0x12EE` test at every cas_slider stop site.
    fn stop_slider(&mut self) {
        if std::mem::take(&mut self.slider) {
            self.sounds.push(FeSoundRequest::Stop("FE_SOUND_CAS_SLIDER"));
        }
    }
    pub(crate) fn take_sounds(&mut self) -> Vec<FeSoundRequest> {
        std::mem::take(&mut self.sounds)
    }
    /// `OnLeave` 0x82680570 stops a slider still looping after the fade.
    pub(crate) fn leave(&mut self) -> Vec<FeSoundRequest> {
        self.stop_slider();
        self.take_sounds()
    }
    /// PC port: the receipt's lines leave the record as Edit Cart's (`UpdateReceiptList`) would
    /// with none kept, as the online game closes the editor for the player: the skater keeps
    /// only what it owns or bought.
    pub(crate) fn drop_receipt(&mut self) -> RecordResult<()> {
        if !self.shop.receipt().is_empty() {
            self.shop.update_receipt_list(&self.db, &self.available_parts, &mut self.record, &self.undo, &[])?;
            self.restore_undo_filters()?;
        }
        Ok(())
    }
    fn can_filter(&self) -> bool {
        self.controller.menu() == EditSkaterMenu::PartThumbnails && self.controller.pooled_grid()
            && self.piercing_location().is_none() && self.controller.category.is_some_and(|o| clothing_slot(o).is_some())
    }

    fn action(&mut self, a: EditSkaterAction, e: &mut EditSkaterEffects) -> RecordResult<()> {
        use EditSkaterAction as A;
        use EditSkaterMenu as M;
        use EditSkaterOption as O;
        match a {
            A::SelectDynamicRow(row) => {
                if self.controller.menu() == M::TattooSources {
                    return self.choose_tattoo_source(row, e);
                }
                if tattoos::installed() {
                    return self.enter_tattoo_region(row, e);
                }
                let key = *self
                    .stamp_zones
                    .get(row)
                    .ok_or("CAC tattoo zone row out of range")?;
                self.stamp_zone = Some(key);
                let a = self.controller.push(M::TattooThumbnails);
                self.action(a, e)?;
            }
            // Finish 0x8268b828 opens the exit confirmation, default Yes; its
            // FrontEndState_Popup::OnEnter 0x82658474 sounds core_popup.
            A::Finish => {
                self.exit_confirmation = Some(0);
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_POPUP"));
            }
            A::OpenReceipt => self.shop.open_receipt(0),
            A::ClearPreview => {
                self.preset_preview = None;
                e.recipe_changed |= self.preview.take().is_some();
                if self.controller.menu() != M::EditSkaterMain {
                    self.camera = SHOP;
                }
            }
            A::EnterMenu(m) => {
                match m {
                    M::Outfits => {
                        self.body = MAIN;
                        self.camera = MAIN;
                        e.recipe_changed |= self.preview_outfit();
                    }
                    M::Tattoos => {
                        self.stamp_zones = Vec::new();
                        for slot in [0, 1, 23] {
                            self.stamp_zones.extend(self.zones_for_slot(slot, true)?);
                        }
                        let extra = if tattoos::installed() {
                            self.camera = PETE;
                            tattoos::EXTRA_ZONES.len()
                        } else {
                            0
                        };
                        self.controller.set_dynamic_count(self.stamp_zones.len() + extra);
                    }
                    M::TattooSources => self.controller.set_dynamic_count(tattoos::SOURCES.len()),
                    M::TattooThumbnails if tattoos::installed() => self.load_tattoo_designs()?,
                    M::TattooThumbnails | M::GraphicThumbnails => {
                        self.load_stamps()?;
                        if m == M::GraphicThumbnails && self.logo_target.is_some() {
                            self.select_worn_graphic()?;
                        } else {
                            self.controller.set_part_count(self.stamps.len(), None);
                        }
                        if m == M::TattooThumbnails {
                            let i = self.vault.instance(
                                STAMP_ZONE,
                                self.stamp_zone.ok_or("CAC stamp zone absent")?,
                            );
                            self.camera = qword(&i, 0)?;
                        }
                    }
                    M::EditSkaterMain => {
                        self.camera = MAIN;
                        self.body = MAIN;
                        self.undo = self.record.clone();
                    }
                    M::BodyShape => {
                        self.scales_before_edit = self.current_body_scales();
                        if self.skate3_female() {
                            let mut rows = M::BodyShape.initial_options().to_vec();
                            rows.insert(1, O::BodyShapeThin);
                            self.controller.set_options(rows);
                        }
                    }
                    M::Slappys | M::MerchandisePools => {
                        self.unified = self.controller.turn_scope().get(1) == Some(&M::Slappys)
                            && !self.controller.skate1_pool && !self.controller.skate2_beta_pool && !self.controller.skate3_pool && !self.controller.skate2_npc_pool;
                        self.source = if self.unified { 0 } else if self.controller.skate1_pool { 6 } else if self.controller.skate2_npc_pool { 5 }
                            else if self.controller.skate3_beta_pool { 4 } else if self.controller.skate3_pool { 3 }
                            else if self.controller.skate2_beta_pool { 2 } else { 1 };
                        if m == M::Slappys && (!self.record.data.is_male || self.controller.skate3_pool) {
                            let rows = self.controller.options().iter().copied()
                                .filter(|row| *row != O::Underwear).collect();
                            self.controller.set_options(rows);
                        }
                        self.camera = SHOP;
                        self.body = SHOP;
                    }
                    M::EditSkaterStyle | M::Gestures => self.gesture_presentation(),
                    M::CustomGraphics => {
                        self.body = SHOP;
                        self.camera = SHOP;
                        self.graphic_error = None;
                    }
                    M::GraphicSlot => self.refresh_graphic_slot(),
                    M::LogoSources => self.logo_sources(),
                    M::Board | M::Skateboards => {
                        self.body = SHOP;
                        self.camera = 0xa9a4_a1c4_34a3_e055;
                    }
                    M::WearStyles => self.wear_styles_menu()?,
                    M::Belts | M::Buckles => {
                        if let Some(key) = O::Belts.camera_key() {
                            self.camera = key;
                        }
                    }
                    M::Underwear => {
                        self.controller.select_option(O::UnderwearStyle);
                        if let Some(key) = O::Legs.camera_key() {
                            self.camera = key;
                        }
                    }
                    M::Hair => {
                        if self.skate3_female() {
                            self.controller.skate3_hair_pool = true;
                        }
                        self.hair_variant = self.installed_hair().and_then(|p| HairVariant::of(&self.db, p)).unwrap_or(HairVariant::Normal);
                    }
                    M::BackAlleyPete => {
                        self.controller.skate2_npc_pool = false;
                        self.camera = PETE;
                        self.body = PETE;
                        self.refresh_body_mods();
                    }
                    M::Accessories => {
                        self.camera = SHOP;
                        self.body = SHOP;
                        if self.controller.turn_scope().get(1) == Some(&M::Accessories) {
                            self.source = 0;
                            self.unified = true;
                        }
                        self.controller.set_options(M::Accessories.initial_options().iter().copied()
                            .chain([O::Backpacks, O::Rings, O::Necklaces, O::WalletChains].into_iter()
                                .filter(|o| !M::Accessories.initial_options().contains(o) && self.unified && self.controller.skate2_npc_merchandise))
                            .filter(|option| *option != O::Tattoos || !tattoos::installed())
                            .filter(|option| *option != O::Belts || (self.record.data.is_male && !self.controller.skate3_pool))
                            .collect());
                    }
                    _ => {}
                }
                if let Some(o) = menu_option(m) {
                    if let Some(key) = o.camera_key() {
                        self.camera = key;
                    }
                }
            }
            A::LoadParts(o) => {
                if let Some(placement) = self.piercing_location() {
                    return self.load_piercings(o, placement);
                }
                // PC port: with Skate 3 data linked, the Merchandise Pools row chosen picks the
                // game whose clothing the list holds.
                let pooled = self.controller.skate3_merchandise;
                let skate3 = self.controller.skate3_pool;
                let beta = self.beta_wardrobe.available() && self.controller.skate2_beta_pool;
                let beta3 = self.controller.skate3_beta_pool;
                let npc = self.controller.skate2_npc_pool;
                let skate3_data = crate::skate3::linked();
                let indices = clothing_parts(&self.db, o, self.record.data.is_male, |p| {
                    self.db
                        .parts
                        .iter()
                        .position(|q| std::ptr::eq(p, q))
                        .is_some_and(|i| {
                            if let Some((_, low)) = crate::beta_wardrobe::waist_style(&self.db, p)
                                && let Some(other) = self.waist_partner(i) {
                                // Represent a saved Low selection with its own part so
                                // re-entering the grid cannot preview the Hip cut over it.
                                let low_part = if low { p } else { &self.db.parts[other] };
                                let worn = self.record.installed_parts[15];
                                let prefer_low = (worn.model, worn.material) == (low_part.model_id, low_part.material_id);
                                if low != prefer_low { return false; }
                            }
                            if self.can_filter() {
                                if !self.available_parts[i] || crate::npc_accessories::is_skate3(p.model_id) { return false; }
                                let pool = if crate::npc_accessories::label(p.model_id).is_some() { 5 }
                                    else if let Some(d) = self.beta_wardrobe.display(p) { if !d.selectable { return false; } if d.skate1 { 6 } else { 2 } }
                                    else if let Some(d) = skate3_data.as_ref().and_then(|d| d.beta_part(p)) { if !d.selectable { return false; } 4 }
                                    else if self.db.is_skate3(i) { 3 } else { 1 };
                                return self.source == 0 || pool == self.source ||
                                    (self.source == FAVORITES && self.favorites.contains(&(p.slot,p.model_id,p.material_id)));
                            }
                            self.available_parts[i]
                                && (crate::npc_accessories::label(p.model_id).is_some() == npc)
                                && !crate::npc_accessories::is_skate3(p.model_id)
                                && (!pooled || self.db.is_skate3(i) == skate3)
                                && match self.beta_wardrobe.display(p) {
                                    Some(display) => display.selectable && (if display.skate1 { self.controller.skate1_pool } else { beta }),
                                    None => !beta && !self.controller.skate1_pool,
                                }
                                && match skate3_data.as_ref().and_then(|data| data.beta_part(p)) {
                                    Some(display) => beta3 && display.selectable,
                                    None => !beta3,
                                }
                        })
                })?;
                self.parts = indices.into_iter().map(Some).collect();
                let slot = clothing_slot(o).ok_or("CAC category has no native part slot")?;
                let removable = record_ops::can_remove_part(slot);
                if removable {
                    self.parts.insert(0, None);
                }
                let worn = self.parts.iter().position(|p| match p {
                    Some(i) => {
                        let p = &self.db.parts[*i];
                        let id = self.record.installed_parts[slot as usize];
                        p.model_id == id.model && p.material_id == id.material
                    }
                    None => {
                        self.record.installed_parts[slot as usize]
                            == skate2_formats::skater_profile::CacPartId::invalid()
                    }
                });
                // SetScreenState82684b40: nullable slots start on Remove;
                // other categories put the worn part at the front.
                if !removable {
                    if let Some(index) = worn {
                        let worn = self.parts.remove(index);
                        self.parts.insert(0, worn);
                    }
                }
                if slot == 15 && self.record.data.is_male && self.source <= 2
                    && let Some(index) = self.db.slot_range(slot).find(|&i| self.db.parts[i].model_id == crate::underwear::MODEL)
                {
                    self.parts.retain(|part| *part != Some(index));
                    self.parts.insert(0, Some(index));
                }
                self.controller.set_part_count(self.parts.len(), Some(0));
                if let Some(key) = o.camera_key() {
                    self.camera = key;
                }
            }
            A::PreviewPart(row) => {
                if self.layering() {
                    self.layer_tee(*self.parts.get(row).ok_or("CAC shirt row out of range")?, true)?;
                } else if let Some(placement) = self.piercing_location() {
                    let choice = self.piercing_choice(row)?;
                    let mut preview = self.record.clone();
                    placement.apply(&self.db, &mut preview, choice)?;
                    self.preview = Some(preview);
                } else if let Some(i) = *self.parts.get(row).ok_or("CAC preview row out of range")? {
                    let mut preview = self.record.clone();
                    record_ops::wear_part(&mut preview, &self.db, &self.db.parts[i])?;
                    self.preview = Some(preview);
                } else {
                    self.preview = None;
                }
                e.recipe_changed = true;
            }
            A::SelectPart(row) => {
                match self.controller.menu() {
                    M::GraphicThumbnails => {
                        self.choose_logo(row, e)?;
                        return Ok(());
                    }
                    M::TattooThumbnails => {
                        if tattoos::installed() {
                            return self.choose_tattoo(row, e);
                        }
                        self.select_stamp(row)?;
                        e.recipe_changed = true;
                        return Ok(());
                    }
                    _ => {}
                }
                if let Some(placement) = self.piercing_location() {
                    let choice = self.piercing_choice(row)?;
                    placement.apply(&self.db, &mut self.record, choice)?;
                    self.preview = None;
                    self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_A_BUTTON"));
                    e.recipe_changed = true;
                    if choice.is_some_and(|id| beta_piercings::GaugeEar::adjustment(id.model).is_some()) {
                        let a = self.controller.push(M::EarStretch);
                        if self.gauge_ear()? == beta_piercings::GaugeEar::Septum {
                            self.controller.set_options(vec![O::GaugeSize]);
                        }
                        self.action(a, e)?;
                    }
                } else {
                    self.colour_filter = false;
                    self.select_part(row, e)?;
                }
            }
            // PC port: Apply Color on a row of a shirt or pants list. A part with a colour of its
            // own opens its colour row, as A does; any other opens the colour filter's. The
            // remove row and standalone underwear have neither.
            A::ApplyColour(row) => {
                if self.layering() { return Ok(()); }
                let Some(i) = *self.parts.get(row).ok_or("CAC selected row out of range")? else {
                    return Ok(());
                };
                let part = &self.db.parts[i];
                if part.model_id == crate::underwear::MODEL { return Ok(()); }
                self.colour_filter = part.slot == SKATE_DECK
                    || (!(flag(part.colourizable) && category_has_colour(self.controller.category))
                        && record_ops::part_filter(part.slot).is_some());
                self.select_part(row, e)?;
            }
            A::AdjustOption { option: option @ (O::BoardLength | O::BoardWidth), forward } => {
                crate::board_size::step(option == O::BoardWidth, forward);
            }
            A::AdjustOption { option: O::HairStyle, forward } if self.controller.saints_pool==0 => {
                if crate::stilwater::pack().is_some() {
                    let mut custom=CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                    if Finish::RowHair.read(&custom.colours,custom.is_male).1!=0 {
                        Finish::RowHair.write(&mut custom,[0.;3],0);
                        Finish::RowHat.write(&mut custom,[0.;3],0);
                        self.record.replace_customizations(&custom.encode()?)?;
                        e.recipe_changed=true;
                    }
                }
                let current = self.record.installed_parts[hair_choices::SLOT];
                let next = self.hair_catalog().step(current, self.hair_variant, forward);
                e.recipe_changed |= self.set_hair(next);
            }
            A::AdjustOption { option: O::HatHairs, .. } | A::ActivateOption(O::HatHairs) => {
                if crate::stilwater::pack().is_some() {
                    let mut custom=CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                    let style=crate::stilwater::style(&custom.colours,custom.is_male);
                    if style.wear[0] != 0 {
                        // The equipped hat requires the fitted cut. Do not turn
                        // that automatic fit into a permanent hair preference.
                        return Ok(());
                    }
                    if style.hair!=0 {
                        Finish::RowHat.write(&mut custom,[0.;3],u8::from(!style.hat));
                        self.record.replace_customizations(&custom.encode()?)?;
                        e.recipe_changed=true;
                        return Ok(());
                    }
                }
                self.hair_variant = match self.hair_variant {
                    HairVariant::Normal => HairVariant::Hat,
                    HairVariant::Hat => HairVariant::Normal,
                };
                let current = self.record.installed_parts[hair_choices::SLOT];
                let next = self.hair_catalog().counterpart(current, self.hair_variant);
                e.recipe_changed |= self.set_hair(next);
            }
            A::AdjustOption { option, forward } => {
                if self.adjust(option, forward, e)? {
                    e.recipe_changed = true;
                }
            }
            A::ActivateOption(o) => match o {
                o if o.row_wear().is_some() => {
                    self.controller.material_site=o.row_wear().expect("wear row");
                    if self.row_material()?.is_none(){ self.adjust(o,true,e)?; e.recipe_changed=true; }
                    if let Some((_,material))=self.row_material()? {
                        let mut rows=[O::RowPrimary,O::RowSecondary,O::RowTrim][..material.count].to_vec();
                        if !material.metals.is_empty(){rows.push(O::RowMetal);}
                        if !rows.is_empty(){
                            let camera = self.camera_key();
                            let action=self.controller.push(M::RowMaterials);
                            self.camera = camera;
                            self.controller.set_options(rows);
                            self.action(action,e)?;
                        }
                    }
                }
                o if buckle_index(o).is_some() => {
                    let index = buckle_index(o).expect("buckle row");
                    let mut custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                    let mut belt = crate::belts::Belt::read(&custom.colours, custom.is_male);
                    if belt.buckle != index || belt.strap == 0 {
                        Finish::RowWear19.write(&mut custom,[0.;3],0);
                        belt.buckle = index;
                        belt.strap = belt.strap.max(1);
                        belt.write(&mut custom);
                        self.record.replace_customizations(&custom.encode()?)?;
                        e.recipe_changed = true;
                    }
                }
                o if o.graphic_slot().is_some() => {
                    self.graphic_slot = o.graphic_slot().expect("selected graphic slot");
                    self.graphic_error = None;
                    let a = self.controller.push(M::GraphicSlot);
                    self.action(a, e)?;
                }
                O::GraphicAdd | O::GraphicReplace => {
                    self.graphic_error = None;
                    self.graphic_pending = true;
                    self.graphic_request = Some(self.graphic_slot);
                }
                O::GraphicDelete => self.graphic_delete = Some(self.graphic_slot),
                O::WearStylesGraphic => self.open_logo_options(e)?,
                O::LogoFront | O::LogoBack | O::LogoLeft | O::LogoRight => {
                    self.logo_zone = o as u8 - O::LogoFront as u8;
                    self.open_logo_sources(e)?;
                }
                O::LogoStock | O::LogoSkate3 | O::LogoLocal => {
                    self.logo_source = o;
                    let a = self.controller.push(M::GraphicThumbnails);
                    self.action(a, e)?;
                }
                O::Grips => {
                    let deck = self.record.installed_parts[SKATE_DECK as usize];
                    self.current_part = self.db.slot_range(SKATE_DECK).find(|&index| {
                        let part = &self.db.parts[index];
                        part.model_id == deck.model && part.material_id == deck.material
                    });
                    if self.current_part.is_some() {
                        self.controller.category = Some(O::Boards);
                        self.colour_filter = true;
                        let action = self.controller.push(M::WearStyles);
                        self.action(action, e)?;
                    }
                }
                O::Finished => self.action(A::Finish, e)?,
                O::WearStylesAccept => {
                    for a in self.controller.update(EditSkaterInput {
                        back: true,
                        ..Default::default()
                    }) {
                        self.action(a, e)?;
                    }
                }
                O::RestoreDefaults => {
                    if !self.confirm_reset {
                        self.confirm_reset = true;
                        return Ok(());
                    }
                    self.confirm_reset = false;
                    self.outfit_status = Some(match self.restore_defaults() {
                        Ok(()) => {
                            e.recipe_changed = true;
                            "Defaults restored"
                        }
                        Err(err) => {
                            eprintln!("Cannot restore default appearance: {err}");
                            "Reset failed"
                        }
                    });
                }
                O::OutfitSave | O::OutfitLoad => {
                    let path = self.outfit_path();
                    let save = o == O::OutfitSave;
                    if save && path.exists() && !self.confirm_save {
                        self.confirm_save = true;
                        return Ok(());
                    }
                    self.confirm_save = false;
                    let result = if save {
                        outfits::save(&path, &self.record, outfits::Extra {
                            scales: self.current_body_scales(), size: crate::board_size::current(),
                            style: self.skate3_style, gestures: self.gesture_settings,
                        })
                    } else {
                        self.load_preset(&path)
                    };
                    self.outfit_status = Some(match result {
                        Ok(()) if save => { e.recipe_changed |= self.preview.take().is_some(); "Saved" },
                        Ok(()) => {
                            self.preview = None;
                            self.preset_preview = None;
                            e.recipe_changed = true;
                            "Equipped"
                        }
                        Err(err) => {
                            eprintln!("Outfit slot {}: {err}", self.outfit + 1);
                            if save { "Save failed" } else if path.is_file() { outfits::load_status(err.as_ref()) } else { "Empty" }
                        }
                    });
                }
                O::PartUndo => {
                    self.record = self.undo.clone();
                    self.preview = None;
                    e.recipe_changed = true;
                }
                O::MorphingUndo => {
                    if self.controller.menu() == M::BodyShape {
                        let skate3_female = self.skate3_female();
                        *self.body_scales.for_appearance_mut(self.record.data.is_male, skate3_female) = self.scales_before_edit;
                    }
                    let (mut custom, _) =
                        CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?;
                    let (undo, _) =
                        CharacterCustomizations::parse_prefix(self.undo.customizations_bytes()?)?;
                    custom.morph_bits = undo.morph_bits;
                    self.record.replace_customizations(&custom.encode()?)?;
                    e.recipe_changed = true;
                }
                O::RestoreBodyDefaults => {
                    let skate3_female = self.skate3_female();
                    let male = self.record.data.is_male;
                    let defaults = record_ops::morph_defaults(&self.morph_vault()?, male)?;
                    let (mut custom, _) =
                        CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?;
                    for option in [O::BodyShapeSize, O::BodyShapeThin] {
                        if option == O::BodyShapeThin && !skate3_female {
                            continue;
                        }
                        let zone = self.morph_zone(option)?;
                        let value = custom.morph_bits.get_mut(zone).ok_or("CAC morph zone out of range")?;
                        let default = *defaults.get(zone).ok_or("CAC morph default out of range")?;
                        e.recipe_changed |= *value != default;
                        *value = default;
                    }
                    if e.recipe_changed {
                        self.record.replace_customizations(&custom.encode()?)?;
                    }
                    *self.body_scales.for_appearance_mut(male, skate3_female) = crate::body_scale::Scales::default();
                }
                O::FemaleModel => e.recipe_changed |= self.switch_female_model()?,
                O::Gender => {
                    // OnMenuSelect8268b408 opens the GenderSwitch popup, whose
                    // FrontEndState_Popup::OnEnter82658474 sounds core_popup.
                    self.gender_confirmation = Some(0);
                    self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_POPUP"));
                }
                // PC port: A on a colour row of tints opens the colour picker on its colour.
                _ if o.definition().kind == "color" || Finish::for_row(o).is_some() => {
                    if self.colour_pickable(o)? {
                        self.open_colour_picker(o)?;
                    }
                }
                _ if o.definition().kind != "option" => {}
                _ => {
                    return Err(
                        format!("CAC native option {o:?} needs its operation binding").into(),
                    );
                }
            },
        }
        Ok(())
    }
    fn installed_hair(&self) -> Option<&skate2_formats::cac_parts::CacPart> {
        let id = self.record.installed_parts[hair_choices::SLOT];
        self.db.find(hair_choices::SLOT as u8, id.model, id.material)
    }

    fn hair_catalog(&self) -> HairCatalog<'_> {
        HairCatalog {
            db: &self.db,
            available: &self.available_parts,
            skate3: self.controller.skate3_hair_pool,
            skate3_female: self.skate3_female(),
        }
    }

    fn set_hair(&mut self, id: Option<CacPartId>) -> bool {
        let current = &mut self.record.installed_parts[hair_choices::SLOT];
        if let Some(id) = id.filter(|&id| id != *current) {
            *current = id;
            self.preview = None;
            return true;
        }
        false
    }

    fn shirt_fit_state(&self, custom: &CharacterCustomizations) -> (u64, bool, u8) {
        let shirt = self.record.installed_parts[23].model;
        let pants = self.record.installed_parts[crate::pants_fit::PANTS].model;
        let raised = custom.is_male && crate::pants_fit::Fit::of(pants)
            .is_some_and(|fit| fit.position(&custom.colours, true, pants) >= 0.9999);
        (shirt, raised, Finish::shirt_fit(&custom.colours, custom.is_male, shirt, raised))
    }

    fn adjust_waist(&mut self, delta: f32) -> RecordResult<(bool, bool)> {
        let model = self.record.installed_parts[crate::pants_fit::PANTS].model;
        let Some(fit) = crate::pants_fit::Fit::of(model) else { return Ok((false, true)); };
        let mut custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
        let old = fit.position(&custom.colours, custom.is_male, model);
        let next = (old + delta).clamp(0., 1.);
        if next != old {
            crate::pants_fit::write_position(&mut custom, model, next);
            self.record.replace_customizations(&custom.encode()?)?;
        }
        Ok((next != old, next <= 0. || next >= 1.))
    }

    fn gauge_ear(&self) -> RecordResult<beta_piercings::GaugeEar> {
        self.controller.category.and_then(Placement::from_option)
            .and_then(beta_piercings::GaugeEar::from_placement).ok_or_else(|| "CAC plug ear missing".into())
    }

    fn adjust_gauge(&mut self, delta: f32, switch_style: bool) -> RecordResult<(bool, bool)> {
        let ear = self.gauge_ear()?;
        let mut custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
        let mut gauge = ear.read(&custom.colours, custom.is_male);
        let next = gauge.stretch + delta;
        gauge.stretch = next.clamp(0., 1.);
        gauge.tunnel ^= switch_style;
        let changed = ear.write(&mut custom, gauge);
        if changed {
            self.record.replace_customizations(&custom.encode()?)?;
        }
        Ok((changed, next <= 0. || next >= 1.))
    }

    fn piercing_location(&self) -> Option<Placement> {
        if self.controller.menu() == EditSkaterMenu::PartThumbnails {
            self.controller.category.and_then(Placement::from_option)
        } else {
            None
        }
    }

    fn piercing_choice(&self, row: usize) -> RecordResult<Option<CacPartId>> {
        Ok(self.parts.get(row).ok_or("CAC piercing row out of range")?.map(|index| {
            let part = &self.db.parts[index];
            CacPartId { model: part.model_id, material: part.material_id }
        }))
    }

    fn load_preset(&mut self, path: &std::path::Path) -> RecordResult<()> {
        let mut record = self.record.clone();
        let extra = outfits::load(path, &mut record, &self.db, &self.vault, &self.available_parts,
            self.policy.unlock_all_clothing, self.female_model_available)?;
        let female3 = crate::female_model::wearing(&record);
        let mut other = self.other_female_outfit.clone();
        if !record.data.is_male && self.female_model_available {
            let mut old = self.record.clone();
            if old.data.is_male {
                record_ops::switch_gender(&mut old, &self.db, &self.vault)?;
            }
            if crate::female_model::wearing(&old) != female3 {
                record_ops::store_outfit(&mut old, 1)?;
                other = Some(crate::female_model::read_outfit(&old)?);
            }
        }
        crate::board_size::restore(extra.size)?;
        self.set_gesture_settings(extra.gestures)?;
        self.skate3_style = extra.style;
        *self.body_scales.for_appearance_mut(record.data.is_male, female3) = extra.scales;
        self.other_female_outfit = other;
        self.controller.skate1_merchandise = self.beta_wardrobe.has_skate1() && record.data.is_male;
        self.undo = record.clone();
        self.record = record;
        self.refresh_body_mods();
        Ok(())
    }
    // Start from the same parts and morphs as character creation. Only
    // replace the equipped appearance. The slot browser may be previewing
    // a different model and must never supply the source or destination.
    fn restore_defaults(&mut self) -> RecordResult<()> {
        let male = self.record.data.is_male;
        let mut fresh = record_ops::fresh_record(&self.db, &self.vault, male)?;
        let custom = fresh.customizations_bytes()?.to_vec();
        fresh.owned_parts.clone_from(&self.record.owned_parts);
        fresh.rebuild_unused_owned_slots(CacPartId::invalid())?;
        fresh.closet_and_customizations.clone_from(&self.record.closet_and_customizations);
        fresh.replace_customizations(&custom)?;
        record_ops::store_outfit(&mut fresh, usize::from(!male))?;
        fresh.encode()?;
        let gestures = PcGestureSettings::default();
        gestures.validate()?;
        crate::board_size::restore([crate::board_size::STOCK; 2])?;
        self.set_gesture_settings(gestures)?;
        self.skate3_style = PcSkate3Style::default();
        *self.body_scales.for_appearance_mut(male, false) = Default::default();
        self.controller.skate1_merchandise = self.beta_wardrobe.has_skate1() && male;
        self.preview = None;
        self.preset_preview = None;
        self.undo = fresh.clone();
        self.record = fresh;
        self.refresh_body_mods();
        Ok(())
    }

    fn outfit_path(&self) -> std::path::PathBuf {
        crate::unlimited_animations::settings_root().join(format!("skater-slot-{}.bin", self.outfit + 1))
    }

    fn load_piercings(&mut self, option: EditSkaterOption, placement: Placement) -> RecordResult<()> {
        let installed = placement.installed(&self.db, &self.record)?;
        let mut selected = 0;
        let gender = if self.record.data.is_male { "male" } else { "female" };
        self.parts.clear();
        self.parts.push(None);
        for index in self.db.slot_range(beta_piercings::SLOT) {
            let part = &self.db.parts[index];
            let npc = self.controller.skate2_npc_pool && part.model_id == crate::npc_accessories::SAMMY_PIERCING;
            let beta = self.controller.turn_scope().contains(&EditSkaterMenu::BackAlleyPete)
                && self.beta_wardrobe.display(part).is_some_and(|display| display.selectable);
            if Placement::authored(&self.db, part) == Some(placement)
                && (npc || (beta && self.db.attribute(part, 15)? == gender))
            {
                if installed.model == part.model_id && installed.material == part.material_id {
                    selected = self.parts.len();
                }
                self.parts.push(Some(index));
            }
        }
        self.controller.set_part_count(self.parts.len(), Some(selected));
        if let Some(camera) = option.camera_key() {
            self.camera = camera;
        }
        Ok(())
    }

    /// `OnThumbnailSelect`'s (`0x8268aee0`) part rows, A's and Apply Color's (`colour_filter`).
    fn select_part(&mut self, row: usize, e: &mut EditSkaterEffects) -> RecordResult<()> {
        use EditSkaterMenu as M;
        let p = *self.parts.get(row).ok_or("CAC selected row out of range")?;
        // OnThumbnailSelect8268aee0: the remove row, an owned part and one already on
        // the receipt sound core_a_button; a locked part, or one the balance does not
        // cover (whose popup's FrontEndState_Popup::OnEnter82658474 sounds core_popup),
        // sounds core_error and stays off; a new part joins the receipt (cas_accept)
        // before it is worn.
        let verdict = match p {
            Some(i) if self.db.parts[i].model_id == crate::underwear::MODEL => ShopSelection::Wear,
            Some(i) if !self.policy.unlock_all_clothing => self.shop.select(&self.db, &self.record, i),
            _ => ShopSelection::Wear,
        };
        match verdict {
            ShopSelection::Locked => {
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_ERROR"));
                return Ok(());
            }
            ShopSelection::NotEnoughCash => {
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_ERROR"));
                self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_POPUP"));
                return Ok(());
            }
            ShopSelection::AddedToReceipt => self.sounds.push(FeSoundRequest::Play("FE_SOUND_CAS_ACCEPT")),
            ShopSelection::Wear => self.sounds.push(FeSoundRequest::Play("FE_SOUND_CORE_A_BUTTON")),
        }
        if self.layering() {
            self.layer_tee(p, false)?;
            e.recipe_changed = true;
            return Ok(());
        }
        self.preview = None;
        if let Some(i) = p {
            // A colourizable or logoable part, or one with other wear styles, opens its
            // wear styles menu; a deck of the worn deck's style subcategory leaves the worn
            // deck on (worn again), and is not worn when it is that deck. PC port: so does a
            // part Apply Color chose.
            let db = Arc::clone(&self.db);
            let part = &db.parts[i];
            let mut wear = Some(part);
            let alternates = self.wear_style_alternates(i).len();
            let colour = flag(part.colourizable) && category_has_colour(self.controller.category);
            let waist_fit = self.record.data.is_male && part.slot as usize == crate::pants_fit::PANTS && crate::pants_fit::Fit::of(part.model_id).is_some();
            if matches!(part.slot, 18 | 25) || (part.slot == 23 && !crate::beta_wardrobe::imported(part.model_id, 23) && crate::hoodie::is_shirt(&db, part)) || colour || alternates > 1 || (part.slot == 23 && crate::hoodie::has_fitted_lining(&db, part)) || flag(part.logoable) || self.colour_filter || waist_fit {
                self.current_part = Some(i);
                let a = self.controller.push(M::WearStyles);
                self.action(a, e)?;
                let style = part.attributes[PART_STYLE_SUBCATEGORY];
                let worn = self.record.installed_parts[usize::from(SKATE_DECK)];
                if part.slot == SKATE_DECK
                    && style != u16::MAX
                    && let Some(deck) = db.find(SKATE_DECK, worn.model, worn.material)
                    && deck.attributes[PART_STYLE_SUBCATEGORY] == style
                {
                    wear = (deck.model_id != part.model_id || deck.material_id != part.material_id).then_some(deck);
                }
            }
            if let Some(part) = wear {
                record_ops::wear_part(&mut self.record, &db, part)?;
            }
        } else {
            record_ops::remove_part(
                &mut self.record,
                &self.db,
                &self.undo,
                clothing_slot(
                    self.controller
                        .category
                        .ok_or("CAC remove category missing")?,
                )
                .ok_or("CAC remove slot missing")?,
            )?;
        }
        // PC port: the garment worn before leaves its colour filter behind.
        self.drop_unworn_filters()?;
        e.recipe_changed = true;
        Ok(())
    }
    /// `FrontEndState_Receipt::ReceiveInput` (`0x82680e08`) and `OnMenuSelect`
    /// (`0x82680ef0`) behind `cas/receipt`'s `UpdateInput`: the menu picker (no wrap) takes
    /// Purchase, Edit Cart or Back to Store; the list moves with Up and Down and toggles its
    /// line with X; B leaves the list for the picker (mode 0) or keeps the cart (mode 1).
    fn receipt_input(&mut self, input: EditSkaterInput, e: &mut EditSkaterEffects) -> RecordResult<()> {
        let receipt = self.shop.receipt().to_vec();
        let Some(screen) = self.shop.screen.as_mut() else { return Ok(()) };
        let play = |sounds: &mut Vec<FeSoundRequest>, name| sounds.push(FeSoundRequest::Play(name));
        match screen.state {
            ReceiptState::MenuPicker => {
                if input.up && screen.option > 0 {
                    screen.option -= 1;
                    play(&mut self.sounds, "FE_SOUND_CORE_NAV_UP");
                }
                if input.down && screen.option + 1 < RECEIPT_OPTIONS.len() {
                    screen.option += 1;
                    play(&mut self.sounds, "FE_SOUND_CORE_NAV_DOWN");
                }
                if !input.select {
                    return Ok(());
                }
                play(&mut self.sounds, "FE_SOUND_CORE_A_BUTTON");
                let (option, kept) = (screen.option, screen.kept.clone());
                match option {
                    0 => {
                        play(&mut self.sounds, "FE_SOUND_CAS_PUCHASE_ITEM");
                        self.shop.update_receipt_list(&self.db, &self.available_parts, &mut self.record, &self.undo, &kept)?;
                        self.restore_undo_filters()?;
                        self.shop.purchase(&self.db, &self.available_parts, &mut self.record)?;
                        self.close_receipt(0, e)?;
                    }
                    1 => screen.state = ReceiptState::ReceiptList,
                    _ => {
                        self.shop.update_receipt_list(&self.db, &self.available_parts, &mut self.record, &self.undo, &kept)?;
                        self.restore_undo_filters()?;
                        self.close_receipt(2, e)?;
                    }
                }
            }
            ReceiptState::ReceiptList => {
                if input.up && screen.row > 0 {
                    screen.row -= 1;
                    play(&mut self.sounds, "FE_SOUND_CORE_NAV_UP");
                }
                if input.down && screen.row + 1 < receipt.len() {
                    screen.row += 1;
                    play(&mut self.sounds, "FE_SOUND_CORE_NAV_DOWN");
                }
                if input.misc && let Some(&line) = receipt.get(screen.row) {
                    play(&mut self.sounds, "FE_SOUND_CORE_A_BUTTON");
                    if let Some(at) = screen.kept.iter().position(|&kept| kept == line) {
                        screen.kept.remove(at);
                    } else {
                        screen.kept.push(line);
                    }
                }
                if input.back {
                    play(&mut self.sounds, "FE_SOUND_CORE_B_BUTTON");
                    if screen.mode == 1 {
                        let kept = screen.kept.clone();
                        self.shop.update_receipt_list(&self.db, &self.available_parts, &mut self.record, &self.undo, &kept)?;
                        self.restore_undo_filters()?;
                        self.close_receipt(-1, e)?;
                    } else {
                        screen.state = ReceiptState::MenuPicker;
                    }
                }
            }
        }
        Ok(())
    }
    /// `OnCompleteImpl` (`0x82659fa8`) pops the receipt; `FrontEndState_CaC::OnGainFocus`
    /// (`0x8268ad88`) then opens the Edit Skater menu after a purchase.
    fn close_receipt(&mut self, last_option: i32, e: &mut EditSkaterEffects) -> RecordResult<()> {
        self.shop.screen = None;
        self.shop.last_option = last_option;
        self.preview = None;
        e.recipe_changed = true;
        if last_option == 0 {
            let a = self.controller.push(EditSkaterMenu::EditSkaterMain);
            self.action(a, e)?;
        }
        Ok(())
    }
    /// What `cas/receipt` reads of the pushed receipt.
    fn receipt_view(&self) -> RecordResult<Option<ReceiptView>> {
        let Some(screen) = &self.shop.screen else { return Ok(None) };
        let mut lines = Vec::new();
        for &line in self.shop.receipt() {
            let part = &self.db.parts[line];
            lines.push(ReceiptLine {
                component: hal("ID_CAC_COMPONENT_TYPE_", skate2_formats::cac_parts::SLOT_NAMES[part.slot as usize]),
                description_candidates: self.description_candidates(line)?,
                price: shop::cost(part),
                kept: screen.kept.contains(&line),
            });
        }
        let subtotal: i32 = screen.kept.iter().map(|&line| shop::cost(&self.db.parts[line])).sum();
        Ok(Some(ReceiptView {
            list: screen.state == ReceiptState::ReceiptList,
            option: screen.option,
            row: screen.row,
            lines,
            cash: self.shop.cash(),
            subtotal,
            balance: self.shop.cash() - subtotal,
        }))
    }
    fn switch_gender(&mut self) -> RecordResult<()> {
        record_ops::switch_gender(&mut self.record, &self.db, &self.vault)?;
        self.ensure_female_model_available()?;
        self.undo = self.record.clone();
        self.refresh_body_mods();

        Ok(())
    }
    fn switch_female_model(&mut self) -> RecordResult<bool> {
        if self.record.data.is_male || !self.female_model_available {
            return Ok(false);
        }
        crate::female_model::swap(&mut self.record, &mut self.other_female_outfit, &self.db, &self.vault)?;
        self.undo = self.record.clone();
        self.preview = None;
        self.refresh_body_mods();
        self.controller.select_option(EditSkaterOption::FemaleModel);
        Ok(true)
    }

    fn morph_vault(&self) -> RecordResult<Arc<AttributeRuntimeVault>> {
        if self.skate3_female() {
            Ok(crate::female_model::morph_vault()?)
        } else {
            Ok(Arc::clone(&self.vault))
        }
    }

    fn morph_zone(&self, o: EditSkaterOption) -> RecordResult<usize> {
        let key = o.morph_key().ok_or("CAC morph collection missing")?;
        let offset = if self.skate3_female() { 4 } else { 8 };
        Ok(word(&self.morph_vault()?.instance(MORPH_CLASS, key), offset)? as usize)
    }
    /// Whether the stored value changed and whether the step passed a bound.
    fn adjust_morph(&mut self, o: EditSkaterOption, delta: f32) -> RecordResult<(bool, bool)> {
        let zone = self.morph_zone(o)?;
        let (min, max) = self.morph_limits(zone)?;
        let (mut c, _) =
            CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?;
        let value = c
            .morph_bits
            .get_mut(zone)
            .ok_or("CAC morph zone out of range")?;
        let stepped = (f32::from_bits(*value).clamp(min, max) - min) / (max - min) + delta;
        let normalized = stepped.clamp(0.0, 1.0);
        let updated = ((max - min) * normalized + min).to_bits();
        let changed = *value != updated;
        if changed {
            *value = updated;
            self.record.replace_customizations(&c.encode()?)?;
        }
        Ok((changed, !(0.0..=1.0).contains(&stepped)))
    }
    // CASMorphParams::Init825916c8; frontend controls normalized values while
    // CACRecord stores the interpolated authored male/female morph range.
    fn morph_limits(&self, zone: usize) -> RecordResult<(f32, f32)> {
        let offset = if self.record.data.is_male { 12 } else { 24 };
        let mut fallback = None;
        let mut exact = None;
        let vault = self.morph_vault()?;
        for key in vault.collections_sorted(MORPH_CLASS)? {
            let i = vault.instance(MORPH_CLASS, key);
            let z = word(&i, 4)? as usize;
            let bounds = (
                f32::from_bits(word(&i, offset)?),
                f32::from_bits(word(&i, offset + 4)?),
            );
            if z > 20 {
                fallback = Some(bounds);
            } else if z == zone {
                exact = Some(bounds);
            }
        }
        let bounds = exact.or(fallback).ok_or("CAC morph limits absent")?;
        if bounds.0 >= bounds.1 {
            return Err("CAC morph range invalid".into());
        }
        Ok(bounds)
    }
    fn row_material(&self)->RecordResult<Option<([u8;4],crate::stilwater::Material)>> {
        let site=self.controller.material_site;
        let Some(group)=crate::stilwater::pack().and_then(|p|p.wear.get(site)) else {return Ok(None)};
        let custom=CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
        let style=crate::stilwater::style(&custom.colours,custom.is_male);
        let changes=style.materials[site];
        Ok(group.get(usize::from(style.wear[site]).wrapping_sub(1))
            .filter(|m| crate::stilwater::wear_label(site, self.controller.row_source(), m).is_some())
            .map(|item|
            (changes,crate::stilwater::material(site,item,changes))))
    }

    fn adjust(
        &mut self,
        o: EditSkaterOption,
        forward: bool,
        e: &mut EditSkaterEffects,
    ) -> RecordResult<bool> {
        use EditSkaterOption as O;
        if let Some(slot)=o.material_channel() {
            let Some((mut changes,material))=self.row_material()? else {return Ok(false)};
            if slot==3 {
                changes[slot]=cycle(material.finish,material.metals.len(),forward) as u8;
            }else{
                changes[slot]=1+cycle(material.colors[slot] as usize,crate::stilwater::COLORS.len(),forward) as u8;
            }
            let mut custom=CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
            crate::stilwater::WEAR[self.controller.material_site].write_material(&mut custom,changes);
            self.record.replace_customizations(&custom.encode()?)?;
            return Ok(true);
        }
        if o == O::OutfitSlot {
            self.outfit = (self.outfit + if forward { 1 } else { 5 }) % 6;
            return Ok(self.preview_outfit());
        }
        if o == O::Studio {
            crate::hud_theme::adjust(crate::hud_theme::Setting::Studio, forward)?;
            return Ok(false);
        }
        if o == O::WaistHeight {
            return Ok(self.adjust_waist(if forward { 0.05 } else { -0.05 })?.0);
        }
        if matches!(o, O::LeftCuff | O::RightCuff) {
            let model = self.record.installed_parts[crate::pants_fit::PANTS].model;
            let mut custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
            let mut cuffs = crate::pants_fit::cuffs(&custom.colours, custom.is_male, model);
            let side = usize::from(o == O::RightCuff);
            let next = if forward { (cuffs[side] + 1).min(3) } else { cuffs[side].saturating_sub(1) };
            if next == cuffs[side] {
                return Ok(false);
            }
            cuffs[side] = next;
            crate::pants_fit::write_cuffs(&mut custom, model, cuffs);
            self.record.replace_customizations(&custom.encode()?)?;
            return Ok(true);
        }
        if matches!(o, O::BeltStyle | O::BeltCut) {
            let mut custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
            let mut belt = crate::belts::Belt::read(&custom.colours, custom.is_male);
            if Finish::RowWear19.read(&custom.colours,custom.is_male).1!=0 {
                Finish::RowWear19.write(&mut custom,[0.;3],0);
            }
            if o == O::BeltCut {
                belt.cut = cycle(usize::from(belt.cut), crate::belts::CUTS.len(), forward) as u8;
                belt.strap = belt.strap.max(1);
            } else {
                belt.strap = cycle(usize::from(belt.strap), crate::belts::STRAPS.len(), forward) as u8;
            }
            belt.write(&mut custom);
            self.record.replace_customizations(&custom.encode()?)?;
            return Ok(true);
        }
        if o == O::UnderwearStyle {
            let mut custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
            let index = crate::pants_fit::underwear(&custom.colours, custom.is_male);
            let style = cycle(usize::from(index), crate::pants_fit::STYLES.len(), forward);
            crate::pants_fit::write_underwear(&mut custom, style as u8);
            self.record.replace_customizations(&custom.encode()?)?;
            return Ok(true);
        }
        if o == O::GaugeStyle {
            return Ok(self.adjust_gauge(0., true)?.0);
        }
        if o == O::GaugeSize {
            return Ok(self.adjust_gauge(if forward { 0.05 } else { -0.05 }, false)?.0);
        }
        if let Some(pack) = crate::stilwater::pack()
            && (matches!(o,O::HairStyle | O::FacialHairStyle | O::HairLength) || gesture_slot(o).is_some() || o.row_wear().is_some()) {
            let mut custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
            let style = crate::stilwater::style(&custom.colours,custom.is_male);
            let change = match o {
                O::HairStyle | O::FacialHairStyle if self.controller.saints_pool!=0 => {
                    let facial=o==O::FacialHairStyle;
                    let (key,id,items) = if facial {(Finish::RowBeard,style.beard,&pack.beard)}
                        else {(Finish::RowHair,style.hair,&pack.hair)};
                    let prefix=if self.controller.saints_pool==1 {"SR1 "} else {"SR2 "};
                    let variants:Vec<_>=items.iter().enumerate().filter(|(_,m)|m.label.starts_with(prefix)).map(|(i,_)|i+1).collect();
                    if variants.is_empty() {return Ok(false);}
                    let index=variants.iter().position(|&v|v==id as usize)
                        .map_or(if forward {0} else {variants.len()-1},|i|cycle(i,variants.len(),forward));
                    if facial {
                        // The native beard is painted into the rostral material.
                        let parts=self.body_parts(O::FacialHairStyle)?;
                        for i in parts.into_iter().flatten() {
                            let p=&self.db.parts[i];
                            let name=self.db.attribute(p,14)?;
                            if matches!(name.to_ascii_lowercase().as_str(),"none"|"clean"|"clean shaven"|"cleanshaven"|"style0"|"style00"|"shaven") {
                                record_ops::wear_part(&mut self.record,&self.db,p)?;
                                break;
                            }
                        }
                    }
                    Some((key,variants[index]))
                }
                O::FacialHairStyle if style.beard!=0 => {
                    Finish::RowBeard.write(&mut custom,[0.;3],0);
                    self.record.replace_customizations(&custom.encode()?)?;
                    None
                }
                O::HairLength if self.controller.saints_pool == 1 && pack.has_hair(1, style.hair) => Some((Finish::RowLength,cycle(style.length as usize,9,forward))),
                O::HairLength => return Ok(false),
                _ if o.row_wear().is_some() => o.row_wear().map(|i| {
                    let mut choices = vec![0];
                    choices.extend(pack.wear[i].iter().enumerate().filter_map(|(id, item)| {
                        crate::stilwater::wear_label(i, self.controller.row_source(), item).map(|_| id + 1)
                    }));
                    let cursor = choices.iter().position(|&id| id == usize::from(style.wear[i])).unwrap_or(0);
                    (crate::stilwater::WEAR[i], choices[cycle(cursor, choices.len(), forward)])
                }),
                _ => gesture_slot(o).zip(style.social).map(|(i,set)| (crate::stilwater::SLOTS[i],1+cycle(set[i],8,forward))),
            };
            if let Some((key,step))=change {
                if step != 0 && matches!(key, Finish::RowWear0 | Finish::RowWear1) {
                    let site = usize::from(key == Finish::RowWear1);
                    record_ops::prepare_import(&mut self.record, &self.db, &self.undo, site)?;
                    custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                }
                if key==Finish::RowWear19 && step!=0 {
                    let mut belt=crate::belts::Belt::read(&custom.colours,custom.is_male);
                    belt.strap=0; belt.buckle=0;
                    belt.write(&mut custom);
                }
                key.write(&mut custom,[0.;3],step as u8);
                self.record.replace_customizations(&custom.encode()?)?;
                return Ok(true);
            }
        }
        if let Some(finish) = Finish::for_row(o).filter(|&finish| finish != Finish::Iris) {
            let mut custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
            if finish == Finish::ShirtFit {
                let (model, raised, old) = self.shirt_fit_state(&custom);
                let step = cycle(old as usize, if raised { 4 } else { 3 }, forward);
                Finish::set_shirt_fit(&mut custom, model, step as u8);
                self.record.replace_customizations(&custom.encode()?)?;
                return Ok(true);
            }
            let (rgb, old) = finish.read(&custom.colours, custom.is_male);
            let step = match finish {
                Finish::GripArt | Finish::WheelArt | Finish::TruckArt | Finish::HatArt => {
                    let modes = if finish == Finish::GripArt { 17 } else { 9 };
                    let mut next = usize::from(old);
                    loop {
                        next=cycle(next,modes,forward);
                        if next==0 || self.graphics[(next-1)%8].is_some(){break next as u8;}
                    }
                }
                Finish::DeckWear => cycle(usize::from(old), 6, forward) as u8,
                Finish::DeckShape | Finish::BoltHead => cycle(usize::from(old), 5, forward) as u8,
                Finish::GripStyle => cycle(usize::from(old), GRIP_STYLES.len(), forward) as u8,
                Finish::ChainLayer | Finish::Freckles => u8::from(old == 0),
                Finish::SecondIris | Finish::Rails | Finish::Bolts | Finish::FrontLeft | Finish::FrontRight | Finish::RearLeft | Finish::RearRight | Finish::FacePaint => if old == 0 { 4 } else { 0 },
                _ => if forward { old.saturating_add(1).min(4) } else { old.saturating_sub(1) },
            };
            if step != old {
                finish.write(&mut custom, rgb, step);
                self.record.replace_customizations(&custom.encode()?)?;
            }
            return Ok(step != old);
        }
        if o.definition().kind == "color" {
            self.adjust_colour(o, forward)?;
            return Ok(true);
        }
        if let Some(slot) = gesture_slot(o) {
            let i = self.gesture_index(slot);
            let id = self.available_gestures[cycle(i, self.available_gestures.len(), forward)];
            match self.gesture_settings.selected {
                GestureSet::SaintsRow2 => return Ok(false),
                GestureSet::Skate2 => {
                    self.record.data.gestures[slot] = id;
                    self.body = GESTURE_BODY[id as usize];
                    e.gesture = Some(id);
                }
                GestureSet::Skate3 => {
                    self.gesture_settings.skate3[slot] = id;
                    self.body = MAIN;
                }
            }
            crate::diagnostics::test_log::event("gesture_assignment", format_args!("set={:?} slot_up_down_left_right={slot} id={id} skate2={:?} skate3={:?}", self.gesture_settings.selected, self.record.data.gestures, self.gesture_settings.skate3));
            return Ok(true);
        }
        match o {
            O::FemaleModel => return self.switch_female_model(),
            O::GesturePreset => {
                let picks=self.gesture_presets();
                let index=self.preset_index().map_or(if forward{0}else{picks.len()-1}, |i|cycle(i,picks.len(),forward));
                match self.gesture_settings.selected {
                    GestureSet::SaintsRow2=>return Ok(false),
                    GestureSet::Skate2=> self.record.data.gestures=picks[index].1,
                    GestureSet::Skate3=> self.gesture_settings.skate3=picks[index].1,
                }
                self.gesture_presentation();
            }
            O::GestureSet => {
                let mut sets=vec![GestureSet::Skate2];
                if self.controller.skate3_gestures { sets.push(GestureSet::Skate3); }
                if crate::stilwater::pack().is_some() { sets.push(GestureSet::SaintsRow2); }
                let current=sets.iter().position(|&set| set==self.gesture_settings.selected).unwrap_or(0);
                let selected=sets[cycle(current,sets.len(),forward)];
                let mut custom=CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                Finish::RowSocial.write(&mut custom,[0.;3],u8::from(selected==GestureSet::SaintsRow2));
                self.record.replace_customizations(&custom.encode()?)?;
                self.set_gesture_settings(PcGestureSettings {selected,..self.gesture_settings})?;
            }
            O::Skate3Style => self.set_skate3_style(PcSkate3Style {
                style: cycle(self.skate3_style.style as usize, SKATE3_STYLE_HAL.len(), forward) as u32,
                ..self.skate3_style
            })?,
            O::Skate3Posture => self.set_skate3_style(PcSkate3Style {
                posture: cycle(self.skate3_style.posture as usize, SKATE3_POSTURE_HAL.len(), forward) as u32,
                ..self.skate3_style
            })?,
            O::EditTrucks | O::EditWheels => {
                let i = usize::from(o == O::EditWheels);
                self.record.data.tuning_bits[i] = step_tuning(self.record.data.tuning_bits[i], forward);
            }
            O::Skate3Trucks | O::Skate3Wheels => {
                let mut tuning_bits = self.skate3_style.tuning_bits;
                let i = usize::from(o == O::Skate3Wheels);
                tuning_bits[i] = step_tuning(tuning_bits[i], forward);
                self.set_skate3_style(PcSkate3Style { tuning_bits, ..self.skate3_style })?;
            }
            O::EditStance => self.record.data.stance = u32::from(self.record.data.stance == 0),
            O::EditPosture => {
                let preference = &mut self.push_styles[usize::from(!self.record.data.is_male)];
                *preference = crate::unlimited_animations::step_push_style(self.record.data.style, *preference, forward);
                self.record.data.style = if *preference<3{u32::from(*preference)}else{1};
                self.push_style_changed = true;
            }
            option if crate::unlimited_animations::trick_styles::row(option).is_some() => {
                let i=crate::unlimited_animations::trick_styles::row(option).unwrap();
                crate::unlimited_animations::trick_styles::step(i,&mut self.trick_styles,forward);
                self.tricks_changed=true;
                return Ok(false);
            }
            O::RunMount | O::AirMount => {
                crate::unlimited_animations::step_mount(o==O::AirMount,forward)?;
                return Ok(false);
            }
            O::WalkBank | O::RunBank | O::RestBank => {
                crate::unlimited_animations::cycle_motion(crate::unlimited_animations::movement(o),forward)?;
                return Ok(false);
            }
            O::IdleAnimation | O::FacialAnimation => {
                crate::unlimited_animations::toggle(o == O::FacialAnimation)?;
                return Ok(false);
            }
            O::HairStyle | O::FacialHairStyle | O::BrowStyle => {
                let parts = self.body_parts(o)?;
                let slot = if o == O::HairStyle { 2 } else { 3 };
                let id = self.record.installed_parts[slot];
                let current = parts
                    .iter()
                    .position(|p| match p {
                        None => id == skate2_formats::skater_profile::CacPartId::invalid(),
                        Some(i) => {
                            let p = &self.db.parts[*i];
                            p.model_id == id.model && p.material_id == id.material
                        }
                    });
                // PC port: a Hair Pools list without the worn style (Skate 3's while a Skate 2
                // style is worn, or the other way round) starts at its first style, or its last
                // going back; an empty one has nothing to step to.
                let pooled = o == O::HairStyle && self.controller.skate3_hair;
                if pooled && parts.is_empty() {
                    return Ok(false);
                }
                let next = match current {
                    Some(current) => cycle(current, parts.len(), forward),
                    None if pooled => if forward { 0 } else { parts.len() - 1 },
                    None => cycle(0, parts.len(), forward),
                };
                match parts
                    .get(next)
                    .ok_or("CAC body selector empty")?
                {
                    Some(i) => {
                        record_ops::wear_part(&mut self.record, &self.db, &self.db.parts[*i])?
                    }
                    None => record_ops::remove_part(&mut self.record, &self.db, &self.undo, 2)?,
                }
            }
            // ReceiveInput 0x8268d818: the next wear style, wrapping, becomes mCurrentPart and is
            // worn.
            O::WearStylesStyle => {
                if self.wear_styles.is_empty() {
                    return Err("CAC wear style list empty".into());
                }
                self.wear_style_index = cycle(self.wear_style_index, self.wear_styles.len(), forward);
                let index = self.wear_styles[self.wear_style_index];
                self.current_part = Some(index);
                let slot = self.db.parts[index].slot;
                let previous = self.record.installed_parts[usize::from(slot)];
                record_ops::wear_part(&mut self.record, &self.db, &self.db.parts[index])?;
                if slot == 15 && crate::beta_wardrobe::imported(self.db.parts[index].model_id, 15)
                    && let Some(row) = self.parts.iter_mut().find(|row| row.is_some_and(|i| self.wear_styles.contains(&i))) {
                    *row = Some(index);
                }
                if slot == 23 && self.wear_styles.iter().any(|&i| crate::hoodie::has_fitted_lining(&self.db,&self.db.parts[i])) {
                    let mut rows = self.controller.options().to_vec();
                    rows.retain(|r| !matches!(r, O::UndershirtTint | O::Zipper | O::LeftSleeve | O::RightSleeve));
                    Self::outer_rows(&self.db,index,&mut rows);
                    self.controller.set_options(rows);
                    self.controller.select_option(O::WearStylesStyle);
                }
                // PC port: the garment's colour filter goes on with the style worn.
                self.move_filter(slot, previous)?;
            }
            _ if o.definition().kind == "morph"
                || o.definition().kind == "option"
                || o.definition().kind == "category"
                || o.definition().kind == "list" =>
            {
                return Ok(false);
            }
            _ => {
                return Err(format!(
                    "CAC native adjustable option {o:?} needs its operation binding"
                )
                .into());
            }
        }
        Ok(true)
    }
    fn body_parts(&self, o: EditSkaterOption) -> RecordResult<Vec<Option<usize>>> {
        use EditSkaterOption as O;
        let mut parts = Vec::new();
        let id = self.record.installed_parts[3];
        let base = self
            .db
            .find(3, id.model, id.material)
            .ok_or("CAC rostral absent")?;
        for (i, p) in self.db.parts.iter().enumerate() {
            if !self.available_parts[i] || flag(p.used_in_game) {
                continue;
            }
            let gender = self.db.attribute(p, 15)?;
            if gender
                == if self.record.data.is_male {
                    "female"
                } else {
                    "male"
                }
            {
                continue;
            }
            let accept = if o == O::HairStyle {
                // The game's whose Hair Pools row was chosen: Skate 2's, else the Skate 3 styles
                // that joined (`Skate3Data::clothing_for`; Skate 3's other hair does not fit the
                // Skate 2 heads).
                p.slot == 2 && self.db.string(p.attributes[16])? == "full"
                    && self.db.is_skate3(i) == self.controller.skate3_hair_pool
                    && (self.skate3_female() || !self.db.is_skate3(i) || crate::skate3::fits_skate2_head(&self.db, p))
            } else {
                p.slot == 3 && p.model_id == base.model_id
                    && [13, 35, 14, 15]
                        .iter()
                        .all(|&a| p.attributes[a] == base.attributes[a])
                    && if o == O::FacialHairStyle {
                        p.attributes[9] == base.attributes[9]
                    } else {
                        p.attributes[12] == base.attributes[12]
                            && (!self.record.data.is_male
                                || self.db.string(p.attributes[9])? != "style7")
                    }
            };
            if accept {
                parts.push(i);
            }
        }
        sort_clothing_parts(&self.db, &mut parts)?;
        if o == O::BrowStyle {
            crate::native_execution_sort::sort(&mut parts, &mut |a, b| {
                Ok::<_, skate2_formats::cac_parts::CacPartError>(
                    self.db.string(self.db.parts[a].attributes[9])?.as_bytes()
                        < self.db.string(self.db.parts[b].attributes[9])?.as_bytes(),
                )
            })?;
        }
        let mut parts: Vec<_> = parts.into_iter().map(Some).collect();
        if o == O::HairStyle && self.record.data.is_male && !self.controller.skate3_hair_pool {
            parts.insert(0, None);
        }
        Ok(parts)
    }
    fn colour_slot(&self, o: EditSkaterOption) -> RecordResult<usize> {
        use EditSkaterOption as O;
        Ok(match o {
            O::HairColour => 1,
            O::FacialHairColour => 7,
            O::EyesColour => 6,
            O::SkinColourDarkness => 2,
            O::WearStylesColour => clothing_colour_zone(
                clothing_slot(
                    self.controller
                        .category
                        .ok_or("CAC colour category absent")?,
                )
                .ok_or("CAC colour part slot absent")?,
            )
            .ok_or("CAC part has no colour zone")?,
            O::WearStylesFilter => record_ops::part_filter(
                clothing_slot(self.controller.category.ok_or("CAC colour category absent")?)
                    .ok_or("CAC colour part slot absent")?,
            )
            .ok_or("CAC part has no colour filter")?,
            _ => return Err("CAC option has no colour zone".into()),
        })
    }
    fn zones_for_slot(&self, slot: u8, skinned: bool) -> RecordResult<Vec<u64>> {
        let mut out = Vec::new();
        for key in self.vault.collections_sorted(STAMP_ZONE)? {
            let i = self.vault.instance(STAMP_ZONE, key);
            let Some(component) = i.try_cached_layout_text(16)? else {
                continue;
            };
            let name = std::str::from_utf8(component.bytes())?.trim_end_matches('\0');
            let skin = i
                .try_cached_layout_field(32, 1)?
                .ok_or("CAC stamp zone skin flag absent")?
                .bytes()[0]
                != 0;
            if name == skate2_formats::cac_parts::SLOT_NAMES[slot as usize] && skin == skinned {
                out.push(key);
            }
        }
        Ok(out)
    }
    pub(crate) fn refresh_graphic_slot(&mut self) {
        use EditSkaterOption as O;
        if self.controller.menu() == EditSkaterMenu::GraphicSlot {
            let rows = if self.graphics[self.graphic_slot].is_some() {
                vec![O::GraphicReplace, O::GraphicDelete]
            } else {
                vec![O::GraphicAdd]
            };
            self.controller.set_options(rows);
        }
    }

    fn load_stamps(&mut self) -> RecordResult<()> {
        let zone = self
            .vault
            .instance(STAMP_ZONE, self.stamp_zone.ok_or("CAC stamp zone missing")?);
        let index = word(&zone, 28)?;
        self.stamps = vec![None];
        if (6..=8).contains(&index) {
            let logos = self.logo_choice_list();
            if !logos.is_empty() {
                self.stamps = logos;
                return Ok(());
            }
            for p in self.db.parts_in_slot(10) {
                let path = self.db.attribute(p, 36)?;
                // RemovePlaceholderStamps825931c8 default-enabled cvar.
                if path.contains("logoEmpty") {
                    continue;
                }
                self.stamps.push(Some(StampChoice {
                    index: None,
                    path: path.into(),
                    description: "ID_CUSTOM_LOGO".into(),
                    material: p.material_id,
                    thumbnail: format!("fe\\cas\\logos\\logo_object_{path}").to_ascii_lowercase(),
                }));
            }
        } else {
            let field = 0xe7ac_d351_b393_7f72;
            for index in 0..zone.try_length(field)? {
                let data = zone
                    .try_array_field_data(field, index, 0x761c_0328_0f99_4647, 16, 0..8)?
                    .ok_or("CAC stamp reference missing")?;
                let key = u64::from_be_bytes(data.bytes().try_into().unwrap());
                let stamp = self.vault.instance(STAMP, key);
                let index = u8::try_from(word(&stamp, 8)?)
                    .map_err(|_| "CAC embedded stamp index overflow")?;
                self.stamps.push(Some(StampChoice {
                    index: Some(index),
                    path: text(&stamp, 0)?,
                    description: text(&stamp, 4)?,
                    material: 0,
                    thumbnail: format!("fe\\cas\\tattoo\\tattoo{}", u32::from(index) + 1),
                }));
            }
        }
        Ok(())
    }
    fn select_stamp(&mut self, row: usize) -> RecordResult<()> {
        let stamp = self.stamps.get(row).ok_or("CAC stamp row out of range")?;
        let zone = self
            .vault
            .instance(STAMP_ZONE, self.stamp_zone.ok_or("CAC stamp zone absent")?);
        let index = u8::try_from(word(&zone, 28)?).map_err(|_| "CAC stamp zone index overflow")?;
        let (mut c, _) =
            CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?;
        if index < 6 {
            let value = stamp.as_ref().and_then(|s| s.index).unwrap_or(8);
            let pair = c
                .embedded
                .iter_mut()
                .find(|p| p[0] == index)
                .ok_or("CAC tattoo zone absent")?;
            pair[1] = value;
        } else {
            let name = text(&zone, 16)?;
            let slot = skate2_formats::cac_parts::SLOT_NAMES
                .iter()
                .position(|&s| s == name)
                .ok_or("CAC stamp component missing")?;
            let key = match slot {
                18 => 0,
                23 => 1,
                11 => 2,
                _ => return Err("CAC dynamic stamp component invalid".into()),
            };
            c.stamps.retain(|s| s.key != key);
            if let Some(stamp) = stamp {
                let target = self.record.installed_parts[slot];
                c.stamps
                    .push(skate2_formats::recipe::customizations::TextureStamp {
                        path: stamp.path.clone(),
                        model_id: target.model,
                        material_id: target.material,
                        stamp_material_id: stamp.material,
                        user_generated: false,
                        key,
                    });
            }
        }
        self.record.replace_customizations(&c.encode()?)?;
        Ok(())
    }
    fn colours(&self, o: EditSkaterOption) -> RecordResult<Vec<u64>> {
        self.zone_colours(self.colour_slot(o)?)
    }
    /// The colours of `slot`'s row; the bottom zone and the colour filters offer the tops'.
    fn zone_colours(&self, slot: usize) -> RecordResult<Vec<u64>> {
        let slot = if slot == record_ops::BOTTOM_COLOUR || record_ops::filter_part_slot(slot).is_some() { TOP_COLOUR } else { slot };
        let mut selected = None;
        for key in self
            .vault
            .collections_sorted(record_ops::COLOUR_ZONE_CLASS)?
        {
            let i = self.vault.instance(record_ops::COLOUR_ZONE_CLASS, key);
            if word(&i, 44)? as usize == slot {
                selected = Some(i);
            }
        }
        let i = selected.ok_or("CAC colour zone absent")?;
        let data = i
            .try_cached_layout_field(8, 8)?
            .ok_or("CAC colour category absent")?;
        let seed = u64::from_be_bytes(data.bytes().try_into().unwrap());
        Ok(self
            .vault
            .descendants_sorted(record_ops::COLOUR_CLASS, seed)?)
    }
    /// The row of `colours` the zone's colour is. The bottom zone has no `colour_ids` entry: its
    /// customization's colour tells, the first row without one. PC port: a colour the picker set
    /// (`edit_skater_colour_picker.rs`) is none of the row's own; the bottom row stands on the one
    /// whose base is nearest, as `colour_ids` names the nearest for the other zones.
    fn colour_position(&self, slot: usize, colours: &[u64]) -> RecordResult<usize> {
        if record_ops::filter_part_slot(slot).is_some() {
            return self.filter_position(slot);
        }
        if let Some(&worn) = self.record.colour_ids.get(slot) {
            return Ok(colours.iter().position(|&key| key == worn).unwrap_or(0));
        }
        let (custom, _) = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?;
        let Some(worn) = custom.colours.iter().find(|c| c.key == slot as i32) else { return Ok(0) };
        let mut nearest = (f32::INFINITY, 0);
        for (index, &key) in colours.iter().enumerate() {
            let colour = self.vault.instance(record_ops::COLOUR_CLASS, key);
            let base = [word(&colour, 32)?, word(&colour, 36)?, word(&colour, 40)?];
            if base == worn.base_rgb_bits {
                return Ok(index);
            }
            let distance: f32 = base
                .iter()
                .zip(&worn.base_rgb_bits)
                .map(|(&own, &worn)| (f32::from_bits(own) - f32::from_bits(worn)).abs())
                .sum();
            if distance < nearest.0 {
                nearest = (distance, index);
            }
        }
        Ok(nearest.1)
    }
    fn adjust_colour(&mut self, o: EditSkaterOption, forward: bool) -> RecordResult<()> {
        let slot = self.colour_slot(o)?;
        let colours = self.colours(o)?;
        let at = self.colour_position(slot, &colours)?;
        // FrontEndState_CaC::OnKey clamps colour selection at either end.
        // Unlike a style selector, a colour strip does not wrap around.
        let next = if forward { at.saturating_add(1).min(colours.len().saturating_sub(1)) }
            else { at.saturating_sub(1) };
        let key = *colours
            .get(next)
            .ok_or("CAC colour list empty")?;
        if record_ops::filter_part_slot(slot).is_some() {
            let (_, colour) = *self.filter_colours(slot)?.get(next).ok_or("CAC colour list empty")?;
            return self.set_filter_colour(slot, colour);
        }
        let colour = self.vault.instance(record_ops::COLOUR_CLASS, key);
        let base = [word(&colour, 32)?, word(&colour, 36)?, word(&colour, 40)?];
        let highlight = [word(&colour, 0)?, word(&colour, 4)?, word(&colour, 8)?];
        self.set_zone_colour(slot, key, base, highlight)
    }
    /// Puts colour `key`, tinting with `base` and `highlight`, on `slot`'s zone and the zones set
    /// with it: their `colour_ids` and customizations, bound to the part worn; an eye or deck colour
    /// wears its own part as well.
    fn set_zone_colour(&mut self, slot: usize, key: u64, base: [u32; 3], highlight: [u32; 3]) -> RecordResult<()> {
        // PC port: a colour filter's colour (the colour picker's), its base the colour on screen.
        if record_ops::filter_part_slot(slot).is_some() {
            return self.set_filter_colour(slot, base.map(f32::from_bits));
        }
        let (mut custom, _) =
            CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?;
        if slot == record_ops::BOTTOM_COLOUR {
            record_ops::ensure_bottom_colour(&mut custom);
        }
        let slots: &[usize] = match slot {
            1 => &[1, 8],
            2 => &[2, 3, 4, 5],
            _ => std::slice::from_ref(&slot),
        };
        for &slot in slots {
            if let Some(id) = self.record.colour_ids.get_mut(slot) {
                *id = key;
            }
            let c = custom
                .colours
                .iter_mut()
                .find(|c| c.key == slot as i32)
                .ok_or("CAC colour slot missing")?;
            c.base_rgb_bits = base;
            c.highlight_rgb_bits = highlight;
        }
        if slot == 6 {
            Finish::Iris.write(&mut custom, Finish::Iris.default_colour(), 0);
        }
        if slot == 6 || slot == 11 {
            let colour = self.vault.instance(record_ops::COLOUR_CLASS, key);
            let name = colour
                .try_cached_layout_text(52)?
                .ok_or("CAC colour name missing")?;
            let name = std::str::from_utf8(name.bytes())?.trim_end_matches('\0');
            let value = self
                .db
                .strings
                .iter()
                .position(|s| s == name)
                .and_then(|n| u16::try_from(n).ok())
                .unwrap_or(u16::MAX);
            let target = if slot == 6 {
                let id = self.record.installed_parts[9];
                let old = self
                    .db
                    .find(9, id.model, id.material)
                    .ok_or("CAC eyes absent")?;
                if old.attributes[PART_EYE_COLOUR] == value { Some(old) } else { self.db
                    .parts_in_slot(9)
                    .find(|p| p.model_id == old.model_id && p.attributes[13] == old.attributes[13] && p.attributes[PART_EYE_COLOUR] == value) }
            } else {
                self.db
                    .parts_in_slot(11)
                    .find(|p| !flag(p.used_in_game) && flag(p.logoable) && p.attributes[PART_DECK_COLOUR] == value)
            };
            if let Some(p) = target {
                if slot == 6 {
                    self.record.installed_parts[9] = skate2_formats::skater_profile::CacPartId {
                        model: p.model_id,
                        material: p.material_id,
                    };
                } else {
                    // PC port: the deck's griptape colour stays with it as its own colour, a
                    // part each, changes.
                    let deck = usize::from(SKATE_DECK);
                    let previous = self.record.installed_parts[deck];
                    record_ops::wear_part(&mut self.record, &self.db, p)?;
                    record_ops::rebind_filter(&mut custom, record_ops::GRIP_FILTER, previous, self.record.installed_parts[deck]);
                }
            }
        }
        // SetColourForZone82599438 binds to the currently installed part.
        // Keeping an earlier item's IDs makes e.g. a newly equipped sock
        // display the new HUD colour while its shader retains the old colour.
        let target_slot = match slot {
            0 => Some(18), 1 => Some(2), 6 => Some(9),
            9 => Some(23), 10 => Some(17), record_ops::BOTTOM_COLOUR => Some(15), _ => None,
        };
        if let Some(target_slot) = target_slot {
            let id = self.record.installed_parts[target_slot];
            let colour = custom.colours.iter_mut().find(|c| c.key == slot as i32)
                .ok_or("CAC colour slot missing")?;
            colour.model_id = id.model;
            colour.material_id = id.material;
        }
        self.record.replace_customizations(&custom.encode()?)?;
        Ok(())
    }
    pub(crate) fn view(&self) -> RecordResult<EditSkaterView> {
        let menu = self.controller.menu();
        let mut rows = Vec::new();
        if menu == EditSkaterMenu::Tattoos {
            for &key in &self.stamp_zones {
                let i = self.vault.instance(STAMP_ZONE, key);
                rows.push(EditSkaterRow {
                    title: text(&i, 24)?,
                    kind: "list".into(),
                    ..Default::default()
                });
            }
            if tattoos::installed() {
                rows.extend(tattoos::EXTRA_ZONES.into_iter().map(|title| EditSkaterRow {
                    title: title.into(), kind: "list".into(), ..Default::default()
                }));
            }
        } else if menu == EditSkaterMenu::TattooSources {
            rows = Self::tattoo_sources_view();
        } else if matches!(
            menu,
            EditSkaterMenu::TattooThumbnails | EditSkaterMenu::GraphicThumbnails
        ) {
            for stamp in &self.stamps {
                let (title, description) = if let Some(s) = stamp {
                    (s.description.clone(), s.description.clone())
                } else if menu == EditSkaterMenu::GraphicThumbnails && self.logo_target.is_some() {
                    let description = if self.graphic_uses_locations() {
                        "#Remove the graphic from this location."
                    } else {
                        "#Remove the graphic from this item."
                    };
                    ("#None".into(), description.into())
                } else {
                    let label = if menu == EditSkaterMenu::GraphicThumbnails {
                        "ID_CAC_REMOVE_STICKER"
                    } else {
                        "ID_CAC_REMOVE_TATTOO"
                    };
                    (label.into(), label.into())
                };
                rows.push(EditSkaterRow {
                    title,
                    description,
                    texture: Some(
                        stamp
                            .as_ref()
                            .map(|s| s.thumbnail.clone())
                            .unwrap_or_else(|| "fe\\cas\\general\\remove".into()),
                    ),
                    status: "owned".into(),
                    ..Default::default()
                });
            }
        } else if menu == EditSkaterMenu::PartThumbnails {
            for entry in &self.parts {
                let row = if let Some(i) = entry {
                    let key = (self.record.data.is_male, *i);
                    if let Some(row) = self.part_rows.borrow().get(&key) {
                        rows.push(EditSkaterRow { status: self.part_status(*i).into(), is_new: self.shop.is_new(*i), ..row.clone() });
                        continue;
                    }
                    let p = &self.db.parts[*i];
                    let row = EditSkaterRow {
                        description_candidates: self.description_candidates(*i)?,
                        title: self.part_description(*i)?,
                        description: self.part_description(*i)?,
                        texture: Some(self.part_thumbnail(*i)?),
                        sponsor_logo: self.sponsor_logo(*i)?,
                        status: self.part_status(*i).into(),
                        is_new: self.shop.is_new(*i),
                        cost: shop::cost(p),
                        ..Default::default()
                    };
                    self.part_rows.borrow_mut().insert(key, row.clone());
                    row
                } else {
                    EditSkaterRow {
                        title: if self.layering() { "#None".into() } else { "ID_CAC_REMOVE_PART".into() },
                        description: "ID_CAC_REMOVE_PART".into(),
                        texture: Some("fe\\cas\\general\\remove".into()),
                        status: "owned".into(),
                        ..Default::default()
                    }
                };
                rows.push(row);
            }
        } else {
            for &o in self.controller.options() {
                let d = o.definition();
                let mut row = EditSkaterRow {
                    title: d.title.into(),
                    description: d.description.into(),
                    kind: d.kind.into(),
                    ..Default::default()
                };
                if let Some(slot) = gesture_slot(o) {
                    let gesture = self.available_gestures[self.gesture_index(slot)];
                    row.subtitle = match self.gesture_settings.selected {
                        GestureSet::SaintsRow2 => String::new(),
                        GestureSet::Skate2 => GESTURE_HAL[gesture as usize].into(),
                        GestureSet::Skate3 => SKATE3_GESTURE_HAL[gesture as usize].into(),
                    };
                }
                if let Some(slot)=o.material_channel() && let Some((_,material))=self.row_material()? {
                    if slot==3 {
                        row.subtitle=format!("#{}",crate::stilwater::METALS[material.metal() as usize].0);
                    } else {
                        row.value=i32::from(material.colors[slot]);
                        row.colours=crate::stilwater::COLORS.iter().map(|c|c.1).collect();
                        row.subtitle=format!("#{}",crate::stilwater::COLORS[material.colors[slot] as usize].0);
                    }
                }
                if let Some(i)=crate::unlimited_animations::trick_styles::row(o) {
                    row.subtitle=crate::unlimited_animations::trick_styles::label(i,&self.trick_styles).into();
                }
                match o {
                    EditSkaterOption::GesturePreset => row.subtitle=self.preset_index().map_or("#Custom",|i|self.gesture_presets()[i].0).into(),
                    EditSkaterOption::GestureSet => row.subtitle = format!("#{}", self.gesture_settings.selected.label()),
                    EditSkaterOption::RunMount | EditSkaterOption::AirMount => {
                        row.subtitle = crate::unlimited_animations::mount_label(o==EditSkaterOption::AirMount).into();
                    }
                    EditSkaterOption::WalkBank | EditSkaterOption::RunBank | EditSkaterOption::RestBank => {
                        row.subtitle=crate::unlimited_animations::motion_label(crate::unlimited_animations::movement(o)).into();
                    }
                    EditSkaterOption::IdleAnimation | EditSkaterOption::FacialAnimation => {
                        let bank = if crate::unlimited_animations::enabled(o == EditSkaterOption::FacialAnimation) {
                            "Beta"
                        } else {
                            "Standard"
                        };
                        row.subtitle = format!("#{bank}");
                    }
                    EditSkaterOption::EditPosture => {
                        row.title = "#Push Style".into();
                        row.description = "#Choose a standard or pro push animation.".into();
                        row.subtitle = crate::unlimited_animations::push_style_label(
                            self.record.data.style, self.push_styles[usize::from(!self.record.data.is_male)],
                        ).into();
                    }
                    _ => {}
                }
                if o == EditSkaterOption::Skate3Style {
                    row.description = skate3_text(d.description);
                    row.subtitle = skate3_text(SKATE3_STYLE_HAL[self.skate3_style.style as usize]);
                }
                if o == EditSkaterOption::Skate3Posture {
                    row.description = skate3_text(d.description);
                    row.subtitle = skate3_text(SKATE3_POSTURE_HAL[self.skate3_style.posture as usize]);
                }
                if d.kind == "color" {
                    let colours = self.colours(o)?;
                    row.value = self.colour_position(self.colour_slot(o)?, &colours)? as i32;
                    for key in colours {
                        let c = self.vault.instance(record_ops::COLOUR_CLASS, key);
                        row.colours.push(
                            [16, 20, 24]
                                .map(|offset| {
                                    word(&c, offset).map(|v| (f32::from_bits(v) * 255.0) as u8)
                                })
                                .into_iter()
                                .collect::<RecordResult<Vec<_>>>()?
                                .try_into()
                                .unwrap(),
                        );
                    }
                }
                if let Some(pack) = crate::stilwater::pack()
                    && (o.row_wear().is_some() || o==EditSkaterOption::HairLength || gesture_slot(o).is_some()) {
                    let custom=CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                    let style=crate::stilwater::style(&custom.colours, custom.is_male);
                    if let Some(index) = o.row_wear() {
                        row.subtitle = pack.wear[index].get(usize::from(style.wear[index]).wrapping_sub(1))
                            .and_then(|item| crate::stilwater::wear_label(index, self.controller.row_source(), item))
                            .map_or_else(|| "#Off".into(), |label| format!("#{label}"));
                    } else if o==EditSkaterOption::HairLength {
                        row.subtitle=if !pack.has_hair(self.controller.saints_pool, style.hair) {"#Off".into()} else {
                            format!("#{}%",100+((i32::from(style.length)+4)%9-4)*10)
                        };
                    } else if let Some((i,set))=gesture_slot(o).zip(style.social) {
                        row.subtitle=format!("#{}",crate::stilwater::SOCIAL[set[i]]);
                    }
                }
                if self.board_grip_view() && o == EditSkaterOption::WearStylesFilter {
                    row.title = "#Grip Color".into();
                }
                if let Some(finish) = Finish::for_row(o) {
                    let custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                    let (rgb, step) = finish.read(&custom.colours, custom.is_male);
                    if finish != Finish::Iris {
                        row.value = i32::from(step);
                    }
                    match finish {
                        Finish::Iris if step != 0 => {
                            if let Some(swatch) = row.colours.get_mut(row.value as usize) {
                                *swatch = rgb.map(|v| (v * 255.0).round() as u8);
                            }
                        }
                        Finish::Iris => {}
                        Finish::GripArt | Finish::WheelArt | Finish::TruckArt | Finish::HatArt => row.subtitle=if step==0 {
                            if self.graphics.iter().all(Option::is_none){"#Add graphics first"}else{"#Off"}.into()
                        }else{format!("#{} {}",if step<=8{"Print"}else{"Cutout"},(step-1)%8+1)},
                        Finish::DeckWear => row.subtitle = ["#Automatic","#Fresh","#25%","#50%","#75%","#100%"][usize::from(step)].into(),
                        Finish::ShirtFit => {
                            let (_, _, active) = self.shirt_fit_state(&custom);
                            row.value = i32::from(active);
                            row.subtitle = ["#Original", "#Cropped", "#Long", "#Tucked"][active as usize].into();
                        }
                        Finish::ChainLayer => row.subtitle = if step == 0 { "#Over Coat" } else { "#Under Coat" }.into(),
                        Finish::Zipper => row.subtitle = ["#Open","#Quarter","#Half","#Three quarters","#Closed"][usize::from(step)].into(),
                        Finish::LeftSleeve | Finish::RightSleeve => row.subtitle = ["#Down","#Wrist","#Forearm","#High","#Elbow"][usize::from(step)].into(),
                        Finish::DeckShape => row.subtitle = ["#Standard","#Football","#Shaped","#Old School","#Cruiser"][usize::from(step)].into(),
                        Finish::BoltHead => row.subtitle = ["#Stock","#Cross","#Slot","#Hex","#Black Cap"][usize::from(step)].into(),
                        Finish::GripStyle => row.subtitle = format!("#{}", GRIP_STYLES[usize::from(step)]),
                        Finish::SecondIris | Finish::Freckles | Finish::FacePaint => row.subtitle = if step == 0 { "#Off" } else { "#On" }.into(),
                        Finish::Rails => row.subtitle = if step == 0 { "#Natural" } else { "#Custom" }.into(),
                        Finish::FrontLeft | Finish::FrontRight | Finish::RearLeft | Finish::RearRight | Finish::Bolts => row.subtitle = if step == 0 { "#Stock" } else { "#Custom" }.into(),
                        _ => row.subtitle = if step == 0 { "#Off".into() } else { format!("#{}%", step * 25) },
                    }
                }
                if menu == EditSkaterMenu::Board && matches!(o, EditSkaterOption::Boards | EditSkaterOption::Trucks | EditSkaterOption::Wheels) {
                    row.kind = "option".into();
                }
                match o {
                    EditSkaterOption::HairStyle
                    | EditSkaterOption::FacialHairStyle
                    | EditSkaterOption::BrowStyle => {
                        let slot = if o == EditSkaterOption::HairStyle {
                            2
                        } else {
                            3
                        };
                        let id = self.record.installed_parts[slot];
                        let found = self.db.slot_range(slot as u8).find(|&i| {
                            let p = &self.db.parts[i];
                            p.model_id == id.model && p.material_id == id.material
                        });
                        if let Some(i) = found {
                            let p = &self.db.parts[i];
                            let (prefix, attr) = match o {
                                EditSkaterOption::HairStyle => ("ID_CAC_HAIRSTYLE_", 19),
                                EditSkaterOption::FacialHairStyle => ("ID_CAC_FACIAL_HAIR_", 14),
                                _ => ("ID_CAC_EYEBROW_", 11),
                            };
                            let style = self.db.attribute(p, attr)?;
                            row.subtitle = if self.db.is_skate3(i) { skate3_style_name(&hal(prefix, style), style) } else { hal(prefix, style) };
                        } else {
                            row.subtitle = "ID_CAC_HAIRSTYLE_BALD".into();
                        }
                        if o == EditSkaterOption::HairStyle
                            && let Some(part) = self.installed_hair()
                            && (hair_choices::is_long_loose(part) || matches!(row.subtitle.as_str(), "ID_CAC_HAIRSTYLE_" | "#"))
                        {
                            row.subtitle = hair_choices::model_label(&self.db, part);
                        }
                        if o!=EditSkaterOption::BrowStyle && let Some(pack)=crate::stilwater::pack() {
                            let custom=CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                            let style=crate::stilwater::style(&custom.colours,custom.is_male);
                            let (items,id)=if o==EditSkaterOption::HairStyle {(&pack.hair,style.hair)} else {(&pack.beard,style.beard)};
                            // The source prefix identifies the catalogue in the local
                            // pack. The source picker already shows it to the player.
                            let pool = self.controller.saints_pool;
                            let item = items.get(usize::from(id).wrapping_sub(1));
                            if pool != 0 {
                                let source = if pool == 1 { "SR1 " } else { "SR2 " };
                                let label = item.and_then(|m| m.label.strip_prefix(source));
                                row.subtitle = format!("#{}", label.unwrap_or("Choose Style"));
                            } else if item.is_some() {
                                row.subtitle = "#Choose Style".into();
                            }
                        }
                    }
                    // GetStringValue 0x826775f0.
                    EditSkaterOption::HatHairs => {
                        let custom=CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                        let style=crate::stilwater::style(&custom.colours,custom.is_male);
                        let enabled = if crate::stilwater::pack().is_some() && style.wear[0] != 0 {
                            true
                        } else if style.hair != 0 && crate::stilwater::pack().is_some() {
                            style.hat
                        } else {
                            self.hair_variant == HairVariant::Hat
                        };
                        row.subtitle = if enabled { "#On" } else { "#Off" }.into();
                        row.value = i32::from(enabled);
                    }
                    EditSkaterOption::WearStylesStyle => {
                        if let Some((name, _)) = self.wear_styles.get(self.wear_style_index)
                            .and_then(|&i| crate::beta_wardrobe::waist_style(&self.db, &self.db.parts[i])) {
                            row.title = "#Waist Height".into();
                            row.subtitle = name.into();
                        } else {
                            row.subtitle = format!("ID_CAC_WEAR_STYLE_OPTION_{}", self.wear_style_index + 1);
                        }
                    }
                    EditSkaterOption::FemaleModel => {
                        row.subtitle = if self.skate3_female() { "#Skate 3" } else { "#Skate 2" }.into();
                    }
                    EditSkaterOption::Gender => {
                        row.title = if self.record.data.is_male {
                            "ID_CAC_CHOOSE_GENDER_MALE"
                        } else {
                            "ID_CAC_CHOOSE_GENDER_FEMALE"
                        }
                        .into()
                    }
                    EditSkaterOption::BoardLength | EditSkaterOption::BoardWidth => {
                        let step = crate::board_size::current()[usize::from(o == EditSkaterOption::BoardWidth)];
                        row.value = i32::from(step);
                        row.subtitle = format!("#{}%", crate::board_size::percent(step));
                    }
                    EditSkaterOption::EditTrucks | EditSkaterOption::EditWheels => {
                        let wheel = o == EditSkaterOption::EditWheels;
                        (row.value, row.subtitle) = tuning_row(self.record.data.tuning_bits[usize::from(wheel)], wheel);
                    }
                    EditSkaterOption::Skate3Trucks | EditSkaterOption::Skate3Wheels => {
                        let wheel = o == EditSkaterOption::Skate3Wheels;
                        (row.value, row.subtitle) = tuning_row(self.skate3_style.tuning_bits[usize::from(wheel)], wheel);
                    }
                    EditSkaterOption::EditStance => {
                        row.subtitle = if self.record.data.stance == 0 {
                            "ID_CAC_STANCE_GOOFY"
                        } else {
                            "ID_CAC_STANCE_REGULAR"
                        }
                        .into()
                    }
                    EditSkaterOption::WaistHeight => {
                        let model = self.record.installed_parts[crate::pants_fit::PANTS].model;
                        if let Some(fit) = crate::pants_fit::Fit::of(model) {
                            let custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                            row.value = (100. * fit.position(&custom.colours, custom.is_male, model)).round() as i32;
                        }
                    }
                    EditSkaterOption::LeftCuff | EditSkaterOption::RightCuff => {
                        let model = self.record.installed_parts[crate::pants_fit::PANTS].model;
                        let custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                        let cuffs = crate::pants_fit::cuffs(&custom.colours, custom.is_male, model);
                        let level = cuffs[usize::from(o == EditSkaterOption::RightCuff)];
                        row.value = i32::from(level);
                        row.subtitle = crate::pants_cuffs::LABELS[usize::from(level)].into();
                    }
                    EditSkaterOption::BeltCut => {
                        let custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                        let belt = crate::belts::Belt::read(&custom.colours, custom.is_male);
                        row.value = i32::from(belt.cut);
                        row.subtitle = crate::belts::CUTS[usize::from(belt.cut)].into();
                    }
                    EditSkaterOption::BeltStyle => {
                        let custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                        let belt = crate::belts::Belt::read(&custom.colours, custom.is_male);
                        row.value = i32::from(belt.strap);
                        row.subtitle = crate::belts::STRAPS[usize::from(belt.strap)].into();
                    }
                    o if buckle_index(o).is_some() => {
                        let index = buckle_index(o).expect("buckle row");
                        let custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                        let belt = crate::belts::Belt::read(&custom.colours, custom.is_male);
                        if belt.strap != 0 && index == belt.buckle {
                            row.title.push_str(" (Equipped)");
                        }
                    }
                    EditSkaterOption::RestoreDefaults if self.confirm_reset => {
                        row.title = "#Press A to Reset".into();
                    }
                    EditSkaterOption::OutfitSave if self.confirm_save => {
                        row.title = "#Press A to Replace".into();
                    }
                    EditSkaterOption::OutfitSlot => {
                        let state = self.outfit_status.unwrap_or_else(|| if self.outfit_path().is_file() { "Saved" } else { "Empty" });
                        row.subtitle = format!("#{} / 6   {}", self.outfit + 1, state);
                    }
                    EditSkaterOption::Studio => {
                        row.subtitle = format!("#{}", crate::hud_theme::current().label(crate::hud_theme::Setting::Studio));
                    }
                    EditSkaterOption::UnderwearStyle => {
                        let custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                        let style = crate::pants_fit::underwear(&custom.colours, custom.is_male);
                        row.value = i32::from(style);
                        row.subtitle = crate::pants_fit::STYLES[usize::from(style)].into();
                    }
                    EditSkaterOption::GaugeSize | EditSkaterOption::GaugeStyle => {
                        let custom = CharacterCustomizations::parse_prefix(self.record.customizations_bytes()?)?.0;
                        let gauge = self.gauge_ear()?.read(&custom.colours, custom.is_male);
                        if o == EditSkaterOption::GaugeSize {
                            row.value = (gauge.stretch * 100.).round() as i32;
                        } else {
                            row.value = i32::from(gauge.tunnel);
                            row.subtitle = if gauge.tunnel { "#Tunnel" } else { "#Plug" }.into();
                        }
                    }
                    _ if o.body_scale().is_some() => {
                        let dimension = o.body_scale().expect("body scale row");
                        let percent = self.current_body_scales().get(dimension);
                        row.value = dimension.slider_value(percent);
                    }
                    _ if d.kind == "morph" => {
                        let zone = self.morph_zone(o)?;
                        let (min, max) = self.morph_limits(zone)?;
                        let (c, _) = CharacterCustomizations::parse_prefix(
                            self.record.customizations_bytes()?,
                        )?;
                        row.value = ((f32::from_bits(
                            *c.morph_bits
                                .get(zone)
                                .ok_or("CAC morph zone out of range")?,
                        )
                        .clamp(min, max)
                            - min)
                            / (max - min)
                            * 100.0
                            + 0.5)
                            .floor() as i32;
                    }
                    _ => {}
                }
                rows.push(row);
            }
        }
        // PC port: the colour picker's own title and buttons; a colour row of tints offers it.
        let picking = self.colour_picker.is_some();
        let adjusting = matches!(menu, EditSkaterMenu::GraphicAdjust | EditSkaterMenu::TattooAdjust);
        let help_a = if adjusting {
            "ID_COMMON_ACCEPT"
        } else if picking {
            "ID_COMMON_ACCEPT"
        } else if self.controller.selected_option().and_then(Finish::for_row).is_some_and(|finish| !matches!(finish,Finish::GripStyle|Finish::BoltHead|Finish::GripArt|Finish::WheelArt|Finish::TruckArt|Finish::HatArt|Finish::DeckShape|Finish::DeckWear|Finish::Zipper|Finish::LeftSleeve|Finish::RightSleeve|Finish::ChainLayer|Finish::ShirtFit)) {
            "#Pick Color"
        } else if matches!(menu.movie_mode(), "list" | "thumbs")
            || self
                .controller
                .selected_option()
                .is_some_and(|o| o.definition().kind == "option")
        {
            "ID_COMMON_SELECT"
        } else if self.controller.selected_option().map(|o| self.colour_pickable(o)).transpose()?.unwrap_or(false) {
            "#Pick Color"
        } else {
            "#"
        };
        // Apply Color is only available on actual shirts and pants.
        let help_y = if !picking
            && menu == EditSkaterMenu::PartThumbnails
            && !self.layering()
            && self.controller.category.is_some_and(colour_filter_category)
            && self.parts.get(self.controller.selected()).copied().flatten()
                .is_some_and(|i| self.db.parts[i].model_id != crate::underwear::MODEL)
        {
            "#Apply Color"
        } else {
            "#"
        };
        if adjusting {
            let (move_label, scale_label) = if menu == EditSkaterMenu::TattooAdjust {
                ("#   Move Tattoo", "#   Scale Tattoo")
            } else {
                ("#   Move Graphic", "#   Scale Graphic")
            };
            rows = [move_label, scale_label, "#   Rotate Left", "#   Rotate Right", "#   Reset"]
                .into_iter().map(|title| EditSkaterRow { title: title.into(), ..Default::default() }).collect();
        }
        if self.can_filter() {
            for (row, item) in rows.iter_mut().zip(&self.parts) {
                if let Some(i) = *item {
                    let part = &self.db.parts[i];
                    row.favorite = Some(self.favorites.contains(&(part.slot, part.model_id, part.material_id)));
                }
            }
        }
        let title = if menu == EditSkaterMenu::LogoSources && self.graphic_uses_locations() {
            if self.logo_zone >= 4 {"#Add Logo / Layer 2"} else {"#Add Logo / Layer 1"}
        } else if menu == EditSkaterMenu::GraphicSlot {
            self.graphic_error.as_deref().unwrap_or(if self.graphic_importing {
                "#Importing image..."
            } else {
                ["#Graphic 1", "#Graphic 2", "#Graphic 3", "#Graphic 4","#Graphic 5","#Graphic 6","#Graphic 7","#Graphic 8"][self.graphic_slot]
            })
        } else if menu == EditSkaterMenu::EarStretch && self.gauge_ear()? == beta_piercings::GaugeEar::Septum {
            "#Septum Size"
        } else if picking {
            "#Pick Color"
        } else if menu == EditSkaterMenu::Skateboards {
            self.controller.category.map_or(menu.title(), |option| option.definition().title)
        } else if menu == EditSkaterMenu::Slappys && self.controller.skate2_npc_pool {
            "#Skate 2 NPC"
        } else if tattoos::installed() && menu.is_tattoo_menu() {
            self.tattoo_gallery_title()
        } else if menu == EditSkaterMenu::GraphicThumbnails && self.logo_target.is_some() {
            match self.logo_source {
                EditSkaterOption::LogoSkate3 => "#Skate 3 Logos",
                EditSkaterOption::LogoLocal => "#Custom Graphics",
                _ => "#Skate 2 Logos",
            }
        } else if menu == EditSkaterMenu::PartThumbnails {
            self.controller
                .category
                .map(|o| o.definition().title)
                .unwrap_or(menu.title())
        } else if self.board_grip_view() {
            "#Grips"
        } else if menu == EditSkaterMenu::WearStyles
            // GetTitleText 0x82649408: the wear styles of a deck.
            && self.current_part.is_some_and(|part| self.db.parts[part].slot == SKATE_DECK)
        {
            "ID_CUSTOM_EDITDECK"
        } else {
            match menu {
                EditSkaterMenu::Slappys if self.controller.row_source() == 1 => "#Saints Row 1",
                EditSkaterMenu::Slappys if self.controller.row_source() == 2 => "#Saints Row 2",
                EditSkaterMenu::HairPools if self.controller.beard_pool => EditSkaterMenu::FacialHair.title(),
                _ => menu.title(),
            }
        };
        Ok(EditSkaterView {
            studio: crate::hud_theme::current().studio(),
            source_filter: self.can_filter().then_some(SOURCES[self.source]),
            gender_confirmation: self.gender_confirmation,
            exit_confirmation: self.exit_confirmation,
            visible: self.controller.visible,
            menu,
            title: title.into(),
            rows,
            selected: self.controller.selected(),
            window_start: self.controller.window_start(),
            wallet: self.shop.balance(&self.db),
            help_a: help_a.into(),
            help_b: if menu == EditSkaterMenu::TattooAdjust { "#Change Tattoo" } else if adjusting { "#Change Graphic" } else if picking { "ID_COMMON_CANCEL" } else { "ID_COMMON_BACK" }.into(),
            help_start: if picking {
                "#"
            } else if menu == EditSkaterMenu::EditSkaterMain {
                "ID_CAC_FINISHED_TITLE"
            } else {
                "ID_COMMON_CONTINUE"
            }
            .into(),
            help_x: if menu == EditSkaterMenu::LogoSources && self.graphic_uses_locations() {"#Switch layer"} else if picking { "ID_CAC_MORPHING_UNDO" } else { "#" }.into(),
            help_y: help_y.into(),
            grip_view: self.board_grip_view() && !matches!(self.controller.selected_option(),
                Some(EditSkaterOption::FrontLeftWheel | EditSkaterOption::FrontRightWheel |
                    EditSkaterOption::RearLeftWheel | EditSkaterOption::RearRightWheel |
                    EditSkaterOption::WheelArt | EditSkaterOption::TruckArt)),
            face_preview: self.controller.selected_option() == Some(EditSkaterOption::FacialAnimation),
            push_preview: match self.controller.selected_option() {
                Some(EditSkaterOption::EditPosture) => Some(crate::unlimited_animations::preview_style(
                    self.record.data.style, self.push_styles[usize::from(!self.record.data.is_male)],
                )),
                Some(row @ (EditSkaterOption::RunMount|EditSkaterOption::AirMount)) => {
                    let air = row==EditSkaterOption::AirMount;
                    Some(20 + 2*usize::from(air) + usize::from(crate::unlimited_animations::mount_beta(air)))
                }
                Some(row) => crate::unlimited_animations::trick_styles::row(row)
                    .map(|i|crate::unlimited_animations::trick_styles::preview(i,&self.trick_styles))
                    .or_else(||crate::unlimited_animations::preview_motion(row)),
                None => None,
            },
            tattoo_camera: self.tattoo_camera(),
            graphic_preview: (menu == EditSkaterMenu::GraphicSlot).then(|| self.graphics[self.graphic_slot].clone()).flatten(),
            colour_picker: self.colour_picker_view(),
            cash_popup: self.shop.not_enough_cash,
            receipt: self.receipt_view()?,
        })
    }
    fn waist_partner(&self, index: usize) -> Option<usize> {
        let p = &self.db.parts[index];
        crate::beta_wardrobe::waist_style(&self.db, p)?;
        self.db.slot_range(15).find(|&i| {
            let q = &self.db.parts[i];
            self.available_parts[i] && self.beta_wardrobe.display(q).is_some_and(|d| d.skate1 && d.selectable)
                && crate::beta_wardrobe::matching_waist(&self.db, p, q)
        })
    }

    fn wear_style_alternates(&self, index: usize) -> Vec<usize> {
        if let Some(other) = self.waist_partner(index) { return vec![index, other]; }
        if self.db.parts[index].model_id == crate::underwear::MODEL {
            return vec![index];
        }
        let mut alternates = shop::wear_style_alternates(&self.db, &self.available_parts, index);
        alternates.retain(|&candidate| self.db.parts[candidate].model_id != crate::underwear::MODEL);
        let beta = self.beta_wardrobe.display(&self.db.parts[index]).map(|e| e.skate1);
        let skate3 = crate::skate3::linked();
        let beta3 = skate3.as_ref().and_then(|data| data.beta_part(&self.db.parts[index])).is_some();
        alternates.retain(|&candidate| {
            let part = &self.db.parts[candidate];
            let same_beta2 = self.beta_wardrobe.display(part).map_or(beta.is_none(), |entry| beta == Some(entry.skate1) && entry.selectable);
            let same_beta3 = skate3.as_ref().and_then(|data| data.beta_part(part))
                .map_or(!beta3, |entry| beta3 && entry.selectable);
            candidate == index || same_beta2 && same_beta3
        });
        alternates
    }

    /// `GetPartStatus` (`0x82659be8`); every part is owned under the unlock policy.
    fn part_status(&self, index: usize) -> &'static str {
        if self.policy.unlock_all_clothing { "owned" } else { self.shop.status(&self.db, &self.record, index) }
    }
    /// `GetThumbnailPath` (`clothing_thumbnail`) under `fe\cas`. PC port: Skate 3 files a part's
    /// thumbnail under one sex only, and some only for its wear style group's other members, so
    /// a linked Skate 3 data folder's part takes the first of those its `fedynamic.big` holds,
    /// else the generic image.
    fn part_thumbnail(&self, index: usize) -> RecordResult<String> {
        let p = &self.db.parts[index];
        if p.model_id == crate::underwear::MODEL {
            return Ok(r"fe\cas\general\remove".into());
        }
        if crate::npc_accessories::label(p.model_id).is_some() {
            return Ok(GENERIC_THUMBNAIL.to_owned());
        }
        if let Some(entry) = self.beta_wardrobe.display(p) {
            return Ok(entry.thumbnail.as_deref().unwrap_or(GENERIC_THUMBNAIL).to_owned());
        }
        if let Some(data) = crate::skate3::linked()
            && let Some(entry) = data.beta_part(p)
        {
            return Ok(entry.thumbnail.as_deref().unwrap_or(GENERIC_THUMBNAIL).to_owned());
        }
        let male = self.record.data.is_male;
        let own = clothing_thumbnail(&self.db, p, male)?;
        if !self.db.is_skate3(index) {
            return Ok(format!("fe\\cas\\{own}"));
        }
        let Some(data) = crate::skate3::linked() else { return Ok(GENERIC_THUMBNAIL.into()) };
        let holds = |path: &str| data.mounts.contains_path(&format!("data\\fe\\cas\\{path}.rx2"));
        let slot = format!("{}\\", skate2_formats::cac_parts::SLOT_NAMES[p.slot as usize].to_ascii_lowercase());
        let bare = own.find(&slot).map_or(own.as_str(), |at| &own[at..]).to_owned();
        let mut candidates = vec![own.clone(), format!("male\\{bare}"), format!("female\\{bare}"), bare];
        let group = wear_style_group(p);
        if group != u16::MAX {
            for (other, q) in self.db.parts.iter().enumerate() {
                if other != index && q.slot == p.slot && self.db.is_skate3(other) && wear_style_group(q) == group {
                    candidates.push(clothing_thumbnail(&self.db, q, male)?);
                }
            }
        }
        Ok(candidates.into_iter().find(|path| holds(path)).map_or_else(|| GENERIC_THUMBNAIL.into(), |path| format!("fe\\cas\\{path}")))
    }
    fn part_description(&self, index: usize) -> RecordResult<String> {
        let p = &self.db.parts[index];
        if p.model_id == crate::underwear::MODEL {
            return Ok("#None".into());
        }
        if let Some(label) = crate::npc_accessories::label(p.model_id) {
            return Ok(format!("#{label}"));
        }
        if let Some(entry) = self.beta_wardrobe.display(p) {
            return Ok(format!("#{}", entry.label));
        }
        if let Some(data) = crate::skate3::linked()
            && let Some(entry) = data.beta_part(p)
        {
            return Ok(format!("#{}", entry.name));
        }
        let id = format!(
            "ID_CAC_PART_{}_{}",
            self.db.attribute(p, 38)?,
            self.db.attribute(p, 36)?
        )
        .to_ascii_uppercase();
        // PC port: a linked Skate 3 data folder's part is named in Skate 3's English (literal
        // text, `#`), else by its slot's component type.
        if self.db.is_skate3(index) {
            let text = crate::skate3::linked().and_then(|data| data.text(&id).filter(|text| !text.is_empty()).map(str::to_owned));
            return Ok(match text {
                Some(text) => format!("#{text}"),
                None => hal("ID_CAC_COMPONENT_TYPE_", skate2_formats::cac_parts::SLOT_NAMES[p.slot as usize]),
            });
        }
        Ok(id)
    }
    fn description_candidates(&self, index: usize) -> RecordResult<Vec<String>> {
        let p = &self.db.parts[index];
        let group = wear_style_group(p);
        let mut out = Vec::new();
        for (i, q) in self.db.parts.iter().enumerate() {
            if q.slot == p.slot
                && q.attributes[13] == p.attributes[13]
                && ((group != u16::MAX && wear_style_group(q) == group) || i == index)
            {
                out.push(self.part_description(i)?);
            }
        }
        out.push(hal(
            "ID_CAC_COMPONENT_TYPE_",
            skate2_formats::cac_parts::SLOT_NAMES[p.slot as usize],
        ));
        Ok(out)
    }
    /// `GetBrandKey` (`0x826496d8`): the first brand filter whose `sponsor` name (layout +0) is
    /// the brand, 0 when none is.
    fn brand_key(&self, brand: &str) -> RecordResult<u64> {
        for &key in &self.brand_filters {
            if self.vault.instance(SPONSOR, key).try_cached_layout_text(0)?.is_some_and(|name| name.bytes() == brand.as_bytes()) {
                return Ok(key);
            }
        }
        Ok(0)
    }
    /// `GetSponsorLogoFileName` (`0x82652f28`) of a part in the part thumbnails: the logo file
    /// (layout +4) of the `sponsor` its brand (`pManufacturerID`, `no_brand` without one) names;
    /// `None` for `no_image` when no sponsor has the brand's name or the sponsor has no logo.
    fn sponsor_logo(&self, index: usize) -> RecordResult<Option<String>> {
        let brand = self.db.attribute(&self.db.parts[index], 34)?;
        let key = self.brand_key(if brand.is_empty() { "no_brand" } else { brand })?;
        let Some(logo) = self.vault.instance(SPONSOR, key).try_cached_layout_text(4)? else { return Ok(None) };
        Ok(Some(std::str::from_utf8(logo.bytes())?.to_owned()))
    }
}
fn flag(v: u8) -> bool {
    v != 0 && v != 255
}
fn hal(prefix: &str, value: &str) -> String {
    // HALUtils::HALifyString82669738: uppercase, then replace each literal
    // space with '_'. Do not strip punctuation or collapse repeated spaces.
    format!("{prefix}{value}").to_ascii_uppercase().replace(' ', "_")
}
/// PC port: a joined Skate 3 hair style's name: Skate 3's English for its id, else the style's
/// own words (`emo short`), each capitalised.
fn skate3_style_name(id: &str, style: &str) -> String {
    let own = || {
        let words: Vec<String> = style
            .split(' ')
            .map(|word| {
                let mut letters = word.chars();
                match letters.next() {
                    Some(first) => first.to_uppercase().chain(letters).collect(),
                    None => String::new(),
                }
            })
            .collect();
        format!("#{}", words.join(" "))
    };
    crate::skate3::linked()
        .and_then(|data| data.text(id).filter(|text| !text.is_empty()).map(|text| format!("#{text}")))
        .unwrap_or_else(own)
}
fn buckle_index(option: EditSkaterOption) -> Option<u8> {
    use EditSkaterOption as O;
    match option {
        O::BuckleClassic => Some(0),
        O::BuckleDiy => Some(1),
        O::BuckleSkitch => Some(2),
        O::BuckleUninsurable => Some(3),
        O::BuckleMongo=>Some(4), O::BuckleUnlimited=>Some(5), O::BuckleTour=>Some(6),
        _ => None,
    }
}

fn menu_option(m: EditSkaterMenu) -> Option<EditSkaterOption> {
    use EditSkaterMenu as M;
    use EditSkaterOption as O;
    Some(match m {
        M::Skin => O::Skin,
        M::BodyShape => O::BodyShape,
        M::Hair | M::HairPools => O::Hair,
        M::FacialHair => O::FacialHair,
        M::FaceMod => O::FaceMod,
        M::FaceDetails => O::FaceDetails,
        M::Eyes => O::Eyes,
        M::Brow => O::Brow,
        M::Nose => O::Nose,
        M::Jaw => O::Jaw,
        M::Mouth => O::Mouth,
        M::Chin => O::Chin,
        _ => return None,
    })
}
/// SetScreenState(10), 0x8268518c..0x82685ed0: GetStringHash inputs in
/// eAnimGestureNames order. These names are unlock IDs, not HAL or clip names.
const GESTURE_UNLOCK_NAMES: [&str; 35] = [
    "gesture_sky",
    "gesture_what",
    "gesture_snap",
    "gesture_thumbdown",
    "gesture_pumphi",
    "gesture_fonz",
    "gesture_bruce",
    "gesture_shrug",
    "gesture_pumplo",
    "gesture_devil",
    "gesture_fu",
    "gesture_throwarms",
    "gesture_doublegun",
    "gesture_peace",
    "gesture_shaka",
    "gesture_spock",
    "gesture_airguitar",
    "gesture_airplane",
    "gesture_flex",
    "gesture_boxing",
    "gesture_clothesline",
    "gesture_paper",
    "gesture_rock",
    "gesture_scissors",
    "gesture_dunno",
    "gesture_fingerpoint",
    "gesture_fingerwag",
    "gesture_fists",
    "gesture_fliptable",
    "gesture_freedom",
    "gesture_getouttahere",
    "gesture_push",
    "gesture_raisetheroof",
    "gesture_wings",
    "gesture_axe",
];
const GESTURE_HAL: [&str; 35] = [
    "ID_GESTURE_SKY",
    "ID_GESTURE_WHAT",
    "ID_GESTURE_SNAP",
    "ID_GESTURE_THMB_DWN",
    "ID_GESTURE_PUMP_HI",
    "ID_GESTURE_FONZ",
    "ID_GESTURE_BRUCE",
    "ID_GESTURE_SHRUG",
    "ID_GESTURE_PUMP_LO",
    "ID_GESTURE_DEVIL",
    "ID_GESTURE_FU",
    "ID_GESTURE_THROWARMS",
    "ID_GESTURE_DOUBLE_GUN",
    "ID_GESTURE_PEACE",
    "ID_GESTURE_SHAKA",
    "ID_GESTURE_SPOCK",
    "ID_GESTURE_AIRGUITAR",
    "ID_GESTURE_AIRPLANE",
    "ID_GESTURE_BICEPFLEX",
    "ID_GESTURE_BOXING",
    "ID_GESTURE_CLOTHESLINE",
    "ID_GESTURE_COM_PAPER",
    "ID_GESTURE_COM_ROCK",
    "ID_GESTURE_COM_SCISSORS",
    "ID_GESTURE_DUNNO",
    "ID_GESTURE_FINGERPOINT",
    "ID_GESTURE_FINGERWAG",
    "ID_GESTURE_FISTS",
    "ID_GESTURE_FLIPTABLE",
    "ID_GESTURE_FREEDOM",
    "ID_GESTURE_GETOUTTAHERE",
    "ID_GESTURE_PUSH",
    "ID_GESTURE_RAISEROOF",
    "ID_GESTURE_WINGS",
    "ID_GESTURE_AXE_SPRAY",
];

// FrontEndState_CaC::GetStringValue 82600018..826000F0: options 54 (style, record +8212) and 53
// (posture, +8216) label values 0..3. GetCACSettings 82590B50 maps style 1/2/3 to the Loose/
// Gonzo/Aggressive animation sets and posture 1/2/3 to the Stiff/Slouch/Buff poses; 0 is neither.
/// Skate 3's own words for `label`: Skate 2 has some of the same ids with other text (its
/// `ID_CAC_LABEL_STYLE_NORMAL` is "Normal", Skate 3's "Standard").
fn skate3_text(label: &str) -> String {
    crate::skate3::linked()
        .and_then(|data| data.strings.get(&skate2_formats::localization::string_hash(label.as_bytes())).cloned())
        .map_or_else(|| label.to_owned(), |text| format!("#{text}"))
}

const SKATE3_STYLE_HAL: [&str; 4] = [
    "ID_CAC_LABEL_STYLE_NORMAL", "ID_CAC_LABEL_STYLE_LOOSE",
    "ID_CAC_LABEL_STYLE_GONZO", "ID_CAC_LABEL_STYLE_AGGRESSIVE",
];
const SKATE3_POSTURE_HAL: [&str; 4] = [
    "ID_CAC_LABEL_POSTURE_1", "ID_CAC_LABEL_POSTURE_2",
    "ID_CAC_LABEL_POSTURE_3", "ID_CAC_LABEL_POSTURE_4",
];

// The Skate 3 Edit Skater's gesture names, FrontEndState_CaC's table (TU3 825F9434, +0x1830
// onward), in CharacterGesture's order; the linked Skate 3 data holds their text.
const SKATE3_GESTURE_HAL: [&str; 37] = [
    "ID_GESTURE_AIRGUITAR", "ID_GESTURE_AIRPLANE", "ID_GESTURE_BOXING", "ID_GESTURE_BRUCE",
    "ID_GESTURE_CHECKTIME", "ID_GESTURE_DEVIL", "ID_GESTURE_DOUBLE_GUN", "ID_GESTURE_DUNNO",
    "ID_GESTURE_FINGERWAG", "ID_GESTURE_FISTS", "ID_GESTURE_BICEPFLEX", "ID_GESTURE_FLIPTABLE",
    "ID_GESTURE_FONZ", "ID_GESTURE_FREEDOM", "ID_GESTURE_FU", "ID_GESTURE_GETAWAY",
    "ID_GESTURE_GETOUTTAHERE", "ID_GESTURE_HANDCUFFS", "ID_GESTURE_PUMP_HI", "ID_GESTURE_PUMP_LO",
    "ID_GESTURE_PREWIND", "ID_GESTURE_PEACE", "ID_GESTURE_FINGERPOINT", "ID_GESTURE_RAISEROOF",
    "ID_GESTURE_SHAKA", "ID_GESTURE_SHRUG", "ID_GESTURE_SKY", "ID_GESTURE_SNAP",
    "ID_GESTURE_SOULARCH", "ID_GESTURE_SPOCK", "ID_GESTURE_SURFSUP", "ID_GESTURE_SWINGHIGH",
    "ID_GESTURE_SWINGLOW", "ID_GESTURE_THROWARMS", "ID_GESTURE_THMB_DWN", "ID_GESTURE_WINGS",
    "ID_GESTURE_YARDSALE",
];

// Native constructor82680054..82680470 std stores. Full64 words recovered
// from lis/ori/insrdi, since Hex-Rays loses high halves in this constructor.
const GESTURE_BODY: [u64; 35] = [
    0x55a60f8bf2e662e8,
    0xb27deaf46386b288,
    0xeaa19b768d9b222f,
    0x81c7c64d5290e218,
    0xb0742355dc5b5c9b,
    0xd1396fdca3740cf8,
    0x6d66ea0b63a7440e,
    0x04883df1614f6ca0,
    0xa93dd26de9c84ea6,
    0xd5def8f55620fb08,
    0x9a1f454a38f70280,
    0x130ff44033181bb6,
    0xad17a9a2283dd9ca,
    0x362c06c263b593bd,
    0x79027f8466ffa848,
    0x1ef1de28802ea038,
    0xbcacffaa652fac9b,
    0xb4689c41b8329176,
    0x151e783eea2f0cbe,
    0x55c88e3f1634398f,
    0x5f72c4925a3b33a5,
    0x45ef058bc984c7e8,
    0xba902cf0210f14af,
    0x9faad84bf3571754,
    0xb0dc570164161df6,
    0x7138813fcd93e42d,
    0xcf3d7cdc67c109ea,
    0xe0a914a40bf94ef2,
    0x60c67224e6fdcc28,
    0xd85e25f874803d8b,
    0x6c53a0716d15efe2,
    0x06110c5bd81cdf44,
    0xe6a8e1c2514e0095,
    0xcb97ca0e1ddbdf14,
    0xbf20555843faa417,
];
