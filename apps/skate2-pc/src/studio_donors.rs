//! Optional player-supplied media. Keep archives read-only and out of the build.
use skate2_formats::mount::MountedBig;
use std::path::{Path, PathBuf};

pub(crate) fn archive(root: &Path, game: u8, member: &str) -> Option<MountedBig> {
    let (env, iso) = if game == 1 {
        ("SKATE1_GAME_ROOT", "Skate1/Skate_1_English.iso")
    } else {
        ("SKATE3_DATA", "Skate3/Skate_3.iso")
    };
    let linked = if game == 3 {
        skate2_core::skate3::linked().map(|d| d.root.clone())
    } else {
        None
    };
    let sibling = |p: &Path| Some(p.parent()?.parent()?.join(iso));
    [
        std::env::var_os(env).map(PathBuf::from),
        linked,
        sibling(root),
        std::env::current_exe().ok().and_then(|p| sibling(&p)),
    ]
    .into_iter()
    .flatten()
    .find_map(|base| MountedBig::open(base.join(member), false).ok())
}

pub(crate) fn menu_banks(root: &Path, system: &mut skate2_audio::system::AudioSystem) {
    if let Some(bytes) =
        archive(root, 1, "data/audio/fe.big").and_then(|b| b.read_path("PAUSE_MENU.abk").ok())
    {
        if system.splicer.load_pause_samples(bytes.into()).is_none() {
            eprintln!("Studio: incompatible Skate 1 pause samples");
        }
    }
    if let Some(bytes) = archive(root, 3, "data/audio/audiofiles.big")
        .and_then(|b| b.read_path(r"data\audio\sk8_menu.bnk").ok())
    {
        if let Err(e) = system
            .splicer
            .load_bank(bytes.into(), skate2_audio::splicer::MENU_THREE)
        {
            eprintln!("Studio: Skate 3 menu bank {e:?}");
        }
    }
}

pub(crate) fn cue(system: &mut skate2_audio::system::AudioSystem, global: &str, key: u64) -> bool {
    use skate2_core::hud_theme::{Setting, current};
    let Some(event) = global.strip_prefix("FE_SOUND_CORE_") else {
        return false;
    };
    let i = match event {
        "NAV_UP" | "NAV_LEFT" => 0,
        "NAV_DOWN" | "NAV_RIGHT" => 1,
        "TAB" => 2,
        "A_BUTTON" | "POPUP" => 3,
        "B_BUTTON" => 4,
        "X_BUTTON" | "Y_BUTTON" => 5,
        _ if event.ends_with("_LEFT") || event.ends_with("_RIGHT") => 2,
        _ => return false,
    };
    match current().index(Setting::MenuSounds) {
        1 => system.menu_cue(key, skate2_audio::splicer::MENU_ONE, i as i32),
        2 => system.menu_cue(
            key,
            skate2_audio::splicer::MENU_THREE,
            [3, 4, 8, 21, 9, 15][i],
        ),
        3 => true,
        _ => false,
    }
}
