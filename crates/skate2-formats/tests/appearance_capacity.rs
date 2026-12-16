use skate2_formats::{
    recipe::{CharacterCustomizations, CharacterRecipe, CHARACTER_RECIPE_VERSION},
    skater_profile::{CacPartId, CacRecord, RecipeData, SkaterProfile, PROFILE_SIZE},
};

fn outfit(size: usize) -> CacRecord {
    let mut recipe = CharacterRecipe {
        version: CHARACTER_RECIPE_VERSION,
        schema_name: "createacharacter".into(),
        category: 0,
        memory_category: 0,
        clone_type: 0,
        components: Vec::new(),
        has_customizations: true,
        customizations: Some(CharacterCustomizations::default()),
        packed_size: 0,
    };
    let empty = recipe.encode().unwrap().len();
    recipe.customizations.as_mut().unwrap().morph_bits = vec![0.5_f32.to_bits(); (size-empty)/4];
    let recipe = recipe.encode().unwrap();
    assert_eq!(recipe.len(), size);
    CacRecord::new(
        RecipeData {
            recipe,
            tuning_bits: [0.5_f32.to_bits(); 2],
            hat_type: 0,
            stance: 1,
            style: 0,
            gestures: [0; 4],
            is_male: true,
        },
        CacPartId { model: 17, material: 31 },
        vec![0; 16],
    )
}

#[test]
fn large_appearance_round_trip_and_return_to_native_size() {
    let mut profile = SkaterProfile::new_empty();
    for size in [8192, 8196, 9724, 7964, 8192] {
        let record = outfit(size);
        profile.set_cac_record(&record).unwrap();
        let bytes = profile.encode().unwrap();
        assert_eq!(bytes.len(), PROFILE_SIZE);
        profile = SkaterProfile::parse(&bytes).unwrap();
        assert_eq!(profile.cac_record().unwrap(), Some(record));
    }
}
