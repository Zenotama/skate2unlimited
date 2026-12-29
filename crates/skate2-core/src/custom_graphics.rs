//! Four retail graphics slots with a high-resolution PC companion payload.
use std::{collections::HashMap, path::Path, sync::{Arc, OnceLock, RwLock}};
use skate2_formats::{
    material::{LinearTextureLevel, PIXEL_FORMAT_A8R8G8B8, TextureEndian},
    recipe::customizations::CharacterCustomizations,
    cac_parts::{self, CacPartDb},
    mount::{MountSet, MountedBig},
    skater_profile::{ProfileError, SkaterProfile},
};

pub(crate) mod artwork;
mod blocks;
mod animation;
pub(crate) mod gif_store;
pub use animation::Animation;
pub const GIF_LIMIT: usize = 16 * 1024 * 1024;
const GIF_LEAF: &str = "UnlimitedAnimatedGraphics";
mod canvas;
pub(crate) mod garment;
pub(crate) mod placement;
mod sharing;
pub(crate) use sharing::{pack_online, unpack_online};
pub(crate) mod online_motion;
pub mod ce_picture;
pub(crate) mod ce_profile;
pub mod outfit_preview;
mod ce_fit;
mod ce_ear;
pub(crate) mod ce_receive;
mod ce_fabric;
mod ce_board;
mod ce_ink;
mod ce_palette;

const RETAIL:usize=4;
pub const COUNT: usize = 8;
pub const WIDTH: usize = canvas::WIDTH;
pub const HEIGHT: usize = canvas::HEIGHT;
const LEGACY_EDGE: usize = 128;
const CAPACITY: usize = 86_016;
const LEAF: &str = "CACBackEnd::Data";
const HIGH_RES_SAVABLE: &str = "SK82_PC";
const HIGH_RES_LEAF: &str = "UnlimitedCustomGraphics";
const LOCAL: &str = "customgraphics://local/";
const SKATE3_ROOT: &str = "customgraphics://skate3/";
static STOCK_LOGOS: OnceLock<HashMap<u64, u64>> = OnceLock::new();
static SKATE3_LOGOS: OnceLock<Vec<String>> = OnceLock::new();
static MODEL_PROJECTIONS: OnceLock<HashMap<u64, u64>> = OnceLock::new();

pub fn mount(mounts: &MountSet, custom: &Path) {
    if let Ok(bytes) = mounts.read_path(cac_parts::DATABASE_PATH)
        && let Ok(db) = CacPartDb::parse(&bytes)
    {
        let lookup = db.master.components.iter().filter(|part| part.name == "Misc")
            .flat_map(|part| &part.models).flat_map(|model| model.lods.iter().min_by_key(|lod| lod.level))
            .flat_map(|lod| &lod.material_instances).flat_map(|instance| &instance.materials)
            .filter_map(|material| material.shader_parameters.iter().find(|p| p.channel_name == "decal")
                .map(|parameter| (material.asset_id, parameter.asset_id))).collect();
        let _ = STOCK_LOGOS.set(lookup);
    }
    let path = custom.join("CustomGraphics.big");
    if !path.is_file() {
        return;
    }
    let result = (|| -> Result<()> {
        let pack = MountedBig::open(path, false)?;
        let logos = String::from_utf8(pack.read_path(r"data\content\customgraphics\skate3.txt")?)?;
        let models = String::from_utf8(pack.read_path(r"data\content\customgraphics\models.txt")?)?;
        let _ = SKATE3_LOGOS.set(logos.lines().filter(|name| !name.is_empty()
            && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')).map(str::to_owned).collect());
        let _ = MODEL_PROJECTIONS.set(models.lines().filter_map(|line| {
            let (original, replacement) = line.split_once(' ')?;
            Some((u64::from_str_radix(original, 16).ok()?, u64::from_str_radix(replacement, 16).ok()?))
        }).collect());
        mounts.push_dlc(pack);
        Ok(())
    })();
    if let Err(error) = result {
        eprintln!("Custom Graphics: {error}");
    }
}

pub(crate) fn skate3_logos() -> &'static [String] {
    SKATE3_LOGOS.get().map_or(&[], Vec::as_slice)
}

pub(crate) fn skate3_path(name: &str) -> String {
    format!("{SKATE3_ROOT}{name}")
}

fn skate3_logo(path: &str) -> Option<&str> {
    let name = placement::base_path(path).strip_prefix(SKATE3_ROOT)?;
    skate3_logos().iter().any(|logo| logo == name).then_some(name)
}

pub(crate) fn skate3_logo_id(id: u32) -> Option<&'static str> {
    skate3_logos().iter().find(|logo| skate2_formats::big::djb2(logo.as_bytes()) == id).map(String::as_str)
}

/// Only the local renderer understands the extra decal UV streams in
/// CustomGraphics.big. Export the stock arenas for the very same garment.
pub(crate) fn portable_arenas(recipe: &mut skate2_formats::recipe::CharacterRecipe) -> bool {
    let mut changed = false;
    let projections = model_projections();
    for lod in recipe.components.iter_mut().flat_map(|p| &mut p.models).flat_map(|m| &mut m.lods) {
        if let Some((&stock, _)) = projections.iter().find(|&(_, &id)| id == lod.arena_asset_id) {
            lod.arena_asset_id = stock;
            changed = true;
        }
    }
    changed
}

fn model_projections() -> &'static HashMap<u64, u64> {
    MODEL_PROJECTIONS.get_or_init(HashMap::new)
}

pub(crate) fn stock_logo_texture(material: u64) -> Option<u64> {
    STOCK_LOGOS.get()?.get(&material).copied()
}

pub(crate) const MATERIALS: [u64; COUNT] = [
    0x0000_58c7_03e3_87e5, 0x0000_58c9_03e3_87e5, 0x0000_58ca_03e3_87e5, 0x0000_58d8_03e3_87e5,
    0x0000_58c7_03e3_87e5, 0x0000_58c9_03e3_87e5, 0x0000_58ca_03e3_87e5, 0x0000_58d8_03e3_87e5,
];
const TEXTURES: [u64; RETAIL] = [
    0x0000_6f56_03e3_87e6, 0x0000_6f58_03e3_87e6, 0x0000_6f59_03e3_87e6, 0x0000_6f67_03e3_87e6,
];

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub(crate) type Slots = [Option<Arc<Image>>; COUNT];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// Local animation or a bounded online preview. Legacy readers see the poster.
    pub gif: Option<Arc<[u8]>>,
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[u8; 4]>,
}

impl Image {
    /// The desktop importer hands in a fitted BGRA canvas, which the save stores with alpha.
    pub fn imported(pixels: Vec<[u8; 4]>) -> Option<Self> {
        (pixels.len() == WIDTH * HEIGHT).then_some(Self { gif: None, width: WIDTH, height: HEIGHT, pixels })
    }
}

fn tuples(index: usize) -> std::ops::Range<usize> {
    let start = 3 + index * 3;
    start..start + 3
}

pub(crate) fn load(profile: &SkaterProfile, path: &Path) -> std::result::Result<Slots, ProfileError> {
    let leaf = profile.leaf("CAC", LEAF)?;
    let high_res = profile.leaf(HIGH_RES_SAVABLE, HIGH_RES_LEAF)?;
    let gifs = profile.leaf(HIGH_RES_SAVABLE, GIF_LEAF)?.filter(|leaf| leaf.version == 1);
    let attach = |index: usize, mut image: Image| {
        if let Some((tag, bytes)) = gifs.as_ref().and_then(|leaf| leaf.tuples.get(index))
            .and_then(|row| row.split_at_checked(4))
            && let Some(blocks) = high_res.as_ref().and_then(|leaf| leaf.tuples.get(index))
            && tag == skate2_formats::big::djb2(blocks).to_le_bytes()
        {
            image.gif = gif_store::read(path, index, bytes);
        }
        Arc::new(image)
    };
    Ok(std::array::from_fn(|index| {
        if index>=RETAIL{
            let data=high_res.as_ref().filter(|leaf|leaf.version==1)?.tuples.get(index)?;
            if data.len()!=WIDTH*HEIGHT{return None}
            return canvas::decode_blocks(WIDTH,HEIGHT,data.clone()).map(|image| attach(index, image));
        }
        let row = leaf.as_ref()?.tuples.get(tuples(index))?;
        let byte_count = u32::from_be_bytes(row[1].as_slice().try_into().ok()?) as usize;
        let native = row[0].get(..byte_count)?;
        let high_res = high_res.as_ref().filter(|leaf| leaf.version == 1)
            .and_then(|leaf| leaf.tuples.get(index))
            .and_then(|bytes| bytes.split_at_checked(4))
            .filter(|(fingerprint, blocks)| {
                *fingerprint == skate2_formats::big::djb2(native).to_le_bytes() && blocks.len() == WIDTH * HEIGHT
            })
            .and_then(|(_, blocks)| canvas::decode_blocks(WIDTH, HEIGHT, blocks.to_vec()));
        high_res.map(|image| attach(index, image)).or_else(|| canvas::decode(native).map(Arc::new))
    }))
}

pub(crate) fn write(profile: &mut SkaterProfile, index: usize, image: Option<&Image>) -> std::result::Result<(), ProfileError> {
    if index >= COUNT {
        return Err(ProfileError("graphics slot out of range"));
    }
    let mut leaf = profile.leaf("CAC", LEAF)?.ok_or(ProfileError("create and save a skater first"))?;
    if leaf.version != 7 || leaf.tuples.get(2).map(Vec::as_slice) != Some(&[0, 0, 0, 2]) {
        return Err(ProfileError("unexpected custom graphics leaf version"));
    }
    let mut large = profile.leaf(HIGH_RES_SAVABLE, HIGH_RES_LEAF)?
        .filter(|leaf| leaf.version == 1 && (RETAIL..=COUNT).contains(&leaf.tuples.len()))
        .map_or_else(|| vec![vec![0]; COUNT], |leaf| leaf.tuples);
    large.resize(COUNT,vec![0]);
    large[index] = vec![0];
    let save = |profile: &mut SkaterProfile, large: &[Vec<u8>]| {
        let gif = image.and_then(|poster| poster.gif.as_deref());
        let existing = profile.leaf(HIGH_RES_SAVABLE, GIF_LEAF)?;
        if gif.is_some() || existing.is_some() {
            let mut rows = existing.map(|leaf| leaf.tuples).unwrap_or_default();
            rows.resize(COUNT, vec![0]);
            rows[index] = vec![0];
            if let Some(bytes) = gif {
                if bytes.len() > GIF_LIMIT || !bytes.starts_with(b"GIF") {
                    return Err(ProfileError("invalid animated graphic"));
                }
                rows[index] = skate2_formats::big::djb2(&large[index]).to_le_bytes().to_vec();
                rows[index].extend_from_slice(&gif_store::id(bytes).to_le_bytes());
            }
            profile.set_leaf(HIGH_RES_SAVABLE, &["CAC"], GIF_LEAF, 1, &rows)?;
        }
        profile.set_leaf(HIGH_RES_SAVABLE, &["CAC"], HIGH_RES_LEAF, 1, large)
    };
    // The retail profile layout stays byte-for-byte compatible. Extra images
    // belong exclusively to the PC leaf and reuse a retail stamp material.
    if index>=RETAIL{
        if let Some(image)=image{
            if (image.width,image.height,image.pixels.len())!=(WIDTH,HEIGHT,WIDTH*HEIGHT){return Err(ProfileError("invalid graphic dimensions"))}
            large[index]=blocks::blocks(image).into_iter().collect();
        }
        return save(profile, &large);
    }
    let row = leaf.tuples.get_mut(tuples(index)).ok_or(ProfileError("missing custom graphics slot"))?;
    if row.iter().map(Vec::len).ne([CAPACITY, 4, 256]) {
        return Err(ProfileError("invalid custom graphics slot shape"));
    }
    for field in &mut *row {
        field.fill(0);
    }
    if let Some(image) = image {
        if (image.width, image.height) != (WIDTH, HEIGHT) || image.pixels.len() != WIDTH * HEIGHT {
            return Err(ProfileError("invalid imported graphic dimensions"));
        }
        let bytes = canvas::encode_native(image);
        let mut pixels = Vec::with_capacity(4 + WIDTH * HEIGHT);
        pixels.extend_from_slice(&skate2_formats::big::djb2(&bytes).to_le_bytes());
        pixels.extend(blocks::blocks(image));
        large[index] = pixels;
        row[0].get_mut(..bytes.len()).ok_or(ProfileError("graphic too large for save slot"))?.copy_from_slice(&bytes);
        row[1].copy_from_slice(&(bytes.len() as u32).to_be_bytes());
        let path = local_path(index);
        row[2][..path.len()].copy_from_slice(path.as_bytes());
    }
    profile.set_leaf("CAC", &[], LEAF, 7, &leaf.tuples)?;
    save(profile, &large)
}

pub(crate) fn local_path(index: usize) -> String {
    format!("{LOCAL}{}", index + 1)
}

pub(crate) fn local_index(path: &str) -> Option<usize> {
    let path = path.split_once('#').map_or(path, |(base, _)| base);
    path.strip_prefix(LOCAL)?.parse::<usize>().ok()?.checked_sub(1).filter(|&i| i < COUNT)
}

fn resident_slots() -> &'static RwLock<Slots> {
    static SLOTS: OnceLock<RwLock<Slots>> = OnceLock::new();
    SLOTS.get_or_init(|| {
        let slots = crate::edit_skater_profile::EditSkaterProfileStore::default_path().ok()
            .and_then(|path| {
                let profile = SkaterProfile::parse(&std::fs::read(&path).ok()?).ok()?;
                load(&profile, &path).ok()
            }).unwrap_or_default();
        RwLock::new(slots)
    })
}

// A pending editor may be cancelled by an online round. Keep its artwork
// private until the session actually accepts the new skater.
thread_local! {
    static PREVIEW: std::cell::RefCell<Option<Slots>> = const { std::cell::RefCell::new(None) };
}

pub(crate) fn with_preview_slots<R>(slots: &Slots, build: impl FnOnce() -> R) -> R {
    struct Restore(Option<Slots>);
    impl Drop for Restore {
        fn drop(&mut self) { PREVIEW.set(self.0.take()); }
    }
    let _restore = Restore(PREVIEW.replace(Some(slots.clone())));
    build()
}

pub(crate) fn loaded_slots() -> Slots {
    if let Some(slots) = PREVIEW.with_borrow(Clone::clone) {
        return slots;
    }
    resident_slots().read().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
}

#[test]
fn cancelled_preview_restores_previous_artwork() {
    let mut outer = Slots::default();
    outer[0] = Some(Arc::new(Image { gif: None, width: 1, height: 1, pixels: vec![[255; 4]] }));
    with_preview_slots(&outer, || {
        let cancelled = with_preview_slots(&Slots::default(), || {
            assert!(loaded_slots()[0].is_none());
            Err::<(), _>("cancelled")
        });
        assert!(cancelled.is_err());
        assert_eq!(loaded_slots(), outer);
        assert!(std::thread::spawn(|| PREVIEW.with_borrow(Option::is_none)).join().unwrap());
    });
    assert!(PREVIEW.with_borrow(Option::is_none));
}

pub(crate) fn publish_slots(slots: Slots) {
    *resident_slots().write().unwrap_or_else(std::sync::PoisonError::into_inner) = slots;
}

pub(crate) fn texture_slot(stamp: &skate2_formats::recipe::customizations::TextureStamp) -> Option<usize> {
    let index = local_index(&stamp.path)?;
    (stamp.stamp_material_id == MATERIALS[index]).then_some(index)
}

pub(crate) fn references_slot(stamp: &skate2_formats::recipe::customizations::TextureStamp, slot: usize) -> bool {
    texture_slot(stamp) == Some(slot)
        || garment::read(Some(stamp)).iter().flatten().any(|graphic| graphic.logo == garment::Logo::Local(slot))
        || crate::unlimited_tattoos::local_slot(stamp) == Some(slot)
}

pub(crate) fn keep_shared_path(stamp: &skate2_formats::recipe::customizations::TextureStamp) -> bool {
    texture_slot(stamp).is_some() || sharing::canvas_marker(stamp) || garment::packed(stamp)
        || online_motion::is_preview(stamp)
        || placement::Placement::read(&stamp.path).is_some() || skate3_logo(&stamp.path).is_some()
        || crate::unlimited_tattoos::is_placement_stamp(stamp)
}

pub(crate) fn material_index(material: u64) -> Option<usize> {
    MATERIALS.iter().position(|&id| id == material)
}

/// Appearance shares keep recoverable graphics while bounding payload size and rejecting
/// stamps that do not carry a local artwork ID. Imported images stay in their SKATER.P slot.
pub(crate) fn shared_artwork(custom: &CharacterCustomizations, index: usize) -> Option<Image> {
    sharing::get(custom, index)
}

pub(crate) fn tattoo_artwork(custom: &CharacterCustomizations, index: usize) -> Option<Image> {
    let slots = loaded_slots();
    if !online_motion::remote(custom)
        && let Some(image) = slots.get(index)?.as_deref()
        && sharing::matches_local(custom, index, image)
    {
        return Some(image.clone());
    }
    let mut poster = shared_artwork(custom, index)?;
    poster.gif = online_motion::preview(custom, index);
    Some(poster)
}

pub(crate) fn pack_artwork(custom: &mut CharacterCustomizations, index: usize, image: &Image) {
    sharing::put(custom, index, image);
}

pub(crate) const GRIP_ART:u64=u64::from_le_bytes(*b"GripSlot");
use crate::appearance_finish::Finish;
pub(crate) const PRINTS: [(Finish, u64, &str); 4] = [
    (Finish::GripArt, GRIP_ART, "Grip print"),
    (Finish::WheelArt, u64::from_le_bytes(*b"WheelArt"), "SkateWheel"),
    (Finish::TruckArt, u64::from_le_bytes(*b"TruckArt"), "SkateTruck"),
    (Finish::HatArt, u64::from_le_bytes(*b"HatPrint"), "Hat"),
];

pub(crate) fn print_steps(custom: &CharacterCustomizations) -> [u8; 4] {
    PRINTS.map(|(finish, _, _)| finish.read(&custom.colours, custom.is_male).1)
}

#[test]
fn independent_gallery_surfaces_round_trip_as_outfit_and_board() {
    use crate::appearance_finish::{board_marker, clothing_marker, is_marker};
    for is_male in [true, false] {
        let mut custom = CharacterCustomizations { is_male, ..Default::default() };
        for ((finish, _, _), step) in PRINTS.into_iter().zip([16, 8, 3, 6]) {
            finish.write(&mut custom, [0.; 3], step);
        }
        let (saved, _) = CharacterCustomizations::parse_prefix(&custom.encode().unwrap()).unwrap();
        assert_eq!(print_steps(&saved), [16, 8, 3, 6]);
        assert!(saved.colours.iter().all(is_marker));
        assert_eq!(saved.colours.iter().filter(|row| board_marker(row)).count(), 3);
        assert_eq!(saved.colours.iter().filter(|row| clothing_marker(row)).count(), 1);
    }
}

fn add_print(scene: &mut crate::character::CharacterScene, (finish, guid, name): (Finish, u64, &str)) {
    use crate::{character::CharacterTextureAsset,texture::NativeTexture};
    use skate2_formats::material::TextureType;
    let Some(custom)=&scene.customizations else{return};
    let step=finish.read(&custom.colours,custom.is_male).1;
    if step==0{return}
    let slot=(step as usize-1)%COUNT;
    let image = if online_motion::remote(custom) {
        tattoo_artwork(custom, slot).map(Arc::new)
    } else {
        loaded_slots()[slot].clone()
    };
    let Some(image) = image else {return};
    let mut texture=NativeTexture{
        dictionary_index:0,guid,name:name.into(),
        texture_type:TextureType::TwoDimensional,endian:TextureEndian::None,
        width:0,height:0,depth:1,mip_levels:1,pixel_format:PIXEL_FORMAT_A8R8G8B8,
        packed_mips:false,mip_data_offset:0,encoded_data:Vec::new(),linear_levels:Vec::new()
    };
    replace_texture(&mut texture,(*image).clone());
    scene.textures.push(CharacterTextureAsset{
        ce_motion: None, ce_maps: None,
        animation: image.gif.clone().map(|bytes| Animation::single(bytes, guid)),
        source_asset_id:guid,loaded_asset_id:guid,entry_path:name.into(),texture
    });
}

/// Install a private texture decoded from the recipe, with its authored alias intact.
pub(crate) fn apply_to_scene(scene: &mut crate::character::CharacterScene) {
    for surface in PRINTS { add_print(scene, surface); }
    let Some(custom) = scene.customizations.as_mut() else { return };
    let references: [bool; COUNT] = std::array::from_fn(|i| custom.stamps.iter().any(|stamp| references_slot(stamp, i)));
    if !references.into_iter().any(|present| present) {
        return;
    }
    for (index, image) in loaded_slots().iter().enumerate() {
        if references[index] && !online_motion::remote(custom) && shared_artwork(custom, index).is_none() && let Some(image) = image {
            pack_artwork(custom, index, image);
        }
    }
    for texture in &mut scene.textures {
        let Some(index) = TEXTURES.iter().position(|&id| id == texture.source_asset_id).filter(|&i| references[i]) else {
            continue;
        };
        let image = if let Some(image) = shared_artwork(custom, index) {
            image
        } else {
            Image { gif: None, width: 1, height: 1, pixels: vec![[0; 4]] }
        };
        replace_texture(&mut texture.texture, image);
    }
}

pub(crate) fn replace_texture(target: &mut crate::texture::NativeTexture, image: Image) {
        target.width = image.width as u32;
        target.height = image.height as u32;
        target.pixel_format = PIXEL_FORMAT_A8R8G8B8;
        target.endian = TextureEndian::None;
        target.packed_mips = false;
        target.mip_data_offset = 0;
        target.encoded_data.clear();
        target.linear_levels = mip_levels(image, [1, 1]);
        target.mip_levels = target.linear_levels.len() as u32;
}

#[derive(Debug)]
pub struct DecalUpdate {
    pub asset: u64,
    pub origin: [u32; 2],
    pub levels: Vec<LinearTextureLevel>,
}

pub(crate) fn mip_levels(mut image: Image, minimum: [usize; 2]) -> Vec<LinearTextureLevel> {
    let mut levels = Vec::new();
    loop {
        let Image {
            width,
            height,
            pixels,
            ..
        } = &image;
        levels.push(LinearTextureLevel {
            level: levels.len() as u32,
            face: 0,
            width: *width as u32,
            height: *height as u32,
            width_in_blocks: *width as u32,
            height_in_blocks: *height as u32,
            bytes_per_block: 4,
            row_pitch: *width as u32 * 4,
            data: pixels.iter().flatten().copied().collect(),
        });
        if *width <= minimum[0] && *height <= minimum[1] {
            break;
        }
        let (w, h) = ((*width / 2).max(1), (*height / 2).max(1));
        let next = (0..w * h)
            .map(|i| {
                let y = 2 * (i / w);
                let x = 2 * (i % w);
                let ys = [y, (y + 1).min(*height - 1)];
                let xs = [x, (x + 1).min(*width - 1)];
                let indices = [
                    ys[0] * width + xs[0],
                    ys[0] * width + xs[1],
                    ys[1] * width + xs[0],
                    ys[1] * width + xs[1],
                ];
                std::array::from_fn(|c| {
                    let sum: u16 = indices.into_iter().map(|p| u16::from(pixels[p][c])).sum();
                    (sum / 4) as u8
                })
            })
            .collect();
        image = Image {
            gif: None,
            width: w,
            height: h,
            pixels: next,
        };
    }
    levels
}
