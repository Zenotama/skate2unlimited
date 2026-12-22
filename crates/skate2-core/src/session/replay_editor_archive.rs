//! Saved footage for the PC presentation recorder. The edit track is the original
//! ICELITE format; the surrounding versioned container replaces console memcard
//! and compressed DataSystem ownership, retaining every recorded presentation.
#[path="replay_editor_archive/codec.rs"]
pub(crate) mod codec;
#[path="replay_editor_archive/characters.rs"]
pub(crate) mod characters;
#[path="replay_editor_archive/records.rs"]
mod records;
use codec::{Store,Reader,Writer,Result};
use characters::{Catalog,Loaded};
use super::super::replay_session::{ReplayFrame,RecordedWorld};
use crate::{presentation_restore::{PresentationSubmission,skater::SkaterFrame},
    challenge::replay::ReplaySystem,attribute_runtime::AttributeRuntimeVault,
    input_cvar_runtime::InputCvarReferences,SelectedPedestrianVisual,SelectedVehicleVisual};
use skate2_formats::{ice_camera::editor::EditableTake,mount::MountSet};
use std::{collections::BTreeMap,sync::Arc};

/// Version 2 adds the world location (`SerializeReplayDataToDataBuffer` writes
/// `sGameInfo.additionalWorldLocation`); a version 1 archive plays in the main world.
// Version 3 records the held clothing dirt separately from the fading damage.
// Version 5 records the two independent deck poses on broken frames only.
// Version 6 adds the local skater's scored injuries only on damaged frames.
// Unlimited version 7 retains the simulated poses, including shoe-only bails.
// Version 9 appends waist and sparse particle records after the v8 fields.
// Version 10 keeps every footprint in the trail and a directional head code.
const MAGIC:&[u8;8]=b"SK2PCR10";
const MAGIC_V9:&[u8;8]=b"SK2PCR09";
const MAGIC_V8:&[u8;8]=b"SK2PCR08";
const MAGIC_V7:&[u8;8]=b"SK2PCR07";
const MAGIC_V6:&[u8;8]=b"SK2PCR06";
const MAGIC_V5:&[u8;8]=b"SK2PCR05";
const MAGIC_V4:&[u8;8]=b"SK2PCR04";
const MAGIC_V3:&[u8;8]=b"SK2PCR03";
const MAGIC_V2:&[u8;8]=b"SK2PCR02";
const MAGIC_V1:&[u8;8]=b"SK2PCR01";
pub(super) struct Archive {
    pub take:EditableTake,
    pub film_pack:bool,
    /// The `fe_locations` key of the additional world the footage was recorded in.
    pub world_location:Option<u64>,
    pub hull_states:Vec<u8>,
    pub index:ReplaySystem,
    pub frames:BTreeMap<u32,Arc<ReplayFrame>>,
}

fn put_vehicle(v:&SelectedVehicleVisual,w:&mut Writer,c:&mut Catalog) {
    v.entity_id.put(w);v.model_key.put(w);v.recipe_id.put(w);c.scene(&v.scene).put(w);
    v.pose_name.put(w);v.transform.put(w);v.wheels.put(w);v.colours.put(w);v.irradiance.put(w);
    v.opacity_parameters.put(w);v.opacity_settings.put(w);v.simulation_center_velocity.put(w);
}
fn get_vehicle(r:&mut Reader<'_>,c:&Catalog)->Result<SelectedVehicleVisual> {
    let entity_id=Store::get(r)?;let model_key=Store::get(r)?;let recipe_id=Store::get(r)?;
    let scene=Arc::clone(c.scenes.get(usize::get(r)?).ok_or("replay vehicle scene")?);
    Ok(SelectedVehicleVisual {entity_id,model_key,recipe_id,scene,pose_name:Store::get(r)?,transform:Store::get(r)?,
        wheels:Store::get(r)?,wheel_radius:0.,colours:Store::get(r)?,irradiance:Store::get(r)?,opacity_parameters:Store::get(r)?,
        opacity_settings:Store::get(r)?,simulation_center_velocity:Store::get(r)?})
}
fn put_pedestrian(v:&SelectedPedestrianVisual,w:&mut Writer,c:&mut Catalog)->Result<()> {
    v.spawn_opacity.put(w);v.entity_id.put(w);v.recipe_id.put(w);v.model_key.put(w);
    c.borrowed_palette(&*v.palette.lock().map_err(|_|"replay pedestrian palette lock")?).put(w);
    v.colours.put(w);v.irradiance.put(w);v.position.put(w);v.material_lod_distance.put(w);
    v.geometry_lod_squared.put(w);v.hierarchy.as_ref().put(w);v.pose.put(w);v.transform.put(w);
    v.local_bounds.put(w);v.bounds_center.put(w);v.world_bounds.put(w);
    v.opacity_parameters.put(w);v.opacity_settings.put(w);v.simulation_center_velocity.put(w);Ok(())
}
fn get_pedestrian(r:&mut Reader<'_>,c:&mut Loaded)->Result<SelectedPedestrianVisual> {
    let spawn_opacity=Store::get(r)?;let entity_id=Store::get(r)?;let recipe_id=Store::get(r)?;let model_key=Store::get(r)?;
    let index=usize::get(r)?;
    let palette=c.pedestrian_palette(index)?;
    let colours=Store::get(r)?;let irradiance=Store::get(r)?;let position=Store::get(r)?;let material_lod_distance=Store::get(r)?;
    let geometry_lod_squared=Store::get(r)?;
    let hierarchy:Arc<crate::character::CharacterHierarchy>=Arc::new(Store::get(r)?);
    let pose:Option<Arc<[crate::animation::AnimationMatrix]>>=Store::get(r)?;
    if pose.as_ref().is_none_or(|pose|pose.len()!=hierarchy.bone_names.len()) {
        return Err("invalid replay pedestrian hierarchy pose".into());
    }
    let transform=Store::get(r)?;
    Ok(SelectedPedestrianVisual{guard_forward:None,spawn_opacity,foot_contacts:0,entity_id,recipe_id,model_key,palette,
        colours,irradiance,position,material_lod_distance,geometry_lod_squared,hierarchy,pose,transform,
        local_bounds:Store::get(r)?,bounds_center:Store::get(r)?,world_bounds:Store::get(r)?,
        opacity_parameters:Store::get(r)?,opacity_settings:Store::get(r)?,simulation_center_velocity:Store::get(r)?})
}
// The render rows are world-space snapshots, not inputs to a new simulation.
// Each active slot preserves the original f32 bits, including spin and age.
#[derive(Default)]
struct BailRows {
    parts: [[[f32; 4]; 3]; 6],
    shoes: [[[f32; 4]; 2]; 2],
    deposits: [[f32; 4]; 24],
    has_trail:bool,
}
impl BailRows {
    fn put(frame: &ReplayFrame, w: &mut Writer) {
        let mut mask = 0_u8;
        for (i, pose) in frame.separated[..5].iter().enumerate() {
            if pose[0][3] != 0. { mask |= 1 << i; }
        }
        for (i, pose) in frame.footwear.iter().enumerate() {
            if pose[0][3] != 0. { mask |= 1 << (5+i); }
        }
        if frame.blood[0][3]>0. { mask |= 128; }
        mask.put(w);
        for (i, pose) in frame.separated[..5].iter().enumerate() {
            if mask & (1 << i) != 0 { pose.put(w); }
        }
        for (i, pose) in frame.footwear.iter().enumerate() {
            if mask & (1 << (5+i)) != 0 { pose.put(w); }
        }
        if mask & 128 != 0 {
            let count=frame.blood.chunks_exact(2).take_while(|p| p[0][3]>0.).count();
            (count as u8).put(w);
            for row in &frame.blood[..2*count] {row.put(w);}
        }
    }

    fn read(r: &mut Reader<'_>, version:u8) -> Result<Self> {
        let mask = u8::get(r)?;
        let mut rows = Self::default();
        // Reject invalid cut indices before they reach the palette lookup.
        for (i, first) in [3_u8, 7, 16, 20, 1].into_iter().enumerate() {
            if mask & (1 << i) == 0 { continue; }
            let pose = &mut rows.parts[i];
            *pose = Store::get(r)?;
            let last = if i == 4 { first } else { first + 2 };
            let tag=pose[0][3];
            if !(first..=last).any(|id| f32::from(id) == tag.floor())
                || (tag.fract()!=0. && (version<9 || tag.fract()>0.4375 || (tag*16.).fract()!=0.))
                || !pose.iter().flatten().all(|x| x.is_finite()) {
                return Err("invalid detached part pose".into());
            }
        }
        for (i, pose) in rows.shoes.iter_mut().enumerate() {
            if mask & (1 << (5+i)) == 0 { continue; }
            *pose = Store::get(r)?;
            if pose[0][3] != 26. || !pose.iter().flatten().all(|x| x.is_finite()) {
                return Err("invalid loose shoe pose".into());
            }
        }
        rows.has_trail=version>=10 && mask & 128 != 0;
        if version < 10 && mask & 128 != 0 {
            rows.deposits = Store::get(r)?;
            if !rows.deposits.iter().flatten().all(|x| x.is_finite()) {
                return Err("invalid replay deposit".into());
            }
        }
        Ok(rows)
    }
}

fn put_frame(frame:&ReplayFrame,w:&mut Writer,c:&mut Catalog)->Result<()> {
    let v=&frame.visual;v.tick.put(w);v.sim_rate.put(w);v.camera.put(w);v.living_world.put(w);
    v.skaters.len().put(w);
    for skater in &v.skaters {
        c.rig(&skater.rig).put(w);c.palette(&skater.palette).put(w);skater.header.put(w);
        skater.pose.put(w);skater.twist_ratios.put(w);skater.materials.is_some().put(w);
        skater.dirt.put(w);
        [0.0_f32; 4].put(w); // Reserved in archives with legacy pose data.
    }
    frame.local_skater.put(w);frame.players_recipe.put(w);frame.audio.put(w);
    frame.world.dynamic_objects.put(w);frame.world.vehicles.len().put(w);
    for v in &frame.world.vehicles {put_vehicle(v,w,c);}
    frame.world.pedestrians.len().put(w);
    for p in &frame.world.pedestrians {put_pedestrian(p,w,c)?;}
    frame.world.traffic_lights.put(w);
    frame.deck.broken.put(w);
    if frame.deck.broken {
        frame.deck.split.put(w);
        frame.deck.pieces.put(w);
        frame.deck.angles.put(w);
    }
    let injured = frame.injuries != [0; 25];
    injured.put(w);
    if injured { frame.injuries.put(w); }
    BailRows::put(frame, w);
    for pose in &frame.headwear {
        let active=pose[0][3]!=0.;
        active.put(w);
        if active {pose.put(w);}
    }
    let waist=frame.separated[5];
    let split=waist[0][3]>0.;
    split.put(w);
    if split {waist.put(w);}
    let mut mask=0u32;
    for (i,drop) in frame.spray.iter().enumerate(){if drop[0][3]>0. {mask|=1<<i;}}
    mask.put(w);
    for (i,drop) in frame.spray.iter().enumerate(){if mask&(1<<i)!=0 {drop.put(w);}}
    let soft=frame.soft.iter().any(|row|row[3]!=0.);
    soft.put(w);
    if soft {frame.soft.put(w);}
    if frame.separated[5][0][3]>0. {frame.pelvis_legs.put(w);}
    Ok(())
}
fn get_frame(r:&mut Reader<'_>,c:&mut Loaded,version:u8)->Result<ReplayFrame> {
    let has_dirt = version >= 3;
    let has_legacy_pose = version >= 4;
    let has_deck = version >= 5;
    let has_injuries = version >= 6;
    let tick=Store::get(r)?;let sim_rate=Store::get(r)?;let camera=Store::get(r)?;let living_world=Store::get(r)?;
    let count=usize::get(r)?;if count==0||count>256 {return Err("replay skater count".into());}
    let mut skaters=Vec::with_capacity(count);
    for _ in 0..count {
        let rig=Arc::clone(c.catalog.rigs.get(usize::get(r)?).ok_or("replay rig reference")?);
        let index=usize::get(r)?;
        let mut palette=Arc::clone(c.catalog.palettes.get(index).ok_or("replay palette reference")?);
        if !palette.has_deck_bone() {
            let mut recorded=(*palette).clone();recorded.set_deck_bone(rig.board);
            palette=Arc::new(recorded);c.catalog.palettes[index]=Arc::clone(&palette);
        }
        let header:[u8;208]=Store::get(r)?;let pose:Vec<skate2_formats::andale::AndaleSqt>=Store::get(r)?;
        if pose.len()!=rig.bind.len() {return Err("replay skater pose length".into());}
        let twist_ratios=Store::get(r)?;
        let materials=if bool::get(r)? {Some(c.material(index,&header)?)} else {None};
        let dirt=if has_dirt {u8::get(r)?} else {
            crate::character::palette::BailAppearance::from_frame(&header,0).peak()
        };
        let legacy_pose: [f32; 4]=if has_legacy_pose {Store::get(r)?} else {[0.0; 4]};
        if legacy_pose.iter().any(|v|!v.is_finite()) {return Err("invalid replay lower-body pose".into());}
        skaters.push(SkaterFrame {plus:None,rig,palette,header,dirt,pose,twist_ratios,materials});
    }
    let local_skater=usize::get(r)?;let players_recipe:Vec<bool>=Store::get(r)?;
    if local_skater>=skaters.len()||players_recipe.len()!=skaters.len() {return Err("replay player roster".into());}
    let audio=Store::get(r)?;let dynamic_objects=Store::get(r)?;
    let count=usize::get(r)?;if count>4096 {return Err("replay vehicle count".into());}
    let vehicles=(0..count).map(|_|get_vehicle(r,&c.catalog)).collect::<Result<Vec<_>>>()?;
    let count=usize::get(r)?;if count>4096 {return Err("replay pedestrian count".into());}
    let pedestrians=(0..count).map(|_|get_pedestrian(r,c)).collect::<Result<Vec<_>>>()?;
    let traffic_lights=Store::get(r)?;
    let mut deck=crate::deck_break::Pose::default();
    if has_deck && bool::get(r)? {
        deck.broken=true;
        deck.split=Store::get(r)?;
        deck.pieces=Store::get(r)?;
        deck.angles=Store::get(r)?;
        if !(-0.187..=0.187).contains(&deck.split)
            || !deck.pieces.iter().flatten().chain(&deck.angles).all(|v|v.is_finite()) {
            return Err("invalid recorded deck pose".into());
        }
    }
    let injuries: [u8; 25] = if has_injuries && bool::get(r)? { Store::get(r)? } else { [0; 25] };
    if injuries.iter().enumerate().any(|(i,&level)| level > 6 && !(i==23 && ((version==9 && level==7) || (version>=10 && level<=86)))) { return Err("invalid recorded injury".into()); }
    let mut injuries=injuries;
    if version==9 && injuries[23]==7 { injuries[23]=23; }
    let mut rows = if version >= 7 { BailRows::read(r,version)? } else { BailRows::default() };
    let mut blood=[[0_f32;4];384];
    if rows.has_trail {
        let count=usize::from(u8::get(r)?);
        if !(1..=192).contains(&count){return Err("invalid trail length".into());}
        for pair in blood[..count*2].chunks_exact_mut(2) {
            pair[0]=Store::get(r)?;
            pair[1]=Store::get(r)?;
            if !(0.0..=0.66).contains(&pair[0][3]) || !pair.iter().flatten().all(|x|x.is_finite()){
                return Err("invalid trail footprint".into());
            }
        }
    } else if version<10 {blood[..24].copy_from_slice(&rows.deposits);}
    let mut headwear=[[[0_f32;4];2];2];
    if version>=8 {
        for (i,pose) in headwear.iter_mut().enumerate(){
            if bool::get(r)? {
                *pose=Store::get(r)?;
                if pose[0][3]!=27.+i as f32 || !pose.iter().flatten().all(|x|x.is_finite()){
                    return Err("invalid replay headwear pose".into());
                }
            }
        }
    }
    let mut spray=[[[0_f32;4];2];32];
    if version>=9 {
        if bool::get(r)? {
            let waist=&mut rows.parts[5];
            *waist=Store::get(r)?;
            let id=waist[0][3];
            if !(14.0..=14.4375).contains(&id) || (id*16.).fract()!=0. ||
                !waist.iter().flatten().all(|x|x.is_finite()) {return Err("invalid replay waist".into());}
        }
        let mask=u32::get(r)?;
        for (i,drop) in spray.iter_mut().enumerate(){
            if mask&(1<<i)==0 {continue;}
            *drop=Store::get(r)?;
            if !(0.0..=0.2).contains(&drop[0][3]) || !drop.iter().flatten().all(|x|x.is_finite()){
                return Err("invalid replay droplet".into());
            }
        }
    }
    let soft:[[f32;4];32]=if version>=10 && bool::get(r)? {Store::get(r)?}else{[[0.;4];32]};
    if soft.iter().any(|p| !p.iter().all(|v|v.is_finite()) || !matches!(p[3],0.|1.|2.|3.)) {
        return Err("invalid replay soft part".into());
    }
    let pelvis_legs:[[f32;4];6]=if version>=10 && rows.parts[5][0][3]>0. {
        Store::get(r)?
    } else {[[0.;4];6]};
    if pelvis_legs.iter().any(|p|!p.iter().all(|x|x.is_finite()) || !matches!(p[3],0.|1.)) {
        return Err("invalid recorded leg pose".into());
    }
    Ok(ReplayFrame {pelvis_legs,soft,spray,headwear,footwear: rows.shoes,separated: rows.parts,blood,injuries,deck,visual:PresentationSubmission {camera,pip_camera:None,skaters,living_world,tick,sim_rate},audio,
        world:RecordedWorld {dynamic_objects,vehicles,pedestrians,traffic_lights},local_skater,players_recipe})
}

pub(super) fn encode(take:&EditableTake,film_pack:bool,world_location:Option<u64>,hull_states:Vec<u8>,
    index:&ReplaySystem,frames:&BTreeMap<u32,Arc<ReplayFrame>>,start:u32)->Result<Vec<u8>> {
    let mut catalog=Catalog::default();let mut payload=Writer::default();
    let frame_numbers: Vec<_> = index.frames().skip_while(|&frame| frame < start).collect();
    frame_numbers.len().put(&mut payload);
    for frame in frame_numbers {
        frame.put(&mut payload);
        put_frame(frames.get(&frame).ok_or("save replay frame missing")?,&mut payload,&mut catalog)?;
    }
    let mut output=Writer(MAGIC.to_vec());take.serialize().put(&mut output);
    film_pack.put(&mut output);world_location.unwrap_or(u64::MAX).put(&mut output);
    hull_states.put(&mut output);catalog.put(&mut output)?;
    output.0.extend_from_slice(&payload.0);
    let crc=skate2_formats::skater_profile::native_crc(&output.0);crc.put(&mut output);
    Ok(output.0)
}
pub(super) fn decode(data:&[u8],mounts:&MountSet,vault:&Arc<AttributeRuntimeVault>,cvars:&InputCvarReferences)->Result<Archive> {
    let length=data.len().checked_sub(4).ok_or("truncated replay header")?;
    let crc=u32::from_be_bytes(data[length..].try_into().map_err(|_|"replay checksum length")?);
    if skate2_formats::skater_profile::native_crc(&data[..length])!=crc {return Err("replay checksum mismatch".into());}
    let mut r=Reader::new(&data[..length]);
    let magic=r.bytes(8)?;
    let version = match magic {
        v if v == MAGIC => 10,
        v if v == MAGIC_V9 => 9,
        v if v == MAGIC_V8 => 8,
        v if v == MAGIC_V7 => 7,
        v if v == MAGIC_V6 => 6,
        v if v == MAGIC_V5 => 5,
        v if v == MAGIC_V4 => 4,
        v if v == MAGIC_V3 => 3,
        v if v == MAGIC_V2 => 2,
        v if v == MAGIC_V1 => 1,
        _ => return Err("unsupported replay archive version".into()),
    };
    let located = version >= 2;
    let take=EditableTake::parse(&Vec::<u8>::get(&mut r)?)?;
    let film_pack=bool::get(&mut r)?;
    let world_location=if located {Some(u64::get(&mut r)?).filter(|&key|key!=u64::MAX)} else {None};
    let hull_states=Vec::<u8>::get(&mut r)?;
    if hull_states.len()<12 || u32::from_be_bytes(hull_states[..4].try_into().unwrap())!=3
        || u32::from_be_bytes(hull_states[8..12].try_into().unwrap()) as usize>(hull_states.len()-12)/12 {
        return Err("invalid replay dynamic hull states".into());
    }
    if !take.length().is_finite()||take.length()<1.5 {
        return Err("invalid replay editing parameters".into());
    }
    let catalog=Catalog::get(&mut r,mounts,vault)?;
    let materials=vec![None;catalog.palettes.len()];
    let pedestrian_palettes=vec![None;catalog.palettes.len()];
    let mut catalog=Loaded {catalog,materials,pedestrian_palettes,vault:Arc::clone(vault),cvars:cvars.clone()};
    let count=usize::get(&mut r)?;if count==0||count>crate::challenge::replay::MAX_FRAMES {return Err("replay frame count".into());}
    let mut index=ReplaySystem::default();let mut frames=BTreeMap::new();
    for _ in 0..count {
        let number=u32::get(&mut r)?;if !index.store_frame(number).0 {return Err("replay frame order".into());}
        frames.insert(number,Arc::new(get_frame(&mut r,&mut catalog,version)?));
    }
    // Pins can retain old footage across gaps longer than the ring's normal
    // duration. Validate against the saved frame span, without a time cap.
    let span=(index.last_frame_number_written()-index.oldest_frame_number_written()) as f32*(1.0/60.0);
    if take.length()!=span.max(1.5) {return Err("replay edit track does not match recorded frame span".into());}
    if r.offset!=r.data.len() {return Err("trailing replay data".into());}
    Ok(Archive {take,film_pack,world_location,hull_states,index,frames})
}
