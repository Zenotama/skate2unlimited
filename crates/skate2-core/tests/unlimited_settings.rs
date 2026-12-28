use skate2_core::ui::{graphics::Group, options::*, pause_menu::PauseMenuInput};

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
                // Physics is always listed. Without the optional game it
                // follows Mods and only exposes the base physics row.
                let rows = s.rows();
                let physics = rows.iter().position(|&r| r == Row::PhysicsSettings).unwrap();
                if skate3_linked {
                    assert_eq!(rows[physics - 1], Row::VideoSettings);
                    assert_eq!(rows.last(), Some(&Row::Mods));
                } else {
                    assert_eq!(rows[physics - 1], Row::Mods);
                    assert_eq!(physics + 1, rows.len());
                }
                for nested in [
                    Row::ThemeSettings,
                    Row::CityMapSettings,
                    Row::WeatherSettings,
                    Row::HdrCalibration,
                ] {
                    assert!(!s.rows().contains(&nested));
                }
                s.page = Page::Video;
                assert!(!s.rows().contains(&Row::WeatherSettings));
                s.page = Page::Mods;
                assert_eq!(s.title(), "Mods");
                assert_eq!(s.rows().first(), Some(&Row::ThemeSettings));
                assert_eq!(s.rows().contains(&Row::CityMapSettings), city_map_installed);
                assert_eq!(s.rows().contains(&Row::InstalledContent), !in_game);
                for &row in s.rows() {
                    assert_eq!(s.mod_enabled(row).is_some(), row != Row::InstalledContent);
                }
                assert!(s.rows().contains(&Row::HdrCalibration));
                assert!(s.rows().contains(&Row::GraphicsGroup(Group::Improvements)));
                assert!(s.rows().contains(&Row::TravelStyle));
                assert!(s.rows().contains(&Row::GoreSettings));
                for group in [
                    ModGroup::Startup, ModGroup::Skater, ModGroup::Clothing, ModGroup::Sidekick,
                    ModGroup::Sound, ModGroup::Nodes, ModGroup::Graphics,
                ] {
                    assert!(s.rows().contains(&Row::ModGroup(group)));
                    let child = Snapshot { page: Page::ModGroup(group), ..s };
                    assert!(matches!(child.rows()[0], Row::Component(_) | Row::DayCycle));
                }
            }
        }
        let mut p = ProfileSettings::default();
        let mut c = Controller::default();
        c.open(in_game, VideoScreen::Game, &p);
        c.acknowledge_intro();
        let select = PauseMenuInput {
            select: true,
            ..Default::default()
        };
        let back = PauseMenuInput {
            cancel: true,
            ..Default::default()
        };
        for (row, page) in [
            (Row::Mods, Page::Mods),
            (Row::HdrCalibration, Page::Hdr),
            (
                Row::GraphicsGroup(Group::Improvements),
                Page::GraphicsGroup(Group::Improvements),
            ),
            (Row::ThemeSettings, Page::Theme),
            (Row::CameraSettings, Page::Camera),
            (Row::TravelStyle, Page::Travel),
            (Row::GoreSettings, Page::Gore),
        ] {
            let s = c.snapshot();
            assert!(s.rows().contains(&row));
            for _ in 0..s.rows().len() {
                if c.snapshot().rows()[c.snapshot().selected] == row {
                    break;
                }
                c.update(
                    PauseMenuInput {
                        down: true,
                        ..Default::default()
                    },
                    &mut p,
                );
            }
            c.update(select, &mut p);
            assert_eq!(c.snapshot().page, page);
            if page == Page::Hdr {
                assert_eq!(c.snapshot().title(), "HDR Settings");
                assert_eq!(c.snapshot().rows().len(), 8);
            }
            if page != Page::Mods {
                c.update(back, &mut p);
                assert_eq!(c.snapshot().page, Page::Mods);
                assert_eq!(c.snapshot().rows()[c.snapshot().selected], row);
            }
        }
        c.update(back, &mut p);
        assert_eq!(c.snapshot().page, Page::Options);
        assert_eq!(
            c.snapshot().rows()[c.snapshot().selected],
            Row::Mods
        );
    }
}

// Settings are process-wide and persisted. Give the controller its own empty
// save directory even when the developer has a real save root configured.
#[test]
fn independent_graphics_switches() {
    use skate2_core::ui::{
        graphics::{self, Control, Profile},
        hdr,
    };
    let root = std::env::temp_dir().join(format!("unlimited-ui-{}", std::process::id()));
    if std::env::var_os("UNLIMITED_TEST_CHILD").is_none() {
        std::fs::create_dir(&root).unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "independent_graphics_switches"])
            .env("UNLIMITED_TEST_CHILD", "1")
            .env("SKATE2_SAVE_ROOT", &root)
            .current_dir(&root)
            .status()
            .unwrap();
        std::fs::remove_dir_all(root).unwrap();
        assert!(status.success());
        return;
    }
    assert_eq!(
        std::env::current_dir().unwrap(),
        std::path::PathBuf::from(std::env::var_os("SKATE2_SAVE_ROOT").unwrap())
    );
    let mut settings = ProfileSettings::default();
    let mut c = Controller::default();
    c.open(false, VideoScreen::Game, &settings);
    c.acknowledge_intro();
    let select = PauseMenuInput {
        select: true,
        ..Default::default()
    };
    let back = PauseMenuInput {
        cancel: true,
        ..Default::default()
    };
    let go = |c: &mut Controller, settings: &mut ProfileSettings, row| {
        for _ in 0..c.snapshot().rows().len() {
            let s = c.snapshot();
            if s.rows()[s.selected] == row {
                c.update(select, settings);
                return;
            }
            c.update(
                PauseMenuInput {
                    down: true,
                    ..Default::default()
                },
                settings,
            );
        }
        panic!("Missing {row:?}");
    };
    go(&mut c, &mut settings, Row::Mods);
    assert!(!c.snapshot().rows().contains(&Row::GraphicsSettings));
    go(
        &mut c,
        &mut settings,
        Row::GraphicsGroup(Group::Improvements),
    );
    assert!(
        c.snapshot()
            .disabled_reason(Row::Graphics(Control::Sun))
            .is_some()
    );
    go(&mut c, &mut settings, Row::Improvements);
    assert_eq!(
        c.snapshot().disabled_reason(Row::Graphics(Control::Sun)),
        None
    );
    c.update(back, &mut settings);
    Profile::selected().bind();
    assert_eq!(graphics::active().anisotropy(), 16);
    assert!(!graphics::active().linear());
    go(&mut c, &mut settings, Row::HdrCalibration);
    go(&mut c, &mut settings, Row::Hdr(hdr::Control::Output));
    assert!(!hdr::current().enabled);
    assert!(
        c.snapshot()
            .disabled_reason(Row::Graphics(Control::Hud))
            .is_some()
    );
    c.update(back, &mut settings);
    go(&mut c, &mut settings, Row::ModGroup(ModGroup::Graphics));
    go(&mut c, &mut settings, Row::DayCycle);
    assert!(c.snapshot().clock.dynamic());
    assert!(c.snapshot().disabled_reason(Row::PostFx).is_some());
    go(&mut c, &mut settings, Row::GraphicsSettings);
    assert_eq!(c.snapshot().rows()[0], Row::GraphicsPreset);
    c.update(
        PauseMenuInput {
            right: true,
            ..Default::default()
        },
        &mut settings,
    );
    assert!(c.snapshot().preview_preset.is_some());
    c.update(select, &mut settings);
    Profile::selected().bind();
    assert_eq!(graphics::active().probe_size(), 0);
    assert!(graphics::active().linear());
    assert_eq!(graphics::active().anisotropy(), 16);
    assert!(!hdr::current().enabled);
    c.update(back, &mut settings);
    go(&mut c, &mut settings, Row::WeatherSettings);
    c.update(back, &mut settings);
    assert_eq!(
        c.snapshot().rows()[c.snapshot().selected],
        Row::WeatherSettings
    );
    go(&mut c, &mut settings, Row::DayCycle);
    assert!(c.snapshot().disabled_reason(Row::WeatherSettings).is_some());
    c.update(back, &mut settings);
    assert_eq!(c.snapshot().disabled_reason(Row::PostFx), None);
    go(
        &mut c,
        &mut settings,
        Row::GraphicsGroup(Group::Improvements),
    );
    go(&mut c, &mut settings, Row::Improvements);
    Profile::selected().bind();
    assert_eq!(graphics::active().anisotropy(), 1);
    assert!(!graphics::active().linear());
    assert!(graphics::current().linear());
}

#[test]
fn postfx_master_precedes_and_gates_every_child() {
    let mut s = Snapshot {
        page: Page::PostFx,
        ..Default::default()
    };
    s.clock = Default::default();
    s.values.postfx = false;
    assert_eq!(s.rows()[0], Row::PostFx);
    for &row in &s.rows()[1..] {
        let Row::LightingPage(section) = row else {
            panic!("not a lighting group")
        };
        assert!(s.disabled_reason(row).is_some());
        let inner = Snapshot {
            page: Page::Lighting(section),
            ..s
        };
        for &control in inner.rows() {
            assert!(inner.disabled_reason(control).is_some());
        }
    }
}
#[test]
fn travel_camera_has_independent_rows() {
    use skate2_core::ui::components::Component::*;
    let page = Snapshot {
        page: Page::Travel,
        ..Default::default()
    };
    assert_eq!(
        page.rows(),
        &[Row::Component(Travel), Row::Component(MapFlight), Row::Travel(0),
          Row::Component(TimeFlight), Row::Travel(1), Row::Component(LoadingCover), Row::Travel(2)]
    );
    assert_eq!(Row::TravelStyle.kind(), "option");
}

#[test]
fn theme_visibility_and_scale_follow_menu_style() {
    use skate2_core::hud_theme::{Setting, current};
    if let Ok(style) = std::env::var("UNLIMITED_TEST_MENU_STYLE") {
        let prefs = current();
        let studio = style == "studio";
        assert_eq!(prefs.menus(), studio);
        assert_eq!(prefs.right(), studio);
        assert!((prefs.window(200., 100., 300., 400.)-255.).abs()<0.001);
        assert!((prefs.hud_scale()-1.1).abs()<0.001);
        assert_eq!(prefs.transition(), 5);
        assert!((prefs.scale() - 1.2).abs() < 1e-6);
        assert_eq!(prefs.opacity(), 0.5);
        assert_eq!(prefs.label(Setting::Symbols), "Original");
        assert_eq!(prefs.label(Setting::MinimapStyle), if studio { "Compass" } else { "Square" });
        assert_eq!(prefs.label(Setting::CompassStyle), if studio { "Thin" } else { "Standard" });
        assert_eq!(prefs.studio_sidekick(), studio);
        if studio {
            assert_eq!(prefs.clock_hour(0), (12, Some("AM")));
            assert_eq!(prefs.clock_hour(11), (11, Some("AM")));
            assert_eq!(prefs.clock_hour(12), (12, Some("PM")));
            assert_eq!(prefs.clock_hour(23), (11, Some("PM")));
            assert_eq!(prefs.clock_hour(24), (12, Some("AM")));
        } else {
            assert_eq!(prefs.clock_hour(0), (0, None));
            assert_eq!(prefs.clock_hour(23), (23, None));
        }
        assert_eq!(prefs.label(Setting::SongOrder), if studio { "Song - Artist" } else { "Artist - Song" });
        assert_eq!(prefs.label(Setting::MapIcons), if studio { "Original" } else { "Studio" });
        for in_game in [false, true] {
            let theme = Snapshot {
                page: Page::Theme,
                hud_theme: prefs,
                in_game,
                ..Default::default()
            };
            assert!(theme.rows().contains(&Row::Theme(Setting::Scale)));
            let mut visible = theme.rows().to_vec();
            for &row in theme.rows() {
                if let Row::ThemeSection(section) = row {
                    let submenu = Snapshot { page: Page::ThemeSection(section), ..theme };
                    visible.extend_from_slice(submenu.rows());
                }
            }
            assert_eq!(prefs.label(Setting::OwnedStyle), "Skate 1");
            assert_eq!(prefs.label(Setting::KilledStyle), "Skate 3");
            assert_eq!(prefs.label(Setting::NewMap), "On");
            for key in [
                Setting::SongOrder, Setting::Sidekick, Setting::ClockFormat,
                Setting::RoundFade, Setting::OwnedStyle, Setting::KilledStyle,
                Setting::NewMap,
            ] {
                assert_eq!(visible.iter().filter(|&&row| row == Row::Theme(key)).count(), 1);
            }
            assert_eq!(theme.rows().contains(&Row::Hud), in_game);
            for key in [
                Setting::Anchor,
                Setting::Windows,
                Setting::WindowWidth,
                Setting::TrickStyle,
                Setting::HudScale,
                Setting::Opacity,
                Setting::Type,
                Setting::Backdrop,
                Setting::Palette,
                Setting::Symbols,
                Setting::MapIcons,
                Setting::MinimapStyle,
                Setting::CompassStyle,
            ] {
                assert_eq!(visible.contains(&Row::Theme(key)), studio, "{key:?}");
            }
            assert!(!visible.contains(&Row::Theme(Setting::TimerPosition)));
            if studio {
                assert!(visible.contains(&Row::HudEditor));
            }
        }
        return;
    }
    let root = std::env::temp_dir().join(format!("unlimited-theme-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    for (name, value) in [
        ("round", "static"),
        ("atlas", "on"),
        ("owned", "skate1"),
        ("killed", "skate3"),
        ("anchor", "right"),
        ("windows", "custom"),
        ("width", "85"),
        ("hud-size", "110"),
        ("scale", "120"),
        ("opacity", "50"),
        ("symbols", "original"),
    ] {
        std::fs::write(root.join(format!("skate2-menu-{name}.txt")), value).unwrap();
    }
    for style in ["original", "studio"] {
        std::fs::write(root.join("skate2-menu-menus.txt"), style).unwrap();
        if style == "studio" {
            std::fs::write(root.join("skate2-menu-compass.txt"), "thin").unwrap();
            std::fs::write(root.join("skate2-menu-clock-format.txt"), "12").unwrap();
            std::fs::write(root.join("skate2-menu-sidekick.txt"), "studio").unwrap();
            std::fs::write(root.join("skate2-menu-song-order.txt"), "song").unwrap();
            std::fs::write(root.join("skate2-menu-minimap.txt"), "compass").unwrap();
            std::fs::write(root.join("skate2-menu-map-icons.txt"), "original").unwrap();
        }
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "theme_visibility_and_scale_follow_menu_style"])
            .env("UNLIMITED_TEST_MENU_STYLE", style)
            .env("SKATE2_SAVE_ROOT", &root)
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(status.success());
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn studio_radar_and_camera_defaults() {
    use skate2_core::hud_theme::{Preferences, Setting};
    let prefs = Preferences::default();
    let mut menu = Snapshot { page: Page::Theme, hud_theme: prefs, ..Default::default() };
    assert_eq!(prefs.window(196.,196.,288.,450.),prefs.window(445.,196.,288.,450.));
    assert!(menu.rows().contains(&Row::ThemeSection(ThemeSection::Menus)));
    menu.page = Page::ThemeSection(ThemeSection::Menus);
    assert!(menu.rows().contains(&Row::Theme(Setting::Windows)));
    assert!(!menu.rows().contains(&Row::Theme(Setting::WindowWidth)));
    assert!(menu.rows().contains(&Row::Theme(Setting::Case)));
    menu.page = Page::ThemeSection(ThemeSection::Navigation);
    assert!(menu.rows().contains(&Row::Theme(Setting::Location)));
    assert!(!menu.rows().contains(&Row::Theme(Setting::CompassStyle)));
    menu.page = Page::Camera;
    assert_eq!(menu.rows()[0], Row::Component(skate2_core::ui::components::Component::Camera));
    assert_eq!(&menu.rows()[1..], &[Setting::AutoCenter, Setting::LookOnly, Setting::IdleView,
        Setting::IdleDelay].map(Row::Theme));
    menu.page = Page::ModGroup(ModGroup::Sidekick);
    assert!(menu.rows().contains(&Row::Theme(Setting::PhoneZoom)));
    assert_eq!(prefs.label(Setting::AutoCenter), "On");
    assert_eq!(prefs.label(Setting::PhoneZoom), "Off");
    assert_eq!(prefs.label(Setting::IdleView), "Off");
}

#[test]
fn custom_music_blocks_game_sources_and_restores_playlist() {
    use skate2_core::ui::music_player::{self, AptState, Manager, ProfileMusicPlayer};
    let root = std::env::temp_dir().join(format!("music-source-{}", std::process::id()));
    if std::env::var_os("UNLIMITED_MUSIC_TEST_CHILD").is_none() {
        std::fs::create_dir(&root).unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "custom_music_blocks_game_sources_and_restores_playlist",
            ])
            .env("UNLIMITED_MUSIC_TEST_CHILD", "1")
            .env("SKATE2_SAVE_ROOT", &root)
            .current_dir(&root)
            .status()
            .unwrap();
        std::fs::remove_dir_all(root).unwrap();
        assert!(status.success());
        return;
    }
    assert_eq!(
        std::env::current_dir().unwrap(),
        std::path::PathBuf::from(std::env::var_os("SKATE2_SAVE_ROOT").unwrap())
    );
    let mut player = music_player::Controller::default();
    let mut manager = Manager::new(ProfileMusicPlayer::reset(&[12, 25]), vec![12, 25]);
    let mut settings = ProfileSettings::default();
    player.open_sources(&mut manager, &settings);
    player.loaded(&mut manager);
    player.acknowledge_intro();
    let down = PauseMenuInput {
        down: true,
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
    let mut press = |p: &mut music_player::Controller, input| {
        assert!(!p.update(input, &mut manager, &mut settings).unwrap());
    };
    assert_eq!(player.snapshot().source, Some(0));
    press(&mut player, select);
    assert_eq!(player.snapshot().state, AptState::Ambient);
    player.return_to_sources();
    press(&mut player, down);
    press(&mut player, select);
    assert_eq!(player.snapshot().state, AptState::Player);
    player.return_to_sources();
    for input in [down, select, select, back, down, select] {
        press(&mut player, input);
    }
    assert!(skate2_core::phone_music::custom());
    assert_eq!(player.snapshot().source, Some(0));
    for input in [down, down, select, select] {
        press(&mut player, input);
    }
    assert!(!skate2_core::phone_music::custom());
    assert_eq!(player.snapshot().source, Some(1));
    assert_eq!(player.snapshot().state, AptState::Player);
}

#[test]
fn studio_saved_anchors_and_panel_widths() {
    use skate2_core::hud_theme::current;
    if let Ok(expected) = std::env::var("UNLIMITED_TEST_MENU_SLOT") {
        let prefs = current();
        let index = expected.parse::<usize>().unwrap();
        assert_eq!(prefs.menu_slot(), index);
        assert_eq!(prefs.right(), index % 3 == 2);
        let sizes = [(320., 320.), (480., 480.), (240., 240.), (320., 320.), (240., 450.)];
        let (small, large) = sizes[index % sizes.len()];
        assert_eq!(prefs.window(222., 240., 320., 480.), small);
        assert_eq!(prefs.window(450., 240., 320., 480.), large);
        return;
    }
    let root = std::env::temp_dir().join(format!("studio-slots-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let modes = ["off", "max", "min", "custom", "fit"];
    for (index, anchor) in ["tl", "tc", "tr", "left", "center", "right", "bl", "bc", "br"]
        .iter().enumerate()
    {
        std::fs::write(root.join("skate2-menu-anchor.txt"), anchor).unwrap();
        std::fs::write(root.join("skate2-menu-windows.txt"), modes[index % modes.len()]).unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "studio_saved_anchors_and_panel_widths"])
            .env("UNLIMITED_TEST_MENU_SLOT", index.to_string())
            .env("SKATE2_SAVE_ROOT", &root)
            .current_dir(&root)
            .status().unwrap();
        assert!(status.success());
    }
    std::fs::remove_dir_all(root).unwrap();
}
