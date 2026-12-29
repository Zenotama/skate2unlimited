//! Selected clone3 material binding over the finalized scene and same palette.
use super::{
    CharacterScene,
    grip_surface::{COLOUR_KEY as GRIP_COLOUR_KEY, GripSurface},
    palette::{CharacterPalette, CharacterPaletteIdentity},
};
use crate::{
    attribute_runtime::AttributeRuntimeVault,
    input_cvar_runtime::InputCvarReferences,
    player::mounted_recipe::finalize::FinalizedRecipeScene,
    presentation::{PresentationMaterialValue, PresentationMesh},
    texture::NativeTexture,
};
use skate2_formats::attrib::string_hash64;
use std::sync::Arc;
#[path = "skater/skater_presentation_ropa_state.rs"]
pub(crate) mod ropa;

#[derive(Debug)]
pub enum CharacterMaterialError {
    AlreadyBound,
    EntityReplacementPending,
    ForeignOwner,
    Missing(&'static str),
    UnsupportedEffect(String),
    MaterialMetadata,
    Attribute {
        class: u64,
        collection: u64,
        reason: String,
    },
    Finalization(String),
    Ropa(String),
    EnabledClothPending,
    ClothUpdatePending,
}
impl std::fmt::Display for CharacterMaterialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyBound => f.write_str("selected material owner is already bound"),
            Self::EntityReplacementPending => f.write_str(
                "presentation header requires entity replacement outside selected admission",
            ),
            Self::ForeignOwner => {
                f.write_str("material source differs from finalized scene/palette")
            }
            Self::Missing(s) => write!(f, "selected material missing {s}"),
            Self::UnsupportedEffect(s) => {
                write!(f, "selected material effect {s:?} is unsupported")
            }
            Self::MaterialMetadata => {
                f.write_str("selected material requires known nonempty channel1 metadata")
            }
            Self::Attribute {
                class,
                collection,
                reason,
            } => write!(
                f,
                "material attribute {class:016x}/{collection:016x}: {reason}"
            ),
            Self::Finalization(s) => write!(f, "material finalized membership: {s}"),
            Self::Ropa(s) => write!(f, "material ropa state: {s}"),
            Self::ClothUpdatePending => f.write_str(
                "non-disabled cloth requires its live Update before repeated GPU publication",
            ),
            Self::EnabledClothPending => f.write_str(
                "native InitCloth must complete before material GPU skinning publication",
            ),
        }
    }
}
impl std::error::Error for CharacterMaterialError {}
#[derive(Clone)]
struct Entry {
    part: usize,
    mesh: usize,
    render_model: usize,
    mesh_index: usize,
    texture: usize,
    /// defaulthair's `i_alpha` texture.
    alpha: Option<usize>,
    cas_textures: [Option<usize>; 3],
    effect: String,
    material_key: (u64, u64),
    /// PC port: a deck mesh's griptape (`grip_surface`).
    grip: Option<GripSurface>,
    print: Option<PrintPlane>,
    // Half gap between the left and right front panels, hem to collar.
    opening: [f32; 4],
    shirt_hem: f32,
}
// Project in the rest pose. Folding opposite wheels and trucks onto
// one set of bounds works with both combined and split hardware meshes.
#[derive(Clone, Copy)]
struct PrintPlane {
    texture: u64,
    kind: f32,
    center: [f32; 4],
    scale: [f32; 4],
}

fn print_plane(component: &str, points: &[[f32; 3]]) -> Option<PrintPlane> {
    let (kind, u, v, depth) = match component {
        "SkateWheel" => (2., 2, 1, 0),
        "SkateTruck" => (8., 0, 2, 1),
        "Hat" => (9., 0, 1, 2),
        _ => return None,
    };
    let (_, texture, _) = crate::custom_graphics::PRINTS.into_iter().find(|row| row.2 == component)?;
    let mut low = [f32::INFINITY; 3];
    let mut high = [f32::NEG_INFINITY; 3];
    for &[x, y, z] in points {
        let point = match component {
            "SkateWheel" => [x.abs(), y, z.abs()],
            "SkateTruck" => [x, y, z.abs()],
            _ => [x, y, z],
        };
        for i in 0..3 {
            low[i] = low[i].min(point[i]);
            high[i] = high[i].max(point[i]);
        }
    }
    let size = high[u] - low[u];
    let height = high[v] - low[v];
    if !(size > 0.001 && height > 0.001) { return None; }
    let mid = |i: usize| (high[i] + low[i]) * 0.5;
    let width = (size * 0.90).min(height * 1.9);
    Some(PrintPlane {
        texture, kind,
        center: [mid(u), mid(v), mid(depth), 1.],
        scale: if component == "Hat" {
            [width.recip(), 2. / width, 0., 0.]
        } else {
            // Each wheel and hanger shares the same folded bind-space bounds.
            [size.recip(), height.recip(), (high[depth] - low[depth]).max(0.001).recip(), 0.]
        },
    })
}

#[test]
fn gallery_projection_keeps_opposite_wheels_aligned() {
    let pair = [[-0.08, 0., -0.22], [0.1, 0.04, 0.18]];
    let wheel = print_plane("SkateWheel", &pair).unwrap();
    assert!((wheel.center[0] - 0.2).abs() < 1e-6);
    assert!((wheel.center[2] - 0.09).abs() < 1e-6);
    assert!((wheel.scale[1] * 0.04 - 1.).abs() < 1e-5);
    assert!((wheel.scale[2] * 0.02 - 1.).abs() < 1e-5);
    let truck = print_plane("SkateTruck", &pair).unwrap();
    assert!((truck.scale[0] * 0.18 - 1.).abs() < 1e-5);
    assert!((truck.scale[1] * 0.04 - 1.).abs() < 1e-5);
    assert!(print_plane("Hat", &[]).is_none());
    assert!(print_plane("SkateTruck", &[[0.; 3]]).is_none());
    assert!(print_plane("Pants", &pair).is_none());
}

/// Owns no geometry, texture copy or independent palette. Public methods only
/// expose checked borrowed inputs to the actual GPU consumer.
pub struct CharacterMaterialAdmission {
    scene: Arc<CharacterScene>,
    palette: CharacterPaletteIdentity,
    entries: Vec<Entry>,
    ropa: ropa::PresentationRopaState,
    entity_header: Option<(i64, bool)>,
    has_live_cloth_effects: Option<bool>,
    cloth: crate::skater_ropa_runtime::SkaterRopaRuntime,
    cvars: InputCvarReferences,
    vault: Arc<AttributeRuntimeVault>,
    /// PC port: customization colours set after the scene was built (`set_colours`), which the
    /// meshes take in place of the scene's own.
    colours: Option<Vec<skate2_formats::recipe::customizations::Colour>>,
    gauge_centers: [Option<[f32; 3]>; 2],
    elbow: [[f32;4];4],
    chest: [[f32; 36]; 3],
    rim: [[f32;4];5],
}
pub struct CharacterMaterialView<'a> {
    pub bone_names: &'a [String],
    pub inverse_bind_pose: &'a [[f32; 16]],
    /// Prepared CPU stream uses the entity transform instead of skin matrices.
    pub cpu_rows: Option<&'a [[f32;4]]>,
    /// GetCustomColour82cff8c8: base, highlight; untouched fourth lanes are one.
    pub colours: [[f32; 4]; 2],
    pub tattoos: [[f32; 4]; 2],
    /// PC port: Edit Griptape's colour on a deck mesh: what its diffuse squared is multiplied by,
    /// then the most of it that counts (`GripSurface::gain`), within the rectangle of its first
    /// texture coordinate set that holds its top face alone.
    pub grip: Option<([f32; 4], [f32; 4])>,
    pub grip_bounds: [f32; 4],
    pub finish: [[f32; 4]; 15],
    pub ce_motion: Option<[f32;3]>,
    pub ce_surface: bool,
    pub normal: Option<&'a NativeTexture>,
    pub decal: Option<&'a NativeTexture>,
    pub decal2: Option<&'a NativeTexture>,
    pub geometry: &'a PresentationMesh,
    pub rest_positions: &'a [[f32;3]],
    pub texture: &'a NativeTexture,
    /// The `alpha` channel defaulthair samples as `i_alpha`; None for the
    /// body effects, which declare no such sampler.
    pub alpha: Option<&'a NativeTexture>,
    pub effect: &'a str,
    /// The material's Attribulator class and variant
    /// (`GetAttribulatorKeyFromAttrMaterialName`), whose `DrawOrder` is the
    /// first `InstanceSortKey` byte (`CreateEffectListFromMaterialKey`
    /// 0x82e203f8).
    pub material_key: (u64, u64),
    pub ropa_vertex_params_x: Option<f32>,
}
#[cfg(test)]
#[path = "character_material_admission_tests.rs"]
mod tests;
impl CharacterMaterialAdmission {
    /// Returns draw-only vertex corrections for a posed skater's CPU cloth mesh.
    ///
    /// # Errors
    /// Returns a cloth stream error if the published mesh cannot be posed.
    pub fn cloth_body_overlay(
        &self,
        palette: &CharacterPalette,
        part: usize,
        mesh: usize,
    ) -> Result<Option<skate2_formats::render::NativeMeshGeometry>, CharacterMaterialError> {
        self.cloth.body_overlay(palette, part, mesh).map_err(CharacterMaterialError::Ropa)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "checked same-owner model, effect and texture admission"
    )]
    pub(crate) fn try_new(
        finalized: &FinalizedRecipeScene,
        palette: &CharacterPalette,
        vault: Arc<AttributeRuntimeVault>,
        cvars: InputCvarReferences,
    ) -> Result<Self, CharacterMaterialError> {
        use CharacterMaterialError as E;
        let scene = finalized
            .scene()
            .map_err(|e| E::Finalization(e.to_string()))?;
        if !Arc::ptr_eq(scene, palette.scene()) {
            return Err(E::ForeignOwner);
        }
        let visible = finalized
            .instances(palette.skinning().lod_level)
            .map_err(|e| E::Finalization(e.to_string()))?
            .collect::<Vec<_>>();
        let lod_zero = finalized
            .instances(0)
            .map_err(|e| E::Finalization(e.to_string()))?
            .collect::<Vec<_>>();
        let mut has_live_cloth_effects = Some(false);
        for (lod, instance) in finalized
            .ordered_instances()
            .map_err(|e| E::Finalization(e.to_string()))?
        {
            if !lod_zero.iter().any(|other| std::ptr::eq(*other, instance)) {
                continue;
            }
            match &lod.ropa_effects {
                Some(effects) if effects.contains(&instance.guid) => {
                    has_live_cloth_effects = Some(true)
                }
                None if has_live_cloth_effects != Some(true) => has_live_cloth_effects = None,
                _ => {}
            }
        }
        let mut entries = Vec::new();
        // Sample each layer separately for chains worn inside an open coat.
        let mut arms = ArmSamples::default();
        let mut chest = [[0_f32; 36]; 3];
        let measure = scene.components.iter().any(|p| (p.name == "Jewellery" && !p.models.is_empty())
            || (p.name == "OuterTorso" && p.models.iter().any(|m| crate::beta_wardrobe::imported(m.asset_id, 23))));
        let mut rim = [[0_f32;4];5];
        let fitted = scene.components.iter().filter(|p| p.name == "Pants")
            .flat_map(|p| &p.models).any(|m| m.asset_id == crate::underwear::MODEL || crate::beta_wardrobe::imported(m.asset_id, 15));
        let trace = std::env::var_os("SKATE2_TRACE_CHAINS").is_some();
        for (part_index, part) in palette.skinning().parts.iter().enumerate() {
            let lod = &scene.components[part.component_index].models[part.model_index].lods
                [part.lod_index];
            let mut instances = lod
                .arena
                .instances
                .iter()
                .filter(|i| visible.iter().any(|v| std::ptr::eq(*v, *i)));
            let instance = instances
                .next()
                .ok_or(E::Missing("finalized palette part instance"))?;
            if instances.next().is_some() {
                return Err(E::Missing("unambiguous finalized instance"));
            }
            let render_model = instance
                .render_model
                .ok_or(E::Missing("finalized render model"))?;
            let model = lod
                .arena
                .models
                .get(render_model)
                .ok_or(E::Missing("render model"))?;
            // Existing palette admission currently uses its first render model.
            // Do not silently bind different geometry while that route is retained.
            if lod.arena.instances.iter().find_map(|i| i.render_model) != Some(render_model) {
                return Err(E::ForeignOwner);
            }
            for (mesh_index, link) in model.meshes.iter().enumerate() {
                let mesh = lod
                    .arena
                    .meshes
                    .get(link.mesh_index)
                    .ok_or(E::Missing("model mesh"))?;
                // Resolve82853ef0/ef4 reads table[i].mesh then mesh+0x24.
                let material_index = mesh.material.ok_or(E::Missing("mesh material"))?;
                let material = lod
                    .arena
                    .materials
                    .get(material_index)
                    .ok_or(E::Missing("material"))?;
                let name = match material.channels.get(1).map(|c| &c.value) {
                    Some(PresentationMaterialValue::Raster { stream_name, .. })
                        if !stream_name.is_empty() =>
                    {
                        stream_name
                    }
                    _ => return Err(E::MaterialMetadata),
                };
                validate_material_name(name)?;
                let key =
                    crate::presentation::PresentationMaterialEffect::from_serialized_name(name);
                let class = key.attribute_class_id.ok_or(E::MaterialMetadata)?;
                let collection = key.material_variant_id.ok_or(E::MaterialMetadata)?;
                // PC port: a linked Skate 3 data folder's clothing names `material_character`
                // collections Skate 2 lacks; each reads as its Skate 2 counterpart throughout
                // (`crate::skate3`).
                let collection = match crate::skate3::character_material_alias(class, collection) {
                    Some(alias) if vault.instance(class, collection).is_null() => alias,
                    _ => collection,
                };
                let instance = vault.instance(class, collection);
                if instance.is_null() {
                    return Err(E::Missing(
                        "authored material collection; fallback admission pending",
                    ));
                }
                let text = instance
                    .try_get_text(string_hash64("effect"), 0)
                    .map_err(|e| E::Attribute {
                        class,
                        collection,
                        reason: e.to_string(),
                    })?;
                let effect = text
                    .as_ref()
                    .map_or(Ok("default"), |v| std::str::from_utf8(v.bytes()))
                    .map_err(|_| E::MaterialMetadata)?;
                if !matches!(
                    effect,
                    "defaultcharacter"
                        | "defaulthair"
                        | "defaulthair_ropa"
                        | "defaultcharacter_ropa"
                        | "cacstamp_cloth"
                        | "cacstamp_cloth_ropa"
                        | "cacstamp_skin"
                        | "cacstamp_face"
                        | "cacstamp_shift"
                        | "cac_hair"
                        | "cac_hair_ropa"
                        | "defaultlivingworld"
                ) {
                    return Err(E::UnsupportedEffect(effect.to_owned()));
                }
                // Scope writes are ordered; the final matching binding wins.
                let guid = diffuse_guid(material)?;
                let texture = scene
                    .bound_texture_index(guid)
                    .ok_or(E::Missing("original diffuse texture residency"))?;
                // defaulthair.fx defaultPS also samples `i_alpha`, bound from
                // the material's "alpha" channel the same way.
                let linked_surface = crate::skate3::marquees::original_schema(&scene.schema_name).is_some()
                    && matches!(effect, "defaultcharacter" | "defaultcharacter_ropa");
                let alpha = if linked_surface {
                    raster_guid(material, "specular", "specular mask", "specular texture").ok()
                        .and_then(|guid| scene.bound_texture_index(guid))
                } else if matches!(
                    effect,
                    "defaulthair"
                        | "defaulthair_ropa"
                        | "cacstamp_skin"
                        | "cacstamp_face"
                        | "cacstamp_shift"
                        | "cac_hair"
                        | "cac_hair_ropa"
                ) {
                    match raster_guid(material, "alpha", "alpha channel", "raster alpha binding") {
                        Ok(guid) => Some(
                            scene
                                .bound_texture_index(guid)
                                .ok_or(E::Missing("original alpha texture residency"))?,
                        ),
                        // PC port: as a CAS map (below), a linked Skate 3 data folder's clothing
                        // can leave its alpha map out.
                        Err(E::Missing(_)) if crate::skate3::linked().is_some() => {
                            crate::skate3::note_missing_cas_channel(effect, "alpha");
                            None
                        }
                        Err(error) => return Err(error),
                    }
                } else {
                    None
                };
                let mut cas_textures = [None; 3];
                if effect.starts_with("cac") || matches!(effect, "defaultcharacter" | "defaulthair" | "defaulthair_ropa" | "defaultcharacter_ropa") {
                    let skate3_face = effect == "cacstamp_face"
                        && scene.components[part.component_index].models[part.model_index].asset_id == crate::female_model::HEAD;
                    // The face has no dirt sampler. Its third CAS binding can carry the
                    // separate Skate 3 specular mask while the first decal still serves stamps.
                    let secondary = if skate3_face { "specular" } else { "decal2" };
                    for (slot, name) in ["normal", "decal", secondary].into_iter().enumerate() {
                        if (slot > 0 && (!effect.starts_with("cac") || effect.starts_with("cac_hair")))
                            || (slot == 2 && effect == "cacstamp_face" && !skate3_face)
                        {
                            continue;
                        }
                        let guid = match raster_guid(material, name, "CAS texture channel", "CAS texture raster") {
                            Ok(guid) => guid,
                            // PC port: a linked Skate 3 data folder's clothing, read through
                            // Skate 2's `material_character`, can leave out a map Skate 2's
                            // program samples; the renderer draws it as none
                            // (`crate::skate3::note_missing_cas_channel`).
                            Err(E::Missing(_)) if crate::skate3::linked().is_some() => {
                                crate::skate3::note_missing_cas_channel(effect, name);
                                continue;
                            }
                            Err(error) => return Err(error),
                        };
                        cas_textures[slot] = Some(
                            scene
                                .bound_texture_index(guid)
                                .ok_or(E::Missing("original CAS texture residency"))?,
                        );
                    }
                }
                // SKATE2_DIAGNOSTIC_CAS_HIDE=<component>[:<effect>],...: those meshes are not
                // drawn. Set at all, every part's meshes are listed with their effects.
                if let Ok(hide) = std::env::var("SKATE2_DIAGNOSTIC_CAS_HIDE") {
                    let component = &scene.components[part.component_index];
                    let hidden = hide.split(',').any(|rule| match rule.split_once(':') {
                        Some((name, only)) => name.eq_ignore_ascii_case(&component.name) && only == effect,
                        None => rule.eq_ignore_ascii_case(&component.name),
                    });
                    eprintln!(
                        "cas hide: {} model {:#018x} mesh {mesh_index} {effect}{}",
                        component.name,
                        component.models[part.model_index].asset_id,
                        if hidden { " (hidden)" } else { "" },
                    );
                    if hidden {
                        continue;
                    }
                }
                // PC port: a deck mesh's griptape, which Edit Griptape's colour goes over.
                let deck = scene.components[part.component_index]
                    .name
                    .eq_ignore_ascii_case(skate2_formats::cac_parts::SLOT_NAMES[11]);
                let grip = deck
                    .then(|| GripSurface::of(&mesh.geometry, &scene.textures[texture].texture))
                    .flatten();
                // SKATE2_DIAGNOSTIC_GRIP: each deck mesh's griptape.
                if deck && std::env::var_os("SKATE2_DIAGNOSTIC_GRIP").is_some() {
                    eprintln!(
                        "grip: deck model {:#018x} mesh {mesh_index} {effect}: {grip:?}",
                        scene.components[part.component_index].models[part.model_index].asset_id,
                    );
                }
                let component=scene.components[part.component_index].name.as_str();
                if trace {
                    let mut lo=[f32::MAX;3];let mut hi=[f32::MIN;3];
                    for &[x,y,z] in &mesh.geometry.positions {
                        for (i,v) in [2.*x,2.*y+0.8,2.*z].into_iter().enumerate(){lo[i]=lo[i].min(v);hi[i]=hi[i].max(v);}
                    }
                    eprintln!("Chain fit {component} {effect} {lo:?} {hi:?}");
                }
                if effect == "cacstamp_skin" && matches!(component,"Arm"|"OuterTorso"|"InnerTorso") {
                    arms.add(&mesh.geometry, &mesh.skin_palette, &model.bone_names);
                }
                // The neck and the upper sternum live on the face mesh.
                if measure && component == "Rostral" && effect == "cacstamp_face" {
                    sample_upper_body(&mesh.geometry, &mut chest[0]);
                }
                if matches!(component,"OuterTorso"|"InnerTorso"){
                    if fitted && effect == "cacstamp_skin" && let Some(profile) = torso_rim(&mesh.geometry) {
                        rim = profile;
                        if trace { eprintln!("Garment native rim {rim:?}"); }
                    }
                    let layer=if effect=="cacstamp_skin"{0}else if component=="InnerTorso"{1}else{2};
                    if measure {
                        sample_upper_body(&mesh.geometry, &mut chest[layer]);
                    }
                }
                let mut opening = [0.12_f32; 4];
                let mut shirt_hem = f32::INFINITY;
                if scene.components[part.component_index].name == "OuterTorso" {
                    for &[x, y, z] in &mesh.geometry.positions {
                        if x.abs() < 0.094 {
                            shirt_hem = shirt_hem.min(2.0 * y + 0.8);
                        }
                        if z > 0.031 && y > 0.034 && y < 0.33 {
                            let row = ((y - 0.034) / 0.074) as usize;
                            opening[row] = opening[row].min(x.abs() * 2.);
                        }
                    }
                }
                entries.push(Entry {
                    print: print_plane(component, &mesh.geometry.positions),
                    opening,
                    shirt_hem,
                    part: part_index,
                    mesh: mesh_index,
                    render_model,
                    mesh_index: link.mesh_index,
                    texture,
                    alpha,
                    cas_textures,
                    effect: effect.to_owned(),
                    material_key: (class, collection),
                    grip,
                });
            }
        }
        if trace { eprintln!("Chain profile {chest:?} size {}", scene.waist_size); }
        let cloth=crate::skater_ropa_runtime::SkaterRopaRuntime::new(palette.scene(),palette,&vault).map_err(E::Ropa)?;
        if has_live_cloth_effects.is_some(){has_live_cloth_effects=Some(!cloth.is_empty());}
        let mut gauge_centers = [None; 2];
        for model in scene.components.iter().filter(|component| component.name == "Piercings").flat_map(|component| &component.models) {
            if let Some(ear) = crate::beta_piercings::GaugeEar::from_model(model.asset_id)
                && let Some(mesh) = model.lods.iter().min_by_key(|lod| lod.level).and_then(|lod| lod.arena.meshes.first())
            {
                let bounds = &mesh.bounding_box;
                gauge_centers[ear as usize] = Some(std::array::from_fn(|axis| bounds.minimum[axis].midpoint(bounds.maximum[axis])));
            }
        }
        Ok(Self {
            scene: Arc::clone(scene),
            palette: palette.identity(),
            entries,
            ropa: ropa::PresentationRopaState::default(),
            entity_header: None,
            has_live_cloth_effects,
            cloth,
            vault,
            cvars,
            colours: None,
            elbow: arms.profile(),
            chest,
            rim,
            gauge_centers,
        })
    }
    pub(crate) fn try_construct_from_header(
        &mut self,
        header: &[u8],
    ) -> Result<(), CharacterMaterialError> {
        use CharacterMaterialError as E;
        let peer = i64::from_be_bytes(
            header
                .get(160..168)
                .ok_or(E::Missing("frame peer"))?
                .try_into()
                .expect("eight bytes"),
        );
        let flags = u32::from_be_bytes(
            header
                .get(192..196)
                .ok_or(E::Missing("frame locality"))?
                .try_into()
                .expect("four bytes"),
        );
        let identity = (peer, flags & 0x8000 != 0);
        // UpdatePresEntity827e61e8 replaces the entity only for another peer; a skater
        // that stops or starts being the local one keeps its entity.
        if self.entity_header.is_some_and(|old| old.0 != identity.0) {
            return Err(E::EntityReplacementPending);
        }
        if self.ropa.is_attempted() {
            return self
                .ropa
                .vertex_x()
                .map(|_| ())
                .map_err(|e| E::Ropa(e.to_string()))
                .and_then(|()| self.require_disabled_cloth());
        }
        self.entity_header = Some(identity);
        self.ropa
            .try_construct_with_effects(
                &self.scene.schema_name,
                flags & 0x8000 != 0,
                // UpdatePresEntity827e6298..62a8 uses ld + cmpdi -1.
                // Hex-Rays incorrectly narrows this test to LODWORD(peerId).
                peer != -1,
                &self.vault,
                &self.cvars,
                self.has_live_cloth_effects,
            )
            .map_err(|e| match e {
                ropa::PresentationRopaError::EnabledClothPending => E::EnabledClothPending,
                other => E::Ropa(other.to_string()),
            })?;
        self.require_disabled_cloth()
    }
    /// `SceneCharacterManager::CreateCharacterRenderable` (`0x82871150`)
    /// constructs a scene character's `SkaterPresEntity` with
    /// `isClothDisabled` = !`kNISCharacterClothOn` (default off), so its
    /// cloth is disabled whatever the entity's locality.
    pub(crate) fn try_construct_scene_character(&mut self) -> Result<(), CharacterMaterialError> {
        self.ropa
            .try_construct(&self.scene.schema_name, false, true, &self.vault, &self.cvars)
            .map_err(|e| CharacterMaterialError::Ropa(e.to_string()))?;
        self.require_disabled_cloth()
    }
    /// `SceneCharacterManager::InstanceFrozenSkater` (`0x82874f90`): the frozen copy is
    /// a new renderable of the local player's recipe (`GetPlayerRecipeID`),
    /// `CreateCharacterRenderable` (`0x82871150`) with `clothDisabled` set, which the
    /// `SkaterPresEntity` constructor (`0x827e5740`) builds non-local without cloth, so its
    /// ROPA meshes are GPU-skinned on the copy's pose. It binds this entity's materials.
    pub(crate) fn try_frozen_copy(&self) -> Result<Self, CharacterMaterialError> {
        let mut copy = Self {
            scene: Arc::clone(&self.scene),
            palette: self.palette.clone(),
            entries: self.entries.clone(),
            ropa: ropa::PresentationRopaState::default(),
            entity_header: None,
            has_live_cloth_effects: Some(false),
            cloth: crate::skater_ropa_runtime::SkaterRopaRuntime::without_effects(),
            cvars: self.cvars.clone(),
            vault: Arc::clone(&self.vault),
            colours: self.colours.clone(),
            elbow:self.elbow,
            chest:self.chest,
            rim:self.rim,
            gauge_centers: self.gauge_centers,
        };
        copy.try_construct_scene_character()?;
        Ok(copy)
    }
    /// CACPresEntity827ea540 supplies isClothDisabled=true to its base.
    /// It uses the same base BindConstants and then forces GPU skinning.
    pub(crate) fn try_construct_cas(&mut self) -> Result<(), CharacterMaterialError> {
        self.ropa
            .try_construct(
                &self.scene.schema_name,
                false,
                true,
                &self.vault,
                &self.cvars,
            )
            .map_err(|e| CharacterMaterialError::Ropa(e.to_string()))?;
        self.require_disabled_cloth()
    }
    fn require_disabled_cloth(&self) -> Result<(), CharacterMaterialError> {
        match self.ropa.cloth_disabled() {
            Some(true) => Ok(()),
            Some(false) if self.ropa.has_no_live_effects() => Ok(()),
            Some(false) if !self.cloth.is_empty() => Ok(()),
            Some(false) => Err(CharacterMaterialError::ClothUpdatePending),
            None => Err(CharacterMaterialError::Missing(
                "constructed presentation entity",
            )),
        }
    }
    /// # Errors
    /// Rejects foreign palettes, absent mesh bindings or incomplete ropa state.
    pub fn view<'a>(
        &'a self,
        palette: &CharacterPalette,
        part: usize,
        mesh: usize,
    ) -> Result<CharacterMaterialView<'a>, CharacterMaterialError> {
        use CharacterMaterialError as E;
        if self.palette != palette.identity() || !Arc::ptr_eq(&self.scene, palette.scene()) {
            return Err(E::ForeignOwner);
        }
        self.require_disabled_cloth()?;
        let entry = self
            .entries
            .iter()
            .find(|e| e.part == part && e.mesh == mesh)
            .ok_or(E::Missing("mesh binding"))?;
        let indices = &palette.skinning().parts[part];
        let lod = &self.scene.components[indices.component_index].models[indices.model_index].lods
            [indices.lod_index];
        let model = &lod.arena.models[entry.render_model];
        if model.meshes[mesh].mesh_index != entry.mesh_index {
            return Err(E::ForeignOwner);
        }
        let recipe_model =
            &self.scene.components[indices.component_index].models[indices.model_index];
        // Mesh-local palette indices, stored one-based so a missing joint
        // falls back to the authored skinning. The same blend keeps the lower
        // torso, elastic, denim and belt aligned as the rider leans.
        let joint = |name: &str| {
            let bones = &lod.arena.meshes[entry.mesh_index].skin_palette;
            bones.iter().position(|&i| model.bone_names.get(usize::from(i)).is_some_and(|s| s == name))
                .map_or(0., |index| (index + 1) as f32)
        };
        let waist_joints = || ["Hips", "Spine"].map(joint);
        let colour_owner = recipe_model;
        let mut colours = [[1.0; 4]; 2];
        let mut grip = None;
        let mut finish = [[0.0; 4]; 15];
        let mut underwear = None;
        if crate::skate3::marquees::original_schema(&self.scene.schema_name).is_some()
            && matches!(entry.effect.as_str(), "defaultcharacter" | "defaultcharacter_ropa")
        {
            // Separate specular texture on imported skaters. Opaque albedo
            // without a mask gets a subdued highlight like Skate 2 skin.
            // The retail default_gray swatch is a constant placeholder.
            // It carries no per-pixel gloss detail like a real mask.
            finish[5][1] = match entry.alpha {
                Some(i) if self.scene.textures[i].texture.guid == 0x0000_1e64_03e3_8818 => 2.,
                Some(_) => 1.,
                None => -1.,
            };
        }
        // PC port: colours set since the scene was built stand for its own (`set_colours`).
        let custom_colours = self
            .colours
            .as_deref()
            .or_else(|| self.scene.customizations.as_ref().map(|custom| custom.colours.as_slice()));
        if let Some(custom_colours) = custom_colours {
            use crate::{appearance_finish::{FACE, Finish}, beta_piercings::GaugeEar};
            let male = self.scene.customizations.as_ref().is_none_or(|custom| custom.is_male);
            match self.scene.components[indices.component_index].name.as_str() {
                "Hair" if self.scene.components[indices.component_index].models.len()==2
                    && self.scene.components.iter().any(|p|p.name=="Hat" && !p.models.is_empty()) => {
                    finish[13][3] = if indices.model_index==0 {13.} else {14.};
                }
                "Hat" => finish[13]=[0.,1.708,0.025,15.],
                "Glasses" => finish[13]=[0.,1.621,0.066,16.],
                "Jewellery" => {
                    let tucked=Finish::ChainLayer.read(custom_colours,male).1!=0;
                    let lined=self.chest[1].iter().any(|&z|z>0.)
                        || self.scene.components.iter().any(|c|c.name=="OuterTorso" && c.models.len()>1);
                    let closed=self.scene.customizations.as_ref().is_some_and(|c|
                        Finish::ChainLayer.read(&c.colours,male).0[0]>0.5);
                    let inner=tucked && (lined || closed);
                    let zip=0.;
                    finish[13]=[if inner {1.}else{0.},zip,f32::from(u8::from(tucked && closed)),9.];
                    // The original chain swing shader reads four centre-front
                    // depths at 1.12, 1.24, 1.36 and 1.48 m. Undo the radial
                    // fit and its atlas overrides. The garment sampler's origin
                    // is 11 mm forward of the chain's bind origin.
                    let front = |row: usize| {
                        let i = row * 6;
                        let mut r = self.chest[0][i].max(self.chest[1][i]);
                        if !inner { r = r.max(self.chest[2][i]); }
                        if r > 0. { r + 0.011 } else { 0. }
                    };
                    let between = |a: f32, b: f32, t: f32| {
                        if a > 0. && b > 0. { a + t * (b-a) } else { a.max(b) }
                    };
                    finish[8] = [front(0), between(front(0),front(1),70./95.), front(2),
                        between(front(4),front(5),16./52.)];
                }
                "Organ" => {
                    finish[0] = Finish::Iris.shader(custom_colours, male);
                    finish[1] = Finish::SecondIris.shader(custom_colours, male);
                },
                "Rostral" => {
                    for (row, detail) in finish[1..5].iter_mut().zip(FACE) {
                        *row = detail.shader(custom_colours, male);
                    }
                    finish[5][3]=1.;
                    finish[2]=Finish::Brows.shader(custom_colours,male);
                    finish[0]=Finish::EyeShadow.shader(custom_colours,male);
                    finish[8]=Finish::Moustache.shader(custom_colours,male);
                    finish[14]=Finish::Goatee.shader(custom_colours,male);
                    let sideburns = Finish::Sideburns.shader(custom_colours,male);
                    finish[5][..3].copy_from_slice(&sideburns[..3]);
                    finish[13][0]=sideburns[3];
                    finish[13][1]=Finish::EarAngle.read(custom_colours,male).0[0];
                    finish[7]=Finish::Stubble.shader(custom_colours,male);
                    finish[6]=Finish::Blush.shader(custom_colours,male);
                    finish[9]=Finish::LipTint.shader(custom_colours,male);
                    for ear in GaugeEar::BOTH {
                        if let Some(center) = self.gauge_centers[ear as usize] {
                            finish[10 + ear as usize] = ear.read(custom_colours, male).shader(center);
                        }
                    }
                }
                "Piercings" => {
                    use crate::beta_piercings::{self, Gauge};
                    let id = recipe_model.asset_id;
                    finish[7][3]=Finish::EarAngle.read(custom_colours,male).0[0];
                    let marker = beta_piercings::worn_marker(custom_colours, male, id);
                    finish[6] = marker.map(beta_piercings::Finish::read).unwrap_or_default().shader();
                    if let Some(ear) = GaugeEar::from_model(id)
                        && let Some(center) = self.gauge_centers[ear as usize]
                    {
                        finish[12] = ear.read(custom_colours, male).shader(center);
                    } else if let Some(marker) = marker {
                        let bounds = &lod.arena.meshes[entry.mesh_index].bounding_box;
                        let middle = |i: usize| bounds.minimum[i].midpoint(bounds.maximum[i]);
                        let top = GaugeEar::adjustment(id) == Some(GaugeEar::Septum);
                        let pivot = if top { bounds.maximum[1] } else { middle(1) };
                        finish[13] = [middle(0), pivot, middle(2), 5.];
                        let size = Gauge::from_marker(marker).stretch;
                        // Older non-adjustable jewelry stored zero for the untouched size.
                        finish[14][0] = if !top && marker.base_rgb_bits[1] == 0 {
                            1.
                        } else if top {
                            0.62 + 0.76 * size + 0.68 * (size - 0.5).max(0.) * 2.
                        } else {
                            0.72 + 0.56 * size
                        };
                    }
                }
                "Leg" | "Sock" if male && crate::underwear::full_legs(&self.scene) => {
                    let [left, right] = crate::pants_cuffs::exposed(&self.scene);
                    let sock = self.scene.components[indices.component_index].name == "Sock";
                    finish[13] = [left, right, 1., if sock { 11. } else { 23. }];
                }
                "Sock" if self.scene.components.iter().any(|p| p.name=="Feet" && !p.models.is_empty()) => {
                    finish[13][3]=11.;
                }
                "Feet" => { finish[13][3]=12.; }
                "Leg" if male && crate::pants_fit::standalone(&self.scene)
                    && self.scene.texture(crate::pants_fit::SWATCH_ID).is_some() => {
                    finish[13][3] = 4.;
                }
                "InnerTorso" if matches!(entry.effect.as_str(), "cacstamp_cloth" | "cacstamp_cloth_ropa") => {
                    finish[5][3] = 6.;
                    // The inner material receives the original shirt colours below.
                }
                "OuterTorso" if entry.effect=="cacstamp_skin"
                    && self.scene.components[indices.component_index].models.len() > 1
                    && self.scene.components.iter().any(|p| p.name=="InnerTorso" && !p.models.is_empty()) => {
                    // Keep only the arms of the whole-torso skin behind a lined coat.
                    finish[13][3] = 8.;
                }
                "OuterTorso" | "InnerTorso" if male && entry.effect=="cacstamp_skin"
                    && self.scene.components.iter().filter(|p|p.name=="Pants").flat_map(|p|&p.models)
                        .any(|m| m.asset_id == crate::underwear::MODEL || crate::beta_wardrobe::imported(m.asset_id, 15)) => {
                    if self.scene.components.iter().filter(|p| p.name == "Pants").flat_map(|p| &p.models)
                        .any(|m| crate::beta_wardrobe::imported(m.asset_id, 15)) {
                        // Level the sloping cut at its lowest native point. The
                        // importer uses one waist plane for both Hip and Low.
                        finish[13][2] = self.rim.iter().flat_map(|r| [r[1], r[3]])
                            .filter(|y| *y > 0.98).fold(1.025_f32, f32::min);
                    }
                    // Extend the lower skin edge behind the new, level waistband.
                    finish[13][..2].copy_from_slice(&waist_joints());
                    finish[13][3]=7.;
                }
                "OuterTorso" if male && crate::beta_wardrobe::imported(recipe_model.asset_id, 23) => {
                    pack_upper_body(&mut finish, &self.chest[0]);
                    finish[13][3] = 20.;
                }
                "OuterTorso" if matches!(entry.effect.as_str(), "cacstamp_cloth" | "cacstamp_cloth_ropa") => {
                    let adjustment = [0., Finish::LeftSleeve.shader(custom_colours, male)[3],
                        Finish::RightSleeve.shader(custom_colours, male)[3]];
                    if adjustment != [0.; 3] {
                        finish[5][3] = 7.;
                        finish[9]=["LeftForeArm","RightForeArm","LeftArm","RightArm"].map(joint);
                        finish[14][..3].copy_from_slice(&adjustment);
                        finish[8] = entry.opening;
                        // These rows otherwise hold a tucked shirt's torso contour.
                        finish[..4].copy_from_slice(&self.elbow);
                    }
                    let mut raised = false;
                    if male && let Some((id, fit)) = self.scene.components.iter()
                        .filter(|part| part.name == "Pants")
                        .flat_map(|part| &part.models)
                        .find_map(|model| crate::pants_fit::Fit::of(model.asset_id).map(|fit| (model.asset_id, fit)))
                    {
                        raised = fit.position(custom_colours, true, id) >= 0.9999;
                        let [offset, _] = fit.shader(custom_colours, true, id);
                        let belt = crate::belts::Belt::read(custom_colours, true).strap != 0;
                        finish[13] = [offset[2], if belt { 0.009 } else { 0. }, self.scene.waist_size, 3.];
                    }
                    let hem = if crate::beta_wardrobe::imported(recipe_model.asset_id, 23) { 0 }
                        else { Finish::shirt_fit(custom_colours, male, recipe_model.asset_id, raised) };
                    if hem != 0 && (0.68..1.055).contains(&entry.shirt_hem) {
                        finish[14] = [f32::from(hem), entry.shirt_hem, 0., 1.];
                        if hem == 3 {
                            finish[13][..2].copy_from_slice(&waist_joints());
                            finish[13][3] = 17.;
                        } else if finish[13][3] == 0. {
                            finish[13][3] = 18.;
                        }
                    }
                }
                "Pants" if male && crate::beta_wardrobe::imported(recipe_model.asset_id, 15) => {
                    finish[13][..2].copy_from_slice(&waist_joints());
                    finish[13][2] = crate::pants_fit::HIGH_WAIST - 0.998;
                    finish[13][3] = 19.;
                }
                "Pants" if male && entry.effect == "cacstamp_cloth" => {
                    // Sample the anatomical leg at the fitted height, independent of the garment rim.
                    finish[8] = ["LeftUpLeg", "RightUpLeg", "LeftLeg", "RightLeg"].map(joint);
                    finish[9] = [joint("LeftUpLegTwist"), joint("RightUpLegTwist"), 0., 0.];
                    if recipe_model.asset_id == crate::underwear::MODEL {
                        underwear = self.scene.texture(crate::pants_fit::SWATCH_ID).map(|asset| &asset.texture);
                        finish[13][..2].copy_from_slice(&waist_joints());
                        finish[13][3] = 2.;
                        // Cull only concealed fabric. Fit and texture stay fixed while denim moves.
                        if let Some(outer) = self.scene.components[indices.component_index].models.first()
                            && let Some(fit) = crate::pants_fit::Fit::of(outer.asset_id)
                        {
                            finish[13][2] = fit.shader(custom_colours, true, outer.asset_id)[0][2];
                        }
                        let style = crate::pants_fit::underwear(custom_colours, true).max(1);
                        finish[14][0] = if underwear.is_some() { f32::from(style) } else { 3. };
                    } else if let Some(fit) = crate::pants_fit::Fit::of(recipe_model.asset_id) {
                        finish[13..15].copy_from_slice(&fit.shader(custom_colours, male, recipe_model.asset_id));
                        let belt = crate::belts::Belt::read(custom_colours, true);
                        finish[14][..2].copy_from_slice(&waist_joints());
                        finish[9][2] = match recipe_model.asset_id {
                            id if crate::pants_fit::is_shorts(id) => 2.,
                            id if crate::pants_fit::is_slim(id) => 1.,
                            _ => 0.,
                        };
                        finish[14][2] = f32::from(belt.strap);
                        finish[14][3] = f32::from(belt.cut);
                    }
                }
                "SkateWheel" => {
                    // Bind space stays fixed when each wheel spins on its axle.
                    finish[5][3]=2.;
                    for (dst, source) in finish[6..10].iter_mut().zip([Finish::FrontLeft,Finish::FrontRight,Finish::RearLeft,Finish::RearRight]) {
                        *dst=source.shader(custom_colours,male);
                    }
                },
                "SkateBoard" => if let Some(surface) = entry.grip {
                    finish[5][3]=3.;
                    finish[14][1]=f32::from(Finish::DeckWear.read(custom_colours,male).1);
                    finish[14][0]=f32::from(Finish::DeckShape.read(custom_colours,male).1);
                    if let Some(art)=self.scene.texture(crate::custom_graphics::GRIP_ART) {
                        underwear=Some(&art.texture);
                        finish[5][2]=f32::from(Finish::GripArt.read(custom_colours,male).1);
                    }
                    finish[5][1] = f32::from(Finish::BoltHead.read(custom_colours,male).1);
                    finish[5][0] = f32::from(Finish::GripStyle.read(custom_colours, male).1);
                    finish[6] = Finish::Rails.shader(custom_colours, male);
                    if finish[6][3] == 0. {
                        finish[6][..3].copy_from_slice(&surface.natural_ply);
                    }
                    finish[7..9].copy_from_slice(&surface.rails);
                    finish[9] = Finish::Bolts.shader(custom_colours, male);
                },
                _ => {}
            }
            if let Some(print) = entry.print
                && !entry.effect.contains("hair") && entry.effect != "cacstamp_skin"
                && let Some(art) = self.scene.texture(print.texture)
            {
                underwear = Some(&art.texture);
                finish[5] = [0., 0., 1., print.kind];
                finish[0] = print.center;
                finish[1] = print.scale;
            }
            if self.scene.components[indices.component_index].name=="Pants" && recipe_model.asset_id!=crate::underwear::MODEL
                && entry.effect != "cacstamp_skin" {
                finish[5][3] = 5.;
                if finish[13][3] == 1. {
                    let [left, right] = crate::pants_fit::cuffs(custom_colours, male, recipe_model.asset_id);
                    finish[6] = [f32::from(left), f32::from(right), 0., 0.];
                }
            }
            if entry.effect == "cacstamp_skin" && self.scene.components[indices.component_index].name == "OuterTorso"
                && self.scene.components[indices.component_index].models.len() > 1 {
                finish[14][2] = if self.scene.components[indices.component_index].models.iter()
                    .any(|m| crate::beta_wardrobe::imported(m.asset_id, 23)) { 23. } else { 22. };
                // Measure the front opening on the cloth, never the backing skin itself.
                finish[6] = [0.12; 4];
                for cloth in self.entries.iter().filter(|e| e.effect != "cacstamp_skin"
                    && palette.skinning().parts[e.part].component_index == indices.component_index)
                {
                    for (width, edge) in finish[6].iter_mut().zip(cloth.opening) {
                        *width = width.min(edge);
                    }
                }
            }
            // The arm backing can be a separate layer or part of the bare torso.
            // Only a rolled long sleeve is guaranteed to cover the upper arm.
            if matches!(finish[13][3], 7. | 8.) && self.scene.components[indices.component_index].name == "OuterTorso" {
                finish[14][..2].copy_from_slice(&[Finish::LeftSleeve, Finish::RightSleeve]
                    .map(|f| f.shader(custom_colours, male)[3]));
            }
            if matches!(finish[13][3],1. | 2. | 7. | 17. | 19.) || finish[14][3] == 1. && finish[14][0] == 1. && matches!(finish[13][3], 3. | 18.) {
                finish[..5].copy_from_slice(&self.rim);
                finish[9][3] = self.scene.waist_size;
            }
            // Shared bind-space proportions for skin, facial features, hair and fittings.
            // Three 7-bit slider readings occupy one exactly representable float.
            let part = self.scene.components[indices.component_index].name.as_str();
            let style = f32::from(Finish::Complexion.read(custom_colours, male).1);
            if matches!(part, "Rostral" | "Beard" | "Hair" | "Hat" | "Glasses" | "Piercings") {
                let (shape, _) = Finish::HeadShape.read(custom_colours, male);
                let [x,y,z] = shape.map(|v| (100. * v).round());
                let packed = if [x,y,z] == [50.; 3] { 0. } else { 1. + x + y*128. + z*16384. };
                if part == "Rostral" {
                    finish[13][2] = packed;
                    finish[12][0] = style;
                } else if packed > 0. {
                    finish[11] = [packed, 0., -42., 0.];
                }
            } else if entry.effect == "cacstamp_skin" {
                finish[12][0] = style;
            }
            // PC port: Edit Griptape's colour goes on the deck drawn, whichever of the installed
            // deck's parts that is (`assemble_parts` wears another in the game).
            grip = entry
                .grip
                .zip(custom_colours.iter().find(|c| c.key == GRIP_COLOUR_KEY))
                .map(|(surface, colour)| (surface.gain(colour.base_rgb_bits.map(f32::from_bits)), surface.rectangle));
            if let (Some(surface), Some(tint)) = (entry.grip, diagnostic_grip_tint()) {
                grip = Some((surface.gain(tint), surface.rectangle));
            }
            // The chosen LOD material vector is the same ordered material map
            // consumed by RebindToMaterials. Each instance maps one RModel mesh.
            if let Some(material) = lod
                .material_instances
                .get(mesh)
                .and_then(|m| m.materials.first())
            {
                // PC port: the griptape's colour, bound to its deck, is no colour of the part's.
                // The two cuts share one saved hair tint. The alternate
                // mesh has a different model and material ID.
                let hair_tint = matches!(finish[13][3], 13. | 14.)
                    .then(|| custom_colours.iter().find(|c| c.key == 1)).flatten();
                let lining = (finish[5][3] == 6.).then(|| self.scene.customizations.as_ref()
                    .and_then(|custom| custom.colours.iter().find(|c| c.key == crate::hoodie::LINING_COLOUR))).flatten();
                if let Some(colour) = lining.or(hair_tint).or_else(|| custom_colours.iter().find(|c| {
                    c.key != GRIP_COLOUR_KEY && !crate::beta_piercings::is_marker(c) && !crate::pants_fit::is_marker(c) && !crate::belts::is_marker(c)
                        && c.model_id == colour_owner.asset_id && c.material_id == material.asset_id
                })) {
                    for axis in 0..3 {
                        colours[0][axis] = f32::from_bits(colour.base_rgb_bits[axis]);
                        colours[1][axis] = f32::from_bits(colour.highlight_rgb_bits[axis]);
                    }
                }
            }
        }
        let mut tattoos = [[8.; 4]; 2];
        if let Some(custom) = &self.scene.customizations {
            for &[part, index] in &custom.embedded {
                let slot = match part {
                    0 => Some((0, 0)),
                    1 => Some((0, 1)),
                    2 => Some((0, 2)),
                    3 => Some((0, 3)),
                    4 => Some((1, 1)),
                    5 => Some((1, 0)),
                    _ => None,
                };
                if let Some((row, lane)) = slot {
                    tattoos[row][lane] = f32::from(index.min(8));
                }
            }
        }
        // The entity enables cloth as a whole, but only successfully
        // initialized effects publish a mesh. A second cut (e.g. loose
        // hair) may have no solver, or no stepped frame after leaving CAS.
        // Select the geometry, palette and shader branch together.
        // Use CPU positions with the garment's own stamp textures.
        let extra = entry.effect == "cacstamp_cloth" && lod.ropa_bindings.iter().any(|b|
            b.model_index == entry.render_model && crate::skater_ropa_runtime::extra_top(recipe_model.asset_id, b.model_id));
        let ropa = entry.effect.ends_with("_ropa") || extra;
        // Ropa publishes hips-relative positions. The adjusted shirt
        // hem and sleeve tools need the authored bind-space vertices and
        // joint palette for both shadow and colour, just as in the editor.
        let tailored = self.scene.components[indices.component_index].name == "OuterTorso"
            && ropa
            && (finish[5][3] == 7. || finish[14][3] == 1.);
        let cpu = if ropa && !tailored && self.cloth_live() {
            self.cloth.view(part, mesh)
        } else {
            None
        };
        let ropa_vertex_params_x = if extra && cpu.is_none() { None } else if ropa {
            let value = self.ropa.vertex_x().map_err(|e| E::Ropa(e.to_string()))?;
            Some(if cpu.is_none() && value == 0.0 { 1.0 } else { value })
        } else {
            None
        };
        let ce = self.scene.textures[entry.texture].ce_maps.as_deref();
        Ok(CharacterMaterialView {
            ce_motion: self.scene.textures[entry.texture].ce_motion,
            ce_surface: ce.is_some(),
            bone_names: &model.bone_names,
            inverse_bind_pose: &model.inverse_bind_pose,
            cpu_rows:cpu.map(|(_,rows)|rows),
            colours,
            tattoos,
            grip,
            grip_bounds: entry.grip.map_or([0.; 4], |surface| surface.rectangle),
            finish,
            normal: ce.map(|maps| &maps[0]).or_else(|| entry.cas_textures[0].map(|i| &self.scene.textures[i].texture)),
            decal: entry.cas_textures[1].map(|i| &self.scene.textures[i].texture),
            decal2: ce.map(|maps| &maps[1]).or_else(|| entry.cas_textures[2].map(|i| &self.scene.textures[i].texture)),
            rest_positions: &lod.arena.meshes[entry.mesh_index].geometry.positions,
            geometry: cpu.map_or(&lod.arena.meshes[entry.mesh_index],|(geometry,_)|geometry),
            texture: &self.scene.textures[entry.texture].texture,
            alpha: ce.map(|maps| &maps[1]).or(underwear).or_else(|| entry.alpha.map(|index| &self.scene.textures[index].texture)),
            effect: &entry.effect,
            material_key: entry.material_key,
            ropa_vertex_params_x,
        })
    }
    /// PC port: Edit Skater's change of colours alone (a colour row's, the colour picker's): the
    /// customization colours the meshes take from here on, the scene and its GPU objects kept.
    pub(crate) fn set_gauge_centers(&mut self, anchors: [[f32; 3]; crate::beta_piercings::ExpandedPlacement::ANCHOR_COUNT]) {
        for ear in crate::beta_piercings::GaugeEar::BOTH {
            if let Some(center) = &mut self.gauge_centers[ear as usize] {
                *center = anchors[ear.placement().anchor_index(false)];
            }
        }
    }

    pub(crate) fn set_colours(&mut self, colours: Vec<skate2_formats::recipe::customizations::Colour>) {
        self.colours = Some(colours);
    }
    pub fn animation(&self, source: &crate::texture::NativeTexture) -> Option<&crate::custom_graphics::Animation> {
        self.scene.textures.iter().find(|asset| std::ptr::eq(&asset.texture, source))?.animation.as_ref()
    }

    pub fn meshes(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.entries.iter().map(|e| (e.part, e.mesh))
    }
    pub(crate) fn update_cloth(&mut self,palette:&CharacterPalette,hips:[f32;16],inverse:[f32;16],
        world:[f32;16],clock:crate::skater_ropa_runtime::ClothClock,wipeout:u32)->Result<(),CharacterMaterialError>{
        if self.ropa.cloth_disabled()==Some(false)&&!self.ropa.has_no_live_effects()&&!self.cloth.is_empty(){
            self.cloth.update(palette,hips,inverse,world,clock,wipeout,&self.cvars).map_err(CharacterMaterialError::Ropa)?;
            self.ropa.cloth_initialized();
        }
        Ok(())
    }
    fn cloth_live(&self)->bool{
        self.ropa.cloth_disabled()==Some(false)&&!self.ropa.has_no_live_effects()&&!self.cloth.is_empty()
    }
    /// Whether the presentation's restore has yet to step the cloth to `frame`.
    pub(crate) fn cloth_needs_step(&self,frame:u32)->bool{
        self.cloth_live()&&self.cloth.needs_step(frame)
    }
    /// The step of `update_cloth`, without publishing.
    pub(crate) fn step_cloth(&mut self,palette:&CharacterPalette,hips:[f32;16],inverse:[f32;16],
        clock:crate::skater_ropa_runtime::ClothClock,wipeout:u32)->Result<(),CharacterMaterialError>{
        if self.cloth_live(){
            self.cloth.step(palette,hips,inverse,clock,wipeout,&self.cvars).map_err(CharacterMaterialError::Ropa)?;
        }
        Ok(())
    }
    /// The step of the entity a NIS borrows, by `time`.
    pub(crate) fn step_borrowed_cloth(
        &mut self,
        palette: &CharacterPalette,
        hips: [f32; 16],
        inverse: [f32; 16],
        time: crate::skater_ropa_runtime::ClothTime,
    ) -> Result<(), CharacterMaterialError> {
        if self.cloth_live() {
            self.cloth
                .step_borrowed(palette, hips, inverse, time, &self.cvars)
                .map_err(CharacterMaterialError::Ropa)?;
        }
        Ok(())
    }
    /// The step of a skater a replay-controlled scene restores, by the replay's `clock`;
    /// `wipeout` is the restored frame's `mFramesInWipeOut`.
    pub(crate) fn step_restored_cloth(
        &mut self,
        palette: &CharacterPalette,
        hips: [f32; 16],
        inverse: [f32; 16],
        clock: crate::skater_ropa_runtime::ClothClock,
        wipeout: u32,
    ) -> Result<(), CharacterMaterialError> {
        if self.cloth_live() {
            self.cloth
                .step_restored(palette, hips, inverse, clock, wipeout, &self.cvars)
                .map_err(CharacterMaterialError::Ropa)?;
        }
        Ok(())
    }
    /// Publishes the cloth `fraction` of the way from the step before the last to the last.
    pub(crate) fn publish_cloth(&mut self,palette:&CharacterPalette,world:[f32;16],fraction:f32)
        ->Result<(),CharacterMaterialError>{
        if self.cloth_live(){
            self.cloth.publish(palette,world,fraction).map_err(CharacterMaterialError::Ropa)?;
            self.ropa.cloth_initialized();
        }
        Ok(())
    }
    /// Actual retained constructor decision; absent until the header is consumed.
    #[must_use]
    pub fn cloth_disabled(&self) -> Option<bool> {
        self.ropa.cloth_disabled()
    }
}
/// `SKATE2_DIAGNOSTIC_GRIP_TINT=<red>,<green>,<blue>`: every deck's griptape wears that tint (a
/// colour on screen, squared, as Edit Griptape's picker stores one), whatever its skater's own.
fn diagnostic_grip_tint() -> Option<[f32; 3]> {
    static TINT: std::sync::OnceLock<Option<[f32; 3]>> = std::sync::OnceLock::new();
    *TINT.get_or_init(|| {
        let text = std::env::var("SKATE2_DIAGNOSTIC_GRIP_TINT").ok()?;
        let mut lanes = text.split(',').map(|lane| lane.trim().parse::<f32>().ok());
        Some([lanes.next()??, lanes.next()??, lanes.next()??])
    })
}

pub(crate) fn diffuse_guid(
    material: &crate::presentation::PresentationMaterial,
) -> Result<u64, CharacterMaterialError> {
    raster_guid(
        material,
        "diffuse",
        "diffuse channel",
        "raster diffuse binding",
    )
}
/// The last channel named `name` from index 2 (scope writes are ordered, so
/// the final binding wins), which must be a sampled raster.
fn raster_guid(
    material: &crate::presentation::PresentationMaterial,
    name: &str,
    missing: &'static str,
    not_raster: &'static str,
) -> Result<u64, CharacterMaterialError> {
    use CharacterMaterialError as E;
    let channel = material
        .channels
        .iter()
        .skip(2)
        .rfind(|c| c.shader_input == name)
        .ok_or(E::Missing(missing))?;
    match &channel.value {
        PresentationMaterialValue::Raster { guid, .. } if channel.flags & 2 == 0 => Ok(*guid),
        _ => Err(E::Missing(not_raster)),
    }
}
fn validate_material_name(name: &str) -> Result<(), CharacterMaterialError> {
    let (class, variant) = name
        .split_once('.')
        .ok_or(CharacterMaterialError::MaterialMetadata)?;
    // Native asserts suffix strlen>1. Checked selected host admission stays
    // within both native scratch buffers and refuses embedded C terminators.
    if name.as_bytes().contains(&0) || class.len() > 246 || !(2..=255).contains(&variant.len()) {
        return Err(CharacterMaterialError::MaterialMetadata);
    }
    Ok(())
}


// Resample the bare arms once per admitted costume. Map palette entries by
// name, never by slot number across meshes. Eight overlapping 3 cm bins on
// each side retain the original elbow transition when fabric moves up it.
#[derive(Default)]
struct ArmSamples {
    sums: [[f32; 8]; 2],
    counts: [[f32; 8]; 2],
}

impl ArmSamples {
    fn add(&mut self, mesh: &skate2_formats::render::NativeMeshGeometry, palette: &[u16], bones: &[String]) {
        use skate2_formats::render::{NativeVertexAttributeValues::UnsignedByte4, VertexSemantic};
        let bytes = |semantic| mesh.attributes.iter().find_map(|a| match &a.values {
            UnsignedByte4(v) if a.semantic == semantic => Some(v),
            _ => None,
        });
        let (Some(indices), Some(weights)) = (bytes(VertexSemantic::BlendIndices(0)), bytes(VertexSemantic::BlendWeight(0))) else { return };
        for ((&[x,y,z], ids), w) in mesh.positions.iter().zip(indices).zip(weights) {
            let side = usize::from(x < 0.);
            let name = if side == 0 { "Left" } else { "Right" };
            let d = (2.*x.abs()-0.373)*0.64 - (2.*y-0.393)*0.69 + (2.*z-0.003)*0.34;
            if x.abs() < 0.13 || d.abs() > 0.15 { continue; }
            let mut arm = 0.;
            let mut forearm = 0.;
            for (i, id) in ids.iter().enumerate() {
                let Some(bone) = palette.get(usize::from(*id)).and_then(|&v| bones.get(usize::from(v)))
                    .and_then(|b| b.strip_prefix(name)) else { continue };
                let weight = if i == 3 { 255.-w[..3].iter().map(|&v| f32::from(v)).sum::<f32>() } else { f32::from(w[i]) };
                if bone.starts_with("ForeArm") { forearm += weight.max(0.); }
                else if bone.starts_with("Arm") { arm += weight.max(0.); }
            }
            if arm + forearm < 128. { continue; }
            for bin in 0..8 {
                let proximity = (1.-((d+0.105)-bin as f32*0.03).abs()/0.045).max(0.);
                self.sums[side][bin] += proximity*forearm/(arm+forearm);
                self.counts[side][bin] += proximity;
            }
        }
    }

    fn profile(&self) -> [[f32;4];4] {
        std::array::from_fn(|row| std::array::from_fn(|lane| {
            let (side,i) = (row/2, (row%2)*4+lane);
            let count = self.counts[side][i];
            if count < 0.5 { 0. } else { 1. + self.sums[side][i]/count }
        }))
    }
}

// The male torso ends on a sloped open ring. Intersect its lower
// edges with vertical half-planes in morphed bind space. Two samples
// (radius, height) fit in each of the five unused garment rows.
// Six heights by six rays. Skip the material role and accessory rows.
fn pack_upper_body(finish: &mut [[f32; 4]; 15], samples: &[f32; 36]) {
    for (i, row) in samples.chunks_exact(4).enumerate() {
        finish[i + usize::from(i >= 5)].copy_from_slice(row);
    }
}

fn sample_upper_body(mesh: &skate2_formats::render::NativeMeshGeometry, samples: &mut [f32; 36]) {
    // Slice the actual triangles so a sparse collar still has a surface.
    let rays: [(f32, f32); 6] =
        std::array::from_fn(|i| (i as f32 * std::f32::consts::PI / 5.).sin_cos());
    for draw in &mesh.draws {
        let start = draw.start_index as usize;
        let Some(indices) = mesh.indices.get(start..start.saturating_add(draw.index_count as usize)) else { continue };
        for tri in indices.chunks_exact(3) {
            let vertex = |i: usize| {
                let index = i64::from(tri[i]) + i64::from(draw.base_vertex_index);
                mesh.positions.get(index as usize).map(|&[x,y,z]| [2.*x, 2.*y+0.8, 2.*z])
            };
            let (Some(a), Some(b), Some(c)) = (vertex(0), vertex(1), vertex(2)) else { continue };
            if [a,b,c].iter().all(|v| v[0].abs() > 0.204 || v[1] < 1.17) { continue; }
            for (row, h) in [1.17, 1.265, 1.36, 1.412, 1.464, 1.516].into_iter().enumerate() {
                let mut line = [[0.; 2]; 2];
                let mut n = 0;
                for (p, q) in [(a,b),(b,c),(c,a)] {
                    if (p[1] >= h) == (q[1] >= h) { continue; }
                    let t = (h-p[1])/(q[1]-p[1]);
                    line[n] = [p[0]+t*(q[0]-p[0]), p[2]+t*(q[2]-p[2])-0.011];
                    n += 1;
                }
                if n != 2 { continue; }
                for (i, &(x,z)) in rays.iter().enumerate() {
                    for dx in [x, -x] {
                        let [p,q] = line;
                        let u = p[0]*z-p[1]*dx;
                        let v = q[0]*z-q[1]*dx;
                        if (u-v).abs() < 1e-7 { continue; }
                        let t = u/(u-v);
                        if !(-0.0001..=1.0001).contains(&t) { continue; }
                        let r = dx*(p[0]+t*(q[0]-p[0])) + z*(p[1]+t*(q[1]-p[1]));
                        let sample = &mut samples[row*6+i];
                        // Where a ray passes along the shoulder, use the collar
                        // intersection and avoid pulling the chain to the upper arm.
                        let limit = if matches!(i, 2 | 3) && row >= 4 { 0.144 } else { 0.225 };
                        if (0.018..limit).contains(&r) { *sample = sample.max(r); }
                    }
                }
            }
        }
    }
}

fn torso_rim(mesh: &skate2_formats::render::NativeMeshGeometry) -> Option<[[f32; 4]; 5]> {
    let mut samples = [[0., f32::INFINITY]; 10];
    let rays: [(f32, f32); 10] =
        std::array::from_fn(|i| (i as f32 * std::f32::consts::PI / 9.).sin_cos());
    for draw in &mesh.draws {
        let start = draw.start_index as usize;
        let end = start.checked_add(draw.index_count as usize)?;
        for tri in mesh.indices.get(start..end)?.chunks_exact(3) {
            let point = |i: usize| {
                let index = usize::try_from(i64::from(tri[i]) + i64::from(draw.base_vertex_index)).ok()?;
                let &[x, y, z] = mesh.positions.get(index)?;
                Some([x * 2., y * 2. + 0.8, z * 2. - 0.011])
            };
            let face = [point(0)?, point(1)?, point(2)?];
            if face.iter().all(|p| p[1] > 1.08 || p[0].abs() > 0.21) { continue; }
            for i in 0..3 {
                let a = face[i];
                let b = face[(i + 1) % 3];
                for (sample, &(x, z)) in samples.iter_mut().zip(&rays) {
                    let da = a[0] * z - a[2] * x;
                    let db = b[0] * z - b[2] * x;
                    if (da - db).abs() < 1e-7 { continue; }
                    let t = da / (da - db);
                    if !(-0.0001..=1.0001).contains(&t) { continue; }
                    let at = |k: usize| a[k] + (b[k] - a[k]) * t;
                    let radius = x * at(0) + z * at(2);
                    if (0.065..0.21).contains(&radius) && (0.98..1.08).contains(&at(1)) && at(1) < sample[1] {
                        *sample = [radius, at(1)];
                    }
                }
            }
        }
    }
    if samples.iter().any(|p| !p[1].is_finite()) { return None; }
    Some(std::array::from_fn(|row| [samples[2*row][0], samples[2*row][1],
        samples[2*row+1][0], samples[2*row+1][1]]))
}
