// Skate's authored Own the Spot data on the host's two native challenge graphs.
use crate::challenge::{
    attrib_db::{AttribDb, Element, Synthesis},
    keys::{class, hash64},
};
use skate2_formats::{
    location::LocationTable,
    mount::{MountSet, MountedBig},
    pegasus::{LOCATION_DESC_DATA_TYPE_ID, LocationDescData},
    rw4::Arena,
    stream::{CollectionMap, CollectionPayload, decode_arena},
};
use std::{collections::BTreeMap, sync::{Arc, Mutex, OnceLock, Weak}};

#[path = "party_venues.rs"]
mod venues;
#[path = "party_missions.rs"]
pub(crate) mod missions;
pub(super) use missions::load as load_missions;
pub(crate) use venues::party_keys;

pub(crate) const TITLE: &str = "Skate 1 Own the Spot";
const SOLO_PREFIX: &str = "skate1_solo_ots_";
pub(crate) const PARTY_PREFIX: &str = "skate1_party_ots_";
pub(crate) const KILLED_IT_SCORE: u64 = 0x32e0_9854_0a7e_fcad;
const TITLES: &str = r"data\skate1\spot_titles.json";
const EXTRA_PARTY_SPOTS: &str = r"data\skate1\party_spots.json";
const VAULT: &str = r"data\skate1\db\skater.vlt";
const LOCATORS: &str = r"data\content\world\stream\S1_BAM\S1_BAM_Sim.loc";
const AUTHORED_LOCATORS: &str = r"data\skate1\spot_locators.json";
const SIM_MAP: &str = r"data\content\world\stream\S1_BAM\S1_BAM_Sim.xsm";
const COUNT: u8 = 20;
const PARTY_COUNT: u8 = 26;
const SOLO_TEMPLATE: &str = "f_1a_02_ots_wf01_artstructure";
const PARTY_TEMPLATE: &str = "f_1a_24_ots_svm13_rockgap_ol";
const SESSION_TEMPLATE: &str = "f_1a_21_ots_wf1_boatpool_ol";

pub(crate) fn keys(party: bool) -> impl Iterator<Item = u64> {
    static SOLO: OnceLock<[u64; COUNT as usize]> = OnceLock::new();
    static PARTY: OnceLock<[u64; PARTY_COUNT as usize]> = OnceLock::new();
    let keys: &[u64] = if party {
        PARTY.get_or_init(|| std::array::from_fn(|index| hash64(&name((index + 1) as u8, true))))
    } else {
        SOLO.get_or_init(|| std::array::from_fn(|index| hash64(&name((index + 1) as u8, false))))
    };
    keys.iter().copied()
}

pub(crate) fn is_solo(key: u64) -> bool {
    keys(false).any(|spot| spot == key)
}

pub(crate) fn is_party(key: u64) -> bool {
    keys(true).any(|spot| spot == key) || venues::contains(key)
}

fn name(number: u8, party: bool) -> String {
    let prefix = if party { PARTY_PREFIX } else { SOLO_PREFIX };
    format!("{prefix}{number:02}")
}

pub(crate) fn is_spot_locator(name: &str) -> bool {
    name.starts_with("ol_skate_") || name.starts_with("he_p1_skate02_") || name.contains("ownspot") || name.starts_with("fp_u1_ots20_") || name.contains("spotbattle")
}

#[derive(Clone)]
pub(crate) struct SpotLocator {
    pub name: String,
    pub transform: [f32; 16],
    pub sub_locations: Vec<[f32; 16]>,
}

struct CachedLocators {
    archive: Weak<MountedBig>,
    locators: Vec<SpotLocator>,
}

static LOCATORS_CACHE: Mutex<Option<CachedLocators>> = Mutex::new(None);

pub(crate) fn locators(mounts: &MountSet) -> Result<Vec<SpotLocator>, String> {
    if let Some(data) = crate::skate1::linked() {
        return Ok(data.spot_locators.clone());
    }
    let Some(archive) = mounts.dlc_archives().into_iter()
        .find(|archive| archive.archive().find_path(TITLES).is_some()) else {
        return mounts.archives().iter().find(|archive| archive.archive().find_path(TITLES).is_some())
            .map_or_else(|| Ok(Vec::new()), |archive| read_locators(archive).map_err(|error| error.to_string()));
    };
    let mut cache = LOCATORS_CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(cached) = cache.as_ref()
        && cached.archive.ptr_eq(&Arc::downgrade(&archive))
    {
        return Ok(cached.locators.clone());
    }
    let locators = read_locators(&archive).map_err(|error| format!("Skate spot locators: {error}"))?;
    *cache = Some(CachedLocators { archive: Arc::downgrade(&archive), locators: locators.clone() });
    Ok(locators)
}

fn read_locators(archive: &MountedBig) -> Result<Vec<SpotLocator>, Box<dyn std::error::Error>> {
    let mut locators: BTreeMap<_, _> = LocationTable::parse(&archive.read_path(LOCATORS)?)?
        .locations.into_iter().filter_map(|location| {
            let key = location.name.to_ascii_lowercase();
            is_spot_locator(&key).then_some((
                key, SpotLocator { name: location.name, transform: location.transform, sub_locations: Vec::new() },
            ))
        }).collect();
    if archive.archive().find_path(AUTHORED_LOCATORS).is_some() {
        let stored: BTreeMap<String, ([u32; 16], Vec<[u32; 16]>)> =
            serde_json::from_slice(&archive.read_path(AUTHORED_LOCATORS)?)?;
        for (name, (transform, slots)) in stored {
            let locator = locators.get_mut(&name).ok_or_else(|| format!("Unknown Skate spot locator {name}"))?;
            locator.transform = transform.map(f32::from_bits);
            locator.sub_locations = slots.into_iter().map(|slot| slot.map(f32::from_bits)).collect();
        }
        missions::apply(&mut locators);
        return Ok(locators.into_values().collect());
    }
    let map = CollectionMap::parse(&archive.read_path(SIM_MAP)?)?;
    for row in map.collections {
        let path = format!(r"data\content\world\stream\S1_BAM\{}.xsf", row.filename);
        let bytes = archive.read_path(&path)?;
        let start = row.payload_offset as usize;
        let payload = bytes.get(start..start + row.payload_size as usize).ok_or("Sim payload range")?;
        for asset in CollectionPayload::parse(payload, row.asset_count)?.assets {
            let resources = decode_arena(&payload[asset.data_range])?.resources;
            let arena = Arena::parse(&resources)?;
            for entry in arena.dictionary.iter().filter(|entry| entry.type_id == LOCATION_DESC_DATA_TYPE_ID) {
                let bytes = arena.object_bytes(&resources, entry).ok_or("Sim locator data")?;
                let data = LocationDescData::parse(bytes)?;
                for desc in &data.locations {
                    let Some(locator) = desc.name.as_ref().and_then(|name| locators.get_mut(&name.to_ascii_lowercase())) else { continue };
                    if desc.sub_location_count > 0 && locator.sub_locations.is_empty() {
                        locator.sub_locations = data.sub_locations_for(desc).ok_or("Sim locator spawn array")?
                            .iter().map(|spawn| spawn.transform).collect();
                    }
                }
            }
        }
    }
    missions::apply(&mut locators);
    Ok(locators.into_values().collect())
}

/// The scope check is the city pack's own catalog, so an older pack stays usable.
pub(crate) fn graft(mounts: &MountSet, db: &mut AttribDb) -> Result<(), String> {
    if !mounts.contains_path(TITLES) {
        return Ok(());
    }
    let bytes = mounts
        .read_path(TITLES)
        .map_err(|error| error.to_string())?;
    let titles: BTreeMap<String, String> =
        serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    let source = AttribDb::load(mounts, &[VAULT]).map_err(|error| error.to_string())?;
    let locators = locators(mounts)?;
    install(db, &source, &locators, &titles, Some(mounts))
}

pub(crate) fn titles(db: &AttribDb, english: impl Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    (1..=COUNT).filter_map(|number| {
        let name = name_in_skate(number);
        let id = db.attribute(class::CHALLENGES, hash64(&name), hash64("Title"))?.text(0)?;
        Some((name, english(id)?))
    }).collect()
}

fn world_location() -> u64 {
    crate::skate1::linked().map_or_else(|| hash64("s1_city_school"), |data| data.district.render_location)
}

/// The link supplies its own multiplayer graph. Only add the solo campaign and two extra ramps.
pub(crate) fn graft_native(data: &crate::skate1::Skate1Data, db: &mut AttribDb) -> Result<(), String> {
    install(db, &data.db, &data.spot_locators, &data.solo_titles, None)
}

fn install(
    db: &mut AttribDb,
    source: &AttribDb,
    locators: &[SpotLocator],
    titles: &BTreeMap<String, String>,
    legacy: Option<&MountSet>,
) -> Result<(), String> {
    let has_location = |name: &str| locators.iter().any(|locator| locator.name.eq_ignore_ascii_case(name));
    venues::install(db, source, locators, legacy.is_some());
    let progression = class::PROGRESSION_CHALLENGES;
    let native_progression = db
        .collections(progression)
        .iter()
        .copied()
        .find(|&key| db.layout_text(progression, key, 1) == Some(SOLO_TEMPLATE))
        .ok_or("Skate 2 Own the Spot progression template missing")?;
    let mut loaded = 0;
    for number in 1..=COUNT {
        let solo = name_in_skate(number);
        let title = titles
            .get(&solo)
            .ok_or_else(|| format!("Skate spot title missing: {solo}"))?;
        for &party in if legacy.is_some() { &[false, true][..] } else { &[false][..] } {
            let first = format!("mp_{solo}");
            let second = format!("mp_fp_u1_ownspot_{number:02}");
            let key = if party {
                [hash64(&first), hash64(&second)]
                    .into_iter()
                    .find(|&key| source.has_collection(class::CHALLENGES, key))
            } else {
                Some(hash64(&solo))
            };
            let Some(key) = key else {
                return Err(format!("Skate spot party record missing: {solo}"));
            };
            let target = name(number, party);
            let spot = ShippedSpot {
                key,
                target: &target,
                title,
                number,
                party,
                session: party && number == 6, // The Old Pool uses the host's Session Spot rules.
            };
            graft_spot(db, source, &spot, has_location)
                .ok_or_else(|| format!("Cannot register Skate spot {target}"))?;
            if !party && !graft_progression(db, native_progression, &spot) {
                return Err(format!(
                    "Cannot register Skate spot progression for {target}"
                ));
            }
            loaded += 1;
        }
    }
    if let Some(mounts) = legacy.filter(|m| m.contains_path(EXTRA_PARTY_SPOTS)) {
        let data = mounts.read_path(EXTRA_PARTY_SPOTS).map_err(|error| error.to_string())?;
        let extra: Vec<AdditionalPartySpot> = serde_json::from_slice(&data).map_err(|error| error.to_string())?;
        if extra.len() != usize::from(PARTY_COUNT - COUNT) {
            return Err("Unexpected Skate 1 Party Play location count".into());
        }
        for (number, entry) in (COUNT + 1..=PARTY_COUNT).zip(&extra) {
            let target = name(number, true);
            let spot = ShippedSpot {
                key: hash64(&entry.source),
                target: &target,
                title: &entry.title,
                number,
                party: true,
                session: entry.session,
            };
            graft_spot(db, source, &spot, has_location)
                .ok_or_else(|| format!("Cannot register Skate spot {target} ({})", entry.source))?;
            loaded += 1;
        }
    }
    if std::env::var_os("SKATE2_TRACE_CAREER").is_some() {
        eprintln!(
            "Skate 1 Own the Spot: {loaded} entries use the native challenge graphs"
        );
    }
    Ok(())
}

fn graft_progression(db: &mut AttribDb, template: u64, spot: &ShippedSpot<'_>) -> bool {
    const CLASS: u64 = class::PROGRESSION_CHALLENGES;
    let key = hash64(spot.target);
    let id = 0x5331_0000 | u32::from(spot.number);
    if db
        .collections(CLASS)
        .iter()
        .any(|&row| db.layout_word(CLASS, row, 12) == id)
    {
        return false;
    }
    let mut layout = [0_u8; 64];
    layout[28] = 1; // Starting: DLC spots can be selected together.
    layout[44..48].copy_from_slice(&db.layout_word(CLASS, template, 11).to_be_bytes());
    layout[48..52].copy_from_slice(&id.to_be_bytes());
    let mut values = Synthesis::default();
    let layout_index = values.value(&layout, &[(4, spot.target.to_owned())]);
    let name_index = values.text_value(spot.target);
    let title_index = values.text_value(&format!("#{}", spot.title));
    let nodes = db.synthesize(values);
    let drop = db.definition_keys(CLASS);
    db.graft(
        CLASS,
        key,
        template,
        &drop,
        &[
            (hash64("Name"), nodes[name_index]),
            (hash64("Title"), nodes[title_index]),
        ],
    ) && db.set_grafted_layout(CLASS, key, nodes[layout_index])
}

struct ShippedSpot<'a> {
    key: u64,
    target: &'a str,
    title: &'a str,
    number: u8,
    party: bool,
    session: bool,
}

#[derive(serde::Deserialize)]
struct AdditionalPartySpot {
    source: String,
    title: String,
    session: bool,
}

fn graft_spot(
    db: &mut AttribDb,
    source: &AttribDb,
    spot: &ShippedSpot<'_>,
    has_location: impl Fn(&str) -> bool,
) -> Option<()> {
    const C: u64 = class::CHALLENGES;
    const G: u64 = class::CHALLENGE_GLOBAL_DATA;
    const L: u64 = class::CHALLENGE_LOCAL_DATA;
    const O: u64 = class::CHALLENGE_OBJECTIVE;
    const ATTEMPT: u64 = 0x5382_98df_635d_3f72;
    const WAITING: u64 = 0x8357_b4a9_1366_b98e;
    const LOCAL_SPOT_VOLUMES: u64 = 0x0a67_5615_20c8_5c04;
    let template = hash64(if spot.session {
        SESSION_TEMPLATE
    } else if spot.party {
        PARTY_TEMPLATE
    } else {
        SOLO_TEMPLATE
    });
    let key = hash64(spot.target);
    let attr = |field| source.attribute(C, spot.key, hash64(field));
    let locator = |field| {
        attr(field)
            .and_then(|value| value.text(0))
            .filter(|value| !value.is_empty())
    };
    let attempt = if spot.party {
        locator("SkateAttemptSpawnPoint")?
    } else {
        locator("StartLocation")?
    };
    let observer = locator("Location")?;
    let map_start = locator("MapStartLocation").unwrap_or(attempt);
    let welcome = if spot.party { observer } else { map_start };
    if ![attempt, observer, map_start]
        .into_iter()
        .all(&has_location)
    {
        eprintln!(
            "Skate spot {} missing a source locator: {attempt}, {observer}, {map_start}",
            spot.target
        );
        return None;
    }
    let template_reference = |field| {
        db.attribute(C, template, hash64(field))?
            .ref_spec(0)
            .map(|(_, key)| key)
    };
    let template_global = template_reference("GlobalData")?;
    let template_local = template_reference("LocalData")?;
    let mut values = Synthesis::default();
    let mut global = vec![
        (hash64("Location"), values.text_value(welcome)),
        (
            hash64("WorldLocation"),
            values.value(
                &reference(class::FE_LOCATIONS, world_location()),
                &[],
            ),
        ),
        (hash64("AvailableOnline"), values.word([0; 4])),
    ];
    let image = format!("s1_ots_{:02}", spot.number);
    global.push((hash64("FELargeImage"), values.text_value(if crate::skate1::is_linked() { "any_location" } else { &image })));
    let mut challenge = vec![
        (hash64("Name"), values.text_value(spot.target)),
        (
            hash64("Title"),
            values.text_value(&format!("#{}", spot.title)),
        ),
        (hash64("GlobalData"), values.value(&reference(G, key), &[])),
        (hash64("LocalData"), values.value(&reference(L, key), &[])),
        (hash64("StartLocation"), values.text_value(attempt)),
        (hash64("MapStartLocation"), values.text_value(map_start)),
        // The host's optional end film belongs to its own spot geometry.
        (0x5ef5_d603_94d1_9004, values.text_value("")),
    ];
    for field in [
        "PointRequirement",
        "TimeLimit",
        "NumRounds",
        "OutOfBoundsTime",
        "OTSIntroDelay",
        "AllowSessionMarkersToBeUsed",
        "AllowSessionMarkersToBeSet",
        "GlobalActivateRadius",
    ] {
        let field = hash64(field);
        if db.defines_alike(C, source, C, field)
            && let Some(node) = source.copy_value(C, spot.key, field, &mut values)
        {
            challenge.push((field, node));
        }
    }
    let score = source.copy_value(C, spot.key, hash64("OTSScoringBoundary"), &mut values)?;
    let bounds = source.copy_value(C, spot.key, hash64("OTSTriggerBoundary"), &mut values)?;
    let volume = source.copy_value(C, spot.key, hash64("OTSSpotVolumes"), &mut values)?;
    challenge.extend([
        (hash64("OTSScoringBoundary"), score),
        (hash64("OTSTriggerBoundary"), bounds),
    ]);
    let local = vec![(LOCAL_SPOT_VOLUMES, volume)];
    let arrows = convert_arrows(db, source, spot, &mut values, &has_location)?;
    challenge.push((hash64("VisualIndicators"), arrows));
    let objective = if spot.party {
        challenge.extend([
            (hash64("SpotVolumes"), volume),
            (hash64("ScoringBoundary"), score),
            (hash64("ChallengeBoundary"), bounds),
            (ATTEMPT, values.text_value(attempt)),
            (WAITING, values.text_value(observer)),
        ]);
        None
    } else {
        // Skate has one authored target. Use it as the baseline for the
        // host's Kill target until the player has a qualifying personal best.
        let point_requirement = hash64("PointRequirement");
        let target = challenge.iter().find(|&&(field, _)| field == point_requirement)?.1;
        challenge.push((KILLED_IT_SCORE, target));
        let objective_field = hash64("Objectives");
        let template_objective = db.attribute(C, template, objective_field)?.ref_spec(0)?.1;
        let objective_key = hash64(&format!("{}/objective", spot.target));
        let objective_reference = reference(O, objective_key);
        let size = db.definition(C, objective_field)?.size;
        challenge.push((
            objective_field,
            values.array(size, &[Element::Bytes(&objective_reference)]),
        ));
        let definition = solo_objective_definition(
            db, template_objective, &attr("OTSSpotVolumes")?, &mut values,
        )?;
        Some((template_objective, objective_key, [
            (crate::challenge::objectives::field::SCORING_BOUNDARY, score),
            (crate::challenge::objectives::field::OBJECTIVE_DEFINITION, definition),
        ]))
    };
    let nodes = db.synthesize(values);
    let mut graft = |class, key, template, fields: &[(u64, usize)], removed: &[&str]| {
        let fields: Vec<_> = fields
            .iter()
            .map(|&(field, index)| (field, nodes[index]))
            .collect();
        let drop: Vec<_> = fields
            .iter()
            .map(|&(field, _)| field)
            .chain(removed.iter().map(|name| hash64(name)))
            .collect();
        db.graft(class, key, template, &drop, &fields)
    };
    if let Some((template, key, objective)) = objective
        && !graft(O, key, template, &objective, &[])
    {
        return None;
    }
    if !graft(G, key, template_global, &global, &["UnlockChallenge"])
        || !graft(L, key, template_local, &local, &[])
        || !graft(
            C,
            key,
            template,
            &challenge,
            &[
                "DebugName",
                "Description",
                "RequiredChallengeHull",
                "IntroPresentationEvents",
                "NISFlyThroughScene",
                "NISIntroScene",
                "NISOutroScene",
            ],
        )
    {
        return None;
    }
    Some(())
}

/// Retail's objective completes when the sequence hits its particular obstacle.
/// Keep that completion test and its points handler, substituting the imported
/// spot's original obstacles for the template's Art Structure volume.
fn solo_objective_definition(
    db: &AttribDb,
    template: u64,
    volumes: &crate::challenge::attrib_db::Attribute<'_>,
    values: &mut Synthesis,
) -> Option<usize> {
    let field = crate::challenge::objectives::field::OBJECTIVE_DEFINITION;
    let definition = db.attribute(class::CHALLENGE_OBJECTIVE, template, field)?;
    let bytes = definition.value_bytes(0)?;
    let location = definition.data(0)?;
    let mut checks = Vec::new();
    for index in 0..volumes.len() {
        let id = u64::from_be_bytes(volumes.value_bytes(index)?.get(8..16)?.try_into().ok()?);
        if id != 0 {
            checks.push(format!("ObjectiveTrigger.EnteredVolume({id})"));
        }
    }
    if checks.is_empty() {
        return None;
    }
    let mut texts = vec![(0, format!("do return {} end", checks.join(" or ")))];
    for offset in [12, 16] {
        if let Some(text) = db.text_at(location.offset_by(offset)) {
            texts.push((offset, text.to_owned()));
        }
    }
    Some(values.value(&bytes, &texts))
}

/// An owned Skate 1 spot challenges the player to beat their previous score.
pub(crate) fn personal_best_target(world: &crate::challenge::system::World, key: u64) -> Option<f32> {
    if !is_solo(key) {
        return None;
    }
    let requirement = world.db.attribute(class::CHALLENGES, key, hash64("PointRequirement"))?.i32(0)?;
    let best = crate::challenge::signpost_progress::challenge_save_data(world, key, "ABD Points Earned");
    #[expect(clippy::cast_precision_loss, reason = "Lua scores use f32")]
    (best >= requirement).then_some(best as f32)
}

/// Skate stores obstacle arrows as location names. Give those same transforms
/// to Skate 2's native obstacle ribbon and let its challenge graph show them.
fn convert_arrows(
    db: &AttribDb,
    source: &AttribDb,
    spot: &ShippedSpot<'_>,
    values: &mut Synthesis,
    has_location: impl Fn(&str) -> bool,
) -> Option<usize> {
    const FIELD: u64 = 0x7ae8_fef7_7a54_bb91;
    let template = db
        .attribute(class::CHALLENGES, hash64(SOLO_TEMPLATE), FIELD)?
        .value_bytes(0)?;
    let original = source.attribute(class::CHALLENGES, spot.key, FIELD);
    let solo = || {
        source.attribute(
            class::CHALLENGES,
            hash64(&name_in_skate(spot.number)),
            FIELD,
        )
    };
    let arrows = original.filter(|attr| !attr.is_empty()).or_else(solo)?;
    let mut locators = Vec::new();
    for index in 0..arrows.len() {
        let raw = arrows.value_bytes(index)?;
        if raw[0] != 0 || raw.get(24..28) != Some(&4_u32.to_be_bytes()) {
            continue;
        }
        let locator = source.text_at(arrows.data(index)?.offset_by(4))?;
        if has_location(locator) && !locators.contains(&locator) {
            locators.push(locator);
        }
    }
    if locators.is_empty() && spot.party && spot.number <= COUNT {
        for index in 0..solo()?.len() {
            let arrow = solo()?.data(index)?;
            let locator = source.text_at(arrow.offset_by(4))?;
            if has_location(locator) && !locators.contains(&locator) {
                locators.push(locator);
            }
        }
    }
    let size = u16::try_from(template.len()).ok()?;
    let bytes = template.repeat(locators.len());
    let texts = locators
        .into_iter()
        .enumerate()
        .map(|(index, locator)| (index as u32 * u32::from(size) + 0x18, locator.to_owned()))
        .collect::<Vec<_>>();
    Some(values.raw_array(u16::try_from(texts.len()).ok()?, size, &bytes, &texts))
}

fn name_in_skate(number: u8) -> String {
    format!("fp_u1_ownspot{number:02}")
}

fn reference(class: u64, key: u64) -> [u8; 24] {
    let mut value = [0; 24];
    value[..8].copy_from_slice(&class.to_be_bytes());
    value[8..16].copy_from_slice(&key.to_be_bytes());
    value
}
