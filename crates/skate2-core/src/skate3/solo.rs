//! Solo events from the mounted Skate 3 bank. The host supplies the offline
//! state graphs. Each objective still evaluates the source game's Lua.
use super::*;
use crate::challenge::objectives::field as obj;
use crate::challenge::stuff_menu::category as cat;

const OWN: u64 = 0xbe84_e249_4e2f_c3aa;
const KILL: u64 = 0x3677_267f_3aec_f0c8;
const OBJECTIVES: u64 = 0xc4b3_4541_5e85_37be;
const POINTS: u64 = 0x0c0c_fefb_9fc6_eb73;
const TRIGGER: u64 = 0xc2a0_54ab_f59e_414c;
const SCORING: u64 = 0x232a_8bed_9679_d405;
const O: u64 = class::CHALLENGE_OBJECTIVE;
const G: u64 = class::CHALLENGE_GLOBAL_DATA;
const L: u64 = class::CHALLENGE_LOCAL_DATA;
pub(crate) const CATEGORIES: [i32; 6] = [
    cat::S3_SPOTS,
    cat::S3_FILM,
    cat::S3_PHOTO,
    cat::S3_LOTS,
    cat::S3_GAPS,
    cat::S3_STAGES,
];

pub(crate) struct Event {
    pub key: u64,
    pub(super) source: u64,
    pub title: String,
    pub category: i32,
    pub stream: &'static str,
    pub render: u64,
    pub position: [f32; 2],
    /// The run-up is distinct from the pin used to locate the spot on the map.
    pub spot_start: Option<[f32; 16]>,
}

impl Skate3Data {
    pub(crate) fn solo_event(&self, key: u64) -> Option<&Event> {
        self.solo.iter().find(|event| event.key == key)
    }

    // Keep the unfinished solo conversions out of the live activity database.
    pub(crate) fn graft_spots(&self, db: &mut AttribDb) {
        for event in self.solo.iter().filter(|e| e.category == cat::S3_SPOTS) {
            self.graft_event(db, event);
        }
    }

    #[cfg(test)]
    pub(crate) fn graft_solo(&self, db: &mut AttribDb) {
        // The Quarry and industrial trick lists use TU3's eight-entry
        // tre-flip group, which is absent in Skate 2's challenge bank.
        use crate::challenge::tricks::{TRICK_GROUP_CLASS, TRICKS};
        let group = hash64("3flips");
        if !db.has_collection(TRICK_GROUP_CLASS, group) {
            let mut values = Synthesis::default();
            if let Some(i) = self
                .db
                .copy_value(TRICK_GROUP_CLASS, group, TRICKS, &mut values)
            {
                let node = db.synthesize(values)[i];
                db.graft(
                    TRICK_GROUP_CLASS,
                    group,
                    hash64("late_flips"),
                    &[],
                    &[(TRICKS, node)],
                );
            }
        }
        let mut counts = [0; CATEGORIES.len()];
        for event in &self.solo {
            if self.graft_event(db, event).is_some() {
                if let Some(i) = CATEGORIES
                    .iter()
                    .position(|&category| category == event.category)
                {
                    counts[i] += 1;
                }
            }
        }
        eprintln!(
            "Skate 3 solo challenges: {} spots, {} films, {} photos, {} lot gaps, {} more lot stages",
            counts[0], counts[1], counts[2], counts[4], counts[5]
        );
    }
}

pub(super) fn catalog(
    lots: &[lots::Lot],
    db: &mut AttribDb,
    mounts: &MountSet,
    text: &dyn Fn(&str) -> Option<String>,
    locators: &HashMap<u32, [f32; 16]>,
    areas: &HashMap<u32, usize>,
    districts: &[District],
) -> Vec<Event> {
    let mut events = Vec::new();
    for source in db.leaf_collections(CHALLENGES) {
        let Some((_, global)) = refer(db, CHALLENGES, source, GLOBAL_DATA) else {
            continue;
        };
        let Some(name) = string(db, CHALLENGES, source, CHALLENGE_NAME).map(str::to_owned) else {
            continue;
        };
        let category = match db
            .attribute(G, global, CHALLENGE_TYPE)
            .and_then(|a| a.i32(0))
        {
            Some(9) => cat::S3_SPOTS,
            Some(7) => cat::S3_FILM,
            Some(38) => cat::S3_PHOTO,
            Some(42) if name.contains("_gap_") => cat::S3_GAPS,
            Some(42) if lots.iter().any(|lot| lot.stages.contains(&source)) => cat::S3_STAGES,
            _ => continue,
        };
        let Some(title) = string(db, G, global, TITLE)
            .and_then(text)
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        else {
            continue;
        };
        let Some(hash) = string(db, G, global, LOCATION).map(hash_value32) else {
            continue;
        };
        let Some(district) = areas.get(&hash).and_then(|&index| districts.get(index)) else {
            continue;
        };
        let Some(at) = locators.get(&hash) else {
            continue;
        };
        let key = hash64(&format!("s3_solo_{name}"));
        let path = format!(r"{LOCAL_DATA_VAULTS}\{name}.vlt");
        if db.load_more(mounts, &path).is_err() {
            continue;
        }
        let spot_start = if category == cat::S3_SPOTS {
            refer(db, CHALLENGES, source, LOCAL_DATA)
                .and_then(|(_, local)| string(db, L, local, START_LOCATION))
                .and_then(|start| {
                    local_spawn(mounts, &name, start)
                        .or_else(|| locators.get(&hash_value32(start)).copied())
                })
        } else {
            None
        };
        events.push(Event {
            spot_start,
            source,
            key,
            title,
            category,
            stream: district.spec.stream,
            render: district.render_location,
            position: [at[12], at[14]],
        });
    }
    events.sort_by_key(|e| e.key);
    events.dedup_by_key(|e| e.key);
    events.sort_by_key(|e| e.title.to_lowercase());
    events
}

// The map teleports before the challenge streams its Sim hull. Read the
// matching location now, with the same first-player slot as GetSpawnLocation.
// Unavailable data leaves the normal challenge locator as the fallback.
fn local_spawn(
    mounts: &skate2_formats::mount::MountSet,
    mission: &str,
    locator: &str,
) -> Option<[f32; 16]> {
    use skate2_formats::{
        pegasus::{LOCATION_DESC_DATA_TYPE_ID, LocationDescData},
        rw4::Arena,
        stream::{CollectionMap, CollectionPayload, decode_arena},
    };
    let dir = format!(r"data\content\missions\{mission}");
    let map = CollectionMap::parse(
        &mounts
            .read_path(&format!(r"{dir}\{mission}_sim.xsm"))
            .ok()?,
    )
    .ok()?;
    for row in map.collections {
        let bytes = mounts
            .read_path(&format!(r"{dir}\{}.xsf", row.filename))
            .ok()?;
        let start = row.payload_offset as usize;
        let payload = bytes.get(start..start + row.payload_size as usize)?;
        for asset in CollectionPayload::parse(payload, row.asset_count)
            .ok()?
            .assets
        {
            let Ok(decoded) = decode_arena(payload.get(asset.data_range)?) else {
                continue;
            };
            let resources = decoded.resources;
            let Ok(arena) = Arena::parse(&resources) else {
                continue;
            };
            for entry in arena
                .dictionary
                .iter()
                .filter(|e| e.type_id == LOCATION_DESC_DATA_TYPE_ID)
            {
                let data = LocationDescData::parse(arena.object_bytes(&resources, entry)?).ok()?;
                for desc in &data.locations {
                    if desc
                        .name
                        .as_deref()
                        .is_some_and(|name| name.eq_ignore_ascii_case(locator))
                    {
                        return Some(
                            data.sub_locations_for(desc)
                                .and_then(|s| s.first())
                                .map_or(desc.transform, |s| s.transform),
                        );
                    }
                }
            }
        }
    }
    None
}

fn refer(db: &AttribDb, class: u64, key: u64, field: u64) -> Option<(u64, u64)> {
    db.attribute(class, key, field)?.ref_spec(0)
}
fn string(db: &AttribDb, class: u64, key: u64, field: u64) -> Option<&str> {
    db.attribute(class, key, field)?
        .text(0)
        .filter(|v| !v.is_empty())
}

// TU3 passes 64-bit IDs as quoted decimals. Translate them before the
// host Lua VM narrows them, using the same ID mapping as trigger dispatch.
fn script(source: &str, volumes: &mut Vec<u64>) -> Option<String> {
    let mut result = String::with_capacity(source.len());
    for (index, token) in source.split('"').enumerate() {
        if index % 2 == 1
            && token.len() >= 14
            && let Ok(id) = token.parse::<u64>()
        {
            if !volumes.contains(&id) {
                volumes.push(id);
            }
            result.push_str(&id_float(id).to_string());
        } else {
            result.push_str(token);
        }
        result.push('"');
    }
    result.pop();
    // Do not offer missions whose objective depends on missing host services.
    let mut calls = crate::challenge::objective_natives::natives();
    calls.extend(crate::challenge::objective_natives::LINKED_QUERIES);
    for line in source.lines() {
        let code = line.split("--").next()?;
        for prefix in code.split('(').collect::<Vec<_>>().split_last()?.1 {
            let call = prefix
                .trim_end()
                .rsplit(|ch: char| !ch.is_ascii_alphanumeric() && !matches!(ch, '_' | '.'))
                .next()?;
            if let Some((module, method)) = call.split_once('.')
                && !calls.iter().any(|&(m, f, _)| m == module && f == method)
            {
                return None;
            }
        }
    }
    Some(result)
}

type Fields = Vec<(u64, usize)>;
fn nodes(all: &[ForeignNode], fields: &Fields) -> Vec<(u64, ForeignNode)> {
    fields.iter().map(|&(f, i)| (f, all[i])).collect()
}

impl Skate3Data {
    fn graft_event(&self, db: &mut AttribDb, event: &Event) -> Option<()> {
        let src = &*self.db;
        let key = event.key;
        let spot = event.category == cat::S3_SPOTS;
        let template = hash64(if spot {
            "f_1a_02_ots_wf01_artstructure"
        } else {
            "m_6p_03_film_team_03"
        });
        let (_, g) = refer(src, CHALLENGES, event.source, GLOBAL_DATA)?;
        let (_, l) = refer(src, CHALLENGES, event.source, LOCAL_DATA)?;
        let (_, tg) = refer(db, CHALLENGES, template, GLOBAL_DATA)?;
        let (_, tl) = refer(db, CHALLENGES, template, LOCAL_DATA)?;
        let (_, to) = refer(db, CHALLENGES, template, OBJECTIVES)?;
        let stage = matches!(event.category, cat::S3_GAPS | cat::S3_STAGES);
        let (group, own) = if stage {
            (G, g)
        } else {
            refer(src, G, g, OWN)?
        };
        let objectives = src.attribute(group, own, OBJECTIVES)?;
        if objectives.is_empty() {
            return None;
        }
        let location = string(src, G, g, LOCATION)?;
        let start = string(src, L, l, START_LOCATION).unwrap_or(location);
        let source_name = string(src, CHALLENGES, event.source, CHALLENGE_NAME)?;
        let name = format!("s3_solo_{source_name}");
        let mut v = Synthesis::default();
        let mut global = vec![(LOCATION, v.text_value(location)), (ONLINE, v.word([0; 4]))];
        if let Some(image) = src.copy_value(G, g, FE_LARGE_IMAGE, &mut v) {
            global.push((FE_LARGE_IMAGE, image));
        }
        let mut challenge = vec![
            (CHALLENGE_NAME, v.text_value(&name)),
            (TITLE, v.text_value(&format!("#{}", event.title))),
            (GLOBAL_DATA, v.value(&record_reference(G, key), &[])),
            (LOCAL_DATA, v.value(&record_reference(L, key), &[])),
            (START_LOCATION, v.text_value(start)),
            (
                MAP_START_LOCATION,
                v.text_value(string(src, G, g, MAP_START_LOCATION).unwrap_or(location)),
            ),
            (0x5ef5_d603_94d1_9004, v.text_value("")),
        ];
        let mut local = Vec::new();
        // GenerateHullName (0x82e0ec30) defaults to the activity name.
        // Keep that default tied to the source, e.g. photo_univ_06, even
        // though the host activity has a different name for save isolation.
        let hull = if string(src, G, g, REQUIRED_CHALLENGE_HULL).is_some() {
            src.copy_value(G, g, REQUIRED_CHALLENGE_HULL, &mut v)?
        } else {
            v.array(
                db.definition(CHALLENGES, REQUIRED_CHALLENGE_HULL)?.size,
                &[Element::Text(source_name)],
            )
        };
        challenge.push((REQUIRED_CHALLENGE_HULL, hull));
        for (class, record, field) in [
            (L, l, VISUAL_INDICATORS),
            (L, l, TIME_LIMIT),
            (L, l, CHALLENGE_BOUNDARY),
            (G, g, 0xce53_161a_0e75_4f51),
            (group, own, POINTS),
        ] {
            if let Some(i) = src.copy_value(class, record, field, &mut v) {
                challenge.push((field, i));
            }
        }
        if let Some(description) = string(src, G, g, DESCRIPTION).and_then(|id| self.text(id)) {
            challenge.push((DESCRIPTION, v.text_value(&format!("#{description}"))));
        }
        let scoring = if spot {
            let (class, kill) = refer(src, G, g, KILL)?;
            let score = src.copy_value(L, l, SCORING, &mut v)?;
            challenge.extend([
                (SCORING, score),
                (TRIGGER, src.copy_value(G, g, TRIGGER, &mut v)?),
                (
                    crate::skate1_city::spots::KILLED_IT_SCORE,
                    src.copy_value(class, kill, POINTS, &mut v)?,
                ),
            ]);
            Some(score)
        } else {
            None
        };
        let mut objects = Vec::new();
        let mut references = Vec::new();
        let mut volumes = Vec::new();
        for index in 0..objectives.len() {
            let (class, source) = objectives.ref_spec(index)?;
            if class != O {
                return None;
            }
            let id = hash64(&format!("{name}/objective/{index}"));
            let mut fields = vec![(CHALLENGE_NAME, v.text_value(&format!("{name}_{index}")))];
            let def = src.attribute(O, source, obj::OBJECTIVE_DEFINITION)?;
            let at = def.data(0)?;
            let mut code = script(src.text_at(at)?, &mut volumes)?;
            let mut caption = None;
            if stage {
                caption = lots::adapt(src, l, &mut code, &mut v, &mut fields)?;
                for field in [
                    obj::DISPLAY_IN_HUD,
                    obj::FRACTION_DENOMINATOR,
                    obj::VISUAL_INDICATOR_MODE,
                ] {
                    if !fields.iter().any(|&(f, _)| f == field)
                        && let Some(i) = src.copy_value(O, source, field, &mut v)
                    {
                        fields.push((field, i));
                    }
                }
                // A tag summary owns the stage once its actual quota is met.
                if index == 0
                    && objectives.len() > 1
                    && src
                        .attribute(O, source, obj::FRACTION_DENOMINATOR)
                        .and_then(|a| a.i16(0))
                        .unwrap_or(0)
                        > 1
                {
                    fields.push((obj::MASTER_OBJECTIVE, v.word([1, 0, 0, 0])));
                }
            }
            let mut texts = vec![(0, code)];
            for offset in [12, 16] {
                if let Some(ref replacement) = caption {
                    texts.push((offset, format!("#{replacement}")));
                } else if let Some(label) =
                    src.text_at(at.offset_by(offset)).filter(|s| !s.is_empty())
                {
                    let label = self
                        .text(label)
                        .map_or_else(|| label.to_owned(), |s| format!("#{s}"));
                    let label = if stage {
                        lots::caption(&label, &texts[0].1, source_name)
                    } else {
                        label
                    };
                    texts.push((offset, label));
                }
            }
            fields.push((
                obj::OBJECTIVE_DEFINITION,
                v.value(&def.value_bytes(0)?, &texts),
            ));
            for field in [
                obj::OBJECTIVE_TRIGGERS,
                obj::VISUAL_INDICATORS,
                obj::FAILURES,
            ] {
                if !fields.iter().any(|&(f, _)| f == field)
                    && let Some(i) = src.copy_value(O, source, field, &mut v)
                {
                    fields.push((field, i));
                }
            }
            if let Some(score) = scoring {
                fields.push((obj::SCORING_BOUNDARY, score));
            } else {
                // Mode 5 on the disc enables on entry to the attempt. The host
                // activates this project's group at the beginning of the run.
                fields.push((obj::ACTIVATION_MODE, v.word([0; 4])));
                if let Some(i) = src.copy_value(O, source, obj::POINTS_VALID, &mut v) {
                    fields.push((obj::POINTS_VALID, i));
                }
            }
            objects.push((id, fields));
            references.push(record_reference(O, id));
        }
        if spot {
            if volumes.is_empty() {
                return None;
            }
            let data: Vec<_> = volumes
                .into_iter()
                .map(|id| [0u64.to_be_bytes(), id.to_be_bytes()].concat())
                .collect();
            local.push((
                LOCAL_SPOT_VOLUMES,
                v.array(
                    16,
                    &data.iter().map(|b| Element::Bytes(b)).collect::<Vec<_>>(),
                ),
            ));
        }
        challenge.push((
            OBJECTIVES,
            v.array(
                db.definition(CHALLENGES, OBJECTIVES)?.size,
                &references
                    .iter()
                    .map(|b| Element::Bytes(b))
                    .collect::<Vec<_>>(),
            ),
        ));
        let all = db.synthesize(v);
        for (id, fields) in objects {
            if !db.graft(
                O,
                id,
                to,
                &[
                    obj::FAILURES,
                    obj::FAILURES_WITH_EVENTS,
                    obj::HINTS,
                    obj::ACTIVATION_EVENTS,
                    obj::COMPLETION_EVENTS,
                    obj::FAILURE_EVENTS,
                    obj::SCORING_BOUNDARY,
                    obj::VISUAL_INDICATORS,
                ],
                &nodes(&all, &fields),
            ) {
                return None;
            }
        }
        if !db.graft(
            G,
            key,
            tg,
            &[hash64("UnlockChallenge"), FE_LARGE_IMAGE],
            &nodes(&all, &global),
        ) || !db.graft(L, key, tl, &[LOCAL_SPOT_VOLUMES], &nodes(&all, &local))
        {
            return None;
        }
        db.graft(
            CHALLENGES,
            key,
            template,
            &[
                DEBUG_NAME,
                DESCRIPTION,
                INTRO_PRESENTATION_EVENTS,
                REQUIRED_CHALLENGE_HULL,
                CHALLENGE_BOUNDARY,
                VISUAL_INDICATORS,
                hash64("NISFlyThroughScene"),
                hash64("NISIntroScene"),
                hash64("NISOutroScene"),
            ],
            &nodes(&all, &challenge),
        )
        .then_some(())
    }
}
