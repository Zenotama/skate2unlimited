//! Build the original city's local DLC archive from the converted streams.
use super::{Result, pack, skate2_beta_world, world_vault};
use skate2_formats::{
    location::LocationTable,
    mount::MountedBig,
    rw4::Arena,
    stream::{CollectionMap, CollectionPayload, CollectionSpace, decode_arena},
};
use std::{
    collections::BTreeMap,
    fmt::Write as _,
    fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

#[path = "skate1_city_population.rs"]
mod city_population;
#[path = "skate1_city_stream.rs"]
mod city_stream;

const STREAM: &str = "S1_BAM";
const DIRECTORY: &str = r"data\content\world\stream\S1_BAM";
const VAULT: &str = r"data\db\skate1_san_vanelona.vlt";
const IMAGES: &str = r"data\fe\source\images\locations";
const CATHEDRAL_PREVIEW: &str = "ss_ot_8_cathedral";
const LOOSE_MODELS: [&str; 4] = [
    "DIST_skybox_Textures",
    "DIST_skybox",
    "DIST_ProxyWorld_Textures",
    "DIST_ProxyWorld",
];

// Each choice retains the original location's orientation and uses its Skate photo.
const STOPS: &[(&str, &str, &str, &str)] = &[
    (
        "s1_city_school",
        "#Oliver Elementary",
        "OL_Besttrick_Suburbs_School_challengelocator",
        "10_location_photo_elementaryschool",
    ),
    (
        "s1_city_community",
        "#Community Center",
        "OL_freeskate_suburbs_community_center_challengelocator",
        "08_location_photo_communitycenter",
    ),
    (
        "s1_city_mansion",
        "#PJ's Mansion",
        "SUB_Mansion",
        "11_location_photo_pjmansion",
    ),
    (
        "s1_city_matrix",
        "#Matrix Plaza",
        "Fn_Start_Matrix",
        "01_location_photo_matrixplaza",
    ),
    (
        "s1_city_library",
        "#Financial Library",
        "online_library_freeskate_challengelocator",
        "34_location_photo_library",
    ),
    (
        "s1_city_parkade",
        "#The Parkade",
        "Fn_Start_Parkade",
        "03_location_photo_parkade",
    ),
    (
        "s1_city_zen",
        "#Zen Plaza",
        "Fn_Start_Zen",
        "00_location_photo_centralplaza",
    ),
    (
        "s1_city_gallery",
        "#Art Gallery",
        "ol_artgallery_freeskate_locator",
        "07_location_photo_artgallery",
    ),
    (
        "s1_city_hall",
        "#City Hall",
        "ol_freeskate_cityhall_challengelocator",
        "05_location_photo_loweroldtown",
    ),
    (
        "s1_city_xgames",
        "#X Games",
        "online_freeskate_xgames_challengelocator",
        "13_location_photo_xgames",
    ),
    (
        "s1_city_skate_plaza",
        "#Skate Plaza",
        "Z_SkatePlaza",
        "05_location_photo_loweroldtown",
    ),
    (
        "s1_city_cathedral",
        "#Cathedral",
        "Z_Cathedral",
        CATHEDRAL_PREVIEW,
    ),
    (
        "s1_city_diy",
        "#DIY Park",
        "Z_DIYPark",
        "location_photo_DIY",
    ),
    (
        "s1_city_mega",
        "#Mega Compound",
        "Z_MegaPark",
        "14_location_photo_megacompound",
    ),
    ("s1_city_monument", "#Monument", "Z_Monument", ""),
    ("s1_city_regs", "#Reg's", "Z_Regs", ""),
    ("s1_city_slappys", "#Slappy's", "Z_Slappys", ""),
    ("s1_city_warehouse", "#Warehouse", "Z_Warehouse", ""),
    (
        "s1_city_urban_top",
        "#Urban Residential Hilltop",
        "Z_UrbanResTop",
        "",
    ),
    ("s1_city_planb", "#Plan B Warehouse", "Z_PlanB", ""),
];

enum Entry {
    File(PathBuf),
    Data(Vec<u8>),
}

fn original_resources(source: &Path, files: &mut BTreeMap<String, Entry>) -> Result<()> {
    use skate2_formats::{attrib::AttributeVaultMetadata, big::BigEntryKey, host_path};

    let vault = host_path::read(&source.join("data/db/skater.vlt"))?;
    for dependency in AttributeVaultMetadata::parse(&vault)?.dependencies {
        if dependency.name.contains(['/', '\\', ':']) || dependency.name.starts_with('.') {
            return Err("Invalid vault dependency".into());
        }
        let bytes = host_path::read(&source.join("data/db").join(&dependency.name))?;
        files.insert(
            format!(r"data\skate1\db\{}", dependency.name),
            Entry::Data(bytes),
        );
    }
    files.insert(r"data\skate1\db\skater.vlt".into(), Entry::Data(vault));

    let load = MountedBig::open(source.join("data/big/miscload.big"), false)?;
    for name in ["Default_cameragraph.xml", "Default_definitions.lua"] {
        let bytes = load.read_path(&format!(r"data\script\camera\{name}"))?;
        files.insert(format!(r"data\skate1\camera\{name}"), Entry::Data(bytes));
    }
    let textures = host_path::read(&source.join("data/content/textures/globaltextures.rx2"))?;
    files.insert(
        r"data\skate1\postfx\grunge.rgb".into(),
        Entry::Data(grunge_vignette(&textures)?),
    );

    let audio = source.join("data/audio");
    for name in [
        "ambienceresident.big",
        "skate.ems",
        "emitters.big",
        "emitters2.big",
    ] {
        let bytes = host_path::read(&audio.join(name))?;
        files.insert(format!(r"data\skate1\audio\{name}"), Entry::Data(bytes));
    }
    // Put the raw streams in the outer BIG so the audio reader can seek
    // directly to any EA-XMA packet by virtual path.
    let ambience = MountedBig::open(audio.join("ambience.big"), false)?;
    for entry in &ambience.archive().entries {
        if let BigEntryKey::Name(name) = &entry.key
            && name.to_ascii_lowercase().ends_with(".sns")
        {
            files.insert(
                format!(r"data\skate1\audio\{name}"),
                Entry::Data(ambience.read_path(name)?),
            );
        }
    }
    let miscboot = MountedBig::open(source.join("data/big/miscboot.big"), false)?;
    for district in [
        "danny",
        "financial",
        "oldtown",
        "outskirts",
        "park",
        "planb",
        "suburbs",
        "urbanrez",
        "xgames",
    ] {
        let name = format!("cc_{district}.rgb");
        let bytes = miscboot.read_path(&format!(r"data\colourcubes\{name}"))?;
        if bytes.len() != 32 * 32 * 32 * 3 {
            return Err(format!("Unexpected Skate colour cube size for {name}").into());
        }
        files.insert(
            format!(r"data\skate1\colourcubes\{name}"),
            Entry::Data(bytes),
        );
    }
    Ok(())
}

fn grunge_vignette(arena: &[u8]) -> Result<Vec<u8>> {
    use skate2_formats::{
        material::Texture,
        pegasus::{TABLE_OF_CONTENTS_TYPE_ID, TableOfContents},
    };
    let resources = Arena::split_file_resources(arena)?;
    let arena = Arena::parse(&resources)?;
    let index = arena
        .dictionary
        .iter()
        .find(|entry| entry.type_id == TABLE_OF_CONTENTS_TYPE_ID)
        .ok_or("Skate global texture index is missing")?;
    let index = TableOfContents::parse(
        arena
            .object_bytes(&resources, index)
            .ok_or("Skate global texture index range")?,
    )?;
    let authored = index
        .entries
        .iter()
        .find(|entry| entry.name.eq_ignore_ascii_case("CoreX_Grunge.Texture"))
        .ok_or("Skate grunge texture is missing")?;
    let descriptor = arena
        .local_entry(authored.object)
        .ok_or("Skate grunge descriptor")?;
    let texture = Texture::parse(
        arena
            .object_bytes(&resources, descriptor)
            .ok_or("Skate grunge descriptor range")?,
    )?;
    let texels = arena
        .local_entry(texture.data)
        .ok_or("Skate grunge pixels")?;
    let level = texture.decode_top_level(
        arena
            .object_bytes(&resources, texels)
            .ok_or("Skate grunge pixel range")?,
    )?;
    let mut pixels = Vec::with_capacity(64 * 36 * 3);
    for y in 0..36 {
        for x in 0..64 {
            let mut sum = [0u16; 3];
            for (dy, dx) in [(1, 1), (1, 3), (3, 1), (3, 3)] {
                let texel = super::image::pixel(
                    &level,
                    texture.pixel_format,
                    (x * 4 + dx) * level.width as usize / 256,
                    (y * 4 + dy) * level.height as usize / 144,
                )
                .ok_or("Unsupported Skate grunge texture format")?;
                for channel in 0..3 {
                    sum[channel] += u16::from(texel[channel]);
                }
            }
            pixels.extend(sum.map(|value| (value / 4) as u8));
        }
    }
    Ok(pixels)
}

fn original_spot_resources(source: &Path, files: &mut BTreeMap<String, Entry>) -> Result<()> {
    use skate2_formats::big::BigEntryKey;

    // The English retail disc's solo `fp_u1_ownspot18` boundary and the
    // `ol_fp_u1_ownspot*` Party Play boundaries live in miscgame.big.
    for (archive, prefix) in [
        ("miscgame", r"data\boundary\"),
        ("miscload", r"data\stream\"),
        ("missions", r"data\content\missions\"),
    ] {
        let archive = MountedBig::open(source.join(format!("data/big/{archive}.big")), false)?;
        for entry in &archive.archive().entries {
            let BigEntryKey::Name(path) = &entry.key else {
                continue;
            };
            let lower = path.to_ascii_lowercase();
            if let Some(name) = lower.strip_prefix(prefix)
                && (name.starts_with("fp_u1_ownspot")
                    || name.starts_with("ol_fp_u1_ownspot")
                    || name.starts_with("ol_spotbattle_")
                    || name.starts_with("mp_spotbattle_"))
            {
                let bytes = archive.read_path(path)?;
                if prefix == r"data\boundary\"
                    && skate2_formats::boundary_xml::parse(&bytes)?.len() < 3
                {
                    return Err(format!(
                        "Skate spot polygon has fewer than three vertices: {path}"
                    )
                    .into());
                }
                files.insert(format!(r"data\skate1\{}", &lower[5..]), Entry::Data(bytes));
            }
        }
    }
    // BackEndState_PartyPlay::mLocations (Spot Battle) supplies the matching photos.
    let spots = [
        ("15_location_photo_junkjiving", "Junk Jiving"),
        ("16_location_photo_therightgrind", "The Right Grind"),
        ("17_location_photo_rooftorough", "Roof to Rough"),
        ("18_location_photo_bombthebank", "Bomb the Bank"),
        ("19_location_photo_nomansland", "No Man's Land"),
        ("20_location_photo_theoldpool", "The Old Pool"),
        ("21_location_photo_bigasswall", "Big Ass Wall"),
        ("22_location_photo_areyounuts", "Are You Nuts?"),
        ("23_location_photo_rampedup", "Ramped Up"),
        ("24_location_photo_clankityclank", "Clankity Clank"),
        ("25_location_photo_grindinthepark", "Bent Ledge Park"),
        ("26_location_photo_lakeside", "Lakeside"),
        ("27_location_photo_theclaw", "The Claw"),
        ("28_location_photo_snakesbank", "Snake's Bank"),
        ("29_location_photo_claustrophobia", "Claustrophobia"),
        ("30_location_photo_thegauntlet", "The Gauntlet"),
        ("31_location_photo_curvature", "Curvature"),
        ("32_location_photo_aspottostair", "A Spot to Stair"),
        ("33_location_photo_trafficjam", "Traffic Jam"),
        ("12_location_photo_hellavator", "Hellavator"),
    ];
    let screens = MountedBig::open(source.join("data/fe/screens.big"), false)?;
    let mut mounts = skate2_formats::mount::MountSet::new();
    mounts.set_loose_root(source);
    mounts.push(MountedBig::open(
        source.join("data/big/english.big"),
        false,
    )?);
    mounts.push(MountedBig::open(
        source.join("data/big/miscboot.big"),
        false,
    )?);
    let base = r"data\fe\languages\english\LANGUAGE_English";
    let histogram_file = mounts.read_path(&format!("{base}_HISTOGRAM.BIN"))?;
    let histogram = skate2_formats::localization::Histogram::parse(&histogram_file)?;
    let category_files = ["Global", "FrontEnd", "InGame"]
        .map(|category| mounts.read_path(&format!("{base}_{category}.BIN")));
    let [global, front_end, in_game] = category_files;
    let category_files = [global?, front_end?, in_game?];
    let categories = category_files
        .iter()
        .map(|file| skate2_formats::localization::LanguageCategory::parse(file))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut strings = BTreeMap::new();
    let database = super::attrib_db::AttribDb::load(&mounts, &["data/db/skater.vlt"])?;
    let hash = skate2_formats::attrib::string_hash64;
    let class = hash("challenges");
    let english = |id: &str| -> Result<String> {
        let label = skate2_formats::localization::string_hash(id.as_bytes());
        let packed = categories
            .iter()
            .find_map(|category| category.packed_string(label))
            .ok_or_else(|| format!("Missing English Skate spot title: {id}"))?;
        let text = histogram.unpack(packed, 256, false)?;
        if !text.valid || !text.terminated {
            return Err(format!("Invalid English Skate spot title: {id}").into());
        }
        Ok(String::from_utf16(&text.units)?)
    };
    for (index, (photo, title)) in spots.into_iter().enumerate() {
        let ordinal = index + 1;
        let image = format!("s1_ots_{ordinal:02}");
        files.insert(
            format!(r"{IMAGES}\{image}.rx2"),
            Entry::Data(location_preview(&screens, photo, &image)?),
        );
        let name = format!("fp_u1_ownspot{ordinal:02}");
        let key = hash(&name);
        let id = database
            .attribute(class, key, hash("Title"))
            .and_then(|text| text.text(0))
            .ok_or_else(|| format!("Missing Skate spot title ID: {name}"))?;
        if !english(id)?.eq_ignore_ascii_case(title) {
            return Err(format!("English Skate spot title does not match {title}: {id}").into());
        }
        strings.insert(name, title);
    }
    files.insert(
        r"data\skate1\spot_titles.json".into(),
        Entry::Data(serde_json::to_vec(&strings)?),
    );
    // The first six Spot Battle locations in the original Party Play location table.
    let extra_spots = [
        (
            "mp_spotbattle_oldtown_warehouststeps",
            "02_location_photo_walrus",
            "The Walrus",
            false,
        ),
        (
            "mp_spotbattle_financial_matrixrail",
            "04_location_photo_30stair",
            "30 Stair Rail",
            false,
        ),
        (
            "mp_spotbattle_urbanres_minimega",
            "06_location_photo_minimega",
            "Mini Mega",
            true,
        ),
        (
            "mp_spotbattle_suburbs_dumpsters",
            "09_location_photo_dumpsterdiving",
            "Dumpster Diving",
            false,
        ),
        (
            "mp_spotbattle_financial_xgames",
            "13_location_photo_xgames",
            "X Games",
            true,
        ),
        (
            "mp_spotbattle_outskirts_megapark",
            "14_location_photo_megacompound",
            "Mega Compound",
            true,
        ),
    ];
    let mut party = Vec::new();
    for (i, (name, photo, title, session)) in extra_spots.into_iter().enumerate() {
        let image = format!("s1_ots_{:02}", spots.len() + i + 1);
        let id = database
            .attribute(class, hash(name), hash("LocationID"))
            .and_then(|text| text.text(0))
            .ok_or_else(|| format!("Missing Skate location ID: {name}"))?;
        if !english(id)?.eq_ignore_ascii_case(title) {
            return Err(
                format!("English Skate location title does not match {title}: {id}").into(),
            );
        }
        files.insert(
            format!(r"{IMAGES}\{image}.rx2"),
            Entry::Data(location_preview(&screens, photo, &image)?),
        );
        party.push(serde_json::json!({ "source": name, "title": title, "session": session }));
    }
    files.insert(
        r"data\skate1\party_spots.json".into(),
        Entry::Data(serde_json::to_vec(&party)?),
    );
    files.insert(
        r"data\skate1\spot_locators.json".into(),
        Entry::Data(original_spot_locators(source)?),
    );
    Ok(())
}

fn original_spot_locators(source: &Path) -> Result<Vec<u8>> {
    use skate2_formats::{
        host_path,
        pegasus::{LOCATION_DESC_DATA_TYPE_ID, LocationDescData},
        refpack,
    };

    // Dedicated locator arenas can be absent from the converted simulation bank.
    let stream = source.join("data/content/world/stream");
    let map = host_path::read(&stream.join("BAM.xsm"))?;
    let locations = LocationTable::parse(&host_path::read(&stream.join("BAM.loc"))?)?;
    let word = |bytes: &[u8], offset: usize| {
        u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap())
    };
    if map.len() < 32 || word(&map, 4) != 2 || map.len() != 32 + word(&map, 16) as usize * 40 {
        return Err("Skate spot locator collection map is invalid".into());
    }
    let mut bank = host_path::open(&stream.join("BAM.xsf"))?;
    let mut locators = BTreeMap::new();
    for row in map[32..].chunks_exact(40) {
        let mut payload = vec![0; word(row, 20) as usize];
        bank.seek(SeekFrom::Start(u64::from(word(row, 16))))?;
        bank.read_exact(&mut payload)?;
        for block in CollectionPayload::parse(&payload, word(row, 24))?.assets {
            let raw = refpack::decompress(&payload[block.data_range])?;
            let resources = Arena::split_file_resources(&raw)?;
            let arena = Arena::parse(&resources)?;
            for entry in arena
                .dictionary
                .iter()
                .filter(|entry| entry.type_id == LOCATION_DESC_DATA_TYPE_ID)
            {
                let data = LocationDescData::parse(
                    arena
                        .object_bytes(&resources, entry)
                        .ok_or("Skate spot locator extent")?,
                )?;
                for locator in &data.locations {
                    let Some(name) = locator.name.as_deref() else {
                        continue;
                    };
                    let key = name.to_ascii_lowercase();
                    if !(key.contains("ownspot")
                        || key.starts_with("fp_u1_ots20_")
                        || key.contains("spotbattle"))
                        || locations.find(name).is_none()
                    {
                        continue;
                    }
                    let slots = data
                        .sub_locations_for(locator)
                        .ok_or("Skate spot spawn slots")?;
                    let slots: Vec<_> = slots
                        .iter()
                        .map(|slot| slot.transform.map(f32::to_bits))
                        .collect();
                    let value = (locator.transform.map(f32::to_bits), slots);
                    match locators.entry(key) {
                        std::collections::btree_map::Entry::Vacant(entry) => {
                            entry.insert(value);
                        }
                        std::collections::btree_map::Entry::Occupied(entry)
                            if entry.get() != &value =>
                        {
                            return Err(format!("Conflicting authored spot locator {name}").into());
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    if locators.is_empty() {
        return Err("Skate spot atlas contains no authored start transforms".into());
    }
    println!("Skate 1: {} exact streamed spot locators", locators.len());
    Ok(serde_json::to_vec(&locators)?)
}

fn destination_ground(
    work: &Path,
    map: &CollectionMap,
    space: &CollectionSpace,
    target: [f32; 3],
) -> Result<skate2_beta_world::Ground> {
    let mut ground = Vec::new();
    for zone in space.focus_collections(target, 28., 16) {
        let row = map
            .collections
            .iter()
            .find(|row| row.id == zone.id)
            .ok_or("Sim tile absent from map")?;
        let stream = fs::read(work.join(format!("{}.xsf", row.filename)))?;
        let start = row.payload_offset as usize;
        let payload = stream
            .get(start..start + row.payload_size as usize)
            .ok_or("Sim tile payload range")?;
        for block in CollectionPayload::parse(payload, row.asset_count)?.assets {
            let resources = decode_arena(&payload[block.data_range])?.resources;
            let arena = Arena::parse(&resources)?;
            skate2_beta_world::add_ground(&arena, &resources, &mut ground)?;
        }
    }
    Ok(ground)
}

fn location_preview(screens: &MountedBig, photo: &str, key: &str) -> Result<Vec<u8>> {
    let bytes = screens.read_path(&format!(r"{IMAGES}\{photo}.rx2"))?;
    rename_primary_texture(bytes, photo, key)
}

fn rename_primary_texture(mut bytes: Vec<u8>, source: &str, key: &str) -> Result<Vec<u8>> {
    let original = format!("{source}_textures\\1.Texture\0");
    let renamed = format!("{key}.Texture");
    let offset = bytes
        .windows(original.len())
        .position(|window| window.eq_ignore_ascii_case(original.as_bytes()))
        .ok_or_else(|| format!("Could not find the primary Skate texture for {source}"))?;
    if renamed.len() >= original.len() {
        return Err(format!("Preview name {renamed} does not fit").into());
    }
    let slot = &mut bytes[offset..offset + original.len()];
    slot.fill(0);
    slot[..renamed.len()].copy_from_slice(renamed.as_bytes());
    Ok(bytes)
}

pub(crate) fn build(
    source: &Path,
    work: &Path,
    output: &Path,
    stock: &Path,
    progress: &dyn Fn(u8),
) -> Result<()> {
    let mut files = BTreeMap::new();
    original_resources(source, &mut files)?;
    original_spot_resources(source, &mut files)?;
    files.extend(
        crate::skate1_import::skate1_ped_animation::playback_resources(source, stock)?
            .into_iter()
            .map(|(path, bytes)| (path, Entry::Data(bytes))),
    );
    let (detail_normals, height_maps) =
        crate::skate1_import::skate1_shadows::surface_resources(source)?;
    files.insert(
        r"data\skate1\detail_normals.bin".into(),
        Entry::Data(detail_normals),
    );
    files.insert(
        r"data\skate1\shadow_heights.bin".into(),
        Entry::Data(height_maps),
    );
    files.extend(
        city_population::prepare(source, stock)?
            .into_iter()
            .map(|(path, bytes)| (path, Entry::Data(bytes))),
    );
    let (mut stream_overrides, city_dmo_chunks) = city_stream::prepare(source, work)?;
    files.insert(
        r"data\skate1\dmo_chunks.bin".into(),
        Entry::Data(city_dmo_chunks),
    );
    for suffix in ["Sim", "Pres", "Tex"] {
        for extension in ["xsm", "xss", "xst"] {
            let filename = format!("{STREAM}_{suffix}.{extension}");
            let original = || Entry::File(work.join(&filename));
            files.insert(
                format!(r"{DIRECTORY}\{filename}"),
                stream_overrides
                    .remove(&filename)
                    .map_or_else(original, Entry::Data),
            );
        }
        let map = CollectionMap::parse(&fs::read(work.join(format!("{STREAM}_{suffix}.xsm")))?)?;
        for row in map.collections {
            let filename = format!("{}.xsf", row.filename);
            let original = || Entry::File(work.join(&filename));
            files.insert(
                format!(r"{DIRECTORY}\{filename}"),
                stream_overrides
                    .remove(&filename)
                    .map_or_else(original, Entry::Data),
            );
        }
    }
    for (filename, data) in stream_overrides {
        files.insert(format!(r"{DIRECTORY}\{filename}"), Entry::Data(data));
    }
    for model in LOOSE_MODELS {
        let filename = format!("{model}.rx2");
        files.insert(
            format!(r"data\content\world\skate1\models\{filename}"),
            Entry::File(work.join("models").join(filename)),
        );
    }
    let map = CollectionMap::parse(&fs::read(work.join(format!("{STREAM}_Sim.xsm")))?)?;
    let space = CollectionSpace::parse(&fs::read(work.join(format!("{STREAM}_Sim.xss")))?)?;
    let original = fs::read_to_string(work.join(format!("{STREAM}_Sim.loc")))?;
    let table = LocationTable::parse(original.as_bytes())?;
    let end = original
        .rfind("</LocationTable>")
        .ok_or("LocationTable terminator missing")?;
    let mut locations = original[..end].to_owned();
    let screens = MountedBig::open(source.join("data/fe/screens.big"), false)?;
    let map_image = screens.read_path(r"data\fe\source\screens\mapping\maps\mainmap.rx2")?;
    files.insert(
        r"data\fe\source\images\map\s1_city_map.rx2".into(),
        Entry::Data(rename_primary_texture(map_image, "mainmap", "s1_city_map")?),
    );
    let mut rows = Vec::new();
    for &(key, title, original_name, photo) in STOPS {
        let mut transform = table
            .find(original_name)
            .ok_or_else(|| format!("missing original start {original_name}"))?
            .transform;
        let position = [transform[12], transform[13], transform[14]];
        let ground = destination_ground(work, &map, &space, position)?;
        let start = skate2_beta_world::spawn_footprint(&ground, position).ok_or_else(|| {
            format!("{title} has no safe ground near {position:?} ({original_name})")
        })?;
        transform[12..15].copy_from_slice(&start);
        let values = transform.map(|value| value.to_string()).join(",");
        writeln!(
            locations,
            "<Location><Name>{key}</Name><Category>Spawn</Category><Transform>{values}</Transform></Location>"
        )?;
        println!("{title} {key} {start:?} from {position:?}");
        let image = match photo {
            "" => "",
            // Skate 2 ships a dedicated photo of the same Old Town landmark.
            CATHEDRAL_PREVIEW => CATHEDRAL_PREVIEW,
            _ => {
                files.insert(
                    format!(r"{IMAGES}\{key}.rx2"),
                    Entry::Data(location_preview(&screens, photo, key)?),
                );
                key
            }
        };
        rows.push((STREAM, key, title, key, image));
    }
    locations.push_str(&original[end..]);
    let _ = LocationTable::parse(locations.as_bytes())?;
    files.insert(
        format!(r"{DIRECTORY}\{STREAM}_Sim.loc"),
        Entry::Data(locations.into_bytes()),
    );
    files.insert(
        VAULT.into(),
        Entry::Data(world_vault::skate1_city_locations(&rows)?),
    );
    // Survey the final gate and collision overrides before writing any large cache.
    progress(64);
    let tables = super::travel::survey(
        |name, range| {
            let data = match files
                .get(name)
                .ok_or_else(|| format!("Missing collision bank {name}"))?
            {
                Entry::File(path) => std::borrow::Cow::Owned(fs::read(path)?),
                Entry::Data(bytes) => std::borrow::Cow::Borrowed(bytes.as_slice()),
            };
            match range {
                None => Ok(data.into_owned()),
                Some(span) => Ok(data
                    .get(span.start as usize..span.end as usize)
                    .ok_or("Truncated simulation bank")?
                    .to_vec()),
            }
        },
        stock,
    )?;
    files.extend(
        tables
            .into_iter()
            .map(|(name, data)| (name.to_owned(), Entry::Data(data))),
    );
    progress(71);
    let partial = output.with_extension("partial");
    pack::write_named_big_stream(
        &partial,
        files.keys().map(String::as_str),
        |name| match &files[name] {
            Entry::File(path) => Ok(std::borrow::Cow::Owned(fs::read(path)?)),
            Entry::Data(bytes) => Ok(std::borrow::Cow::Borrowed(bytes.as_slice())),
        },
    )?;
    let archive = MountedBig::open(&partial, false)?;
    if archive.archive().entries.len() != files.len() {
        return Err("Skate 1 city archive lost entries".into());
    }
    for (name, entry) in &files {
        if let Entry::Data(expected) = entry
            && archive.read_path(name)? != *expected
        {
            return Err(format!("Archive roundtrip changed {name}").into());
        }
    }
    fs::rename(&partial, output)?;
    println!(
        "Skate 1 San Vanelona: {} entries and {} destinations",
        files.len(),
        rows.len()
    );
    Ok(())
}
