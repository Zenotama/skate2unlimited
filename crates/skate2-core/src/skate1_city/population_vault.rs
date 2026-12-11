//! Publish city-specific ambient entities in the stock runtime attribute graph.

use super::{Result, population::{ROSTERS, RosterEntry}};
use crate::challenge::attrib_db::AttribDb;
use skate2_formats::{
    attrib::{AttributeChunkFile, AttributeExportKind, AttributePointerKind, AttributeVaultMetadata, COLLECTION_LOAD_TYPE_ID, string_hash64},
    mount::MountSet,
};
use std::{collections::BTreeMap, sync::OnceLock};

const MODELS: u64 = 0x4e74_0a66_70f2_41a7;
const ENTITIES: u64 = 0x60d7_03c7_7cab_1631;
const MODEL_ROOT: u64 = 0xd7ed_bd36_2d7d_2152;
const LOAD_MODEL: u64 = 0xa75a_f7f3_cfab_e6e1;
const CATEGORY: u64 = 0xf689_7cc7_b637_850c;
const COPY_FIELDS: &[u64] = &[
    0x1202_6e2e_ed18_cc8d, 0xdf76_d7d7_7385_7edb, // colour palettes
    0xf983_f251_8b33_5286, 0xfd7a_6614_2f16_b9cc, // dimensions, wheel radius
    0xb470_a934_64f8_4774, 0xe8de_c586_45cb_5eaf, 0xc972_76e3_3f3e_aaf3, // pedestrian capsules
];
const ROSTER_PATH: &str = r"data\skate1\population.json";
const STOCK_VAULT: &str = r"data\db\skater.vlt";
const STOCK_BIN: &str = r"data\db\skater.bin";

struct Extension { bytes: Vec<u8>, rosters: [Vec<RosterEntry>; 2] }
static EXTENSION: OnceLock<Option<Vec<u8>>> = OnceLock::new();

pub(crate) fn expanded(mounts: &MountSet, path: &str, original: &[u8]) -> Option<Vec<u8>> {
    if !path.replace('/', "\\").eq_ignore_ascii_case(STOCK_VAULT) || !mounts.contains_path(ROSTER_PATH) {
        return None;
    }
    EXTENSION.get_or_init(|| {
        let result = (|| -> Result<_> {
            let extension = build_extension(mounts, original)?;
            let bin = mounts.read_path(STOCK_BIN)?;
            let merged = append_collections(original, bin.len(), &extension.bytes)?;
            let _ = ROSTERS.set(extension.rosters);
            Ok(merged)
        })();
        result.inspect_err(|error| eprintln!("Skate 1 San Vanelona ambient roster: {error}")).ok()
    }).clone()
}

fn append_collections(stock: &[u8], bin_len: usize, added: &[u8]) -> Result<Vec<u8>> {
    let chunks = AttributeChunkFile::parse(stock)?;
    let required = |tag| chunks.chunks.iter().find(|chunk| chunk.tag == tag).ok_or("Missing stock vault chunk");
    let data = required(*b"DatN")?;
    let exports = required(*b"ExpN")?;
    let pointers = required(*b"PtrN")?;
    if data.offset + data.size != exports.offset || exports.offset + exports.size != pointers.offset {
        return Err("Unexpected stock ambient vault chunk ordering".into());
    }
    let stock_metadata = AttributeVaultMetadata::parse(stock)?;
    let added_metadata = AttributeVaultMetadata::parse(added)?;
    let mut out = stock[..exports.offset].to_vec();
    while out.len() % 128 != added_metadata.data.start % 128 { out.push(0); }
    let shift = out.len().checked_sub(added_metadata.data.start).ok_or("Ambient vault relocation")?;
    out.extend(&added[added_metadata.data.clone()]);
    let data_size = u32::try_from(out.len() - data.offset)?;
    out[data.offset + 4..data.offset + 8].copy_from_slice(&data_size.to_be_bytes());
    let mut table = u64::try_from(stock_metadata.exports.len() + added_metadata.exports.len())?.to_be_bytes().to_vec();
    for (metadata, relocate) in [(&stock_metadata, 0), (&added_metadata, shift)] {
        for entry in &metadata.exports {
            table.extend(entry.object_id.to_be_bytes());
            table.extend(entry.type_id.to_be_bytes());
            table.extend(entry.data_size.to_be_bytes());
            table.extend(u32::try_from(entry.data_offset as usize + relocate)?.to_be_bytes());
        }
    }
    chunk(&mut out, b"ExpN", &table)?;
    let pointer_end = pointers.payload.end - 24;
    let mut fixups = stock[pointers.payload.start..pointer_end].to_vec();
    for fixup in &added_metadata.pointer_fixups {
        if fixup.dependency_index != 0 { return Err("Ambient vault references an external buffer".into()); }
        let (operation, slot, target) = match fixup.kind {
            AttributePointerKind::SelectTargetBase => (2u32, fixup.target_delta, 0u64),
            AttributePointerKind::Direct => (3, u32::try_from(fixup.target_delta as usize + shift)?, fixup.argument + shift as u64),
            _ => return Err("Unexpected ambient vault fixup".into()),
        };
        fixups.extend(slot.to_be_bytes());
        fixups.extend((operation << 16).to_be_bytes());
        fixups.extend(target.to_be_bytes());
    }
    fixups.extend(&stock[pointer_end..pointers.payload.end]);
    chunk(&mut out, b"PtrN", &fixups)?;
    out.extend(&stock[pointers.offset + pointers.size..]);
    AttributeVaultMetadata::parse(&out)?.resolve_pointers(&[out.len(), bin_len])?;
    Ok(out)
}

fn archetype(name: &str, vehicles: bool) -> &'static str {
    if vehicles {
        if name.contains("sportscar") { return "sports_car_01"; }
        if name.contains("van") { return "minivan_01"; }
        if name.contains("taxi") { return "taxi_sedan_01"; }
        if name.contains("fit") { return "hatchback_01"; }
        if name.contains("suva") { return "suv_01"; }
        if ["pickup", "cemtr", "garb", "semi"].iter().any(|term| name.contains(term)) { return "pickup_truck_01"; }
        "fourdoor_sedan_01"
    } else {
        if name.contains("business_woman") { return "female_business_1"; }
        if name.contains("business_man") { return "male_business_1"; }
        if name.contains("teenage_female") { return "female_teenager_1"; }
        if name.contains("teenage_male") { return "male_teenager_1"; }
        if name.contains("female") || name.contains("granny") { return "female_adult_1"; }
        if name.contains("jock") { return "male_jock_1"; }
        "male_business_1"
    }
}

fn build_extension(mounts: &MountSet, vlt: &[u8]) -> Result<Extension> {
    let manifest: BTreeMap<String, Vec<String>> = serde_json::from_slice(&mounts.read_path(ROSTER_PATH)?)?;
    let db = AttribDb::load(mounts, &[STOCK_VAULT])?;
    let bin = mounts.read_path(STOCK_BIN)?;
    let meta = AttributeVaultMetadata::parse(vlt)?;
    let pointers = meta.resolve_pointers(&[vlt.len(), bin.len()])?;
    let definition = meta.exports.iter().find(|e| e.object_id == MODELS && e.kind() == AttributeExportKind::Class)
        .ok_or("Stock ambient model class is missing")?;
    let types: BTreeMap<_, _> = definition.class_definitions(&[vlt, &bin], &pointers)?
        .into_iter().map(|field| (field.key, field.type_id)).collect();
    let mut output = Vault::default();
    let mut rosters = [Vec::new(), Vec::new()];
    for (group, namespace) in ["livingworld", "vehicle"].into_iter().enumerate() {
        let mut names = manifest.get(namespace).ok_or("Missing ambient roster")?.iter().collect::<Vec<_>>();
        if group == 1 {
            // Let regular street cars populate first while the large commercial vehicles load.
            names.sort_by_key(|name| ["cemtr", "garb", "semi"].iter().any(|part| name.contains(part)));
        }
        for name in names {
            // Story cast and security keep their own authored event controllers.
            if group == 0 && ["s1_cuz", "s1_deran_chung", "s1_mike_photographer", "s1_security_guard_01"].contains(&name.as_str()) { continue; }
            let template = archetype(name, group == 1);
            let model = db.collections(MODELS).iter().copied().find(|&id| db.layout_text(MODELS, id, 0) == Some(template))
                .ok_or_else(|| format!("missing stock ambient model {template}"))?;
            let model_parent = db.parent(MODELS, model).ok_or("Stock ambient model has no parent")?;
            let template_entity = db.collections(ENTITIES).iter().copied().find(|&id| {
                let key = (u64::from(db.layout_word(ENTITIES, id, 2)) << 32) | u64::from(db.layout_word(ENTITIES, id, 3));
                key == model_parent
            }).ok_or_else(|| format!("missing stock ambient entity for {template}"))?;
            let model_key = string_hash64(name);
            let entity_key = string_hash64(&format!("{name}_entity"));
            let mut nodes = BTreeMap::from([(LOAD_MODEL, Value::Inline([1, 0, 0, 0])), (CATEGORY, Value::Inline(if group == 1 { 3u32 } else { 0u32 }.to_be_bytes()))]);
            for &key in COPY_FIELDS {
                let Some(attr) = db.attribute(MODELS, model, key) else { continue; };
                if attr.is_array() && !attr.is_empty() {
                    let mut items = (0..attr.len()).map(|index| attr.value_bytes(index).ok_or("Ambient model array value"));
                    let first = items.next().ok_or("Empty ambient model palette")??;
                    let size = u16::try_from(first.len())?;
                    let count = u16::try_from(attr.len())?;
                    let mut data = [count, count, size, 0].into_iter().flat_map(u16::to_be_bytes).collect::<Vec<_>>();
                    data.extend(first);
                    for item in items { data.extend(item?); }
                    nodes.insert(key, Value::Indirect(data, 2));
                } else if !attr.is_array() && let Some(bytes) = attr.value_bytes(0) {
                    if bytes.len() <= 4 {
                        let mut word = [0; 4];
                        word[..bytes.len()].copy_from_slice(&bytes);
                        nodes.insert(key, Value::Inline(word));
                    } else {
                        nodes.insert(key, Value::Indirect(bytes, 0));
                    }
                }
            }
            let mut layout = vec![0; 8];
            layout[4..8].copy_from_slice(&db.layout_word(MODELS, model, 1).to_be_bytes());
            let begin = output.collection(MODELS, model_key, MODEL_ROOT, &layout, nodes, &types)?;
            let filename = output.data.len();
            output.data.extend(name.as_bytes());
            output.data.push(0);
            output.pointers.push((begin, filename));
            let mut layout: Vec<u8> = (0..8).flat_map(|index| db.layout_word(ENTITIES, template_entity, index).to_be_bytes()).collect();
            layout[8..16].copy_from_slice(&model_key.to_be_bytes());
            output.collection(ENTITIES, entity_key, template_entity, &layout, BTreeMap::new(), &types)?;
            rosters[group].push(RosterEntry { model: model_key, entity: entity_key, name: name.to_owned() });
        }
    }
    let bytes = output.finish()?;
    if std::env::var_os("SKATE2_TRACE_SKATE1_CITY").is_some() {
        eprintln!("Skate 1 San Vanelona: prepared {} pedestrian and {} traffic entries", rosters[0].len(), rosters[1].len());
    }
    Ok(Extension { bytes, rosters })
}

enum Value { Inline([u8; 4]), Indirect(Vec<u8>, u8) }

#[derive(Default)]
struct Vault {
    data: Vec<u8>,
    exports: Vec<(u64, usize, usize)>,
    pointers: Vec<(usize, usize)>,
}

impl Vault {
    fn collection(&mut self, class: u64, id: u64, parent: u64, layout: &[u8], nodes: BTreeMap<u64, Value>, types: &BTreeMap<u64, u64>) -> Result<usize> {
        let at = self.data.len().next_multiple_of(16);
        let format_types: Vec<_> = nodes.keys().map(|key| types.get(key).copied().ok_or("Ambient model attribute type missing"))
            .collect::<std::result::Result<_, _>>()?;
        let size = 48 + format_types.len() * 8 + nodes.len() * 16;
        self.data.resize(at + size, 0);
        for (index, value) in [id, class, parent].into_iter().enumerate() {
            self.data[at + index * 8..at + (index + 1) * 8].copy_from_slice(&value.to_be_bytes());
        }
        self.data[at + 32..at + 36].copy_from_slice(&u32::try_from(nodes.len())?.to_be_bytes());
        let type_count = u16::try_from(format_types.len())?.to_be_bytes();
        self.data[at + 36..at + 38].copy_from_slice(&type_count);
        self.data[at + 38..at + 40].copy_from_slice(&type_count);
        for (index, ty) in format_types.iter().enumerate() {
            let slot = at + 48 + index * 8;
            self.data[slot..slot + 8].copy_from_slice(&ty.to_be_bytes());
        }
        let layout_at = self.data.len();
        self.data.extend(layout);
        self.pointers.push((at + 40, layout_at));
        for (index, (key, value)) in nodes.into_iter().enumerate() {
            let slot = at + 48 + format_types.len() * 8 + index * 16;
            self.data[slot..slot + 8].copy_from_slice(&key.to_be_bytes());
            self.data[slot + 12..slot + 14].copy_from_slice(&u16::try_from(index)?.to_be_bytes());
            match value {
                Value::Inline(word) => {
                    self.data[slot + 8..slot + 12].copy_from_slice(&word);
                    self.data[slot + 14] = 0x40;
                }
                Value::Indirect(bytes, flags) => {
                    let target = self.data.len().next_multiple_of(16);
                    self.data.resize(target, 0);
                    self.data.extend(bytes);
                    self.data[slot + 14] = flags;
                    self.pointers.push((slot + 8, target));
                }
            }
        }
        self.exports.push((id, at, size));
        Ok(layout_at)
    }

    fn finish(self) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        chunk(&mut out, b"Vers", &3u64.to_be_bytes())?;
        let mut deps = 2u64.to_be_bytes().to_vec();
        deps.extend([0; 20]);
        deps.extend(11u32.to_be_bytes());
        deps.extend(b"skater.vlt\0skater.bin\0");
        chunk(&mut out, b"DepN", &deps)?;
        let mut exports = u64::try_from(self.exports.len())?.to_be_bytes().to_vec();
        let base = out.len() + 16 + 24 * self.exports.len() + 8;
        for (key, at, size) in self.exports {
            exports.extend(key.to_be_bytes());
            exports.extend(COLLECTION_LOAD_TYPE_ID.to_be_bytes());
            exports.extend(u32::try_from(size)?.to_be_bytes());
            exports.extend(u32::try_from(base + at)?.to_be_bytes());
        }
        chunk(&mut out, b"ExpN", &exports)?;
        chunk(&mut out, b"DatN", &self.data)?;
        let mut pointers = vec![0; 16];
        pointers[4..8].copy_from_slice(&0x0002_0000u32.to_be_bytes());
        for (slot, target) in self.pointers {
            pointers.extend(u32::try_from(base + slot)?.to_be_bytes());
            pointers.extend(0x0003_0000u32.to_be_bytes());
            pointers.extend(u64::try_from(base + target)?.to_be_bytes());
        }
        pointers.extend([0; 24]);
        chunk(&mut out, b"PtrN", &pointers)?;
        chunk(&mut out, b"EndC", &[])?;
        AttributeVaultMetadata::parse(&out)?.resolve_pointers(&[out.len(), 0])?;
        Ok(out)
    }
}

fn chunk(out: &mut Vec<u8>, tag: &[u8; 4], payload: &[u8]) -> Result<()> {
    out.extend(tag);
    out.extend(u32::try_from(payload.len() + 8)?.to_be_bytes());
    out.extend(payload);
    Ok(())
}
