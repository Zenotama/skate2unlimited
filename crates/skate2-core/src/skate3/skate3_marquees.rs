//! Retail Skate 3 skaters loaded from the linked marquee archive.
use crate::challenge::attrib_db::AttribDb;
use crate::ui::freeskate_option::{Character, CHARACTERS_MARQUEE};
use skate2_formats::{big::BigEntryKey, hash::rw_hash64_string, mount::MountSet, recipe::CharacterRecipe};
use std::collections::HashMap;

pub(super) const SCHEMA_PREFIX: &str = "unlimited_s3_";

pub(super) struct Marquee {
    pub id: u64,
    pub original_name: String,
    pub label: String,
    pub recipe: CharacterRecipe,
}

pub(super) fn catalog(mounts: &MountSet, db: &AttribDb, strings: &HashMap<u32, String>) -> Vec<Marquee> {
    let mut roster = Vec::new();
    let mut admitted = std::collections::HashSet::new();
    // The existing Skate 3 link puts retail before its linked DLC archives.
    for (archive, entry) in mounts.archives().iter().flat_map(|archive| {
        archive.archive().entries.iter().map(move |entry| (archive, entry))
    }) {
        let BigEntryKey::Name(path) = &entry.key else { continue };
        let normalized = path.replace('/', "\\").to_ascii_lowercase();
        let Some(name) = normalized.strip_prefix(r"data\content\recipe\marquee\")
            .and_then(|name| name.strip_suffix(".recipe"))
        else { continue };
        if admitted.contains(name) { continue; }
        if (name.starts_with("z_") && name != "z_kook_1") || name.starts_with("ai_skater_")
            || name.starts_with("tutorial_") || name.ends_with("_prop") || name.ends_with("_hom") {
            continue;
        }
        let Ok(bytes) = archive.read_entry(entry) else { continue };
        let Ok(mut recipe) = CharacterRecipe::parse(&bytes) else { continue };
        if !["Rostral", "SkateBoard"].iter().all(|part| recipe.components.iter().any(|c| c.name == *part))
            || recipe.asset_requests("marquee").iter().any(|request| !mounts.contains_path(&request.entry_path)) {
            continue;
        }
        admitted.insert(name.to_owned());
        let key = skate2_formats::attrib::string_hash64(name);
        let label_id = db.layout_text(CHARACTERS_MARQUEE, key, 1).unwrap_or_default();
        let label = match name {
            "z_kook_1" => "Fabio".to_owned(),
            "danny_way_vert" => "Danny Way".to_owned(),
            _ => strings.get(&skate2_formats::localization::string_hash(label_id.as_bytes()))
                .cloned().unwrap_or_else(|| display_name(name)),
        };
        let original_name = recipe.schema_name.clone();
        recipe.schema_name = format!("{SCHEMA_PREFIX}{original_name}");
        let id = rw_hash64_string(&recipe.schema_name);
        roster.push(Marquee { id, original_name, label, recipe });
    }
    roster.sort_by(|a, b| a.label.cmp(&b.label).then_with(|| a.original_name.cmp(&b.original_name)));
    roster
}

fn display_name(name: &str) -> String {
    name.split('_').map(|word| {
        let mut chars = word.chars();
        chars.next().map_or_else(String::new, |initial| format!("{}{}", initial.to_ascii_uppercase(), chars.as_str()))
    }).collect::<Vec<_>>().join(" ")
}

pub(crate) fn merge(roster: &mut Vec<Character>, db: &AttribDb) -> HashMap<u64, Vec<u64>> {
    let Some(data) = super::linked() else { return HashMap::new() };
    let mut switches: HashMap<u64, Vec<u64>> = HashMap::new();
    for imported in &data.marquees {
        let name = if imported.original_name == "danny_way_vert" { "danny_way" } else { &imported.original_name };
        let existing = roster.iter().filter_map(|character| character.marquee).find(|&id| {
            db.layout_text(CHARACTERS_MARQUEE, id, 0).is_some_and(|stock| stock == name)
                || (id != imported.id && data.marquees.iter().any(|base| base.id == id && base.original_name == name))
        });
        if let Some(existing) = existing {
            switches.entry(existing).or_default().push(imported.id);
        } else {
            roster.push(Character { marquee: Some(imported.id), label: format!("#{}", imported.label) });
        }
    }
    switches
}

pub(crate) fn recipe(id: u64) -> Option<CharacterRecipe> {
    let data = super::linked()?;
    data.marquees.iter().find(|character| character.id == id).map(|character| character.recipe.clone())
}

pub(crate) fn original_schema(schema: &str) -> Option<&str> {
    schema.strip_prefix(SCHEMA_PREFIX)
}

pub(crate) fn original_id(id: u64) -> Option<u64> {
    let data = super::linked()?;
    let character = data.marquees.iter().find(|character| character.id == id)?;
    Some(skate2_formats::attrib::string_hash64(&character.original_name))
}
