//! Convert Skate's authored positioned and random emitters for the native mixer.
use super::Result;
use crate::challenge::attrib_db::{AttribDb, Element, Synthesis};
use skate2_formats::{attrib::string_hash64 as hash, big::{BigArchive, BigEntryKey}, mount::{MountSet, MountedBig}, refpack};
use std::{collections::BTreeMap, sync::Arc};

const VAULT: &str = r"data\skate1\db\skater.vlt";
const EMS: &str = r"data\skate1\audio\skate.ems";
const AUD_EMITTER: u64 = 0xf0ce_f367_088e_fff8;
const AUD_WP_EMITTERS: u64 = 0x39a2_de02_3291_2ce5;
const VOLUME_TYPE: u64 = 0x6d18_b867_4d7e_5337;
const FALLOFF_TYPE: u64 = 0xf209_c093_f40a_4ccc;
const ALTERNATIVE_KEYS: u64 = 0xc48a_b73a_227b_3b00;
const WP_EMITTERS: u64 = 0x5ca0_6ca0_86d8_f953;
const WP_WEIGHTS: u64 = 0x07dd_abf9_6e5f_2731;
const WP_GAIN_STEPS: u64 = 0x7946_0eef_1a82_53b0;
const SKATE1_AEMS: u32 = 0;
const SKATE2_AEMS: u32 = 1;
const SKATE1_VOLUME_SIZE: usize = 56;
const SKATE2_VOLUME_SIZE: usize = 72;

type Banks = BTreeMap<String, Arc<[u8]>>;

fn emitter_key(key: u64) -> u64 {
    key ^ 0x5331_454d_4954_5445
}

pub(crate) fn emitter_set_key(key: u64) -> u64 {
    key ^ 0x5331_454d_4752_4f55
}

fn read_banks(read: impl Fn(&str) -> Option<Vec<u8>>) -> Banks {
    let mut banks = Banks::new();
    for bank in ["emitters.big", "emitters2.big"] {
        let Some(bytes) = read(bank) else { continue };
        let Ok(index) = BigArchive::parse(&bytes) else { continue };
        for entry in index.entries {
            let Ok(range) = entry.data_range() else { continue };
            let BigEntryKey::Name(name) = entry.key else { continue };
            let Some(data) = bytes.get(range) else { continue };
            let name = name.to_ascii_lowercase();
            if !name.ends_with(".abk") { continue; }
            let data = if refpack::decompressed_size(data).is_ok() {
                let Ok(decoded) = refpack::decompress(data) else { continue };
                Arc::from(decoded)
            } else {
                Arc::from(data)
            };
            banks.entry(name).or_insert(data);
        }
    }
    banks
}

struct Emitter {
    bank: String,
    gain: u32,
    duration: u32,
    id: u32,
    falloff: u32,
    variations: Vec<u64>,
}

fn source_emitter(source: &AttribDb, banks: &Banks, key: u64) -> Option<Emitter> {
    let field = |field| source.attribute(AUD_EMITTER, key, hash(field));
    if source.attribute(AUD_EMITTER, key, VOLUME_TYPE)?.u32(0)? != SKATE1_AEMS { return None; }
    let bank = field("filename")?.text(0)?.to_ascii_lowercase();
    if !banks.contains_key(&bank) { return None; }
    let variations = field("variations").map_or_else(Vec::new, |values| {
        (0..values.len()).filter_map(|index| values.ref_spec(index).map(|(_, key)| key)).collect()
    });
    Some(Emitter {
        bank,
        gain: field("volume")?.u32(0)?,
        duration: field("duration")?.u32(0)?,
        id: field("aemsID")?.u32(0)?,
        falloff: field("falloff").and_then(|value| value.u32(0)).unwrap_or(0),
        variations,
    })
}

fn graft_emitter_sets(source: &AttribDb, target: &mut AttribDb, emitters: &BTreeMap<u64, Emitter>) -> usize {
    const CLASS: u64 = AUD_WP_EMITTERS;
    let Some(&template) = target.collections(CLASS).first() else { return 0 };
    let Some(reference_size) = target.definition(CLASS, WP_EMITTERS).map(|definition| definition.size) else { return 0 };
    let Some(weight_size) = target.definition(CLASS, WP_WEIGHTS).map(|definition| definition.size) else { return 0 };
    let removed = target.definition_keys(CLASS);
    let mut count = 0;
    for &original in source.collections(CLASS) {
        let key = emitter_set_key(original);
        if target.has_collection(CLASS, key) { continue; }
        let Some(members) = source.attribute(CLASS, original, WP_EMITTERS) else { continue };
        let weights = source.attribute(CLASS, original, hash("weight"));
        let (references, weights): (Vec<_>, Vec<_>) = (0..members.len()).filter_map(|index| {
            let (_, member) = members.ref_spec(index)?;
            if !emitters.contains_key(&member) { return None; }
            let reference = [AUD_EMITTER.to_be_bytes(), emitter_key(member).to_be_bytes()].concat();
            let weight = weights.as_ref().and_then(|a| a.u32(index)).unwrap_or(10).to_be_bytes();
            Some((reference, weight))
        }).unzip();
        if references.is_empty() { continue; }
        let time = |name| source.attribute(CLASS, original, hash(name))?.f32(0).filter(|t| *t >= 0.0 && t.is_finite());
        let Some(min) = time("min_time") else { continue };
        let max = time("max_time").unwrap_or(min).max(min);
        let mut fields = Synthesis::default();
        let layout = fields.value(&[0.25, min, 1.0, max].map(f32::to_be_bytes).concat(), &[]);
        let scale = fields.word(1000u32.to_be_bytes());
        let refs: Vec<_> = references.iter().map(|bytes| Element::Bytes(bytes)).collect();
        let weights: Vec<_> = weights.iter().map(|bytes| Element::Bytes(bytes)).collect();
        let member_list = fields.array(reference_size, &refs);
        let weight_list = fields.array(weight_size, &weights);
        let nodes = target.synthesize(fields);
        let attributes = [(WP_EMITTERS, nodes[member_list]), (WP_WEIGHTS, nodes[weight_list]), (WP_GAIN_STEPS, nodes[scale])];
        if target.graft(CLASS, key, template, &removed, &attributes)
            && target.set_grafted_layout(CLASS, key, nodes[layout])
        {
            count += 1;
        }
    }
    count
}

pub struct CityEmitters {
    pub banks: Vec<(String, Arc<[u8]>)>,
    pub volumes: Vec<u8>,
}

pub fn load(mounts: &MountSet, archive: &MountedBig, target: &mut AttribDb) -> Result<CityEmitters> {
    let banks = read_banks(|name| archive.read_path(&format!(r"data\skate1\audio\{name}")).ok());
    let source = AttribDb::load(mounts, &[VAULT])?;
    register(&source, target, banks, &mounts.read_path(EMS)?)
}

pub fn load_native(data: &crate::skate1::Skate1Data, target: &mut AttribDb) -> Result<CityEmitters> {
    use skate2_formats::host_path;
    let read = |name: &str| host_path::read(&host_path::on_disk(&data.root.join("data/audio").join(name)));
    let banks = read_banks(|name| read(name).ok());
    register(&data.db, target, banks, &read("skate.ems")?)
}

fn register(source: &AttribDb, target: &mut AttribDb, banks: Banks, bytes: &[u8]) -> Result<CityEmitters> {
    let emitters: BTreeMap<_, _> = source.collections(AUD_EMITTER).iter().filter_map(|&key| {
        source_emitter(source, &banks, key).map(|emitter| (key, emitter))
    }).collect();
    let template = target.collections(AUD_EMITTER).iter().copied()
        .find(|&key| target.layout_text(AUD_EMITTER, key, 0).is_some_and(|name| !name.is_empty()))
        .ok_or("Stock positional audio collection missing")?;
    let removed = target.definition_keys(AUD_EMITTER);
    let variant_size = target.definition(AUD_EMITTER, ALTERNATIVE_KEYS).map(|d| d.size);
    for (&key, emitter) in &emitters {
        let key = emitter_key(key);
        if target.has_collection(AUD_EMITTER, key) { continue; }
        let mut fields = Synthesis::default();
        let layout = [0, emitter.gain, emitter.duration, emitter.id].map(u32::to_be_bytes).concat();
        let layout = fields.value(&layout, &[(0, format!("skate1/{}", emitter.bank))]);
        let kind = fields.word(SKATE2_AEMS.to_be_bytes());
        let falloff = fields.word(emitter.falloff.to_be_bytes());
        let mut attributes = vec![(VOLUME_TYPE, kind), (FALLOFF_TYPE, falloff)];
        if let Some(size) = variant_size {
            let variants: Vec<_> = emitter.variations.iter().filter(|key| emitters.contains_key(key)).map(|&key| {
                [AUD_EMITTER.to_be_bytes(), emitter_key(key).to_be_bytes()].concat()
            }).collect();
            if !variants.is_empty() {
                let elements: Vec<_> = variants.iter().map(|variant| Element::Bytes(variant)).collect();
                attributes.push((ALTERNATIVE_KEYS, fields.array(size, &elements)));
            }
        }
        let nodes = target.synthesize(fields);
        let attributes: Vec<_> = attributes.into_iter().map(|(field, node)| (field, nodes[node])).collect();
        if !target.graft(AUD_EMITTER, key, template, &removed, &attributes)
            || !target.set_grafted_layout(AUD_EMITTER, key, nodes[layout])
        {
            return Err(format!("Could not register Skate 1 emitter {}", emitter.bank).into());
        }
    }

    let (header, records) = bytes.split_at_checked(4).ok_or("Skate 1 emitter volume header")?;
    let count = u32::from_be_bytes(header.try_into()?) as usize;
    if count.checked_mul(SKATE1_VOLUME_SIZE) != Some(records.len()) { return Err("Skate 1 emitter volume length".into()); }
    let mut volumes = vec![0; 4];
    for row in records.chunks_exact(SKATE1_VOLUME_SIZE) {
        let key = u64::from_be_bytes(row[48..56].try_into()?);
        if !emitters.contains_key(&key) { continue; }
        let start = volumes.len();
        volumes.resize(start + SKATE2_VOLUME_SIZE, 0);
        let volume = &mut volumes[start..];
        volume[..4].copy_from_slice(&row[..4]);
        volume[8..48].copy_from_slice(&row[4..44]);
        volume[48..56].copy_from_slice(&emitter_key(key).to_be_bytes());
    }
    let count = ((volumes.len() - 4) / SKATE2_VOLUME_SIZE) as u32;
    volumes[..4].copy_from_slice(&count.to_be_bytes());
    graft_emitter_sets(source, target, &emitters);
    Ok(CityEmitters {
        banks: banks.into_iter().map(|(name, bytes)| (format!("skate1/{name}"), bytes)).collect(),
        volumes,
    })
}
