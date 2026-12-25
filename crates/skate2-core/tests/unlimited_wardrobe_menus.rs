use skate2_core::stilwater::pack;
use skate2_core::ui::edit_skater::{
    EditSkaterController as Editor, EditSkaterInput as Input, EditSkaterMenu as M,
    EditSkaterOption as O,
};

fn choose(editor: &mut Editor, option: O) {
    assert!(
        editor.options().contains(&option),
        "{option:?} missing in {:?}",
        editor.menu()
    );
    for _ in 0..editor.options().len() {
        if editor.selected_option() == Some(option) {
            editor.update(Input {
                select: true,
                ..Default::default()
            });
            return;
        }
        editor.update(Input {
            down: true,
            ..Default::default()
        });
    }
    panic!("could not reach {option:?}");
}

fn back(editor: &mut Editor) {
    editor.update(Input {
        back: true,
        ..Default::default()
    });
}

#[test]
fn imported_sources_follow_parents_through_back_and_reentry() {
    if std::env::var_os("SKATE2_STILWATER").is_none() {
        return;
    }
    if pack().expect("local conversion").wear.len() < 20 {
        return;
    }
    let mut editor = Editor::default();
    editor.open(false);
    editor.skate2_beta_merchandise = true;
    editor.skate3_merchandise = true;
    choose(&mut editor, O::SlappysMerch);
    assert_eq!(editor.menu(), M::MerchandisePools);
    assert_eq!(
        editor.options(),
        &[
            O::Skate2Merchandise,
            O::Skate2BetaMerchandise,
            O::Skate3Merchandise,
            O::SaintsRow1,
            O::SaintsRow2,
        ]
    );
    choose(&mut editor, O::SaintsRow1);
    assert_eq!(editor.options(), &[O::RowWear0, O::RowWear1]);
    back(&mut editor);
    choose(&mut editor, O::SaintsRow2);
    assert_eq!(editor.options(), &[O::Belts]);
    choose(&mut editor, O::Belts);
    assert_eq!(editor.options(), &[O::RowWear19]);
    back(&mut editor);
    back(&mut editor);
    choose(&mut editor, O::Skate2Merchandise);
    assert_eq!(editor.options(), M::Slappys.initial_options());
    back(&mut editor);
    back(&mut editor);
    choose(&mut editor, O::Clothes);
    assert_eq!(editor.options(), M::Slappys.initial_options());
    choose(&mut editor, O::Accessories);
    choose(&mut editor, O::Belts);
    assert_eq!(editor.menu(), M::BeltSources);
    choose(&mut editor, O::SaintsRow2);
    assert_eq!(editor.options(), &[O::RowWear19]);
    back(&mut editor);
    choose(&mut editor, O::Skate2Hair);
    assert_eq!(editor.options(), M::Belts.initial_options());

    editor.push(M::EditSkaterMain);
    choose(&mut editor, O::BackAlleyPete);
    editor.set_options(vec![O::Piercings, O::Hair, O::FacialHair]);
    choose(&mut editor, O::Piercings);
    for source in [O::SaintsRow1, O::SaintsRow2, O::Skate2Hair] {
        assert_eq!(editor.menu(), M::PiercingSources);
        choose(&mut editor, source);
        for region in [
            O::PiercingEars,
            O::PiercingEyebrows,
            O::PiercingNose,
            O::PiercingMouth,
        ] {
            choose(&mut editor, region);
            let original = editor.menu().initial_options();
            assert!(!editor.options().is_empty());
            if source == O::Skate2Hair {
                assert_eq!(editor.options(), original);
            } else {
                assert!(editor.options().iter().all(|o| !original.contains(o)));
            }
            back(&mut editor);
        }
        back(&mut editor);
    }
    back(&mut editor);
    for (category, menu) in [(O::Hair, M::Hair), (O::FacialHair, M::FacialHair)] {
        choose(&mut editor, category);
        for source in [O::SaintsRow2, O::SaintsRow1, O::Skate2Hair] {
            assert_eq!(editor.menu(), M::HairPools);
            choose(&mut editor, source);
            assert_eq!(editor.menu(), menu);
            assert_eq!(
                editor.options().contains(&O::HairLength),
                menu == M::Hair && source != O::Skate2Hair
            );
            back(&mut editor);
        }
        back(&mut editor);
    }
}
