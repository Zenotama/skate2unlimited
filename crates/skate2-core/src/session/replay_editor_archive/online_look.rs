//! Leave the standard v1 scene playable on Rust Port and S3CE. An optional
//! inert stamp carries only model selections for peers with the same imports.
use super::{CharacterRecipe, CharacterScene, MountSet, OnlineParts, Result, admissible};
use base64::prelude::{BASE64_STANDARD, Engine as _};
use skate2_formats::recipe::customizations::TextureStamp;
use std::sync::Arc;

const PREFIX: &str = "ULLOOK1:";
const LIMIT: usize = 48 * 1024;
const CAC: &str = "createacharacter";

pub(super) fn attach(base: &mut CharacterRecipe, mut full: CharacterRecipe) {
    let Some(custom) = base.customizations.as_mut() else {
        return;
    };
    full.customizations = None;
    full.has_customizations = false;
    if admissible(&full).is_err() {
        return;
    }
    let Ok(raw) = full.encode() else { return };
    if raw.len() > LIMIT {
        return;
    }
    custom.stamps.push(TextureStamp {
        path: format!("{PREFIX}{}", BASE64_STANDARD.encode(raw)),
        model_id: 0,
        material_id: 0,
        stamp_material_id: 0,
        user_generated: true,
        key: 0,
    });
    custom.stamp_capacity = custom.stamp_capacity.max(custom.stamps.len() as u32);
}

pub(super) fn selections(base: &CharacterRecipe) -> Option<CharacterRecipe> {
    let payload = base
        .customizations
        .as_ref()?
        .stamps
        .iter()
        .filter(|s| s.user_generated)
        .find_map(|s| s.path.strip_prefix(PREFIX))?;
    if payload.len() > LIMIT * 4 / 3 {
        return None;
    }
    let full = CharacterRecipe::parse(&BASE64_STANDARD.decode(payload).ok()?).ok()?;
    admissible(&full).ok()?;
    if full.category != base.category
        || full.schema_name != base.schema_name
        || full.has_customizations
        || full.components.is_empty()
        || full.components.iter().any(|c| {
            !skate2_formats::cac_parts::SLOT_NAMES.contains(&c.name.as_str())
                || c.models.is_empty()
                || c.models.iter().any(|m| m.lods.is_empty())
        })
    {
        return None;
    }
    Some(full)
}

pub(super) fn send(
    recipe: &mut CharacterRecipe,
    category: &str,
    mounts: &MountSet,
    detail: bool,
) -> Result<(OnlineParts, Option<CharacterScene>)> {
    // Very large stacks of custom images can exceed the server limit.
    // A retry keeps the body and clothing even if thumbnails cannot fit.
    if !detail && let Some(custom) = recipe.customizations.as_mut() {
        custom.stamps.retain(|stamp| {
            !(0xe0..0xe0 + crate::custom_graphics::COUNT as u8).contains(&stamp.key)
        });
    }
    let mut original = recipe.clone();
    // First handle the special donor meshes and the stock model caps.
    let map = OnlineParts::project(recipe, category, |_| true)?;
    if category != CAC {
        return Ok((map, None));
    }
    let linked = crate::skate3::linked();
    let restored = crate::custom_graphics::portable_arenas(recipe);
    let present = |path: &str| {
        mounts
            .archives()
            .iter()
            .any(|a| a.archive().find_path(path).is_some())
            || linked.as_ref().is_some_and(|game| {
                game.mounts
                    .archives()
                    .iter()
                    .any(|a| a.archive().find_path(path).is_some())
            })
    };
    let male = recipe.customizations.as_ref().is_none_or(|c| c.is_male);
    let replaced = crate::edit_skater_character::fill_missing_parts_by(
        mounts, recipe, male, category, present,
    )
    .map_err(|e| e.to_string())?;
    admissible(recipe)?;
    let rebuilt = if replaced.is_empty() && !restored {
        None
    } else {
        let mut scene = crate::mounted_character_scene::own_character_scene_category(mounts, recipe, category)
            .map_err(|e| e.to_string())?;
        // Loading fitted pants adds an Unlimited-only liner again. A v1
        // palette may address only models actually present in the wire recipe.
        for (part, wire) in scene.components.iter_mut().zip(&recipe.components) {
            part.models.truncate(wire.models.len());
        }
        Some(scene)
    };
    if std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
        eprintln!(
            "online: outgoing look {} slots, {} portable, defaults {:?}",
            original.components.len(),
            recipe.components.len(),
            replaced
        );
    }
    // Jewelry is already described by compact per-site colour records.
    // Keep the extended look within the stock model limit even with all
    // sites occupied. The receiver resolves the hardware in its own catalog.
    if original.customizations.as_ref().is_some_and(|c| c.colours.iter().any(crate::beta_piercings::is_marker)) {
        original.components.retain(|c| c.name != "Piercings");
    }
    if detail && original.components != recipe.components {
        attach(recipe, original);
    }
    Ok((map, rebuilt))
}

pub(super) fn receive(mounts: &MountSet, recipe: &CharacterRecipe) -> Option<Arc<CharacterScene>> {
    let full = selections(recipe);
    let projected = full.is_none();
    let mut exact = full.unwrap_or_else(|| recipe.clone());
    exact.customizations = recipe.customizations.clone().map(super::shared);
    exact.has_customizations = true;
    if !exact
        .asset_requests(CAC)
        .iter()
        .all(|r| mounts.contains_path(&r.entry_path))
    {
        return None;
    }
    let count = restore_jewelry(mounts, &mut exact).unwrap_or(0);
    if projected && count == 0 { return None; }
    let scene =
        crate::mounted_character_scene::own_character_scene_category(mounts, &exact, CAC).ok()?;
    if count != 0 && std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
        eprintln!("online: restored {count} local jewelry models");
    }
    if std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
        eprintln!(
            "online: matched extended look ({} slots)",
            scene.components.len()
        );
    }
    Some(Arc::new(scene))
}

// Only local database rows can expand the four-model wire component.
// Resolve at most one item per site and preserve a legacy unmarked item.
fn restore_jewelry(mounts: &MountSet, exact: &mut CharacterRecipe) -> Option<usize> {
    use crate::beta_piercings::{is_marker, saved_models};
    let custom = exact.customizations.as_ref()?;
    if !custom.colours.iter().any(is_marker) || !crate::beta_wardrobe::installed(mounts) {
        return None;
    }
    let (db, wardrobe) = crate::beta_wardrobe::clothing_catalog(mounts).ok()?;
    let source = db.master.components.iter().find(|p| p.name == "Piercings")?;
    let gender = if custom.is_male { "male" } else { "female" };
    let models: Vec<_> = saved_models(&db, custom).filter_map(|(_, id)| {
        let part = db.find(crate::beta_piercings::SLOT, id.model, id.material)?;
        if !wardrobe.display(part)?.selectable || db.attribute(part, 15).ok()? != gender {
            return None;
        }
        crate::edit_skater_character::compose_model(&db, source, id, custom).ok()
    }).collect();
    let count = models.len();
    if count == 0 { return None; }
    if let Some(p) = exact.components.iter_mut().find(|p| p.name=="Piercings") {
        p.models.retain(|m| !models.iter().any(|item| item.asset_id == m.asset_id));
        p.models.truncate(1);
        p.models.extend(models);
    } else {
        exact.components.push(skate2_formats::recipe::CharacterComponent {
            name: "Piercings".into(), models,
        });
    }
    Some(count)
}
