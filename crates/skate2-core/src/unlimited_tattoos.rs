//! Typed Skate 3-style tattoo choices and the original ASI's save markers.
use crate::{
    character::CharacterScene,
    custom_graphics::{self, Image, artwork::{self, read_logo, read_logo_path}},
};
use skate2_formats::{
    big::djb2, cac_parts::CacPartDb, mount::{MountSet, MountedBig},
    recipe::customizations::{CharacterCustomizations, Colour, TextureStamp},
    skater_profile::CacPartId,
};
use std::{path::Path, sync::{Arc, OnceLock}};

pub(crate) mod placement;
mod surface;

pub(crate) use surface::Patch as LivePatch;
use placement::{Ink, Placement};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const FIRST_KEY: i32 = -3316;
const FIRST_STAMP: u8 = 0x80;
const CLOSET_STAMPS: [u8; 2] = [0xa0, 0xb0];
pub(crate) const NATIVE_ZONES: usize = 6;
const FRONT_TORSO: usize = 2;
const ZONES: usize = 12;
pub(crate) const LAYER:u8=ZONES as u8;
pub(crate) const EXTRA_ZONES: [&str; 6] = ["#Face", "#Neck", "#Left Hand", "#Right Hand", "#Left Palm", "#Right Palm"];
const MARKER: u64 = u64::from_le_bytes(*b"LogoTat1");
const ATLAS: u64 = 0x0000_1365_03e3_87e6;
const TATTOO_CATALOG: &str = "data\\content\\tattoos\\skate3.txt";
const RETAIL_LOGO_BASE: u64 = 0x536b_334c_0000_0000;
const LOCAL_BASE: u64 = u64::from_be_bytes(*b"LocalTat");
pub(crate) const STOCK_BASE: u64 = u64::from_be_bytes(*b"Sk2Tat00");
pub(crate) const SOURCES: [&str; 7] = [
    "#Skate 3 Tribal", "#Skate 3 Animal", "#Skate 3 Stylish", "#Skate 2 Base",
    "#Custom Graphics", "#Skate 2 Logos", "#Skate 3 Logos",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Design {
    pub artwork: u64,
    pub placement: Placement,
}

#[derive(Clone, Debug)]
pub(crate) struct Choice {
    pub artwork: u64,
    pub thumbnail: String,
}

struct Imported {
    id: u64,
    name: String,
    source: usize,
}

static IMPORTED: OnceLock<Vec<Imported>> = OnceLock::new();

pub fn mount(mounts: &MountSet, custom: &Path) {
    let path = custom.join("Tattoos.big");
    if !path.is_file() {
        return;
    }
    let data = (|| -> Result<_> {
        let archive = MountedBig::open(path, false)?;
        let manifest = String::from_utf8(archive.read_path(TATTOO_CATALOG)?)?;
        let designs = manifest.lines().filter_map(|line| {
            let mut fields = line.split_ascii_whitespace();
            let name = fields.next()?;
            let id = u64::from_str_radix(fields.next()?, 16).ok()?;
            let source = match fields.next().and_then(|value| value.parse::<u8>().ok()).unwrap_or(3) {
                1 => 0,
                2 => 1,
                0 | 3 => 2,
                _ => return None,
            };
            (name.starts_with("tattoo_") && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && source < 3)
                .then(|| Imported { id, name: name.to_owned(), source })
        }).collect::<Vec<_>>();
        if designs.is_empty() {
            return Err("the Skate 3 tattoo manifest has no designs".into());
        }
        mounts.push_dlc(archive);
        Ok(designs)
    })();
    match data {
        Ok(designs) => { let _ = IMPORTED.set(designs); }
        Err(error) => eprintln!("Tattoos: {error}"),
    }
}

pub(crate) fn installed() -> bool {
    IMPORTED.get().is_some()
}

pub(crate) fn gallery(db: &CacPartDb, slots: &custom_graphics::Slots, source: usize) -> Vec<Choice> {
    match source {
        0..=2 => IMPORTED.get().into_iter().flatten().filter(|design| design.source == source).map(|design| Choice {
            artwork: design.id, thumbnail: format!("fe\\cas\\tattoos\\{}", design.name),
        }).collect(),
        3 => (0..8).map(|cell| Choice {
            artwork: STOCK_BASE + cell, thumbnail: format!("fe\\cas\\tattoo\\tattoo{}", cell + 1),
        }).collect(),
        4 => slots.iter().enumerate().filter(|(_, image)| image.is_some()).map(|(index, _)| Choice {
            artwork: LOCAL_BASE + index as u64, thumbnail: format!("fe\\cas\\logos\\usergen_logo_{}", index % 4 + 1),
        }).collect(),
        5 => db.parts_in_slot(10).filter_map(|part| {
            let name = db.attribute(part, 36).ok()?;
            if name.contains("logoEmpty") { return None }
            let artwork = custom_graphics::stock_logo_texture(part.material_id)?;
            Some(Choice { artwork, thumbnail: format!("fe\\cas\\logos\\logo_object_{name}").to_ascii_lowercase() })
        }).collect(),
        _ => custom_graphics::skate3_logos().iter().map(|name| Choice {
            artwork: RETAIL_LOGO_BASE | u64::from(djb2(name.as_bytes())), thumbnail: format!("fe\\cas\\customgraphics\\{name}"),
        }).collect(),
    }
}

pub(crate) fn preview_parts(db: &CacPartDb, male: bool, parts: &mut [CacPartId; 26]) {
    let shorts = if male {
        CacPartId { model: 0xaa7c_e07f_1254_8bb0, material: 0x0000_5a00_03e3_87e5 }
    } else {
        CacPartId { model: 0x8161_7f5e_a6ca_6393, material: 0x0000_10a4_03e3_87e5 }
    };
    if db.find(15, shorts.model, shorts.material).is_some() {
        parts[15] = shorts;
    }
    let gender = if male { "male" } else { "female" };
    if let Some(part) = db.parts_in_slot(23).find(|part| {
        !matches!(part.skinned, 0 | u8::MAX) && db.string(part.attributes[13]).ok() == Some(gender)
    }) {
        parts[22] = CacPartId::invalid();
        parts[23] = CacPartId { model: part.model_id, material: part.material_id };
    }
}

pub(crate) fn local_slot(stamp: &TextureStamp) -> Option<usize> {
    logo_zone(stamp)?;
    stamp.stamp_material_id.checked_sub(LOCAL_BASE).filter(|&slot| slot < custom_graphics::COUNT as u64).map(|slot| slot as usize)
}

fn closet_stamp(stamp: &TextureStamp, male: bool) -> Option<u8> {
    let zone = stamp.key.checked_sub(CLOSET_STAMPS[usize::from(!male)])?;
    if stamp.model_id!=MARKER{return None;}
    match zone{z if z<LAYER=>Some(z),z if (32..32+LAYER).contains(&z)=>Some(z-32+LAYER),_=>None}
}

pub(crate) fn remove_closet_stamps(custom: &mut CharacterCustomizations) {
    custom.stamps.retain(|stamp| closet_stamp(stamp, true).is_none() && closet_stamp(stamp, false).is_none());
}

pub(crate) fn store_gender(custom: &mut CharacterCustomizations) {
    let male = custom.is_male;
    let start = CLOSET_STAMPS[usize::from(!male)];
    let designs: [Option<Design>; 2*ZONES] = std::array::from_fn(|zone| worn_logo(custom, zone as u8));
    custom.stamps.retain(|stamp| closet_stamp(stamp, male).is_none() && logo_zone(stamp).is_none());
    custom.colours.retain(|colour| !is_legacy_logo(colour));
    for (zone, design) in designs.into_iter().enumerate() {
        if let Some(design) = design {
            let mut stamp = logo_stamp(zone as u8, design);
            stamp.key = start + (zone as u8%LAYER) + if zone>=ZONES{32}else{0};
            custom.stamps.push(stamp);
        }
    }
    custom.stamp_capacity = custom.stamp_capacity.max(custom.stamps.len() as u32);
}

pub(crate) fn restore_gender(custom: &mut CharacterCustomizations) {
    let male = custom.is_male;
    for stamp in &mut custom.stamps {
        if let Some(zone) = closet_stamp(stamp, male) {
            stamp.key = FIRST_STAMP + zone;
        }
    }
}

pub(crate) fn is_placement_stamp(stamp: &TextureStamp) -> bool {
    logo_zone(stamp).is_some()
}

pub(crate) fn apply(
    mounts: &MountSet,
    scene: &mut CharacterScene,
    active: Option<u8>,
    patches: &mut Vec<LivePatch>,
) {
    let Some(custom) = &mut scene.customizations else { return };
    let layers:[Option<Design>;2*ZONES]=std::array::from_fn(|i|worn_logo(custom,i as u8));
    // Process one cell per region so adding another design never consumes a
    // second retail atlas slot. Keep the edited layer live in either order.
    let selected:[usize;ZONES]=std::array::from_fn(|i|{
        if layers[i+ZONES].is_some() && (active!=Some(i as u8)||layers[i].is_none()){i+ZONES}else{i}
    });
    let choices=selected.map(|i|layers[i]);
    let active=active.map(|zone|zone%LAYER);
    if choices.iter().all(Option::is_none) {
        return;
    }
    custom.colours.retain(|entry| !is_legacy_logo(entry));
    for (zone, design) in layers.iter().enumerate() {
        if let Some(design) = design && !custom.stamps.iter().any(|stamp| logo_zone(stamp) == Some(zone as u8)) {
            custom.stamps.push(logo_stamp(zone as u8, *design));
        }
    }
    custom.stamp_capacity = custom.stamp_capacity.max(custom.stamps.len() as u32);
    let slot = scene.textures.iter().position(|asset| asset.source_asset_id == ATLAS);
    let stock = slot.and_then(|i| {
        let texture = &scene.textures[i].texture;
        artwork::decode(texture.pixel_format, texture.linear_levels.first()?).ok()
    });
    let load=|design:Design|read_artwork(mounts,stock.as_ref(),custom,design.artwork).ok().and_then(Ink::new);
    let inks=selected.map(|i|{
        let mut ink=load(layers[i]?)?;
        let other=if i>=ZONES{i-ZONES}else{i+ZONES};
        if let Some(design)=layers[other] && let Some(second)=load(design){
            ink.other=Some((Box::new(second),design.placement,i<ZONES));
        }
        Some(Arc::new(ink))
    });
    if let Some((slot, atlas)) = slot.zip(stock) {
        apply_atlas(atlas, custom, &mut scene.textures[slot], &choices, &inks, active, patches);
    }
    if choices[FRONT_TORSO].is_some() || choices[NATIVE_ZONES..].iter().any(Option::is_some) {
        surface::apply(scene, &choices, &inks, active, patches);
    }
}

fn read_artwork(mounts: &MountSet, stock: Option<&Image>, custom: &CharacterCustomizations, id: u64) -> Result<Image> {
    if let Some(cell) = id.checked_sub(STOCK_BASE).filter(|&i| i < 8) {
        let atlas = stock.ok_or("missing stock tattoo atlas")?;
        let (origin, size) = cell_bounds(atlas, cell as u8);
        let mut image = surface::crop(atlas, origin, size);
        for pixel in &mut image.pixels {
            let ink = 255 - pixel[0].min(pixel[1]).min(pixel[2]);
            *pixel = [0, 0, 0, ink];
        }
        return Ok(image);
    }
    if let Some(index) = id.checked_sub(LOCAL_BASE).filter(|index| *index < custom_graphics::COUNT as u64) {
        return custom_graphics::tattoo_artwork(custom, index as usize)
            .ok_or_else(|| "custom slot empty".into());
    }
    if let Some(design) = IMPORTED.get().and_then(|all| all.iter().find(|design| design.id == id)) {
        return read_logo_path(mounts, &format!("data\\content\\tattoos\\{}.rx2", design.name));
    }
    if id & 0xffff_ffff_0000_0000 == RETAIL_LOGO_BASE
        && let Some(name) = custom_graphics::skate3_logo_id(id as u32)
    {
        return read_logo_path(mounts, &format!("data\\content\\customgraphics\\{name}.rx2"));
    }
    read_logo(mounts, id)
}

fn marker_key(zone: u8) -> i32 {
    FIRST_KEY + i32::from(zone)
}
fn is_legacy_logo(c: &Colour) -> bool {
    (FIRST_KEY..FIRST_KEY + NATIVE_ZONES as i32).contains(&c.key) && c.model_id == MARKER
}
fn logo_zone(stamp: &TextureStamp) -> Option<u8> {
    let zone = stamp.key.checked_sub(FIRST_STAMP)?;
    (usize::from(zone) < 2*ZONES && stamp.model_id == MARKER).then_some(zone)
}
pub(crate) fn worn_logo(custom: &CharacterCustomizations, zone: u8) -> Option<Design> {
    custom
        .stamps
        .iter()
        .find(|stamp| logo_zone(stamp) == Some(zone))
        .map(|stamp| Design {
            artwork: stamp.stamp_material_id,
            placement: Placement::read(&stamp.path),
        })
        .or_else(|| {
            custom
                .colours
                .iter()
                .find(|c| is_legacy_logo(c) && c.key == marker_key(zone))
                .map(|c| Design {
                    artwork: c.material_id,
                    placement: Placement::default(),
                })
        })
}
fn logo_stamp(zone: u8, design: Design) -> TextureStamp {
    TextureStamp {
        key: FIRST_STAMP + zone,
        path: design.placement.write(),
        model_id: MARKER,
        material_id: 0,
        stamp_material_id: design.artwork,
        user_generated: false,
    }
}

pub(crate) fn set_design(custom: &mut CharacterCustomizations, zone: u8, design: Option<Design>) {
    let key = marker_key(zone);
    custom
        .colours
        .retain(|c| !is_legacy_logo(c) || c.key != key);
    custom.stamps.retain(|stamp| logo_zone(stamp) != Some(zone));
    let region=zone%LAYER;
    if let Some(stamp) = custom.embedded.iter_mut().find(|v| v[0] == region) {
        stamp[1] = 8;
    } else if design.is_some() && usize::from(region) < NATIVE_ZONES {
        custom.embedded.push([region, 8]);
        custom.embedded_capacity = custom.embedded_capacity.max(custom.embedded.len() as u32);
    }
    if let Some(design) = design {
        custom.stamps.push(logo_stamp(zone, design));
    }
    custom.stamp_capacity = custom.stamp_capacity.max(custom.stamps.len() as u32);
}

fn cell_bounds(atlas: &Image, cell: u8) -> ([usize; 2], [usize; 2]) {
    let (width, height) = (atlas.width / 4, atlas.height / 2);
    (
        [
            usize::from(cell % 4) * width,
            usize::from(cell / 4) * height,
        ],
        [width, height],
    )
}

fn apply_atlas(
    mut atlas: Image,
    custom: &mut CharacterCustomizations,
    target: &mut crate::character::CharacterTextureAsset,
    choices: &[Option<Design>; ZONES],
    artwork: &[Option<Arc<Ink>>; ZONES],
    active: Option<u8>,
    patches: &mut Vec<surface::Patch>,
) {
    if atlas.width < 32 || atlas.height < 32 {
        return;
    }
    if custom.embedded.iter().any(|&[zone, _]| {
        let index = usize::from(zone);
        index != FRONT_TORSO && artwork.get(index).is_some_and(Option::is_some)
    }) {
        // A 1K preview atlas still gives each of the eight cells 256x512 pixels.
        // Never downsample original game textures or change the local editor.
        let minimum = if custom_graphics::online_motion::remote(custom) { 1024 } else { 2048 };
        let dims = [atlas.width, atlas.height].map(|side| side.max(minimum));
        atlas = surface::upscale(atlas, dims);
    }
    let mut motion = surface::Motion::default();
    let mut occupied = [false; 8];
    for &[zone, cell] in &custom.embedded {
        if choices.get(usize::from(zone)).is_none_or(Option::is_none) && cell < 8 {
            occupied[usize::from(cell)] = true;
        }
    }
    let mut painted = false;
    for [zone, current] in &mut custom.embedded {
        let index = usize::from(*zone);
        if index == FRONT_TORSO && choices[index].is_some() {
            *current = 8;
            continue;
        }
        let Some((design, ink)) = choices
            .get(index)
            .copied()
            .flatten()
            .zip(artwork.get(index).and_then(Option::as_ref))
        else {
            continue;
        };
        let Some(cell) = occupied.iter().position(|&used| !used) else {
            break;
        };
        let (origin, size) = cell_bounds(&atlas, cell as u8);
        let patch = surface::Patch::cell(origin, size, ink.clone());
        let painted_cell = patch.render(design.placement);
        surface::paste(&mut atlas, origin, &painted_cell);
        if active == Some(*zone) {
            patches.push(patch);
        } else if active.is_none() {
            motion.add(patch, design.placement);
        }
        occupied[cell] = true;
        *current = cell as u8;
        painted = true;
    }
    if painted {
        target.animation = motion.plan(&atlas, target.texture.guid);
        custom_graphics::replace_texture(&mut target.texture, atlas);
    }
}
