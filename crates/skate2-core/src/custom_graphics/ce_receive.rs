//! Read CE's equipped materials, never a path from the network. The v1
//! recipe supplies the skinned base and S3LOOK1 identifies each override.
use super::{Image, blocks, ce_profile, replace_texture};
use crate::character::CharacterScene;
use base64::prelude::{BASE64_STANDARD, Engine as _};
use skate2_formats::{material::LinearTextureLevel, recipe::CharacterRecipe};
use skate2_net::{ce_items, codec::Reader};
use std::sync::Arc;
mod mesh;
mod surface;

pub(crate) type Item = (u64, Arc<[u8]>);

#[derive(Debug, PartialEq)]
pub(crate) struct Selection {
    slot: String,
    model: u64,
    key: u64,
}

fn profile(text: &str) -> Option<Vec<Selection>> {
    let bytes = BASE64_STANDARD
        .decode(text.strip_prefix("S3LOOK1:")?)
        .ok()?;
    let rest = bytes.strip_prefix(b"S3\x01\x02")?;
    let (len, body) = rest.split_at_checked(2)?;
    if usize::from(u16::from_be_bytes(len.try_into().ok()?)) != body.len() {
        return None;
    }
    let body = std::str::from_utf8(body).ok()?;
    let mut result = Vec::new();
    for line in body.lines() {
        let mut f = line.split('\t');
        if f.next() != Some("select") {
            continue;
        }
        let slot = f.next()?;
        let hex = |s: &str| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok();
        let model = hex(f.next()?)?;
        let key = hex(f.next()?)?;
        let key = if model >> 48 == 0xce5e { model } else { key };
        if f.next().is_some()
            || !matches!(key >> 48, 0xce5c | 0xce5e)
            || !matches!(
                slot,
                "SkateBoard"
                    | "SkateWheel"
                    | "SkateTruck"
                    | "Feet"
                    | "Hat"
                    | "Pants"
                    | "OuterTorso"
                    | "InnerTorso"
                    | "Sock"
                    | "Glasses"
                    | "Belt"
                    | "WristItem"
                    | "Equipment" | "Accessory" | "Piercings" | "Jewellery" | "Misc"
            )
        {
            continue;
        }
        if !result.iter().any(|s: &Selection| s.slot == slot) {
            result.push(Selection {
                slot: slot.to_owned(),
                model,
                key,
            });
        }
    }
    Some(result)
}

pub(crate) fn selections(recipe: &CharacterRecipe) -> Vec<Selection> {
    recipe
        .customizations
        .as_ref()
        .and_then(|c| c.stamps.iter().find_map(|s| profile(&s.path)))
        .unwrap_or_default()
}

pub(crate) fn keys(data: &[u8]) -> Vec<u64> {
    if skate2_net::clients::Family::from_look(data) != Some(skate2_net::clients::Family::Community)
    {
        return Vec::new();
    }
    let Some((_, recipe, _)) = ce_profile::local_recipe(data) else {
        return Vec::new();
    };
    selections(&recipe).into_iter().map(|s| s.key).collect()
}

fn header<'a>(bytes: &'a [u8], pick: &Selection) -> Option<(u64, u64, u16, f32, Reader<'a>)> {
    ce_items::check_item(bytes).ok()?;
    let mut r = Reader::new(bytes);
    r.raw(6).ok()?;
    let flags = r.u16().ok()?;
    for field in 0..5 {
        let n = usize::from(r.u8().ok()?);
        let value = r.raw(n).ok()?;
        if field == 3 && !value.is_empty() && value != pick.slot.as_bytes() {
            return None;
        }
    }
    let model = r.u64().ok()?;
    if (pick.key >> 48 == 0xce5e) != (flags & 8 != 0) || (flags & 8 == 0 && model != pick.model) {
        return None;
    }
    let material = r.u64().ok()?;
    r.u64().ok()?; // base-under material
    let strength=r.f32().ok()?;
    Some((model,material,flags,strength,r))
}

// CE may retain the custom material and diffuse IDs in its v1
// recipe even when the companion text has a retail fallback.
// Resolve a real local model before fill_missing_parts can drop
// an optional slot such as Hat. Never use a peer-supplied path.
pub(crate) fn restore(
    mounts: &skate2_formats::mount::MountSet,
    recipe: &mut CharacterRecipe,
    selected: &[Selection],
    items: &[Item],
) -> bool {
    use skate2_formats::{
        cac_parts::{CacPartDb, DATABASE_PATH, SLOT_NAMES},
        skater_profile::CacPartId,
    };
    let Some(custom) = recipe.customizations.as_ref() else {
        return false;
    };
    if selected.is_empty() {
        return false;
    }
    let game = crate::skate3::linked();
    let mut native: Option<Option<CacPartDb>> = None;
    let mut changed = false;
    for pick in selected {
        let Some(slot) = SLOT_NAMES.iter().position(|name| *name == pick.slot) else {
            continue;
        };
        let Some((_, bytes)) = items.iter().find(|(key, _)| *key == pick.key) else {
            continue;
        };
        let Some((base_id, material, _, _, _)) = header(bytes, pick) else {
            continue;
        };
        let resolve = |db: &CacPartDb| {
            let base = db
                .find(slot as u8, base_id, material)
                .or_else(|| db.parts_in_slot(slot as u8).find(|p| p.model_id == base_id))?;
            let master = db.master.components.iter().find(|p| p.name == pick.slot)?;
            let id = CacPartId {
                model: base.model_id,
                material: base.material_id,
            };
            crate::edit_skater_character::compose_model(db, master, id, custom).ok()
        };
        let model = game
            .as_ref()
            .and_then(|g| g.clothing.as_deref())
            .and_then(resolve)
            .or_else(|| {
                let db = native.get_or_insert_with(|| {
                    CacPartDb::parse(&mounts.read_path(DATABASE_PATH).ok()?).ok()
                });
                resolve(db.as_ref()?)
            });
        if let Some(model) = model {
            if std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
                eprintln!(
                    "online: CE restored {} model {:016x}",
                    pick.slot, model.asset_id
                );
            }
            if let Some(part) = recipe.components.iter_mut().find(|c| c.name == pick.slot) {
                if let Some(worn) = part.models.iter_mut().find(|m| m.asset_id == base_id) {
                    *worn = model;
                } else {
                    part.models = vec![model];
                }
            } else {
                recipe
                    .components
                    .push(skate2_formats::recipe::CharacterComponent {
                        name: pick.slot.clone(),
                        models: vec![model],
                    });
            }
            changed = true;
        }
    }
    if changed {
        recipe
            .components
            .sort_by_key(|c| skate2_formats::hash::rw_hash32_string(&c.name));
    }
    changed
}

pub(crate) fn apply(
    mounts: &skate2_formats::mount::MountSet,
    recipe: &CharacterRecipe,
    scene: &mut CharacterScene,
    selected: &[Selection],
    items: &[Item],
) {
    // Bound decoded resident planes separately from the compressed transfer budget.
    let mut pixels = 16 * 1024 * 1024;
    for pick in selected {
        let Some((_, data)) = items.iter().find(|(key, _)| *key == pick.key) else {
            continue;
        };
        let Some((base, _, flags, strength, mut reader)) = header(data, pick) else {
            continue;
        };
        let Some(surface) = surface::read(&mut reader, flags, &mut pixels) else {
            continue;
        };
        let Ok(count) = reader.u8() else {
            continue;
        };
        let Some([primary,skin])=mesh::read_layers(&mut reader,count) else { continue; };
        let mut private=None;
        let mut motion=None;
        if let Some(primary)=primary {
            if !mesh::install(scene,&pick.slot,base,&primary) {
                if surface.image.is_none() {continue;}
                private=mesh::attach(scene,&pick.slot,pick.key,&primary);
                if private.is_none(){continue;}
            }
            motion=primary.motion(flags & 1 != 0,strength);
            if std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
                eprintln!("online: CE mesh {} {} vertices {} joints prop={} motion={motion:?}",
                    pick.slot,primary.points.len(),primary.names.len(),private.is_some());
            }
        }
        if let Some(layer)=skin {
            let applied=mesh::skin(mounts,recipe,scene,&pick.slot,&layer);
            if std::env::var_os("SKATE2_TRACE_ONLINE").is_some(){
                eprintln!("online: CE skin {} applied={applied}",pick.slot);
            }
        }
        let Some(part) = scene.components.iter().find(|c| c.name == pick.slot) else {
            continue;
        };
        let ids = |part: &crate::character::CharacterComponentAsset| {
            part.models
                .iter()
                .flat_map(|m| &m.lods)
                .filter_map(|l| l.material_instances.first())
                .flat_map(|i| &i.materials)
                .flat_map(|m| &m.shader_parameters)
                .filter(|p| p.channel_name == "diffuse")
                .map(|p| p.asset_id)
                .collect::<Vec<_>>()
        };
        let mut diffuse = private.map_or_else(||ids(part),|id|vec![id]);
        for other in scene.components.iter().filter(|c| c.name != pick.slot) {
            let shared = ids(other);
            diffuse.retain(|id| !shared.contains(id));
        }
        let mut count = 0;
        for asset in &mut scene.textures {
            if diffuse.contains(&asset.source_asset_id) || diffuse.contains(&asset.loaded_asset_id)
            {
                if let Some(image) = &surface.image {
                    replace_texture(&mut asset.texture, image.clone());
                }
                asset.ce_motion=motion;
                asset.ce_maps = surface.maps(&asset.texture, pick.key);
                asset.animation = None;
                count += 1;
            }
        }
        if std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
            eprintln!(
                "online: CE applied {} {:016x} roles={:06b} to {count} maps",
                pick.slot, pick.key, surface.roles
            );
        }
    }
}
