//! Optional player-supplied media. Keep archives read-only and out of the build.
use skate2_formats::mount::MountedBig;
use std::path::{Path, PathBuf};

fn roots(root: &Path, game: u8) -> impl Iterator<Item = PathBuf> {
    let (env, iso) = if game == 1 {
        ("SKATE1_GAME_ROOT", "Skate1/Skate_1_English.iso")
    } else {
        ("SKATE3_DATA", "Skate3/Skate_3.iso")
    };
    let linked = if game == 3 {
        skate2_core::skate3::linked().map(|d| d.root.clone())
    } else {
        skate2_core::skate1_import::source()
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
}

pub(crate) fn archive(root: &Path, game: u8, member: &str) -> Option<MountedBig> {
    roots(root, game).find_map(|base| MountedBig::open(base.join(member), false).ok())
}

pub(crate) fn loose(root: &Path, game: u8, member: &str) -> Option<Vec<u8>> {
    roots(root, game).find_map(|base| skate2_formats::host_path::read(&base.join(member)).ok())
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
        } else if let Some(cues) = three_cues(root) {
            eprintln!("Studio: {} Skate 3 core menu cues", cues.len());
            let _ = THREE.set(cues);
        }
    }
}

pub(crate) fn cue(system: &mut skate2_audio::system::AudioSystem, global: &str, key: u64) -> bool {
    use skate2_core::hud_theme::{Setting, current};
    let Some(event) = global.strip_prefix("FE_SOUND_CORE_") else {
        return false;
    };
    match current().index(Setting::MenuSounds) {
        1 => {
            // Auditioned PAUSE_MENU slots. Keep camera, phone and mission cues
            // out of ordinary navigation. This bank has no named FE collection.
            let slot = match event {
                "NAV_UP" | "NAV_DOWN" | "NAV_LEFT" | "NAV_RIGHT" => 0,
                "TAB" => 1,
                "A_BUTTON" => 2,
                "B_BUTTON" => 3,
                "X_BUTTON" => 4,
                "Y_BUTTON" => 5,
                "POPUP" => 6,
                _ if event.ends_with("_LEFT") || event.ends_with("_RIGHT") => 0,
                _ => return false,
            };
            system.menu_cue(key, skate2_audio::splicer::MENU_ONE, slot, None)
        }
        2 => {
            let Some(&(index, gain)) = THREE.get().and_then(|table| table.get(global)) else {
                return false;
            };
            system.menu_cue(key, skate2_audio::splicer::MENU_THREE, index, Some(gain))
        }
        3 => true,
        _ => false,
    }
}

type Cues = std::collections::HashMap<String, (i32, f32)>;
static THREE: std::sync::OnceLock<Cues> = std::sync::OnceLock::new();

// Same FE layout as game_audio::fe_sounds, but read the linked game's
// definitions. Its menu references begin *after* the individual splices.
fn three_cues(root: &Path) -> Option<Cues> {
    use skate2_core::challenge::attrib_db::AttribDb;
    use skate2_formats::mount::MountSet;
    const FE: u64 = 0x5831_CB95_F3E9_0598;
    let standalone;
    let linked = skate2_core::skate3::linked();
    let db = if let Some(data) = &linked {
        data.db.as_ref()
    } else {
        let mut mounts = MountSet::new();
        mounts.push(archive(root, 3, "data/big/db.big")?);
        mounts.join_skater_database().ok()?;
        standalone = AttribDb::load(&mounts, &[r"data\db\skater.vlt"]).ok()?;
        &standalone
    };
    Some(
        db.leaf_collections(FE)
            .into_iter()
            .filter_map(|id| {
                let name = db.layout_text(FE, id, 0)?;
                let gain = f32::from_bits(db.layout_word(FE, id, 1));
                let index = db.layout_word(FE, id, 2) as i32;
                (index > 0 && gain.is_finite() && name.starts_with("core_")).then(|| {
                    (
                        format!("FE_SOUND_{}", name.to_ascii_uppercase()),
                        (index, gain),
                    )
                })
            })
            .collect(),
    )
}
