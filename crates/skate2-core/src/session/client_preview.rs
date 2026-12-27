//! Temporary peer views of the equipped record. Build the portable recipe
//! without opening a socket. Never replace the editor character or save.
use super::*;
use crate::custom_graphics::{
    ce_profile,
    outfit_preview::{SourceRef, View},
};
use skate2_formats::{cac_parts::SLOT_NAMES, skater_profile::CacPartId};

type Work = std::thread::JoinHandle<Option<(SourceRef, [Worn; 3], [bool; 3])>>;
#[derive(Default)]
pub(crate) struct Preview {
    source: Option<SourceRef>,
    pending: Option<Work>,
    variants: Option<([Worn; 3], [bool; 3])>,
    target: usize,
    item: isize,
    status: &'static str,
    pub(crate) character: Option<EditSkaterCharacter>,
}
impl Preview {
    // The default room view crops the lower legs. Use the same shots as the
    // wardrobe pages, without pushing those pages or changing a worn item.
    pub(crate) fn focus(&self) -> Option<EditSkaterOption> {
        let label = self.source.as_ref()?.item_label(self.item)?;
        use EditSkaterOption as O;
        match label {
            "Pants" => Some(O::Legs),
            "Shoes" | "Socks" => Some(O::Shoes),
            "Deck" | "Trucks" | "Wheels" => Some(O::Boards),
            "Hair" => Some(O::Hair),
            "Hat" => Some(O::Hats),
            name if name.starts_with("Deck art ") => Some(O::Boards),
            name if name.starts_with("Hat art ") => Some(O::Hats),
            name if name.starts_with("Leg tattoo ") => Some(O::Legs),
            _ => None,
        }
    }

    pub(crate) fn view(&self) -> (View, &'static str) {
        (
            View::new(
                "Editor".into(),
                None,
                self.source.clone(),
                self.item,
                self.target,
            ),
            self.status,
        )
    }
}

// Only project appearance components the local renderer can dress.
// Head and joint donor cuts in CE are rig-specific. Keep the local rig.
fn project(
    db: &CacPartDb,
    worn: &Worn,
    data: &[u8],
    ce: Option<&ce_profile::Look>,
    target: usize,
) -> (Worn, bool) {
    let (mut ids, mut custom) = worn.clone();
    let mut partial = false;
    let mut projected_shirt = false;
    let mut select = |slot: usize, id: CacPartId| {
        if ids[slot] == id || matches!(slot, 0 | 1 | 3 | 9) {
            return;
        }
        if db.find(slot as u8, id.model, id.material).is_some() {
            let old = std::mem::replace(&mut ids[slot], id);
            for c in &mut custom.colours {
                if c.model_id == old.model && c.key >= 0 {
                    c.model_id = id.model;
                    c.material_id = id.material;
                }
            }
            for s in &mut custom.stamps {
                if s.model_id == old.model {
                    s.model_id = id.model;
                }
            }
        } else {
            partial = true;
        }
    };
    if target == 1 {
        if let Some((_, recipe, _)) = ce_profile::local_recipe(data) {
            for part in recipe.components {
                if let Some(slot) = SLOT_NAMES.iter().position(|s| *s == part.name)
                    && let Some(m) = part.models.first()
                    && let Some(mat) = m
                        .lods
                        .first()
                        .and_then(|l| l.material_instances.first())
                        .and_then(|i| i.materials.first())
                {
                    select(
                        slot,
                        CacPartId {
                            model: m.asset_id,
                            material: mat.asset_id,
                        },
                    );
                }
            }
        }
        custom.colours.retain(|c| {
            !crate::pants_fit::is_marker(c)
                && !crate::belts::is_marker(c)
                && !crate::appearance_finish::is_marker(c)
        });
        custom.stamps.retain(|s| {
            !s.user_generated
                && crate::unlimited_tattoos::local_slot(s).is_none()
                && !(0..crate::custom_graphics::COUNT)
                    .any(|i| crate::custom_graphics::references_slot(s, i))
        });
    } else if let Some(look) = ce {
        let prefix = if target == 2 {
            "select\t"
        } else {
            "without\t1\t"
        };
        for line in look.manifest.lines().filter_map(|l| l.strip_prefix(prefix)) {
            let mut f = line.split('\t');
            if let (Some(name), Some(m), Some(t)) = (f.next(), f.next(), f.next())
                && let Some(slot) = SLOT_NAMES.iter().position(|s| *s == name)
                && let (Ok(model), Ok(material)) =
                    (u64::from_str_radix(m, 16), u64::from_str_radix(t, 16))
                && model >> 48 != 0x5332
                && !look.items.iter().any(|(k, _)| *k == material)
            {
                // The CE client paints the exported composite onto its own
                // shirt. Local CAS needs the original projection mesh for it.
                if name == "OuterTorso"
                    && look.manifest.lines().any(|l| l.starts_with("stamp_png\tOuterTorso\t"))
                    && model != worn.0[slot].model
                {
                    projected_shirt = true;
                    continue;
                }
                select(slot, CacPartId { model, material });
            }
        }
        custom.stamps.retain(|s| {
            if crate::unlimited_tattoos::local_slot(s).is_some() {
                return look.tattoos.iter().any(|(k, _)| *k == s.key);
            }
            if s.key < 3
                && (0..crate::custom_graphics::COUNT)
                    .any(|i| crate::custom_graphics::references_slot(s, i))
            {
                let slot = ["Hat", "OuterTorso", "SkateBoard"][s.key as usize];
                return look
                    .manifest
                    .lines()
                    .any(|l| l.starts_with(&format!("stamp_png\t{slot}\t")))
                    || (s.key == 2
                        && look.manifest.contains("select\tSkateBoard\t")
                        && look.items.iter().any(|(k, _)| {
                            look.manifest.lines().any(|l| {
                                l.starts_with("select\tSkateBoard\t")
                                    && l.ends_with(&format!("{k:016x}"))
                            })
                        }));
            }
            true
        });
    } else {
        partial = true
    }
    ((ids, custom), partial || projected_shirt)
}

impl EditSkaterSession {
    pub(crate) fn prepare_comparison(
        &mut self,
        mounts: &Arc<MountSet>,
        encode: fn(&Arc<crate::character::CharacterScene>, &MountSet) -> Option<Vec<u8>>,
    ) -> Result<()> {
        if self
            .comparison
            .as_ref()
            .is_none_or(|p| !p.status.is_empty())
        {
            return Ok(());
        }
        self.poll_preview(mounts)?;
        if self.requested.is_some() {
            return Ok(());
        }
        let p = self.comparison.as_mut().unwrap();
        let (db, vault, cvars, mounts, worn) = (
            self.db.clone(),
            self.vault.clone(),
            self.cvars.clone(),
            mounts.clone(),
            self.worn.clone(),
        );
        let hierarchy =
            Self::cached_hierarchy(&mounts, &mut self.hierarchies, worn.1.is_male)?.clone();
        p.status = "Preparing local client views...";
        let job = std::thread::Builder::new()
            .name("outfit-comparison".into())
            .stack_size(8 << 20)
            .spawn(move || {
                // Include edits applied only to the live materials since last load.
                let full = Self::build_character(
                    &mounts,
                    &db,
                    &vault,
                    &cvars,
                    worn.clone(),
                    &hierarchy,
                    None,
                    None,
                )
                .ok()?;
                let scene = full.palette.scene();
                let data = encode(scene, &mounts)?;
                let ce = ce_profile::annotate(&data, &mounts, scene);
                let source = SourceRef::new(&data, scene.clone(), ce.as_ref())?;
                let mut partial = [false; 3];
                let variants = std::array::from_fn(|i| {
                    let (v, missing) = project(&db, &worn, &data, ce.as_ref(), i + 1);
                    partial[i] = missing;
                    v
                });
                Some((source, variants, partial))
            });
        if let Ok(job) = job {
            p.pending = Some(job)
        } else {
            p.status = "Preview unavailable. Your outfit is unchanged."
        }
        Ok(())
    }

    pub(super) fn update_comparison(
        &mut self,
        mounts: &Arc<MountSet>,
        input: EditSkaterInput,
        dt: f32,
    ) {
        if input.back || input.start {
            self.comparison = None;
            return;
        }
        let p = self.comparison.as_mut().unwrap();
        self.turn_angle = (self.turn_angle
            + (input.triggers[1] - input.triggers[0]) * dt.min(0.1) * 2.7)
            % std::f32::consts::TAU;
        if p.pending.as_ref().is_some_and(|j| j.is_finished()) {
            if let Some((src, views, partial)) = p.pending.take().unwrap().join().ok().flatten() {
                p.source = Some(src);
                p.variants = Some((views, partial));
                p.status = "Current outfit with Unlimited features";
            } else {
                p.status = "Preview unavailable. Your outfit is unchanged."
            }
        }
        let Some((views, partial)) = &p.variants else {
            return;
        };
        p.item += isize::from(input.down) - isize::from(input.up);
        if input.left == input.right {
            return;
        }
        p.target = (p.target + if input.right { 1 } else { 3 }) % 4;
        p.character = None;
        if p.target == 0 {
            p.status = "Current outfit with Unlimited features";
            return;
        }
        let i = p.target - 1;
        let v = &views[i];
        if let Ok(h) = Self::cached_hierarchy(mounts, &mut self.hierarchies, v.1.is_male) {
            p.character = Self::build_character(
                mounts,
                &self.db,
                &self.vault,
                &self.cvars,
                v.clone(),
                h,
                None,
                None,
            )
            .ok();
        }
        p.status = if p.character.is_none() {
            "Could not load this view. Showing original."
        } else if partial[i] {
            "Some items use your original models."
        } else if i == 0 {
            "Stock fit and supported graphics"
        } else {
            "CE selection on the local body and rig"
        };
        if std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
            eprintln!("outfit comparison {}: {}", p.target, p.status);
        }
    }
}
