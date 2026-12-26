use super::*;
use skate2_formats::cac_parts::CacPart;
pub const DATABASE: &str = "data\\content\\recipe\\createacharacter\\cas_db_skate1.recipe";
pub(super) fn id(kind: &str, value: u64) -> u64 {
    let h = Sha256::digest(format!("Skate1Pack1/{kind}/{value:016x}").as_bytes());
    u64::from_be_bytes(h[..8].try_into().unwrap()) | 0x8000_0000_0000_0000
}
fn pad(v: &mut Vec<u8>, n: usize) {
    while v.len() % n != 0 {
        v.push(0)
    }
}
fn word(v: &mut Vec<u8>, n: u32) {
    v.extend(n.to_be_bytes())
}
pub(super) fn remap_guids(bytes: &mut [u8], mapping: &HashMap<u64, u64>) -> Result<()> {
    use skate2_formats::{
        pegasus::{
            INSTANCE_DATA_TYPE_ID, InstanceData, TABLE_OF_CONTENTS_TYPE_ID, TableOfContents,
        },
        rw4::Arena,
    };
    let resources = Arena::split_file_resources(bytes)?;
    let arena = Arena::parse(&resources)?;
    let mut patches = Vec::new();
    for e in &arena.dictionary {
        let data = arena
            .object_bytes(&resources, e)
            .ok_or("GUID object bounds")?;
        let base = resources
            .iter()
            .take(e.resource_index)
            .map(Vec::len)
            .sum::<usize>()
            + e.object_range.start;
        if e.type_id == TABLE_OF_CONTENTS_TYPE_ID {
            let toc = TableOfContents::parse(data)?;
            let start = u32::from_be_bytes(data[4..8].try_into()?) as usize;
            for (i, entry) in toc.entries.iter().enumerate() {
                if let Some(new) = mapping.get(&entry.guid) {
                    patches.push((base + start + i * 24 + 8, *new));
                }
            }
        }
        if e.type_id == INSTANCE_DATA_TYPE_ID {
            let instances = InstanceData::parse(data)?;
            let start = instances.instances_offset as usize;
            for (i, entry) in instances.instances.iter().enumerate() {
                for (offset, old) in [
                    (96, entry.guid),
                    (104, entry.local_guid),
                    (112, entry.class_key),
                    (120, entry.instance_key),
                ] {
                    if let Some(new) = mapping.get(&old) {
                        patches.push((base + start + i * 160 + offset, *new));
                    }
                }
            }
        }
    }
    if patches.is_empty() {
        return Err("Expected asset GUID was absent from typed RW4 records".into());
    }
    for (at, value) in patches {
        bytes
            .get_mut(at..at + 8)
            .ok_or("GUID patch bounds")?
            .copy_from_slice(&value.to_be_bytes());
    }
    // Resource sizes, pointers and texture/vertex payloads stay unchanged.
    let resources = Arena::split_file_resources(bytes)?;
    let arena = Arena::parse(&resources)?;
    for e in &arena.dictionary {
        if e.type_id == TABLE_OF_CONTENTS_TYPE_ID {
            let toc =
                TableOfContents::parse(arena.object_bytes(&resources, e).ok_or("TOC bounds")?)?;
            if toc.entries.iter().any(|e| mapping.contains_key(&e.guid)) {
                return Err("Old GUID retained in exported TOC".into());
            }
        }
    }
    Ok(())
}
fn encode_db(master: &CharacterRecipe, strings: &[String], parts: &[CacPart]) -> Result<Vec<u8>> {
    let mut out = master.encode()?;
    pad(&mut out, 16);
    word(&mut out, u32::try_from(strings.len())?);
    let offsets = out.len();
    out.resize(offsets + strings.len() * 4, 0);
    for (i, s) in strings.iter().enumerate() {
        let at = u32::try_from(out.len())?;
        out[offsets + i * 4..offsets + i * 4 + 4].copy_from_slice(&at.to_be_bytes());
        out.extend(s.as_bytes());
        out.push(0);
    }
    pad(&mut out, 16);
    word(&mut out, u32::try_from(parts.len())?);
    word(&mut out, 7);
    let mut parts = parts.to_vec();
    parts.sort_by_key(|p| p.slot);
    for slot in 0..26 {
        word(
            &mut out,
            u32::try_from(parts.iter().filter(|p| p.slot == slot).count())?,
        );
    }
    for slot in 0..26 {
        word(
            &mut out,
            u32::try_from(parts.iter().take_while(|p| p.slot < slot).count())?,
        );
    }
    pad(&mut out, 16);
    for p in &parts {
        let start = out.len();
        out.extend(p.model_id.to_be_bytes());
        out.extend(p.material_id.to_be_bytes());
        word(&mut out, p.cost);
        out.extend([
            p.slot,
            p.colourizable,
            p.default,
            p.default_wear_style,
            p.layered,
            p.logoable,
            p.skinned,
            p.used_in_game,
        ]);
        for v in p.attributes {
            out.extend(v.to_be_bytes())
        }
        out.resize(start + 128, 0);
    }
    word(&mut out, 0);
    let parsed = CacPartDb::parse(&out)?;
    if parsed.parts.len() != parts.len() {
        return Err("Pack database roundtrip lost rows".into());
    }
    Ok(out)
}

fn u32_at(b: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_be_bytes(
        b.get(at..at + 4)
            .ok_or("Truncated Skate 1 catalog")?
            .try_into()?,
    ))
}

pub(super) fn preflight(source: &Path) -> Result<()> {
    let db = catalog(&mounted(source, false)?)?;
    if [5, 15, 23]
        .iter()
        .any(|slot| !db.parts.iter().any(|p| p.slot == *slot))
    {
        return Err("Missing Skate 1 clothing categories".into());
    }
    Ok(())
}

// Skate 1 keeps a v4 master and two independent hash-based tables. Rebuild the
// native v7 records only for the slots the linked wardrobe exposes.
fn catalog(mounts: &MountSet) -> Result<CacPartDb> {
    let read = |ext: &str| {
        mounts.read_path(&format!(
            r"data\content\recipe\createacharacter\big_cac.{ext}"
        ))
    };
    let mut recipe = read("recipe")?;
    if u32_at(&recipe, 0)? != 4 || u32_at(&recipe, recipe.len() - 4)? as usize != recipe.len() - 4 {
        return Err("Expected the Skate 1 v4 wardrobe".into());
    }
    recipe.truncate(recipe.len() - 4);
    recipe[..4].copy_from_slice(&7u32.to_be_bytes());
    if let Some(i) = recipe.windows(13).position(|w| w == b"\0\0\0\x09Wristband") {
        recipe[i + 4..i + 13].copy_from_slice(b"WristItem");
    }
    recipe.push(0);
    pad(&mut recipe, 4);
    let end = u32::try_from(recipe.len())?;
    word(&mut recipe, end);
    let master = CharacterRecipe::parse(&recipe)?;
    let table = read("strings")?;
    let base = 8 + u32_at(&table, 0)? as usize * 8;
    let mut names = HashMap::new();
    for row in table
        .get(8..base)
        .ok_or("Truncated Skate 1 string offsets")?
        .chunks_exact(8)
    {
        let start = base + u32_at(row, 4)? as usize;
        let s = table
            .get(start..)
            .ok_or("Invalid Skate 1 string offset")?
            .split(|b| *b == 0)
            .next()
            .unwrap_or_default();
        names.insert(u32_at(row, 0)?, std::str::from_utf8(s)?);
    }
    let source = read("parts")?;
    if source.len() != 128 + 80 * u32_at(&source, 0)? as usize {
        return Err("Unexpected Skate 1 part table".into());
    }
    let field = |row: &[u8], at: usize| {
        names
            .get(&u32::from_be_bytes(row[at..at + 4].try_into().unwrap()))
            .copied()
            .unwrap_or("")
    };
    let rows = source[128..].chunks_exact(80);
    let worn: HashSet<_> = rows.clone().map(|row| field(row, 48)).collect();
    let mut strings = Vec::new();
    let mut indices = HashMap::new();
    let mut intern = |s: &str| -> Result<u16> {
        if s.is_empty() {
            return Ok(u16::MAX);
        }
        if let Some(i) = indices.get(s) {
            return Ok(*i);
        }
        let n = u16::try_from(strings.len())?;
        strings.push(s.to_owned());
        indices.insert(s.to_owned(), n);
        Ok(n)
    };
    let mut parts = Vec::new();
    for row in rows {
        let slot = match row[64] {
            2 => 5,
            7 => 15,
            12 => 23,
            _ => continue,
        };
        let model = field(row, 40);
        let material = field(row, 44);
        if model == "male_full_torso_LOD"
            || (slot == 5
                && (worn.contains(material)
                    || material.ends_with("d_material")
                    || material.contains("_dirty")
                    || material.contains("_worn")))
        {
            continue;
        }
        let mut a = [u16::MAX; 43];
        a[0] = intern(field(row, 48))?;
        a[13] = intern("male")?;
        a[25] = if field(row, 52).is_empty() {
            intern(
                &field(row, 32)
                    .trim_start_matches("ID_SPONSORSHIPBROWSER_")
                    .to_lowercase(),
            )?
        } else {
            intern(field(row, 52))?
        };
        a[26] = intern(material)?;
        a[27] = intern(model)?;
        a[41] = intern(field(row, 16))?;
        if slot == 23 {
            a[1] = intern(if model.contains("slvx") || model.contains("beatertank") {
                "shoulder"
            } else if model.contains("slvs") {
                "bicept"
            } else {
                "wrist"
            })?;
            let kind = [
                ("hoodie", "hoody"),
                ("jacket", "jacket"),
                ("windbreaker", "jacket"),
                ("sweater", "sweater"),
                ("buttonup", "buttonshirt"),
                ("slvl", "ls_tshirt"),
            ]
            .into_iter()
            .find(|(token, _)| model.contains(token))
            .map_or("tshirt", |(_, name)| name);
            a[40] = intern(kind)?;
        }
        if slot == 15 && model.contains("shorts") {
            a[22] = intern("knee down")?
        }
        if slot != 5 {
            a[38] = intern(&format!("skate1/design/skate1/{slot}/{material}"))?
        }
        parts.push(CacPart {
            model_id: u64::from_be_bytes(row[..8].try_into()?),
            material_id: u64::from_be_bytes(row[8..16].try_into()?),
            cost: 0,
            slot,
            colourizable: 0,
            default: 0,
            default_wear_style: 1,
            layered: 0,
            logoable: 0,
            skinned: 0,
            used_in_game: 255,
            necklace_removed: 0,
            attributes: a,
        });
    }
    Ok(CacPartDb::parse(&encode_db(&master, &strings, &parts)?)?)
}

fn label(model: &str, material: &str) -> String {
    let mut lower = material.to_ascii_lowercase();
    if ["lambert", "blinn", "phong"]
        .iter()
        .any(|prefix| lower.starts_with(prefix))
    {
        lower = format!("{} {lower}", model.to_ascii_lowercase());
    }
    if let Some(rest) = lower.strip_prefix("tshirt_")
        && let Some((fit, rest)) = rest.split_once('_')
        && matches!(fit, "loose02" | "loose" | "tight" | "long")
        && let Some(tail) = rest
            .strip_prefix("slvs_nko_")
            .or_else(|| rest.strip_prefix("slvl_nko_"))
    {
        lower = tail.to_owned();
    } else if let Some(rest) = lower.strip_prefix("hoodie_")
        && let Some(tail) = rest
            .strip_prefix("medium_")
            .unwrap_or(rest)
            .strip_prefix("down_")
        && let Some((pocket, tail)) = tail.split_once('_')
        && matches!(pocket, "pko" | "pky" | "pkx")
        && let Some((zip, tail)) = tail.split_once('_')
        && matches!(zip, "zpx" | "zpy" | "zpo")
    {
        lower = tail.to_owned();
    } else if let Some(tail) = ["tshirt_long_", "shoes_", "shoe_"]
        .into_iter()
        .find_map(|prefix| lower.strip_prefix(prefix))
    {
        lower = tail.to_owned();
    }
    let mut words = Vec::new();
    for word in lower.split('_') {
        let name = match word {
            "" | "slvs" | "slvl" | "slvu" | "nko" | "pko" | "pky" | "pkx" | "zpx" | "zpy"
            | "zpo" | "fc" | "trim" | "lod" | "cac" | "material" | "male" | "female" => {
                continue;
            }
            "sanvanelona" => "San Vanelona",
            "blacklabel" => "Black Label",
            "skateboardmag" => "The Skateboard Mag",
            "paulrodriguez" => "Paul Rodriguez",
            "colinmckay" => "Colin McKay",
            "dbusenitz" => "Dennis Busenitz",
            "robdyrdek" => "Rob Dyrdek",
            "ryangallant" | "rgallant" => "Ryan Gallant",
            "pjladd" => "PJ Ladd",
            "ccole" => "Chris Cole",
            "jrattray" => "John Rattray",
            "prodriguez" => "Paul Rodriguez",
            "kr3w" => "KR3W",
            "4star" => "Fourstar",
            "ipath" => "IPath",
            "planb" => "Plan B",
            "dc" => "DC",
            "es" => "ES",
            "dvs" => "DVS",
            _ => {
                let w = word
                    .strip_suffix('c')
                    .filter(|s| s.ends_with(|ch: char| ch.is_ascii_digit()))
                    .unwrap_or(word);
                if let Some((code, num)) = w.split_at_checked(2)
                    && !num.is_empty()
                    && num.bytes().all(|v| v.is_ascii_digit())
                    && let Some(color) = match code {
                        "bk" => Some("Black"),
                        "bl" => Some("Blue"),
                        "lb" => Some("Light Blue"),
                        "br" | "bn" => Some("Brown"),
                        "gn" => Some("Green"),
                        "gy" => Some("Grey"),
                        "rd" => Some("Red"),
                        "wh" | "wt" => Some("White"),
                        "yl" => Some("Yellow"),
                        "pi" => Some("Pink"),
                        "or" => Some("Orange"),
                        "sv" => Some("Silver"),
                        _ => None,
                    }
                {
                    words.push(format!("{color} {num}"));
                    continue;
                }
                let mut initial = true;
                let w = w
                    .chars()
                    .map(|ch| {
                        let out = if initial { ch.to_ascii_uppercase() } else { ch };
                        initial = !ch.is_ascii_alphabetic();
                        out
                    })
                    .collect::<String>();
                words.push(w);
                continue;
            }
        };
        words.push(name.to_owned())
    }
    if words.is_empty() {
        material.to_owned()
    } else {
        words.join(" ")
    }
}

pub(super) fn build(root: &Path, stock: &Path, output: &Path, progress: &dyn Fn(u8)) -> Result<()> {
    let mounts = mounted(root, false)?;
    let db = catalog(&mounts)?;
    let target = skate1_rig::target(stock)?;
    let mut meta = Vec::new();
    let mut models = HashMap::new();
    let mut wanted = HashMap::<u8, HashSet<u64>>::new();
    let mut thumbnails = BTreeMap::new();
    let mut kept = db.parts.clone();
    for part in &mut kept {
        let p = &*part;
        let model = *models
            .entry(p.model_id)
            .or_insert_with(|| id("model", p.model_id));
        wanted.entry(p.slot).or_default().insert(p.model_id);
        let top = db
            .master
            .components
            .iter()
            .find(|c| c.name == SLOT_NAMES[p.slot as usize])
            .and_then(|c| c.models.iter().find(|m| m.asset_id == p.model_id))
            .and_then(|m| m.lods.iter().min_by_key(|l| l.level));
        let diffuse = top
            .into_iter()
            .flat_map(|l| &l.material_instances)
            .filter_map(|i| i.materials.iter().find(|m| m.asset_id == p.material_id))
            .flat_map(|m| &m.shader_parameters)
            .find(|t| t.channel_name == "diffuse");

        let rel = format!(r"fe\cas\skate1\{:016x}_{:016x}", model, part.material_id);
        let mut thumb = None;
        for gender in ["male", "female", ""] {
            let src = format!(
                r"data\fe\cas\{}\{}\{}_{}.rx2",
                gender,
                SLOT_NAMES[p.slot as usize],
                db.string(p.attributes[27])?,
                db.string(p.attributes[26])?
            )
            .replace("\\\\", "\\")
            .to_ascii_lowercase();
            if mounts.contains_path(&src) {
                thumb = Some(src);
                break;
            }
        }
        let thumbnail = thumb
            .or_else(|| {
                diffuse.map(|t| {
                    format!(
                        r"data\content\createacharacter\texture\0x{:016x}.rx2",
                        t.asset_id
                    )
                })
            })
            .map(|src| {
                thumbnails.insert(format!(r"data\{rel}.rx2"), src);
                rel
            });
        meta.push(json!({"slot":part.slot,"model_id":format!("{model:016x}"),"material_id":format!("{:016x}",part.material_id),"name":label(db.string(p.attributes[27])?,db.string(p.attributes[26])?),"selectable":true,"thumbnail":thumbnail}));
        part.model_id = model;
    }
    let mut recipe = db.master.clone();
    recipe.components.retain(|c| {
        SLOT_NAMES
            .iter()
            .position(|n| *n == c.name)
            .is_some_and(|slot| wanted.contains_key(&(slot as u8)))
    });
    let mut copies = HashMap::new();
    let mut texture_jobs = HashMap::new();
    let mut instances = HashMap::new();
    let mut geometry_instances = HashMap::<String, HashSet<u64>>::new();
    let source_schema = recipe.schema_name.clone();
    recipe.schema_name = "cas_db".into();
    for c in &mut recipe.components {
        let slot = SLOT_NAMES
            .iter()
            .position(|n| *n == c.name)
            .ok_or("Component")? as u8;
        c.models.retain(|m| wanted[&slot].contains(&m.asset_id));
        for model in &mut c.models {
            let original = model.asset_id;
            model.asset_id = models[&original];
            let mats: HashSet<_> = db
                .parts
                .iter()
                .filter(|p| p.model_id == original)
                .map(|p| p.material_id)
                .collect();
            for lod in &mut model.lods {
                let old = lod.arena_asset_id;
                let new = id("arena", old);
                let src = format!(
                    "data\\content\\createacharacter\\model\\{}\\{}\\0x{old:016x}.rx2",
                    source_schema, c.name
                );
                let dest = format!(
                    "data\\content\\createacharacter\\model\\{}\\{}\\0x{new:016x}.rx2",
                    recipe.schema_name, c.name
                );
                geometry_instances
                    .entry(dest.clone())
                    .or_default()
                    .insert(lod.asset_id);
                copies.insert(dest, src);
                lod.arena_asset_id = new;
                instances.insert(lod.asset_id, id("instance", lod.asset_id));
                lod.asset_id = instances[&lod.asset_id];
                for instance in &mut lod.material_instances {
                    let fallback = instance
                        .materials
                        .iter()
                        .min_by_key(|m| m.asset_id)
                        .map(|m| m.asset_id);
                    instance
                        .materials
                        .retain(|m| mats.contains(&m.asset_id) || Some(m.asset_id) == fallback);
                    for material in &mut instance.materials {
                        let spec = material
                            .shader_parameters
                            .iter()
                            .find(|p| p.channel_name == "specular")
                            .map(|p| {
                                format!(
                                    "data\\content\\createacharacter\\texture\\0x{:016x}.rx2",
                                    p.asset_id
                                )
                            });
                        for param in &mut material.shader_parameters {
                            let old = param.asset_id;
                            let kind = if matches!(
                                param.channel_name.as_str(),
                                "transparency" | "transparent"
                            ) {
                                "alpha"
                            } else if param.channel_name == "diffuse" && slot == 23 {
                                "diffuse_matte"
                            } else if param.channel_name == "diffuse" && slot == 12 {
                                "diffuse_metal"
                            } else {
                                &param.channel_name
                            };
                            let domain = format!(
                                "texture/{kind}/{}",
                                if kind.starts_with("diffuse") {
                                    spec.as_deref().unwrap_or("")
                                } else {
                                    ""
                                }
                            );
                            let new = id(&domain, old);
                            let kind = kind.to_owned();
                            if kind == "alpha" {
                                param.channel_name = "alpha".into();
                            }
                            param.asset_id = new;
                            let dest = format!(
                                "data\\content\\createacharacter\\texture\\0x{new:016x}.rx2"
                            );
                            copies.insert(
                                dest.clone(),
                                format!(
                                    "data\\content\\createacharacter\\texture\\0x{old:016x}.rx2"
                                ),
                            );
                            texture_jobs.insert(
                                dest,
                                (
                                    kind.clone(),
                                    if kind.starts_with("diffuse") {
                                        spec.clone()
                                    } else {
                                        None
                                    },
                                ),
                            );
                        }
                    }
                }
            }
        }
    }

    let database = encode_db(&recipe, &db.strings, &kept)?;
    let manifest = serde_json::to_vec(&json!({"format":"Skate1Pack1","version":3,"parts":meta}))?;
    let meta_path = r"data\skate1\manifest.json";
    let mut files = thumbnails;
    for (old, new) in &instances {
        let path = format!(r"data\ropa2\0x{old:x}.r2b");
        if mounts.contains_path(&path) {
            files.insert(format!(r"data\ropa2\0x{new:x}.r2b"), path);
        }
    }
    files.extend(copies);
    files.insert(DATABASE.into(), String::new());
    files.insert(meta_path.into(), String::new());
    let mut done = 0;
    pack::write_named_big_stream(output, files.keys().map(String::as_str), |dest| {
        done += 1;
        if done % 32 == 0 {
            progress((done * 100 / files.len()) as u8)
        }
        if dest == DATABASE {
            return Ok(database.clone());
        }
        if dest == meta_path {
            return Ok(manifest.clone());
        }
        let source = &files[dest];
        let mut bytes = mounts
            .read_path(source)
            .map_err(|e| format!("{source}: {e}"))?;
        if let Some(guids) = geometry_instances.get(dest) {
            let component = source.rsplit('\\').nth(1).ok_or("Model path")?;
            bytes = skate1_mesh::convert(&bytes, &target, component)?;
            remap_guids(
                &mut bytes,
                &guids.iter().map(|old| (*old, instances[old])).collect(),
            )?;
        } else if let Some((kind, mask)) = texture_jobs.get(dest) {
            let guid = |path: &str| -> Result<u64> {
                Ok(u64::from_str_radix(
                    path.rsplit('\\')
                        .next()
                        .ok_or("Texture name")?
                        .trim_start_matches("0x")
                        .trim_end_matches(".rx2"),
                    16,
                )?)
            };
            if matches!(
                kind.as_str(),
                "normal" | "diffuse" | "diffuse_matte" | "alpha"
            ) {
                let mask = mask.as_ref().map(|p| mounts.read_path(p)).transpose()?;
                bytes = skate1_texture::convert(&bytes, kind, mask.as_deref())?;
            }
            remap_guids(&mut bytes, &HashMap::from([(guid(source)?, guid(dest)?)]))?;
        }
        Ok(bytes)
    })?;
    let pack = MountedBig::open(output, false)?;
    if pack.archive().entries.len() != files.len()
        || pack.read_path(DATABASE)? != database
        || pack.read_path(meta_path)? != manifest
    {
        return Err("Skate 1 wardrobe failed validation".into());
    }
    Ok(())
}
