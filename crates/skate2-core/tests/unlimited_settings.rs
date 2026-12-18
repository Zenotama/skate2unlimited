use skate2_core::ui::{options::*, pause_menu::PauseMenuInput};
#[test]
fn unlimited_pages_return_to_their_parent() {
    for in_game in [false, true] {
        for skate3_linked in [false, true] {
            for city_map_installed in [false, true] {
                let mut s = Snapshot {
                    in_game,
                    skate3_linked,
                    city_map_installed,
                    page: Page::Options,
                    ..Default::default()
                };
                assert_eq!(s.rows().last(), Some(&Row::UnlimitedSettings));
                assert_eq!(s.rows().contains(&Row::PhysicsSettings), skate3_linked);
                assert!(!s.rows().contains(&Row::CityMapSettings));
                assert!(!s.rows().contains(&Row::ThemeSettings));
                assert!(!s.rows().contains(&Row::WeatherSettings));
                s.page = Page::Unlimited;
                assert_eq!(s.title(), "Unlimited Settings");
                assert_eq!(s.rows().contains(&Row::CityMapSettings), city_map_installed);
                assert!(s.rows().contains(&Row::WeatherSettings));
                assert_eq!(s.rows().last(), Some(&Row::GoreSettings));
                assert_eq!(s.rows().first(), Some(&Row::ThemeSettings));
                s.page = Page::Video;
                assert!(!s.rows().contains(&Row::WeatherSettings));
            }
        }
        let mut p = ProfileSettings::default();
        let mut c = Controller::default();
        c.open(in_game, VideoScreen::Game, &p);
        c.acknowledge_intro();
        let up = PauseMenuInput {
            up: true,
            ..Default::default()
        };
        let select = PauseMenuInput {
            select: true,
            ..Default::default()
        };
        let back = PauseMenuInput {
            cancel: true,
            ..Default::default()
        };
        c.update(up, &mut p);
        c.update(select, &mut p);
        assert_eq!(c.snapshot().page, Page::Unlimited);
        c.update(up, &mut p);
        c.update(up, &mut p);
        c.update(select, &mut p);
        assert_eq!(c.snapshot().page, Page::Weather);
        c.update(up, &mut p);
        c.update(select, &mut p);
        assert_eq!(c.snapshot().page, Page::Hdr);
        assert_eq!(c.snapshot().title(), "HDR Calibration");
        assert_eq!(c.snapshot().rows().len(), 5);
        c.update(back, &mut p);
        assert_eq!(c.snapshot().page, Page::Weather);
        assert_eq!(
            c.snapshot().rows()[c.snapshot().selected],
            Row::HdrCalibration
        );
        c.update(back, &mut p);
        assert_eq!(c.snapshot().page, Page::Unlimited);
        c.update(back, &mut p);
        assert_eq!(c.snapshot().page, Page::Options);
        assert_eq!(
            c.snapshot().rows()[c.snapshot().selected],
            Row::UnlimitedSettings
        );
    }
}
