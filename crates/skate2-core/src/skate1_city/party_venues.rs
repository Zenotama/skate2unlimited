//! Offline S.K.A.T.E. uses the original multiplayer locator and volume
//! references. Hall of Meat is a PC extension at two existing ramp starts.
use super::{AttribDb, Synthesis, class, hash64, reference};
use crate::ui::party_play::Game;
use std::sync::OnceLock;

const SKATE: &[(&str, &str)] = &[
    ("mp_skate_suburbs_school", "Oliver Elementary"),
    ("mp_skate_suburbs_communitycenter", "Community Center"),
    ("mp_skate_suburbs_mansion", "PJ's Mansion"),
    ("mp_skate_financial_matrix", "Matrix Plaza"),
    ("mp_skate_financial_parkade", "The Parkade"),
    ("mp_skate_urbanres_artgallery", "Art Gallery"),
    ("mp_skate_financial_xgames", "X Games"),
    // The library record actually points to the Plaza's he_p1_skate02 turn.
    ("mp_skate_financial_library", "Skate Plaza"),
];
const MEAT: &[(&str, &str, &str)] = &[
    (
        "OL_SpotBattle_megapark_challengelocator",
        "OL_SpotBattle_megapark_observerchallengelocator",
        "Mega Compound",
    ),
    (
        "ol_spotbattle_urbanres_minimega_challengelocator",
        "ol_spotbattle_urbanres_minimega_observerlocator",
        "Mini Mega",
    ),
];

fn names() -> &'static [(Game, String, u64)] {
    static ALL: OnceLock<Vec<(Game, String, u64)>> = OnceLock::new();
    ALL.get_or_init(|| {
        SKATE
            .iter()
            .map(|s| (Game::Skate, format!("skate1_party_{}", s.0)))
            .chain(MEAT.iter().map(|s| {
                (
                    Game::Hom,
                    format!("skate1_party_hom_{}", s.0.to_ascii_lowercase()),
                )
            }))
            .map(|(game, name)| (game, name.clone(), hash64(&name)))
            .collect()
    })
}

pub(super) fn missions() -> impl Iterator<Item = (u64, String)> {
    SKATE
        .iter()
        .zip(names())
        .map(|(&(source, _), (_, _, key))| {
            let mission = if source == "mp_skate_financial_library" {
                "he_p1_skate02".into()
            } else {
                source.replacen("mp_", "OL_", 1)
            };
            (*key, mission)
        })
}

pub(super) fn contains(key: u64) -> bool {
    names().iter().any(|row| row.2 == key)
}

pub(crate) fn party_keys(game: Game) -> impl Iterator<Item = u64> {
    super::keys(true)
        .filter(move |_| game == Game::SpotBattle)
        .chain(
            names()
                .iter()
                .filter(move |row| row.0 == game)
                .map(|row| row.2),
        )
}

pub(super) fn install(db: &mut AttribDb, source: &AttribDb, locators: &[super::SpotLocator], legacy: bool) {
    for (index, (game, name, key)) in names().iter().enumerate() {
        if *game == Game::Skate && (!legacy || super::missions::regions(*key).is_empty()) {
            continue;
        }
        if add(db, source, index, *game, name, *key, locators).is_none() {
            eprintln!("Skipping incomplete Skate 1 venue {name}");
        }
    }
}

fn add(
    db: &mut AttribDb,
    source: &AttribDb,
    index: usize,
    game: Game,
    name: &str,
    key: u64,
    locators: &[super::SpotLocator],
) -> Option<()> {
    const C: u64 = class::CHALLENGES;
    const G: u64 = class::CHALLENGE_GLOBAL_DATA;
    const L: u64 = class::CHALLENGE_LOCAL_DATA;
    let mut values = Synthesis::default();
    let mut fields = Vec::new();
    let (attempt, waiting, title, template) = if game == Game::Skate {
        let (row, title) = SKATE[index];
        let src = hash64(row);
        let text = |field: &str| source.attribute(C, src, hash64(field))?.text(0);
        let volume = source.copy_value(C, src, hash64("SpotVolumes"), &mut values)?;
        let boundary = text("ScoringBoundary")?;
        if boundary.is_empty() {
            return None;
        }
        let bounds = source.copy_value(C, src, hash64("ScoringBoundary"), &mut values)?;
        let mut apron = [0; 16];
        apron[8..].copy_from_slice(&super::missions::START_ID.to_be_bytes());
        fields.extend([
            (hash64("SpotVolumes"), volume),
            (hash64("ChallengeBoundary"), bounds),
            (0xed8c_312e_a6b4_662f, values.value(&apron, &[])),
        ]);
        (
            text("SkateAttemptSpawnPoint")?,
            text("SkateWaitingLocation")?,
            title,
            "ol_skate_01_ot_plazastairs",
        )
    } else {
        let (start, wait, title) = MEAT[index - SKATE.len()];
        (start, wait, title, "ol_hom_20_svm05_megacompound")
    };
    let find = |name: &str| {
        locators
            .iter()
            .find(|loc| loc.name.eq_ignore_ascii_case(name))
    };
    let start_locator = find(attempt)?;
    find(waiting)?;
    if game == Game::Skate {
        super::missions::set_start(key, start_locator)?;
    }
    let base = hash64(template);
    let global = db.attribute(C, base, hash64("GlobalData"))?.ref_spec(0)?.1;
    let local = db.attribute(C, base, hash64("LocalData"))?.ref_spec(0)?.1;
    let start = values.text_value(attempt);
    let world = values.value(
        &reference(class::FE_LOCATIONS, super::world_location()),
        &[],
    );
    let photo = values.text_value("any_location");
    let offline = values.word([0; 4]);
    fields.extend([
        (hash64("Name"), values.text_value(name)),
        (hash64("Title"), values.text_value(&format!("#{title}"))),
        (hash64("GlobalData"), values.value(&reference(G, key), &[])),
        (hash64("LocalData"), values.value(&reference(L, key), &[])),
        (hash64("StartLocation"), start),
        (hash64("MapStartLocation"), start),
        (0x5382_98df_635d_3f72, start),
        (0x8357_b4a9_1366_b98e, values.text_value(waiting)),
        (0x5ef5_d603_94d1_9004, values.text_value("")),
    ]);
    let nodes = db.synthesize(values);
    let challenge: Vec<_> = fields.iter().map(|&(id, i)| (id, nodes[i])).collect();
    let mut drop = vec![
        hash64("DebugName"),
        hash64("RequiredChallengeHull"),
        hash64("IntroPresentationEvents"),
        hash64("VisualIndicators"),
        0x94e9_e347_4802_a0f5,
        hash64("NISFlyThroughScene"),
        hash64("NISIntroScene"),
        hash64("NISOutroScene"),
    ];
    drop.extend(fields.iter().map(|p| p.0));
    if !db.has_collection(L, local) || !db.has_collection(G, global) {
        return None;
    }
    (db.graft(L, key, local, &[hash64("NISFlyThroughDefinition")], &[])
        && db.graft(
            G,
            key,
            global,
            &[hash64("UnlockChallenge")],
            &[
                (hash64("Location"), nodes[start]),
                (hash64("WorldLocation"), nodes[world]),
                (hash64("FELargeImage"), nodes[photo]),
                (hash64("AvailableOnline"), nodes[offline]),
            ],
        )
        && db.graft(C, key, base, &drop, &challenge))
    .then_some(())
}
