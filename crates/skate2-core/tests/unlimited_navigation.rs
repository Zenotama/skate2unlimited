use skate2_core::ui::{map_menu::*, pause_menu::PauseMenuInput};
#[test]
fn page_a_long_list_and_require_separate_confirmation() {
    let locations: Vec<_> = (0..9)
        .map(|key| MapLocation {
            key,
            category: MapCategory::Landmarks,
            localization_key: format!("#{key}"),
            world_position: [0.; 2],
            image: String::new(),
            icon: String::new(),
        })
        .collect();
    let mut menu = MapMenuController::default();
    menu.open();
    let select = PauseMenuInput {
        select: true,
        ..Default::default()
    };
    for _ in 0..2 {
        menu.update(select, &locations);
    }
    assert_eq!(menu.snapshot().category, MapCategory::Landmarks);
    for (right, expected) in [(true, 6), (true, 8), (false, 2), (false, 0)] {
        assert_eq!(
            menu.update(
                PauseMenuInput {
                    left: !right,
                    right,
                    ..select
                },
                &locations
            ),
            MapMenuAction::None
        );
        assert_eq!(menu.snapshot().selected, expected);
        assert!(menu.snapshot().info_location.is_none());
    }
    menu.update(select, &locations);
    assert_eq!(menu.update(select, &locations), MapMenuAction::Teleport(0));
}

#[test]
fn preview_browsing_clears_on_back_and_reopens_on_the_slot() {
    use skate2_core::ui::edit_skater::{
        EditSkaterAction as A, EditSkaterController, EditSkaterInput as Input, EditSkaterMenu as M,
        EditSkaterOption as O,
    };
    let mut c = EditSkaterController::default();
    c.open(false);
    let category = M::Outfits;
    {
        for _ in 0..2 {
            assert_eq!(c.push(category), A::EnterMenu(category));
            assert_eq!(c.options()[c.selected()], O::OutfitSlot);
            let actions = c.update(Input {
                right: true,
                ..Default::default()
            });
            assert!(actions.contains(&A::AdjustOption {
                option: O::OutfitSlot,
                forward: true
            }));
            assert!(!actions.contains(&A::ActivateOption(O::OutfitLoad)));
            c.update(Input {
                down: true,
                ..Default::default()
            });
            assert_eq!(c.options()[c.selected()], O::OutfitSave);
            let back = c.update(Input {
                back: true,
                ..Default::default()
            });
            assert_eq!(back, vec![A::ClearPreview, A::EnterMenu(M::EditSkaterMain)]);
        }
    }
}

#[test]
fn expanding_the_map_preserves_navigation_and_reopens_compact() {
    let mut menu = MapMenuController::default();
    menu.open();
    let before = menu.snapshot();
    menu.toggle_view();
    assert!(menu.snapshot().expanded);
    menu.toggle_view();
    assert_eq!(menu.snapshot(), before);
    menu.toggle_view();
    menu.close();
    menu.open();
    assert!(!menu.snapshot().expanded);
}

#[test]
#[ignore = "requires SKATE1_DATA and SKATE3_DATA"]
fn linked_city_and_port_carverton_keep_independent_map_entries() {
    use skate2_core::{skate1, skate3};
    use std::{path::PathBuf, sync::Arc};
    let source = |name| PathBuf::from(std::env::var_os(name).unwrap());
    let san_van = Arc::new(skate1::Skate1Data::open(&source("SKATE1_DATA"), None).unwrap());
    let port = Arc::new(skate3::Skate3Data::open(&source("SKATE3_DATA")).unwrap());
    let before = (skate1::linked(), skate3::linked());
    skate3::set_linked(Some(Arc::clone(&port)));
    skate1::set_linked(Some(Arc::clone(&san_van)));
    assert_eq!(skate3::linked_areas().len(), port.districts.len() + 1);
    for district in port.districts.iter().chain([&san_van.district]) {
        for spot in &district.spots {
            let (stream, _, resolved) = skate3::linked_teleport(spot.key).unwrap();
            assert_eq!(stream, district.spec.stream);
            assert_eq!(resolved.locator, spot.locator);
        }
    }
    skate1::set_linked(None);
    assert_eq!(skate3::linked_areas().len(), port.districts.len());
    assert!(skate3::linked_teleport(san_van.district.spots[0].key).is_none());
    skate3::set_linked(before.1);
    skate1::set_linked(before.0);
}
