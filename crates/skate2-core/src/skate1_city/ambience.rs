//! Convert Skate's ambience beds and reverb presets into audio vault collections.
use super::Result;
use crate::challenge::attrib_db::{AttribDb, Synthesis};
use skate2_formats::mount::MountSet;

const SKATE1_PRESET_FIELDS: [u64; 44] = [
    0x48376c6d695cddbb, 0x4e7cdd2f6c41296f, 0x22fb428a30d3602c, 0x66588e403f254f64,
    0x8968075e7cbacc4e, 0xfa81ea055905eb17, 0x2490987c531fb4e9, 0x5075cfc3c70acb30,
    0x1812369bc788f71f, 0xd548e99383500988, 0x4c50d4334042e446, 0x4abf29854aa8167a,
    0x3f9a78465cffc183, 0x578ab8d6bf494236, 0xc8a4239f7cbbf072, 0xb3bb9f5129bbcfb5,
    0x2ebe3cbf5e339625, 0x533ed00d3783ef02, 0x8249454ffe32ea2b, 0xdecbddb58ac61519,
    0x2da3fdba90f64924, 0xc76e3b36ec05f9e0, 0x27d28928f58346b1, 0x30dcbfb636929c6a,
    0, 0, 0, 0x3e80a0539763f3df,
    0xeda35434b3617a0a, 0x024737095437438a, 0xe9e26ecca2d28d11, 0x81504b05719020a0,
    0x433b43350289c6ce, 0xfc50736430148b30, 0, 0,
    0, 0x7492f9438252b839, 0x843273c75a0984f5, 0x7b2416b80e3ba149,
    0xd6812fa712aacd13, 0x796d8327e0995ecc, 0xb388dafb738410fc, 0xeecadfa12642d9f3,
];

const AUDIO_VAULT: &str = r"data\skate1\db\skater.vlt";
const AMBIENCE_CLASS: u64 = 0x656a_ae7b_b40f_6c7f;
const REVERB_CLASS: u64 = 0x204c_ac1f_d770_88b8;
const BED_FIELDS: [u64; 4] = [
    0x4d51_8fde_bf91_b7fe, 0x4042_d2f9_6c4e_4b8c, 0x17c3_eb9c_543e_1210, 0x2e2a_bebf_53f1_07ec,
];
const BED_ID_OFFSET: i32 = 100;

pub(crate) fn city_key(key: u64) -> u64 {
    key ^ 0x5331_5f41_5544_494f
}

pub(crate) fn reverb_key(key: u64) -> u64 {
    key ^ 0x5331_5f52_4556_4552
}

fn graft_reverb(source: &AttribDb, target: &mut AttribDb) -> usize {
    let Some(&template) = target.collections(REVERB_CLASS).first() else { return 0 };
    let mut count = 0;
    for &original in source.collections(REVERB_CLASS) {
        let key = reverb_key(original);
        if target.has_collection(REVERB_CLASS, key) { continue; }
        let fields = SKATE1_PRESET_FIELDS.map(|field| {
            source.attribute(REVERB_CLASS, original, field).and_then(|value| value.u32(0)).unwrap_or(0)
        });
        if fields.iter().all(|&value| value == 0) { continue; }
        let mut values = Synthesis::default();
        let layout = values.value(&fields.map(u32::to_be_bytes).concat(), &[]);
        let nodes = target.synthesize(values);
        if target.graft(REVERB_CLASS, key, template, &[], &[])
            && target.set_grafted_layout(REVERB_CLASS, key, nodes[layout])
        {
            count += 1;
        }
    }
    count
}

pub fn graft(mounts: &MountSet, db: &mut AttribDb) -> Result<()> {
    if !mounts.contains_path(AUDIO_VAULT) { return Ok(()); }
    let source = AttribDb::load(mounts, &[AUDIO_VAULT])?;
    graft_from(&source, db)
}

pub fn graft_from(source: &AttribDb, db: &mut AttribDb) -> Result<()> {
    let template = db.collections(AMBIENCE_CLASS).iter().copied()
        .find(|&key| db.layout_word(AMBIENCE_CLASS, key, 1) != 0)
        .ok_or("Stock ambience collection missing")?;
    let drop = db.definition_keys(AMBIENCE_CLASS);
    let mut count = 0;
    for &key in source.collections(AMBIENCE_CLASS) {
        let fields: Option<Vec<u32>> = BED_FIELDS.iter().map(|&field| {
            source.attribute(AMBIENCE_CLASS, key, field)?.u32(0)
        }).collect();
        let Some(mut fields) = fields else { continue };
        if fields[1] == 0 { continue; }
        let target = city_key(key);
        if db.has_collection(AMBIENCE_CLASS, target) { continue; }
        fields[1] += BED_ID_OFFSET as u32;
        let bytes = fields.into_iter().flat_map(u32::to_be_bytes).collect::<Vec<_>>();
        let mut values = Synthesis::default();
        let layout = values.value(&bytes, &[]);
        let nodes = db.synthesize(values);
        if db.graft(AMBIENCE_CLASS, target, template, &drop, &[])
            && db.set_grafted_layout(AMBIENCE_CLASS, target, nodes[layout])
        {
            count += 1;
        }
    }
    let reverbs = graft_reverb(source, db);
    if std::env::var_os("SKATE2_TRACE_AMBIENCE").is_some() {
        eprintln!("Skate 1 San Vanelona: {count} ambience and {reverbs} reverb presets registered");
    }
    Ok(())
}
