//! Wearable marquee parts exposed through the regular Edit Skater catalog.
use std::collections::HashMap;

use skate2_formats::{
    cac_parts::{CacPart, CacPartDb, DATABASE_PATH, SLOT_NAMES},
    mount::{MountSet, MountedBig},
    recipe::{CharacterComponent, CharacterRecipe},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub(crate) const BACKPACK_SLOT: u8 = 7;
pub(crate) const WALLET_CHAIN_SLOT: u8 = 19;
pub(crate) const SAMMY_PIERCING: u64 = 0xf669_c5dc_0027_014c;
pub(crate) const SAMMY_S3_PIERCING: u64 = 0x8101_9534_6130_6488;
pub(crate) const CIGARETTE: u64 = 0xbc36_024e_704b_62be;
pub(crate) const SKI_MASK: u64 = 0xbfcb_a03d_31ca_7ca4;

struct Item {
    character: &'static str,
    component: &'static str,
    model: u64,
    slot: u8,
    name: &'static str,
    label: &'static str,
}

const ITEMS: &[Item] = &[
    Item { character: "mike", component: "Accessory", model: 0xb81f_b9e3_de0d_a891, slot: BACKPACK_SLOT, name: "backpack_mike", label: "Mike's Backpack" },
    Item { character: "sammy", component: "Accessory", model: SAMMY_PIERCING, slot: 24, name: "leftbrow_sammy", label: "Sammy's Piercing" },
    Item { character: "chris_cole", component: "Jewellery", model: 0xb824_6863_e5c2_db50, slot: 6, name: "ring_cole", label: "Chris Cole's Ring" },
    Item { character: "chris_cole", component: "WristItem", model: 0xd44b_71e0_72d0_6d97, slot: WALLET_CHAIN_SLOT, name: "wallet_chain_cole", label: "Chris Cole's Wallet Chain" },
    Item { character: "chris_haslam", component: "WristItem", model: 0xdedc_fa6a_e720_9d18, slot: 21, name: "wristbands_haslam", label: "Chris Haslam's Wristbands" },
    Item { character: "darren_navarette", component: "Glasses", model: 0xa380_3b9e_1725_1bea, slot: 20, name: "glasses_navarette", label: "Darren Navarette's Glasses" },
    Item { character: "eric_koston", component: "Jewellery", model: 0xa6a1_8705_2f4e_0a3c, slot: 6, name: "ring_koston", label: "Eric Koston's Ring" },
    Item { character: "terry_kennedy", component: "Accessory", model: 0xd1c8_a45e_f1e5_7c04, slot: 25, name: "pendant_kennedy", label: "Terry Kennedy's Pendant" },
    Item { character: "terry_kennedy", component: "Jewellery", model: 0x8998_4de8_ef11_450a, slot: 6, name: "ring_kennedy", label: "Terry Kennedy's Ring" },
    Item { character: "terry_kennedy", component: "WristItem", model: 0x8ca3_8cea_c12f_4adb, slot: 21, name: "watch_kennedy", label: "Terry Kennedy's Watch" },
    Item { character: "terry_kennedy", component: "WristItem", model: 0xfb63_91b7_2a23_40b3, slot: 21, name: "bracelet_kennedy", label: "Terry Kennedy's Bracelet" },
];

const SKATE3_ITEMS: &[Item] = &[
    Item { character: "deerman_of_darkwoods", component: "Hair", model: SKI_MASK, slot: 18, name: "balaclava_deerman", label: "Deerman of Darkwoods’ Ski Mask" },
    Item { character: "dan_drehobl", component: "Accessory", model: CIGARETTE, slot: 24, name: "mouthgear_drehobl", label: "Dan Drehobl's Cigarette" },
    Item { character: "mike_prop", component: "Accessory", model: 0xa839_98b0_8103_9f99, slot: BACKPACK_SLOT, name: "backpack_mike_s3", label: "Mike's Skate 3 Backpack" },
    Item { character: "sammy", component: "Accessory", model: SAMMY_S3_PIERCING, slot: 24, name: "leftbrow_sammy_s3", label: "Sammy's Skate 3 Piercing" },
    Item { character: "chris_cole", component: "Jewellery", model: 0xa70b_6510_da0c_1ed9, slot: 6, name: "ring_cole_s3", label: "Chris Cole's Skate 3 Ring" },
    Item { character: "chris_cole", component: "WristItem", model: 0xfdd8_2f01_6633_2d6c, slot: 21, name: "wristbands_cole_s3", label: "Chris Cole's Wristbands" },
    Item { character: "chris_haslam", component: "WristItem", model: 0xf672_0f68_8751_fe1a, slot: 21, name: "wristbands_haslam_s3", label: "Chris Haslam's Skate 3 Wristbands" },
    Item { character: "attiba_jefferson", component: "WristItem", model: 0xc568_5abb_c043_af25, slot: 21, name: "watch_jefferson_s3", label: "Atiba Jefferson's Watch" },
    Item { character: "eric_koston", component: "Jewellery", model: 0x8124_e9fc_9c2d_7f4b, slot: 6, name: "ring_koston_s3", label: "Eric Koston's Skate 3 Ring" },
    Item { character: "terry_kennedy", component: "Accessory", model: 0xcfea_6368_cdb8_01aa, slot: 25, name: "pendant_kennedy_s3", label: "Terry Kennedy's Skate 3 Pendant" },
    Item { character: "terry_kennedy", component: "WristItem", model: 0xed27_868a_e3a1_b6a2, slot: 21, name: "watch_kennedy_s3", label: "Terry Kennedy's Skate 3 Watch" },
    Item { character: "josh_kalis", component: "Jewellery", model: 0x8bd9_036f_a909_2693, slot: 6, name: "ring_kalis_s3", label: "Josh Kalis's Ring" },
];

pub(crate) fn label(model: u64) -> Option<&'static str> {
    ITEMS.iter().chain(SKATE3_ITEMS).find(|item| item.model == model).map(|item| item.label)
}

pub(crate) fn is_skate3(model: u64) -> bool {
    SKATE3_ITEMS.iter().any(|item| item.model == model)
}

fn source(mounts: &MountSet, item: &Item) -> Result<Option<CharacterRecipe>> {
    let path = format!(r"data\content\recipe\marquee\{}.recipe", item.character);
    if !mounts.contains_path(&path) {
        return Ok(None);
    }
    let mut recipe = CharacterRecipe::parse(&mounts.read_path(&path)?)?;
    recipe.components.retain_mut(|component| {
        if component.name != item.component {
            return false;
        }
        component.models.retain(|model| model.asset_id == item.model);
        !component.models.is_empty()
    });
    Ok((!recipe.components.is_empty()).then_some(recipe))
}

fn in_catalog(mut recipe: CharacterRecipe, schema: &str, slot: u8) -> CharacterRecipe {
    recipe.schema_name = schema.to_owned();
    recipe.components[0].name = SLOT_NAMES[usize::from(slot)].to_owned();
    recipe
}

/// Mount views of the installed game archive. The game still uses its original marquee paths
/// for NPCs, and the CAS aliases refer to the same mesh and texture entries.
pub fn mount(mounts: &MountSet) -> Result<()> {
    if let Some(archive) = archive_view(mounts, mounts, ITEMS)? {
        mounts.push_dlc(archive);
    }
    Ok(())
}

pub fn linked_archive(mounts: &MountSet, skate3: &MountSet) -> Result<Option<MountedBig>> {
    archive_view(skate3, mounts, SKATE3_ITEMS)
}

fn archive_view(mounts: &MountSet, game: &MountSet, items: &[Item]) -> Result<Option<MountedBig>> {
    let Some(archive) = mounts.archives().iter().find(|archive| {
        archive.data_path().file_name().is_some_and(|name| name.eq_ignore_ascii_case("marquee.big"))
    }) else {
        return Ok(None);
    };
    let db = CacPartDb::parse(&game.read_path(DATABASE_PATH)?)?;
    let mut aliases = HashMap::new();
    for item in items {
        let Some(recipe) = source(mounts, item)? else { continue };
        let original = recipe.asset_requests("marquee");
        if original.iter().any(|request| !mounts.contains_path(&request.entry_path)) {
            continue;
        }
        let wearable = in_catalog(recipe, &db.master.schema_name, item.slot);
        for (original, wearable) in original.into_iter().zip(wearable.asset_requests("createacharacter")) {
            aliases.insert(original.entry_path.to_ascii_lowercase(), wearable.entry_path);
        }
    }
    Ok((!aliases.is_empty()).then(|| archive.mapped_names(|name| {
        let path = name.replace('/', "\\").to_ascii_lowercase();
        aliases.get(&path).cloned()
    })))
}

pub(crate) fn add_catalog_items(mounts: &MountSet, db: &mut CacPartDb) -> Result<()> {
    for item in ITEMS {
        let Some(recipe) = source(mounts, item)? else { continue };
        let mut recipe = in_catalog(recipe, &db.master.schema_name, item.slot);
        if recipe.asset_requests("createacharacter").iter().any(|request| !mounts.contains_path(&request.entry_path)) {
            continue;
        }
        let component = recipe.components.pop().ok_or("missing marquee component")?;
        let model = component.models.into_iter().next().ok_or("missing marquee accessory")?;
        let material_id = model.lods.iter().flat_map(|lod| &lod.material_instances)
            .flat_map(|instance| &instance.materials).next().ok_or("missing marquee material")?.asset_id;
        let mut attributes = [u16::MAX; 43];
        for (attribute, name) in [(13, "unisex"), (26, item.name), (27, item.name)] {
            attributes[attribute] = u16::try_from(db.strings.len())?;
            db.strings.push(name.to_owned());
        }
        if !db.master.components.iter().any(|known| known.name == component.name) {
            db.master.components.push(CharacterComponent { name: component.name, models: Vec::new() });
        }
        db.insert_local_part(CacPart {
            model_id: model.asset_id,
            material_id,
            cost: 0,
            slot: item.slot,
            colourizable: 0,
            default: 0,
            default_wear_style: 1,
            layered: 0,
            logoable: 0,
            skinned: 1,
            used_in_game: 0,
            necklace_removed: 0,
            attributes,
        }, model)?;
    }
    Ok(())
}
