//! CharacterRecipeLoader::SaveRecipes/LoadRecipes equivalent for the PC
//! presentation archive: retain recipes/remaps, reload the original game assets.
use super::codec::{Result,Store,Writer,Reader};
use crate::{character::{CharacterScene,CharacterSkinningState,palette::CharacterPalette,material_admission::CharacterMaterialAdmission},
    presentation_restore::skater::SkaterRig,attribute_runtime::AttributeRuntimeVault,input_cvar_runtime::InputCvarReferences};
use skate2_formats::{recipe::{CharacterRecipe,CharacterComponent,CharacterModel,CharacterLod,CharacterCustomizations},mount::MountSet};
use std::sync::{Arc,Mutex};
use crate::character::CharacterHierarchy;

#[path="online_look.rs"]
mod online_look;

/// A look as it leaves or enters this console (a recipe message, a replay file). Stamps keep no
/// texture path: the original's user-generated stamps were custom graphics a console downloaded
/// from the path a recipe named, and the port resolves stamps by asset id alone and loads no
/// user-generated one. Colours and morphs that are no number read as neutral ones.
fn shared(mut custom:CharacterCustomizations)->CharacterCustomizations {
    custom.stamps.retain(|stamp| !stamp.user_generated || crate::custom_graphics::keep_shared_path(stamp));
    for stamp in &mut custom.stamps {
        if !crate::custom_graphics::keep_shared_path(stamp) {
            stamp.path.clear();
        }
    }
    for colour in &mut custom.colours {
        for bits in colour.base_rgb_bits.iter_mut().chain(&mut colour.highlight_rgb_bits) {*bits=bounded(*bits,1.0,0.0,8.0);}
    }
    for bits in &mut custom.morph_bits {*bits=bounded(*bits,0.5,-4.0,4.0);}
    custom
}
fn bounded(bits:u32,fallback:f32,min:f32,max:f32)->u32 {
    let value=f32::from_bits(bits);
    if value.is_finite() {value.clamp(min,max).to_bits()} else {fallback.to_bits()}
}

/// About twice the largest original look (Create a Skater's 19 components of up to 2 LODs, 38 in
/// all; a pro's 11): a message or a shared replay names the models and textures this console
/// reads in full, so a larger recipe is refused before any of them loads.
const MOST_COMPONENTS:usize=32;
const MOST_MODELS:usize=4;
const MOST_LODS:usize=4;
const MOST_LODS_IN_ALL:usize=64;
const MOST_TEXTURES:usize=512;

fn admissible(recipe:&CharacterRecipe)->Result<()> {
    check_look(recipe,false)
}

// A stock receiver substitutes or removes a whole component if even one file
// is unavailable. That shifts the indices of later skinning parts. Project the
// outgoing CAC onto shared disc assets first, keeping one matching index map.
#[derive(Default)]
struct OnlineParts(Vec<Vec<Option<(usize,usize)>>>);
impl OnlineParts {
    fn project(recipe:&mut CharacterRecipe,category:&str,present:impl Fn(&str)->bool)->Result<Self> {
        let mut map=Self::default();
        let components=std::mem::take(&mut recipe.components);
        let mut probe=recipe.clone();
        for mut component in components {
            let mut indices=Vec::new();
            let layered=component.name=="Pants" && component.models.len()>1;
            for mut model in std::mem::take(&mut component.models) {
                // These reuse retail arena paths but replace or duplicate the
                // donor meshes. Their local skin palettes are not portable.
                if category=="createacharacter" {
                    if (layered && model.asset_id==crate::underwear::MODEL)
                        || (component.name=="Piercings" && crate::beta_piercings::ExpandedPlacement::from_model(model.asset_id).is_some())
                    {
                        indices.push(None);
                        continue;
                    }
                    if component.name=="Pants" && model.asset_id==crate::underwear::MODEL {
                        model.asset_id=crate::underwear::RETRO_SHORTS;
                    }
                }
                let available=category!="createacharacter" || {
                    probe.components=vec![CharacterComponent{name:component.name.clone(),models:vec![model.clone()]}];
                    probe.asset_requests(category).iter().all(|r|present(&r.entry_path))
                };
                indices.push(if available && component.models.len()<MOST_MODELS {
                    let index=(recipe.components.len(),component.models.len());
                    component.models.push(model);
                    Some(index)
                } else {None});
            }
            map.0.push(indices);
            if !component.models.is_empty() {recipe.components.push(component);}
        }
        if recipe.components.is_empty() {return Err("no shared character models".into());}
        admissible(recipe)?;
        Ok(map)
    }

    // With no trousers equipped the liner is the only Pants model. Its
    // original shorts have the same skeleton, but a different mesh palette.
    fn restore_shorts(scene:&CharacterScene,state:&mut CharacterSkinningState,mounts:&MountSet)->Result<()> {
        use skate2_formats::rw4::Arena;
        for part in &mut state.parts {
            let component=&scene.components[part.component_index];
            if component.name!="Pants" || component.models.len()!=1 || component.models[0].asset_id!=crate::underwear::MODEL {continue;}
            let path=&component.models[0].lods[part.lod_index].entry_path;
            let bytes=mounts.read_path(path).map_err(|e|e.to_string())?;
            let resources=Arena::split_file_resources(&bytes).map_err(|e|e.to_string())?;
            let arena=Arena::parse(&resources).map_err(|e|e.to_string())?;
            let original=crate::mounted_character_scene::own_presentation_arena(&arena,&resources).map_err(|e|e.to_string())?;
            let model=original.instances.iter().find_map(|i|i.render_model).and_then(|i|original.models.get(i))
                .ok_or("missing shorts donor")?;
            part.packed_matrix_count=usize::from(model.total_bone_count);
        }
        Ok(())
    }

    fn remap(&self,state:&mut CharacterSkinningState) {
        state.parts.retain_mut(|p| {
            let Some(&Some(index))=self.0.get(p.component_index).and_then(|m|m.get(p.model_index)) else {return false};
            (p.component_index,p.model_index)=index;
            true
        });
    }
}

fn check_look(recipe:&CharacterRecipe,recorded_cac:bool)->Result<()> {
    // Only a saved local CAC can stack independent placements and one legacy
    // accessory. Network looks retain the original per-component and total caps.
    let mut extra=0;
    for part in &recipe.components {
        if part.models.len()<=MOST_MODELS {continue;}
        if !recorded_cac || part.name!="Piercings" || extra!=0 || part.models.len()>27 {
            return Err("replay character model limit".into());
        }
        extra=part.models.len()-MOST_MODELS;
    }
    let models=||recipe.components.iter().flat_map(|part|&part.models);
    let lods=||models().flat_map(|model|&model.lods);
    let textures:usize=lods().flat_map(|lod|&lod.material_instances).flat_map(|instance|&instance.materials)
        .map(|material|material.shader_parameters.len()).sum();
    if recipe.components.len()>MOST_COMPONENTS || models().any(|model|model.lods.len()>MOST_LODS)
        || lods().count()>MOST_LODS_IN_ALL+2*extra || textures>MOST_TEXTURES+24*extra {
        return Err("replay character larger than any original look".into());
    }
    // These names are folders of the parts' paths: none leads out of the game's own.
    if std::iter::once(&recipe.schema_name).chain(recipe.components.iter().map(|part|&part.name)).any(|name|leaves_its_folder(name)) {
        return Err("replay character name outside the game's folders".into());
    }
    Ok(())
}
fn leaves_its_folder(name:&str)->bool {
    name.split(['\\','/']).any(|folder|folder.trim_end_matches(['.',' ']).is_empty()&&folder.contains(".."))
}

/// The most scenes, palettes and rigs a replay file's catalog holds.
const REPLAY_LIMITS:[usize;3]=[4096,16384,4096];

#[derive(Default)]
pub(crate) struct Catalog {
    pub scenes:Vec<Arc<CharacterScene>>,pub palettes:Vec<Arc<CharacterPalette>>,pub rigs:Vec<Arc<SkaterRig>>,
    /// A look wore parts this console lacks, whose slots took their defaults.
    pub parts_replaced:bool,
}
impl Catalog {
    pub fn scene(&mut self,scene:&Arc<CharacterScene>)->usize {
        if let Some(i)=self.scenes.iter().position(|s|Arc::ptr_eq(s,scene)) {return i;}
        let i=self.scenes.len();self.scenes.push(Arc::clone(scene));i
    }
    pub fn palette(&mut self,palette:&Arc<CharacterPalette>)->usize {
        if let Some(i)=self.palettes.iter().position(|p|p.identity()==palette.identity()&&p.skinning()==palette.skinning()) {return i;}
        self.scene(palette.scene());let i=self.palettes.len();self.palettes.push(Arc::clone(palette));i
    }
    pub fn borrowed_palette(&mut self,palette:&CharacterPalette)->usize {
        if let Some(i)=self.palettes.iter().position(|p|p.identity()==palette.identity()&&p.skinning()==palette.skinning()) {return i;}
        self.palette(&Arc::new(palette.clone()))
    }
    pub fn rig(&mut self,rig:&Arc<SkaterRig>)->usize {
        if let Some(i)=self.rigs.iter().position(|r|Arc::ptr_eq(r,rig)) {return i;}
        let i=self.rigs.len();self.rigs.push(Arc::clone(rig));i
    }
    pub fn put(&self,w:&mut Writer)->Result<()> {
        self.write_catalog(w,None)
    }
    pub fn put_online(&self,w:&mut Writer,mounts:&MountSet,hierarchy:Option<&CharacterHierarchy>,detail:u8)->Result<()> {
        self.write_catalog(w,Some((mounts,hierarchy,detail)))
    }
    fn write_catalog(&self,w:&mut Writer,online:Option<(&MountSet,Option<&CharacterHierarchy>,u8)>)->Result<()> {
        let mut maps=Vec::new();
        self.scenes.len().put(w);
        for scene in &self.scenes {
            let lod=scene.components.iter().flat_map(|p|&p.models).flat_map(|m|&m.lods).next().ok_or("empty replay character")?;
            let path=lod.entry_path.replace('/',"\\");
            let category=path.split('\\').nth(2).ok_or("replay character asset namespace")?;
            category.to_owned().put(w);
            // Only allocation hints differ; geometry, materials and CAC values
            // come from the actual retained recipe. Clone3 is the gameplay copy.
            let mut recipe=CharacterRecipe {version:7,schema_name:scene.schema_name.clone(),category:scene.category,memory_category:15,clone_type:3,
                components:scene.components.iter().map(|part|CharacterComponent {name:part.name.clone(),models:part.models.iter().map(|model|CharacterModel {
                    asset_id:model.asset_id,lods:model.lods.iter().map(|lod|CharacterLod {level:lod.level,asset_id:lod.asset_id,arena_asset_id:lod.arena_asset_id,
                        material_instances:lod.material_instances.clone()}).collect()}).collect()}).collect(),
                has_customizations:scene.customizations.is_some(),customizations:scene.customizations.clone().map(shared),packed_size:0};
            if let Some((mounts,_,detail))=online {
                // Marquee and tutorial skaters normally have no CAC block.
                // Give the network copy alone a disposable identity stamp.
                let empty = recipe.customizations.is_none();
                recipe.has_customizations = true;
                let custom = recipe.customizations.get_or_insert_with(|| CharacterCustomizations {
                    is_male: !recipe.schema_name.ends_with("female"),
                    ..Default::default()
                });
                crate::custom_graphics::online_motion::identify(custom, empty);
                if category=="createacharacter" && !empty {
                    if detail==2 {
                        crate::custom_graphics::online_motion::attach(custom);
                    }
                    if detail!=0 {
                        crate::custom_graphics::pack_online(custom);
                    }
                }
                maps.push(online_look::send(&mut recipe,category,mounts,detail!=0)?);
            }
            recipe.encode().map_err(|e|e.to_string())?.put(w);
        }
        self.palettes.len().put(w);
        for palette in &self.palettes {
            let index=self.scenes.iter().position(|s|Arc::ptr_eq(s,palette.scene())).ok_or("replay palette scene absent")?;
            index.put(w);
            let state=palette.skinning();
            if let Some((mounts,hierarchy,_))=online {
                let (map,rebuilt)=&maps[index];
                if let Some(scene)=rebuilt {
                    scene.build_skinning_state(state.lod_level,hierarchy.ok_or("no player hierarchy")?,"Hips")
                        .map_err(|e|e.to_string())?.put(w);
                } else {
                    let mut projected=state.clone();
                    OnlineParts::restore_shorts(palette.scene(),&mut projected,mounts)?;
                    map.remap(&mut projected);
                    projected.put(w);
                }
            } else {
                state.put(w);
            }
        }
        self.rigs.len().put(w);
        for rig in &self.rigs {
            rig.skeleton.put(w);rig.bind.put(w);rig.inverse_bind.put(w);rig.hips.put(w);rig.board.put(w);
            rig.twist_bones.put(w);rig.local_bounds.put(w);
        }
        Ok(())
    }
    pub fn get(r:&mut Reader<'_>,mounts:&MountSet,vault:&Arc<AttributeRuntimeVault>)->Result<Self> {
        Self::get_at_most(r,mounts,vault,REPLAY_LIMITS,None,&[])
    }
    /// A catalog of at most `scenes` looks, `palettes` palettes and `rigs` rigs, each count
    /// checked before the first of its entries is built.
    pub fn get_at_most(r:&mut Reader<'_>,mounts:&MountSet,vault:&Arc<AttributeRuntimeVault>,
        [scenes,palettes,rigs]:[usize;3],hierarchy:Option<&CharacterHierarchy>,items:&[crate::custom_graphics::ce_receive::Item])->Result<Self> {
        let mut result=Self::default();
        let count=usize::get(r)?;if count>scenes {return Err("replay character count".into());}
        for _ in 0..count {
            let category=String::get(r)?;
            if !matches!(category.as_str(),"marquee"|"livingworld"|"vehicle"|"createacharacter"|"test") {return Err("replay character namespace".into());}
            let mut recipe=CharacterRecipe::parse(&Vec::<u8>::get(r)?).map_err(|e|e.to_string())?;
            if [scenes,palettes,rigs]==REPLAY_LIMITS && category=="createacharacter" {
                check_look(&recipe,true)?;
            } else {
                admissible(&recipe)?;
            }
            if hierarchy.is_some() && recipe.customizations.as_ref().is_some_and(crate::custom_graphics::online_motion::identity_only) {
                recipe.has_customizations = false;
                recipe.customizations = None;
            }
            let selected=if items.is_empty(){Vec::new()}else{crate::custom_graphics::ce_receive::selections(&recipe)};
            if category=="createacharacter" {
                result.parts_replaced|=crate::custom_graphics::ce_receive::restore(mounts,&mut recipe,&selected,items);
                if hierarchy.is_some() && let Some(custom)=recipe.customizations.as_mut() {
                    crate::custom_graphics::unpack_online(custom);
                    crate::custom_graphics::online_motion::mark_remote(custom);
                }
                if hierarchy.is_some() && let Some(scene)=online_look::receive(mounts,&recipe) {
                    result.scenes.push(scene);
                    result.parts_replaced=true;
                    continue;
                }
                let male=recipe.customizations.as_ref().is_none_or(|c|c.is_male);
                let replaced=crate::edit_skater_character::fill_missing_parts(mounts,&mut recipe,male,&category).map_err(|e|e.to_string())?;
                if hierarchy.is_some() && std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
                    eprintln!("online: received look {} slots, defaults {:?}",recipe.components.len(),replaced);
                }
                result.parts_replaced|=!replaced.is_empty();
            }
            recipe.customizations=recipe.customizations.map(shared);
            let mut scene=crate::mounted_character_scene::own_character_scene_category(mounts,&recipe,&category).map_err(|e|e.to_string())?;
            if !selected.is_empty() {
                crate::custom_graphics::ce_receive::apply(mounts,&recipe,&mut scene,&selected,items);
                result.parts_replaced=true;
            }
            result.scenes.push(Arc::new(scene));
        }
        let count=usize::get(r)?;if count>palettes {return Err("replay palette count".into());}
        for _ in 0..count {
            let scene=Arc::clone(result.scenes.get(usize::get(r)?).ok_or("replay scene reference")?);
            let mut skinning=CharacterSkinningState::get(r)?;
            // Network catalogs have exactly one scene. Substitutions change
            // component indices and bind counts, so rebuild from local meshes.
            if result.parts_replaced && let Some(hierarchy)=hierarchy {
                skinning=scene.build_skinning_state(skinning.lod_level,hierarchy,"Hips").map_err(|e|e.to_string())?;
            }
            for part in &skinning.parts {
                let lod=scene.components.get(part.component_index).and_then(|p|p.models.get(part.model_index))
                    .and_then(|m|m.lods.get(part.lod_index)).ok_or("replay skinning part outside recipe")?;
                if part.bone_remap.iter().any(|&i|i>=skinning.hierarchy_inverse_bind_pose.len())||lod.level!=skinning.lod_level {
                    return Err("replay hierarchy remap".into());
                }
            }
            result.palettes.push(Arc::new(CharacterPalette::from_replay_skinning(scene,skinning).map_err(|e|e.to_string())?));
        }
        let count=usize::get(r)?;if count>rigs {return Err("replay skater rig count".into());}
        for _ in 0..count {
            let rig=SkaterRig {skeleton:Store::get(r)?,bind:Store::get(r)?,inverse_bind:Store::get(r)?,hips:Store::get(r)?,board:Store::get(r)?,
                twist_bones:Store::get(r)?,local_bounds:Store::get(r)?,
                rendering_skaters:crate::actor_face_playback::presentation::frame::selected_runtime::render_opacity::rendering_skaters(vault)};
            if rig.bind.len()!=rig.skeleton.parents.len()||rig.inverse_bind.len()!=rig.bind.len() {return Err("replay skater hierarchy lengths".into());}
            let count=rig.bind.len();
            if rig.hips>=count||rig.board>=count||rig.twist_bones.iter().any(|&bone|bone>=count)
                ||rig.skeleton.trajectory_bone.is_some_and(|bone|bone>=count)
                ||rig.skeleton.parts.iter().any(|part|part.bones.start>part.bones.end||part.bones.end>count)
                ||rig.skeleton.parents.iter().enumerate().any(|(bone,&parent)|parent < -1
                    || (parent>=0&&parent as usize>=bone&&rig.skeleton.trajectory_bone!=Some(parent as usize))) {
                return Err("invalid replay skater hierarchy".into());
            }
            result.rigs.push(Arc::new(rig));
        }
        Ok(result)
    }
}
pub(crate) struct Loaded {
    pub catalog:Catalog,
    pub materials:Vec<Option<Arc<Mutex<CharacterMaterialAdmission>>>>,
    pub pedestrian_palettes:Vec<Option<Arc<Mutex<CharacterPalette>>>>,
    pub vault:Arc<AttributeRuntimeVault>,pub cvars:InputCvarReferences,
}
impl Loaded {
    pub fn pedestrian_palette(&mut self,index:usize)->Result<Arc<Mutex<CharacterPalette>>> {
        let palette=self.catalog.palettes.get(index).ok_or("replay pedestrian palette index")?;
        let entry=self.pedestrian_palettes.get_mut(index).ok_or("replay pedestrian palette owner")?;
        Ok(Arc::clone(entry.get_or_insert_with(||Arc::new(Mutex::new(palette.as_ref().clone())))))
    }
    pub fn material(&mut self,index:usize,header:&[u8])->Result<Arc<Mutex<CharacterMaterialAdmission>>> {
        let current=self.materials.get_mut(index).ok_or("replay material palette index")?;
        if let Some(material)=current {return Ok(Arc::clone(material));}
        let palette=&self.catalog.palettes[index];
        let mut finalized=crate::player::mounted_recipe::finalize::FinalizedRecipeScene::new(Arc::clone(palette.scene()));
        finalized.try_finalize(3).map_err(|e|e.to_string())?;
        let mut material=CharacterMaterialAdmission::try_new(&finalized,palette,Arc::clone(&self.vault),self.cvars.clone()).map_err(|e|e.to_string())?;
        material.try_construct_from_header(header).map_err(|e|e.to_string())?;
        let material=Arc::new(Mutex::new(material));*current=Some(Arc::clone(&material));Ok(material)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(components:usize,lods:usize)->CharacterRecipe {
        CharacterRecipe {version:7,schema_name:"test".into(),category:0,memory_category:15,clone_type:3,
            components:(0..components).map(|part|CharacterComponent {name:format!("part{part}"),models:vec![CharacterModel {asset_id:part as u64,
                lods:(0..lods).map(|level|CharacterLod {level:level as u8,asset_id:level as u64,arena_asset_id:(part*8+level) as u64,material_instances:vec![]}).collect()}]}).collect(),
            has_customizations:false,customizations:None,packed_size:0}
    }

    #[test]
    fn extended_look_round_trip_leaves_a_stock_recipe_and_no_nested_stamp() {
        let mut base=recipe(1,1);
        base.components[0].name="Feet".into();
        base.has_customizations=true;
        base.customizations=Some(CharacterCustomizations::default());
        let mut exact=base.clone();
        exact.components[0].models[0].asset_id=42;
        online_look::attach(&mut base,exact.clone());
        let mut wire=CharacterRecipe::parse(&base.encode().unwrap()).unwrap();
        assert_eq!(wire.components[0].models[0].asset_id,0);
        let restored=online_look::selections(&wire).unwrap();
        assert_eq!(restored.components,exact.components);
        assert!(restored.customizations.is_none());
        assert!(shared(wire.customizations.clone().unwrap()).stamps.is_empty());
        wire.customizations.as_mut().unwrap().stamps[0].path.push('!');
        assert!(online_look::selections(&wire).is_none());
        wire.customizations.as_mut().unwrap().stamps.clear();
        exact.components[0].name="../bad".into();
        online_look::attach(&mut wire,exact);
        assert!(online_look::selections(&wire).is_none());
    }

    #[test]
    fn online_stacks_keep_peer_limits_and_matching_remaps() {
        use crate::character::CharacterSkinningPart;
        let mut local=recipe(19,2);
        local.components[0].name="Piercings".into();
        let model=local.components[0].models[0].clone();
        local.components[0].models=(0..19).map(|asset_id|CharacterModel {asset_id,..model.clone()}).collect();
        let mut look=local.clone();
        let map=OnlineParts::project(&mut look,"createacharacter",|_|true).unwrap();
        assert_eq!(local.components[0].models.len(),19);
        assert_eq!(look.components[0].models,local.components[0].models[..4]);
        assert_eq!(look.components[1..],local.components[1..]);
        let mut state=CharacterSkinningState {lod_level:0,hierarchy_inverse_bind_pose:Arc::from([]),
            parts:local.components.iter().enumerate().flat_map(|(component_index,c)|
                (0..c.models.len()).map(move |model_index|CharacterSkinningPart {
                    component_index,model_index,lod_index:0,bone_remap:vec![],fallback_bone_count:0,packed_matrix_count:0
                })).collect()};
        map.remap(&mut state);
        assert_eq!(state.parts.len(),22);
        for part in state.parts {
            assert_eq!(look.components[part.component_index].models[part.model_index],
                local.components[part.component_index].models[part.model_index]);
        }
        assert!(OnlineParts::project(&mut recipe(33,1),"createacharacter",|_|true).is_err());
    }

    #[test]
    fn online_missing_model_and_component_shift_only_their_surviving_peers() {
        let mut look=recipe(4,2);
        let sibling=look.components.remove(2).models.remove(0);
        look.components[1].models.push(sibling);
        let map=OnlineParts::project(&mut look,"createacharacter",|path|
            !path.ends_with("0001.rx2") && !path.ends_with("0008.rx2")).unwrap();
        assert_eq!(map.0,vec![vec![None],vec![None,Some((0,0))],vec![Some((1,0))]]);
        assert_eq!(look.components[0].models[0].asset_id,2);
        assert_eq!(look.components[1].models[0].asset_id,3);
        assert!(OnlineParts::project(&mut look,"createacharacter",|_|false).is_err());
    }

    #[test]
    fn online_uses_retail_shorts_only_for_a_standalone_liner() {
        let mut look=recipe(1,2);
        let pants=&mut look.components[0];
        pants.name="Pants".into();
        let liner=CharacterModel{asset_id:crate::underwear::MODEL,..pants.models[0].clone()};
        pants.models.push(liner.clone());
        let map=OnlineParts::project(&mut look,"createacharacter",|_|true).unwrap();
        assert_eq!(map.0,vec![vec![Some((0,0)),None]]);
        assert_eq!(look.components[0].models.len(),1);
        look.components[0].models=vec![liner];
        OnlineParts::project(&mut look,"createacharacter",|_|true).unwrap();
        assert_eq!(look.components[0].models[0].asset_id,crate::underwear::RETRO_SHORTS);
    }

    #[test]
    fn expanded_piercings_only_in_saved_cac() {
        let mut look=recipe(19,2);
        look.components[0].models=vec![look.components[0].models[0].clone();19];
        assert!(check_look(&look,true).is_err());
        look.components[0].name="Piercings".into();
        assert!(admissible(&look).is_err());
        assert!(check_look(&look,true).is_ok());
        look.components[0].models=vec![look.components[0].models[0].clone();28];
        assert!(check_look(&look,true).is_err());
    }

    #[test]
    fn a_look_the_size_of_the_original_ones_loads_and_a_larger_one_is_refused() {
        assert!(admissible(&recipe(19,2)).is_ok());
        assert!(admissible(&recipe(MOST_COMPONENTS+1,1)).is_err());
        assert!(admissible(&recipe(4,MOST_LODS+1)).is_err());
        assert!(admissible(&recipe(MOST_COMPONENTS,3)).is_err());
    }

    #[test]
    fn a_look_whose_names_lead_out_of_the_game_s_folders_is_refused() {
        for name in ["..","..\\..\\saves","../x","a\\..\\b","a/.. /b","x\\..."] {
            let mut look=recipe(2,1);
            look.schema_name=name.into();
            assert!(admissible(&look).is_err(),"schema {name:?}");
            let mut look=recipe(2,1);
            look.components[1].name=name.into();
            assert!(admissible(&look).is_err(),"part {name:?}");
        }
        for name in ["","test_skater","a.b","v1..2","Upper Body","part\\left"] {
            let mut look=recipe(2,1);
            look.schema_name=name.into();
            look.components[1].name=name.into();
            assert!(admissible(&look).is_ok(),"{name:?}");
        }
    }
}
