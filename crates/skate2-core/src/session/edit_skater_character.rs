//! Native CAS master component/model/material selection.
//! CharacterEntity::CreateCopyFromComponents82d13ad0 and RebindComponentToMaterial82d08fd8.
use skate2_formats::{cac_parts::{CacPartDb,SLOT_NAMES},recipe::CharacterRecipe,skater_profile::CacPartId};
use crate::{character::{palette::CharacterPalette,material_admission::CharacterMaterialAdmission},
    player::mounted_recipe::finalize::FinalizedRecipeScene};
use std::sync::Arc;
pub type EditSkaterCharacterResult<T> = Result<T,Box<dyn std::error::Error>>;

pub(crate) fn filter_outer_fit(db:&CacPartDb, id:CacPartId,
    colours:&mut Vec<skate2_formats::recipe::customizations::Colour>)->(bool,bool) {
    let outer=db.find(23,id.model,id.material);
    let open=outer.is_some_and(|p| crate::hoodie::has_fitted_lining(db,p));
    let sleeves = outer.is_some_and(|p| crate::hoodie::supports_sleeves(db, p));
    colours.retain(|c| !crate::appearance_finish::outer_fit(c)
        || (sleeves && !matches!(c.key,-3550|-3551)));
    (open,sleeves)
}

pub fn compose_recipe(db:&CacPartDb,parts:&[CacPartId;26],
    mut customizations:skate2_formats::recipe::CharacterCustomizations)->EditSkaterCharacterResult<CharacterRecipe> {
    // The retired ASI shine switch stored the previous highlight in this reserved colour record.
    if let Some(index) = customizations.colours.iter().position(|colour| colour.key == -3302) {
        let old = customizations.colours.remove(index);
        if old.material_id != 0
            && let Some(hair) = customizations.colours.iter_mut().find(|colour| colour.key == 1)
            && hair.highlight_rgb_bits == [1.0_f32.to_bits(); 3]
        {
            hair.highlight_rgb_bits = old.highlight_rgb_bits;
        }
    }
    crate::unlimited_tattoos::remove_closet_stamps(&mut customizations);
    // In bare mode the fitted shirt is replaced by the matching skin model
    // from OuterTorso. Leave the installed outfit and its outer model intact.
    let (open,sleeves)=filter_outer_fit(db,parts[23],&mut customizations.colours);
    use crate::appearance_finish::Finish;
    // The scene normally loses the category of a one-piece closed coat.
    // Keep that fact in the presentation copy, leaving the saved choice intact.
    if parts[25]!=CacPartId::invalid() && db.find(23,parts[23].model,parts[23].material)
        .is_some_and(|p|matches!(db.attribute(p,51).ok(),Some("hoody"|"buttonshirt"|"jacket"))
            && !crate::hoodie::has_fitted_lining(db,p))
    {
        let layer=Finish::ChainLayer.read(&customizations.colours,customizations.is_male).1;
        Finish::ChainLayer.write(&mut customizations,[1.,0.,0.],layer);
    }
    // Filter the render copy only. Keep the closet record intact when a mod is off.
    if !crate::ui::components::Component::ShirtFits.enabled() {
        Finish::set_shirt_fit(&mut customizations, parts[23].model, 0);
    }
    let bare = open && crate::hoodie::bare_lining(db, &customizations);
    let imported_top = customizations.is_male && crate::beta_wardrobe::imported(parts[23].model, 23);
    let rolled = [Finish::LeftSleeve, Finish::RightSleeve].into_iter()
        .any(|f| f.read(&customizations.colours, customizations.is_male).1 != 0);
    let skin_model = if bare || (rolled && sleeves) || imported_top {
        customizations.colours.iter().find(|c| c.key == 5)
            .map(|c| CacPartId { model: c.model_id, material: c.material_id })
            .filter(|id| db.find(23, id.model, id.material).is_some_and(|p| !matches!(p.skinned, 0 | 255)))
            .or_else(|| crate::edit_skater_record::backing_body(db, parts, customizations.is_male))
    } else { None };
    let lining = crate::hoodie::take_lining_texture(db, parts, &mut customizations);
    let mut recipe=db.master.clone();
    recipe.components.clear();recipe.clone_type=2;recipe.packed_size=0;
    recipe.has_customizations=true;recipe.customizations=Some(customizations);
    let custom = recipe.customizations.as_ref().expect("recipe includes customizations");
    let mut piercings: Vec<_> = crate::beta_piercings::saved_models(db, custom)
        .filter(|(_, id)| !crate::npc_accessories::is_skate3(id.model)).collect();
    for (slot, id) in parts.iter().copied().enumerate() {
        // Older saves may still reference retired NPC accessories. Do
        // not hide hair or keep wearing gear that can no longer be removed.
        if crate::npc_accessories::is_skate3(id.model) {
            continue;
        }
        let Some(component) = db.master.components.iter().find(|p| p.name == SLOT_NAMES[slot]) else { continue };
        let mut selected = skate2_formats::recipe::CharacterComponent {
            name: component.name.clone(),
            models: Vec::new(),
        };
        let mut add = |id| -> EditSkaterCharacterResult<()> {
            selected.models.push(compose_model(db, component, id, custom)?);
            Ok(())
        };
        if slot == 22 && bare && skin_model.is_some() { continue; }
        if slot == 23 && let Some(body) = skin_model { add(body)?; }
        if slot == usize::from(crate::beta_piercings::SLOT) {
            let legacy = db.find(crate::beta_piercings::SLOT, id.model, id.material)
                .and_then(|part| crate::beta_piercings::Placement::authored(db, part));
            if id != CacPartId::invalid()
                && !piercings.iter().any(|(placement, _)| Some(*placement) == legacy)
            {
                add(id)?;
            }
            for (_, id) in piercings.drain(..) {
                add(id)?;
            }
        } else if id != CacPartId::invalid() {
            add(id)?;
        }
        if !selected.models.is_empty() {
            recipe.components.push(selected);
        }
    }
    if let Some(texture) = lining {
        crate::hoodie::transfer_shirt(&mut recipe, texture);
    }
    recipe.components.sort_by_key(|p|skate2_formats::hash::rw_hash32_string(&p.name));
    if recipe.components.is_empty(){return Err("CAS assembled recipe contains no components".into());}
    Ok(recipe)
}

pub(crate) fn compose_model(
    db: &CacPartDb,
    component: &skate2_formats::recipe::CharacterComponent,
    id: CacPartId,
    custom: &skate2_formats::recipe::CharacterCustomizations,
) -> EditSkaterCharacterResult<skate2_formats::recipe::CharacterModel> {
    let mut model = component.models.iter().find(|model| model.asset_id == id.model).cloned()
        .ok_or_else(|| format!("CAS {} model {:016x} absent from master", component.name, id.model))?;
    for lod in &mut model.lods {
        for instance in &mut lod.material_instances {
            // Native selects the requested material or the first original ordered material.
            let mut material = instance.materials.iter().find(|m| m.asset_id == id.material)
                .or_else(|| instance.materials.iter().min_by_key(|m| m.asset_id)).cloned();
            if let Some(material) = &mut material
                && material.asset_id == id.material
            {
                apply_texture_customizations(&db.master, material, &id, custom)?;
            }
            instance.materials = material.into_iter().collect();
        }
    }
    Ok(model)
}

// The saved recipe may omit socks entirely under long trousers. Resolve
// the closet choice on the mounted copy only, including pre-existing saves.
pub(crate) fn supply_bail_layers(
    mounts: &skate2_formats::mount::MountSet,
    recipe: &mut CharacterRecipe,
    record: &skate2_formats::skater_profile::CacRecord,
) {
    let has_hat = recipe.components.iter().any(|p| p.name == "Hat" && !p.models.is_empty());
    let needs_socks = !recipe.components.iter().any(|p| p.name == "Sock")
        && recipe.components.iter().any(|p| p.name == "Feet" && !p.models.is_empty());
    if !has_hat && !needs_socks { return; }
    let Some(custom) = &recipe.customizations else { return };
    static PARTS: std::sync::OnceLock<CacPartDb> = std::sync::OnceLock::new();
    if PARTS.get().is_none() {
        let Ok(bytes) = mounts.read_path(skate2_formats::cac_parts::DATABASE_PATH) else { return };
        let Ok(db) = CacPartDb::parse(&bytes) else { return };
        let _ = PARTS.set(db);
    }
    let Some(db) = PARTS.get() else { return };
    // Mount both cuts only for playback. Persisting the alternate in the
    // profile would consume CAC space and change the equipped hairstyle.
    if has_hat
        && let Some(index) = recipe.components.iter().position(|p| p.name == "Hair" && p.models.len() == 1)
        && let Some(hair) = db.parts_in_slot(2).find(|p|
            p.model_id == recipe.components[index].models[0].asset_id && db.attribute(p, 18).ok() == Some("hat"))
        && let Some(full) = db.parts_in_slot(2).find(|p|
            p.attributes[17] == hair.attributes[17] && p.attributes[13] == hair.attributes[13]
            && db.attribute(p, 18).ok() == Some("full") && p.model_id != hair.model_id)
        && let Some(master) = db.master.components.iter().find(|p| p.name == "Hair")
    {
        let mut copy = custom.clone();
        for colour in copy.colours.iter_mut().filter(|c| c.key == 1) {
            colour.model_id = full.model_id;
            colour.material_id = full.material_id;
        }
        let id = CacPartId { model: full.model_id, material: full.material_id };
        if let Ok(model) = compose_model(db, master, id, &copy) {
            let hair = skate2_formats::recipe::CharacterComponent { name: master.name.clone(), models: vec![model] };
            let one = CharacterRecipe { components: vec![hair], ..recipe.clone() };
            if one.asset_requests("createacharacter").iter().all(|r| mounts.contains_path(&r.entry_path)) {
                recipe.components[index].models.extend(one.components.into_iter().flat_map(|p| p.models));
            }
        }
    }
    if !needs_socks { return; }
    let Some(master) = db.master.components.iter().find(|p| p.name == "Sock") else { return };
    let choice = record.installed_parts[17];
    let fallback = crate::edit_skater_record::default_part(db, 17, custom.is_male)
        .or_else(|| db.parts_in_slot(17).next());
    for part in [db.find(17, choice.model, choice.material), fallback].into_iter().flatten() {
        let id = CacPartId { model: part.model_id, material: part.material_id };
        let Ok(model) = compose_model(db, master, id, custom) else { continue };
        let sock = skate2_formats::recipe::CharacterComponent { name: master.name.clone(), models: vec![model] };
        let one = CharacterRecipe { components: vec![sock], ..recipe.clone() };
        if one.asset_requests("createacharacter").iter().all(|request| mounts.contains_path(&request.entry_path)) {
            recipe.components.extend(one.components);
            recipe.components.sort_by_key(|p| skate2_formats::hash::rw_hash32_string(&p.name));
            break;
        }
    }
}

/// PC port: a saved skater can wear parts whose files are absent, as Skate 3 clothes are once the
/// Skate 3 data is unlinked. Each component with a missing model or texture takes its slot's
/// native default part (`GetDefaultPartID` 0x82b68f78) for this load only; the saved record keeps
/// the original parts. A slot with no loadable default is left empty. Returns the slots replaced.
pub(crate) fn fill_missing_parts(mounts:&skate2_formats::mount::MountSet,recipe:&mut CharacterRecipe,
    is_male:bool,category:&str)->EditSkaterCharacterResult<Vec<String>> {
    fill_missing_parts_by(mounts,recipe,is_male,category,|path| mounts.contains_path(path))
}

/// The sending console may have a wider wardrobe than a vanilla peer.
pub(crate) fn fill_missing_parts_by(mounts:&skate2_formats::mount::MountSet,recipe:&mut CharacterRecipe,
    is_male:bool,category:&str,available:impl Fn(&str)->bool)->EditSkaterCharacterResult<Vec<String>> {
    let template=CharacterRecipe{components:Vec::new(),customizations:None,..recipe.clone()};
    let present=|component:&skate2_formats::recipe::CharacterComponent| {
        let single=CharacterRecipe{components:vec![component.clone()],..template.clone()};
        single.asset_requests(category).iter().all(|request|available(&request.entry_path))
    };
    if recipe.components.iter().all(|component|present(component)) {return Ok(Vec::new());}
    static DB:std::sync::OnceLock<Arc<CacPartDb>>=std::sync::OnceLock::new();
    let db=match DB.get() {
        Some(db)=>Arc::clone(db),
        None=>{
            let db=Arc::new(CacPartDb::parse(&mounts.read_path(skate2_formats::cac_parts::DATABASE_PATH)?)?);
            Arc::clone(DB.get_or_init(||db))
        }
    };
    let customizations=recipe.customizations.clone();
    let mut replaced=Vec::new();
    let mut components=Vec::with_capacity(recipe.components.len());
    for component in std::mem::take(&mut recipe.components) {
        if present(&component) {components.push(component);continue;}
        replaced.push(component.name.clone());
        let Some(slot)=SLOT_NAMES.iter().position(|name|name.eq_ignore_ascii_case(&component.name)) else {continue};
        let Some(part)=crate::edit_skater_record::default_part(&db,slot as u8,is_male) else {continue};
        let parts:[CacPartId;26]=std::array::from_fn(|i| if i==slot {
            CacPartId{model:part.model_id,material:part.material_id}
        } else {CacPartId::invalid()});
        let Some(customizations)=customizations.clone() else {continue};
        let Ok(default)=compose_recipe(&db,&parts,customizations) else {continue};
        if let Some(fallback)=default.components.into_iter().next() && present(&fallback) {
            components.push(fallback);
        }
    }
    components.sort_by_key(|p|skate2_formats::hash::rw_hash32_string(&p.name));
    recipe.components=components;
    if recipe.components.is_empty(){return Err("CAS recipe has no loadable components".into());}
    Ok(replaced)
}

/// PC port: installed parts the database lacks (Skate 3 clothes with the Skate 3 data unlinked)
/// show as their slots' native defaults; the record keeps the original ids.
pub(crate) fn wearable_parts(db:&CacPartDb,parts:[CacPartId;26],is_male:bool)->[CacPartId;26] {
    std::array::from_fn(|slot| {
        let id=parts[slot];
        let known=id==CacPartId::invalid() || db.master.components.iter()
            .find(|c|c.name==SLOT_NAMES[slot]).is_none_or(|c|c.models.iter().any(|m|m.asset_id==id.model));
        if known {return id;}
        crate::edit_skater_record::default_part(db,slot as u8,is_male)
            .map_or_else(CacPartId::invalid,|part|CacPartId{model:part.model_id,material:part.material_id})
    })
}

/// CreateCopyFromComponents82d13f34..406c matches both model/material, then
/// resolves the FIRST record with the matching key. Raw PPC confirms both
/// comparisons are full64-bit, despite Hex-Rays splitting the registers.
fn apply_texture_customizations(master:&CharacterRecipe,material:&mut skate2_formats::recipe::CharacterMaterial,
    part:&CacPartId,custom:&skate2_formats::recipe::CharacterCustomizations)->EditSkaterCharacterResult<()> {
    let Some(part_stamp)=custom.stamps.iter().find(|s|s.model_id==part.model&&s.material_id==part.material) else{return Ok(());};
    let Some(stamp)=custom.stamps.iter().find(|s|s.key==part_stamp.key) else{return Ok(());};
    if stamp.user_generated && !crate::custom_graphics::keep_shared_path(stamp) {
        return Ok(());
    }
    // GetStampableTextureFromMaterialVariant82d093d0 searches Misc, models in
    // asset order, FIRST LOD only, then original material-instance order.
    let Some(misc)=master.components.iter().find(|c|c.name=="Misc") else{return Ok(());};
    let mut models=misc.models.iter().collect::<Vec<_>>();models.sort_by_key(|m|m.asset_id);
    for model in models {
        let Some(lod)=model.lods.iter().min_by_key(|l|l.level) else{continue;};
        for instance in &lod.material_instances {
            if let Some(source)=instance.materials.iter().find(|m|m.asset_id==stamp.stamp_material_id){
                if let Some(texture)=source.shader_parameters.iter().find(|p|p.channel_name=="decal"){
                    if let Some(channel)=material.shader_parameters.iter_mut().find(|p|p.channel_name=="decal"){
                        channel.asset_id=texture.asset_id;
                    }
                }
                return Ok(());
            }
        }
    }
    Ok(())
}

/// Positions for a retained editor draw. Materials, skin weights and indices hold their bindings.
pub struct EditSkaterMorphUpdate {
    pub part: usize,
    pub mesh: usize,
    pub positions: Vec<[f32; 3]>,
}

struct PreviewMorph {
    part: usize,
    mesh: usize,
    source: Arc<crate::character_morph::MorphPositions>,
    // Preserve the clothing fit carried by the original assembled preview.
    fitting_offsets: Option<Vec<[f32; 3]>>,
}

impl PreviewMorph {
    fn positions(&self, weights: &[u32; 21]) -> EditSkaterCharacterResult<Vec<[f32; 3]>> {
        let mut positions = self.source.positions(weights)?;
        if let Some(offsets) = &self.fitting_offsets {
            for (position, offset) in positions.iter_mut().zip(offsets) {
                for axis in 0..3 {
                    position[axis] += offset[axis];
                }
            }
        }
        Ok(positions)
    }
}

/// Owned scene/texture copies are the host implementation of clone2. Mutating
/// their material bindings cannot modify a retained master or gameplay recipe.
pub struct EditSkaterCharacter {
    pub recipe:Arc<CharacterRecipe>,
    pub palette:CharacterPalette,
    pub materials:CharacterMaterialAdmission,
    pub decal_updates: Vec<crate::custom_graphics::DecalUpdate>,
    pub active_tattoo: Option<u8>,
    preview_morphs: Vec<PreviewMorph>,
    piercing_preview: Option<PiercingPreview>,
    preview_morph_weights: [u32; 21],
    published_morph_weights: [u32; 21],
    pub(crate) tattoo_patches: Vec<crate::unlimited_tattoos::LivePatch>,
    pub(crate) finalized:Arc<FinalizedRecipeScene>,
}
struct PiercingPreview {
    face: Vec<(usize, usize)>,
    jewelry: Vec<(usize, usize, crate::beta_piercings::ExpandedPlacement)>,
    anchors: crate::beta_piercings::PiercingAnchors,
    centers: [[f32; 3]; crate::beta_piercings::ExpandedPlacement::ANCHOR_COUNT],
}

impl EditSkaterCharacter {
    pub(crate) fn load(mounts:&skate2_formats::mount::MountSet,recipe:CharacterRecipe,
        hierarchy:&skate2_formats::andale::AndaleHierarchy,vault:Arc<crate::attribute_runtime::AttributeRuntimeVault>,
        cvars:crate::input_cvar_runtime::InputCvarReferences, active_tattoo: Option<u8>, cache: Option<&mut crate::mounted_character_scene::PreviewCache>)->EditSkaterCharacterResult<Self> {
        let mut tattoo_patches = Vec::new();
        let mut live_morphs = std::collections::BTreeMap::new();
        let scene = crate::mounted_character_scene::own_character_scene_with_decals(
            mounts, &recipe, "createacharacter", active_tattoo, &mut tattoo_patches, cache, Some(&mut live_morphs),
        )?;
        let scene=Arc::new(scene);
        let mut finalized=FinalizedRecipeScene::new(Arc::clone(&scene));
        finalized.try_finalize(2).map_err(|e|format!("CAS finalize: {e:?}"))?;
        let mut palette=CharacterPalette::skater(scene,hierarchy,0)?;
        palette.set_board_size_preview(crate::board_size::current());
        let mut materials=CharacterMaterialAdmission::try_new(&finalized,&palette,vault,cvars)?;
        materials.try_construct_cas()?;
        let preview_morph_weights = recipe.customizations.as_ref()
            .and_then(|custom| custom.morph_bits.as_slice().try_into().ok()).unwrap_or([0; 21]);
        let mut preview_morphs = Vec::new();
        let mut face = Vec::new();
        let mut jewelry = Vec::new();
        let cuffed = crate::pants_cuffs::levels(palette.scene()) != [0; 2];
        let belted = recipe.customizations.as_ref().is_some_and(|c|
            crate::belts::Belt::read(&c.colours, c.is_male).strap != 0);
        for (part, mesh) in materials.meshes() {
            let selected = &palette.skinning().parts[part];
            let component = &palette.scene().components[selected.component_index];
            let model = &component.models[selected.model_index];
            if component.name == "Rostral" {
                face.push((part, mesh));
            } else if component.name == "Piercings"
                && let Some(placement) = crate::beta_piercings::ExpandedPlacement::from_model(model.asset_id)
            {
                jewelry.push((part, mesh, placement));
            }
            if model.asset_id == crate::underwear::MODEL
                || cuffed && matches!(component.name.as_str(), "Pants" | "Leg" | "Sock")
                || component.name == "Sock"
                || component.name == "Pants" && belted
            {
                continue; // The generated geometry replaces the original vertex stream.
            }
            let lod = &model.lods[selected.lod_index];
            let Some(sources) = live_morphs.get(&lod.arena_asset_id) else { continue };
            let view = materials.view(&palette, part, mesh)?;
            let Some(source) = sources.get(&view.geometry.dictionary_index) else { continue };
            let native = source.positions(&preview_morph_weights)?;
            let geometry = &view.geometry.geometry;
            if native.len() != geometry.positions.len() {
                // line_heel and line_waist append fitted interiors even with
                // no cuffs or belt. The live stream only covers original vertices.
                let extra = geometry.positions.len().checked_sub(native.len());
                if matches!(component.name.as_str(), "Feet" | "SkateBoard") && extra.is_some()
                    || component.name == "Pants" && crate::belts::accepts(model.asset_id)
                        && extra == Some(crate::belts::LINING_VERTICES)
                {
                    continue;
                }
                return Err(format!("CAS preview morph stream for {} has {} vertices, retained mesh has {}",
                    component.name, native.len(), geometry.positions.len()).into());
            }
            let offsets: Vec<_> = geometry.positions.iter().zip(native)
                .map(|(fitted, base)| std::array::from_fn(|axis| fitted[axis] - base[axis]))
                .collect();
            let fitting_offsets = offsets.iter().any(|offset| *offset != [0.0; 3]).then_some(offsets);
            preview_morphs.push(PreviewMorph { part, mesh, source: Arc::clone(source), fitting_offsets });
        }
        let piercing_preview = if face.is_empty() || jewelry.is_empty() {
            None
        } else {
            let face_geometry = face.iter().map(|&(part, mesh)| {
                use std::borrow::Cow;
                let geometry = &materials.view(&palette, part, mesh)?.geometry.geometry;
                let neutral = if let Some(morph) = preview_morphs.iter().find(|morph| (morph.part, morph.mesh) == (part, mesh)) {
                    Cow::Owned(morph.positions(&[0; 21])?)
                } else {
                    Cow::Borrowed(geometry.positions.as_slice())
                };
                Ok((geometry, neutral))
            }).collect::<EditSkaterCharacterResult<Vec<_>>>()?;
            let anchors = crate::beta_piercings::PiercingAnchors::new(
                face_geometry.iter().map(|(geometry, neutral)| (*geometry, neutral.as_ref())),
                recipe.customizations.as_ref().is_none_or(|custom| custom.is_male),
            );
            let positions: Vec<_> = face_geometry.iter().map(|(geometry, _)| geometry.positions.as_slice()).collect();
            let centers = anchors.centers(&positions);
            Some(PiercingPreview { face, jewelry, anchors, centers })
        };
        Ok(Self {
            recipe: Arc::new(recipe), palette, materials, decal_updates: Vec::new(), active_tattoo,
            preview_morphs, piercing_preview, preview_morph_weights,
            published_morph_weights: preview_morph_weights,
            tattoo_patches, finalized: Arc::new(finalized),
        })
    }

    pub(crate) fn set_preview_morph_weights(&mut self, weights: &[u32]) -> EditSkaterCharacterResult<()> {
        self.preview_morph_weights = weights.try_into().map_err(|_| "CAS preview requires 21 morph weights")?;
        Ok(())
    }

    /// Resolve the latest input at render time, once per draw, even when the
    /// frontend advanced more than one slider tick since the last frame.
    pub fn take_morph_updates(&mut self) -> EditSkaterCharacterResult<Vec<EditSkaterMorphUpdate>> {
        let weights = &self.preview_morph_weights;
        if weights == &self.published_morph_weights {
            return Ok(Vec::new());
        }
        let mut updates = Vec::new();
        for morph in &self.preview_morphs {
            if !morph.source.changed(&self.published_morph_weights, weights) {
                continue;
            }
            updates.push(EditSkaterMorphUpdate {
                part: morph.part,
                mesh: morph.mesh,
                positions: morph.positions(weights)?,
            });
        }
        if let Some(preview) = &self.piercing_preview
            && updates.iter().any(|update| preview.face.contains(&(update.part, update.mesh)))
        {
            let face = preview.face.iter().map(|&(part, mesh)| {
                use std::borrow::Cow;
                let geometry = &self.materials.view(&self.palette, part, mesh)?.geometry.geometry;
                let positions = if let Some(update) = updates.iter().find(|update| (update.part, update.mesh) == (part, mesh)) {
                    Cow::Borrowed(update.positions.as_slice())
                } else if let Some(morph) = self.preview_morphs.iter().find(|morph| (morph.part, morph.mesh) == (part, mesh)) {
                    Cow::Owned(morph.positions(weights)?)
                } else {
                    Cow::Borrowed(geometry.positions.as_slice())
                };
                Ok(positions)
            }).collect::<EditSkaterCharacterResult<Vec<_>>>()?;
            let positions: Vec<_> = face.iter().map(std::convert::AsRef::as_ref).collect();
            let centers = preview.anchors.centers(&positions);
            self.materials.set_gauge_centers(centers);
            for &(part, mesh, placement) in &preview.jewelry {
                let index = placement.anchor_index(mesh != 0);
                // The retained position buffer uses two metres per packed unit.
                let offset = std::array::from_fn::<_, 3, _>(|axis| (centers[index][axis] - preview.centers[index][axis]) * 0.5);
                let geometry = &self.materials.view(&self.palette, part, mesh)?.geometry.geometry;
                let positions = geometry.positions.iter()
                    .map(|position| std::array::from_fn(|axis| position[axis] + offset[axis]))
                    .collect();
                updates.push(EditSkaterMorphUpdate { part, mesh, positions });
            }
        }
        self.published_morph_weights = *weights;
        Ok(updates)
    }
}
