//! Compare both sizes of the imported mesh with the native Skate 3 driver.
//! No player profile, wardrobe pack or locally generated geometry is required.
use skate2_core::{
    edit_skater_character::compose_recipe, mounted_character_scene::own_character_scene_category,
    skate3,
};
use skate2_formats::{
    cac_parts::{CacPartDb, DATABASE_PATH},
    mount::{MountSet, MountedBig, SKATE2_ARCHIVES},
    recipe::CharacterCustomizations,
    skater_profile::CacPartId,
};
use std::{path::PathBuf, sync::Arc};

#[test]
#[ignore = "requires Skate 2 and Skate 3 game data"]
fn linked_tops_use_authored_thin_deltas_only_below_neutral() {
    let root = PathBuf::from(std::env::var_os("SKATE2_GAME_ROOT").unwrap());
    let linked = PathBuf::from(std::env::var_os("SKATE3_DATA").unwrap());
    let mut mounts = MountSet::new();
    for spec in SKATE2_ARCHIVES {
        mounts.push(MountedBig::open(spec.path_under(&root), spec.use_external_header).unwrap());
    }
    let db = CacPartDb::parse(&mounts.read_path(DATABASE_PATH).unwrap()).unwrap();
    let data = Arc::new(skate3::Skate3Data::open(&linked).unwrap());
    let db = data.clothing_for(&db).unwrap();
    for archive in data.world_archives().unwrap() {
        mounts.push_dlc(archive);
    }
    skate3::set_linked(Some(data));
    let part = |slot, model| {
        let p = db
            .parts_in_slot(slot)
            .find(|p| p.model_id == model)
            .unwrap();
        CacPartId {
            model,
            material: p.material_id,
        }
    };
    // Closed track jacket, open flannel, sweatshirt.
    for model in [
        0xc784_db8a_8b4a_2feb,
        0xfba4_7964_e4af_e292,
        0xe578_7203_4703_ff47,
    ] {
        let sample = |s3: bool, size: f32, second: f32| {
            let mut parts = [CacPartId::invalid(); 26];
            parts[23] = part(23, model);
            if s3 {
                parts[3] = part(3, 0xf2fd_b9aa_8ec6_271c);
            }
            let mut morph_bits = vec![0; 21];
            morph_bits[0] = size.to_bits();
            morph_bits[1] = second.to_bits();
            let custom = CharacterCustomizations {
                is_male: false,
                colours: vec![],
                colour_capacity: 0,
                stamps: vec![],
                stamp_capacity: 0,
                embedded: vec![],
                embedded_capacity: 0,
                morph_bits,
            };
            let recipe = compose_recipe(&db, &parts, custom).unwrap();
            let scene = own_character_scene_category(&mounts, &recipe, "createacharacter").unwrap();
            let top = scene
                .components
                .iter()
                .find(|c| c.name == "OuterTorso")
                .unwrap();
            top.models
                .last()
                .unwrap()
                .lods
                .iter()
                .map(|lod| {
                    let vertices: Vec<_> = lod
                        .arena
                        .meshes
                        .iter()
                        .flat_map(|m| m.geometry.positions.iter().copied())
                        .collect();
                    assert!(
                        !vertices.is_empty() && vertices.iter().flatten().all(|x| x.is_finite())
                    );
                    (lod.level, vertices)
                })
                .collect::<Vec<_>>()
        };
        for size in [0., 0.075, 0.15, 0.5] {
            let imported = sample(false, size, 0.3);
            let expected = sample(true, size, (0.15 - size).max(0.));
            let without = sample(true, size, 0.);
            assert_eq!(imported.len(), 2);
            assert!(imported == expected, "wrong driver for {model:x} at {size}");
            for ((level, actual), (_, base)) in imported.iter().zip(&without) {
                assert_eq!(actual.len(), base.len());
                assert_eq!(actual != base, size < 0.15, "{model:x} LOD {level}");
            }
        }
    }
    skate3::set_linked(None);
}
