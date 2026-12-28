//! Local comparison of the last sent outfit. Never request another player's files.
use super::{Image, ce_profile};
use crate::{character::CharacterScene, texture::NativeTexture};
use skate2_formats::recipe::CharacterRecipe;
use skate2_net::clients::Family;
use std::sync::Arc;

struct Source {
    scene: Arc<CharacterScene>,
    recipe: CharacterRecipe,
    rows: Vec<Row>,
}
struct Row {
    label: String,
    status: [&'static str; 4],
    sample: Sample,
}
enum Sample {
    Mesh(String),
    Art(usize),
    Empty,
}

#[derive(Clone)]
pub(crate) struct SourceRef(Arc<Source>);
impl std::fmt::Debug for SourceRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sent outfit")
    }
}
impl PartialEq for SourceRef {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for SourceRef {}

fn ce_status(ce: Option<&ce_profile::Look>, name: &str, id: u64, mounted: bool) -> &'static str {
    let Some(ce) = ce else { return "No CE profile" };
    for line in ce.manifest.lines() {
        let mut cols = line.split('\t');
        match (mounted, cols.next()) {
            (true, Some("select")) => {}
            (false, Some("without")) if cols.next() == Some("1") => {}
            _ => continue,
        }
        if cols.next() != Some(name) {
            continue;
        }
        let model = cols.next().and_then(|n| u64::from_str_radix(n, 16).ok());
        let material = cols.next().and_then(|n| u64::from_str_radix(n, 16).ok());
        if ce.items.iter().any(|(k, _)| Some(*k) == material) {
            return match name {
                "Pants" => "Fitted download",
                "SkateBoard" => "Custom download",
                "Piercings" => "Plug/tunnel download",
                _ => "Download",
            };
        }
        return match model {
            Some(m) if m >> 48 == 0x5332 => "Mounted item",
            Some(m) if m == id => "Same model",
            _ => "CE substitute",
        };
    }
    "No selection"
}

impl SourceRef {
    pub(crate) fn item_label(&self, index: isize) -> Option<&str> {
        let rows = &self.0.rows;
        let at = index.rem_euclid(rows.len().max(1) as isize) as usize;
        rows.get(at).map(|row| row.label.as_str())
    }

    pub(crate) fn new(
        bytes: &[u8],
        scene: Arc<CharacterScene>,
        ce: Option<&ce_profile::Look>,
    ) -> Option<Self> {
        let (_, mut recipe, _) = ce_profile::local_recipe(bytes)?;
        let custom = recipe.customizations.as_mut()?;
        super::unpack_online(custom);
        let exact = custom.stamps.iter().any(|s| s.path.starts_with("ULLOOK1:"));
        let mut rows = Vec::new();
        for part in &scene.components {
            let Some(model) = part.models.first() else {
                continue;
            };
            let name = part.name.as_str();
            let label = match name {
                "SkateBoard" => "Deck",
                "SkateWheel" => "Wheels",
                "SkateTruck" => "Trucks",
                "OuterTorso" => "Top",
                "Feet" => "Shoes",
                "Sock" => "Socks",
                "Rostral" | "Organ" | "Arm" | "Leg" => continue,
                other => other,
            };
            let portable = match recipe
                .components
                .iter()
                .find(|p| p.name == name)
                .and_then(|p| p.models.first())
            {
                None => "Not included",
                Some(m) if m.asset_id != model.asset_id => "Substitute",
                _ if name == "Pants" && super::ce_fit::waist(&scene).is_some() => "Standard fit",
                _ => "Base model",
            };
            let jewelry = name == "Piercings" && custom.colours.iter().any(crate::beta_piercings::is_marker);
            let local = if jewelry {
                "Wardrobe required"
            } else if exact {
                "Full selection"
            } else if portable == "Standard fit" {
                "Fitted pants"
            } else {
                portable
            };
            rows.push(Row {
                label: label.into(),
                status: [
                    local,
                    portable,
                    ce_status(ce, name, model.asset_id, true),
                    ce_status(ce, name, model.asset_id, false),
                ],
                sample: Sample::Mesh(name.to_owned()),
            });
        }
        // A downloaded deck or head does not imply the remote engine
        // implements the extra geometry or the Unlimited skin shader.
        use crate::appearance_finish::Finish;
        for (key, label) in [
            (Finish::Complexion, "Complexion"),
            (Finish::HeadShape, "Head shape"),
            (Finish::EarAngle, "Ear angle"),
            (Finish::DeckRails, "Deck rails"),
            (Finish::RiserPads, "Riser pads"),
        ] {
            let (rgb, step) = key.read(&custom.colours, custom.is_male);
            let active = match key {
                Finish::HeadShape => rgb != key.default_colour(),
                Finish::EarAngle => rgb[0] > 0.,
                _ => step != 0,
            };
            if active {
                rows.push(Row {
                    label: label.into(),
                    status: ["Shared setting", "Not supported", "Not supported", "Not supported"],
                    sample: Sample::Empty,
                });
            }
        }
        rows.sort_by_key(|r| match r.label.as_str() {
            "Top" => 0,
            "Pants" => 1,
            "Deck" => 2,
            "Wheels" => 3,
            "Trucks" => 4,
            _ => 5,
        });
        for stamp in &custom.stamps {
            let tattoo = crate::unlimited_tattoos::local_slot(stamp);
            let (title, indices, export) = if let Some(index) = tattoo {
                let region = match (stamp.key - 0x80) % crate::unlimited_tattoos::LAYER {
                    0 | 1 => "Arm",
                    2 => "Chest",
                    3 => "Back",
                    4 | 5 => "Leg",
                    _ => "Other",
                };
                let kind = ce
                    .and_then(|c| c.tattoos.iter().find(|(key, _)| *key == stamp.key))
                    .map(|&(_, motion)| if motion { "Animated" } else { "Still image" });
                (format!("{region} tattoo"), vec![index], kind)
            } else if stamp.key <= 2 {
                let (name, title, zone) = [
                    ("Hat", "Hat art", 4),
                    ("OuterTorso", "Shirt art", 0),
                    ("SkateBoard", "Deck art", 3),
                ][stamp.key as usize];
                let slots = (0..super::COUNT)
                    .filter(|&i| super::references_slot(stamp, i))
                    .collect();
                let print = ce.is_some_and(|c| {
                    c.manifest.lines().any(|l| {
                        l.starts_with(&format!("stamp_png\t{name}\t"))
                            && l.split('\t').nth(7)
                                == Some(if zone == 4 {
                                    "4"
                                } else if zone == 3 {
                                    "3"
                                } else {
                                    "0"
                                })
                    })
                });
                (title.to_owned(), slots, print.then_some("Baked print"))
            } else {
                continue;
            };
            for index in indices {
                let present = super::sharing::get(custom, index).is_some();
                let motion = super::online_motion::preview(custom, index).is_some();
                let local = if motion {
                    "Animated"
                } else if present {
                    "Still image"
                } else {
                    "Not included"
                };
                let remote = export.unwrap_or(if ce.is_none() {
                    "No CE profile"
                } else {
                    "Not included"
                });
                rows.push(Row {
                    label: format!("{title}  {}", index + 1),
                    status: [local, "Not supported", remote, remote],
                    sample: Sample::Art(index),
                });
            }
        }
        if rows.is_empty() {
            rows.push(Row {
                label: "Skater".into(),
                status: ["Default"; 4],
                sample: Sample::Empty,
            });
        }
        Some(Self(Arc::new(Source {
            scene,
            recipe,
            rows,
        })))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub peer: String,
    pub client: &'static str,
    pub selected: usize,
    pub target: usize,
    source: Option<SourceRef>,
}
impl View {
    pub(crate) fn new(
        name: String,
        family: Option<Family>,
        source: Option<SourceRef>,
        slot: isize,
        offset: usize,
    ) -> Self {
        let target = (match family {
            Some(Family::Rust) => 1,
            Some(Family::Community) => 2,
            _ => 0,
        } + offset)
            % 4;
        let count = source.as_ref().map_or(1, |s| s.0.rows.len());
        Self {
            peer: format!("{name}  /  {}", family.map_or("Unknown", |f| f.tag())),
            client: [
                "Unlimited",
                "Rust Port",
                "S3CE + Skate 2",
                "S3CE without Skate 2",
            ][target],
            selected: slot.rem_euclid(count as isize) as usize,
            target,
            source,
        }
    }
    pub fn rows(&self) -> impl ExactSizeIterator<Item = (&str, &str)> {
        self.source
            .as_ref()
            .map_or(&[][..], |s| s.0.rows.as_slice())
            .iter()
            .map(|row| (row.label.as_str(), row.status[self.target]))
    }
    pub fn texture(&self) -> Option<NativeTexture> {
        let source = &self.source.as_ref()?.0;
        match &source.rows[self.selected].sample {
            Sample::Mesh(name) => mesh(&source.scene, name).map(native),
            Sample::Art(index) => {
                super::sharing::get(source.recipe.customizations.as_ref()?, *index).map(native)
            }
            Sample::Empty => None,
        }
    }
}

fn native(image: Image) -> NativeTexture {
    use skate2_formats::material::{
        LinearTextureLevel, PIXEL_FORMAT_A8R8G8B8, TextureEndian, TextureType,
    };
    let (width, height) = (image.width as u32, image.height as u32);
    let data = image.pixels.into_iter().flatten().collect();
    NativeTexture {
        dictionary_index: 0,
        guid: 0,
        name: "peer_outfit".into(),
        texture_type: TextureType::TwoDimensional,
        endian: TextureEndian::None,
        width,
        height,
        depth: 1,
        mip_levels: 1,
        pixel_format: PIXEL_FORMAT_A8R8G8B8,
        packed_mips: false,
        mip_data_offset: 0,
        encoded_data: Vec::new(),
        linear_levels: vec![LinearTextureLevel {
            level: 0,
            face: 0,
            width,
            height,
            width_in_blocks: width,
            height_in_blocks: height,
            bytes_per_block: 4,
            row_pitch: width * 4,
            data,
        }],
    }
}

// One thumbnail on a selection change. Use the local model and its source
// diffuse as a reference, never pretend to have rendered a missing CE model.
const N: usize = 320;
fn mesh(scene: &CharacterScene, name: &str) -> Option<Image> {
    use skate2_formats::render::{NativeVertexAttributeValues as V, VertexSemantic as S};
    let model = scene
        .components
        .iter()
        .find(|p| p.name == name)?
        .models
        .first()?;
    let lod = model.lods.iter().min_by_key(|l| l.level)?;
    let diffuse = lod
        .material_instances
        .iter()
        .flat_map(|i| &i.materials)
        .flat_map(|m| &m.shader_parameters)
        .filter(|p| p.channel_name == "diffuse")
        .find_map(|p| super::ce_fabric::texture(scene, p.asset_id));
    let project = |[x, y, z]: [f32; 3]| match name {
        "SkateBoard" => [x + 0.23 * y, z - 0.09 * y, -y],
        "SkateWheel" => [z - 0.4 * x, -y + 0.15 * x, x],
        _ => [x + 0.28 * z, -y + 0.08 * z, z - 0.28 * x],
    };
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for p in lod.arena.meshes.iter().flat_map(|m| &m.geometry.positions) {
        let q = project(*p);
        for i in 0..2 {
            min[i] = min[i].min(q[i]);
            max[i] = max[i].max(q[i]);
        }
    }
    let scale = 0.93 * N as f32 / (max[0] - min[0]).max(max[1] - min[1]);
    if !scale.is_finite() || scale <= 0. {
        return None;
    }
    let mut pixels = vec![[0u8; 4]; N * N];
    let mut depth = vec![f32::NEG_INFINITY; N * N];
    for m in &lod.arena.meshes {
        let g = &m.geometry;
        let uv = g
            .attributes
            .iter()
            .find_map(|a| match (&a.semantic, &a.values) {
                (S::TextureCoordinate(0), V::Float2(v)) => Some(v),
                _ => None,
            });
        for draw in &g.draws {
            let start = draw.start_index as usize;
            for tri in g
                .indices
                .get(start..start + draw.index_count as usize)?
                .chunks_exact(3)
            {
                let mut points = [glam::Vec3::ZERO; 3];
                let mut coords = [glam::Vec2::ZERO; 3];
                for (j, &v) in tri.iter().enumerate() {
                    let index =
                        usize::try_from(i64::from(v) + i64::from(draw.base_vertex_index)).ok()?;
                    let mut q = project(*g.positions.get(index)?);
                    for i in 0..2 {
                        q[i] = (q[i] - (min[i] + max[i]) * 0.5) * scale + N as f32 * 0.5;
                    }
                    q[2] *= scale;
                    points[j] = q.into();
                    if let Some(t) = uv.and_then(|u| u.get(index)) {
                        coords[j] = (*t).into();
                    }
                }
                let [a, b, c] = points;
                let lo = a.min(b).min(c).max(glam::Vec3::ZERO);
                let hi = a.max(b).max(c).min(glam::Vec3::splat((N - 1) as f32));
                let ab = b - a;
                let ac = c - a;
                let normal = ab.cross(ac);
                if normal.z.abs() < 0.0001 {
                    continue;
                }
                let light =
                    0.55 + 0.57 * normal.normalize().dot(glam::vec3(-0.35, -0.45, 0.82)).abs();
                for y in lo.y as usize..=hi.y as usize {
                    for x in lo.x as usize..=hi.x as usize {
                        let d = glam::vec2(x as f32 + 0.5, y as f32 + 0.5) - a.truncate();
                        let u = d.perp_dot(ac.truncate()) / normal.z;
                        let v = ab.truncate().perp_dot(d) / normal.z;
                        if u.min(v) < 0. || u + v > 1. {
                            continue;
                        }
                        let z = a.z + u * ab.z + v * ac.z;
                        let i = y * N + x;
                        if z <= depth[i] {
                            continue;
                        }
                        let mut color = if let Some(img) = &diffuse {
                            let tex = coords[0] * (1. - u - v) + coords[1] * u + coords[2] * v;
                            let at = |f: f32, n: usize| {
                                ((f.rem_euclid(1.) * n as f32) as usize).min(n - 1)
                            };
                            img.pixels[at(tex.y, img.height) * img.width + at(tex.x, img.width)]
                        } else {
                            [204, 198, 189, 255]
                        };
                        if color[3] < 32 && name == "Hair" {
                            continue;
                        }
                        for channel in &mut color[..3] {
                            *channel = (*channel as f32 * light) as u8;
                        }
                        color[3] = 255;
                        pixels[i] = color;
                        depth[i] = z;
                    }
                }
            }
        }
    }
    pixels.iter().any(|p| p[3] != 0).then_some(Image {
        pixels,
        width: N,
        height: N,
        gif: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn client_variants_follow_the_actual_export() {
        let ce=ce_profile::Look{manifest:"select\tHair\t5332000000000001\t7\nwithout\t1\tHair\t22\t8\nselect\tPants\t34\t91\nwithout\t1\tPants\t34\t91\n".into(),
        items:vec![(0x91,vec![])],recipe:vec![],tattoos:vec![]};
        assert_eq!(ce_status(Some(&ce), "Hair", 1, true), "Mounted item");
        assert_eq!(ce_status(Some(&ce), "Hair", 1, false), "CE substitute");
        assert_eq!(
            ce_status(Some(&ce), "Pants", 0x33, false),
            "Fitted download"
        );
        assert_eq!(ce_status(Some(&ce), "Hat", 1, false), "No selection");
        let mut jewelry = ce;
        jewelry.manifest = "select\tPiercings\t34\t91\nwithout\t1\tPiercings\t34\t91\n".into();
        for mounted in [true, false] {
            assert_eq!(ce_status(Some(&jewelry), "Piercings", 1, mounted), "Plug/tunnel download");
        }
        assert_eq!(ce_status(None, "Hair", 1, true), "No CE profile");
        assert_eq!(
            View::new("Peer".into(), Some(Family::Community), None, -1, 1).client,
            "S3CE without Skate 2"
        );
    }
}
