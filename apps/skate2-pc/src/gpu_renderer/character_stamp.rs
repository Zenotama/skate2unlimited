//! livingworld_stamp final programs, rather than the older embedded UPDB text.
//! Source binding: cPresPedestrian::BindConstants8280b5d0. See pedestrian
//! rendering evidence2026-09-30 for final-program differences and limitations.
use super::*;

pub(crate) struct Inputs {
    pub material: [[f32; 4]; 7],
    pub irradiance: [[f32; 4]; 9],
    pub attributes: [[f32; 4]; 3],
    pub light: [f32; 4],
    pub csm: [[f32; 4]; 4],
    pub camera: [f32; 3],
    pub material_lod: f32,
}
impl Inputs {
    fn bytes(&self) -> [u8; 202 * 16] {
        self.bytes_custom([[0.; 4]; 22])
    }
    fn bytes_custom(&self, custom: [[f32; 4]; 22]) -> [u8; 202 * 16] {
        self.bytes_with_injuries(custom, None, [0.; 2])
    }
    fn bytes_with_injuries(&self, custom: [[f32; 4]; 22], injuries: Option<&crate::live_injuries::Rows>, swing: [f32; 2]) -> [u8; 202 * 16] {
        let camera = [self.camera[0], self.camera[1], self.camera[2], self.material_lod];
        // PC weather: overcast keeps the ambient SH and takes the direct key and rim sunlight.
        let mut material = self.material;
        let mut light = self.light;
        let cloud = crate::weather::cloud_cover();
        if cloud > 0. {
            for index in [1, 2, 3, 6] {
                for value in &mut material[index][..3] {
                    *value *= 1. - cloud;
                }
            }
            light[3] = cloud;
        }
        // Hardware scale, cuffs and artwork already use custom[21]. Keep
        // peer cloth motion independent even when several effects coexist.
        let drape = [swing[0], swing[1], 0., 0.];
        let lanes = material
            .iter()
            .chain(&self.irradiance)
            .chain(&self.attributes)
            .chain(std::iter::once(&light))
            .chain(&self.csm)
            .chain(std::iter::once(&camera))
            .chain(custom.iter())
            .chain(std::iter::once(&drape))
            .chain(injuries.into_iter().flatten())
            .flatten();
        let mut data = [0; 202 * 16];
        for (bytes, value) in data.chunks_exact_mut(4).zip(lanes) {
            bytes.copy_from_slice(&value.to_ne_bytes());
        }
        data
    }
}
pub(in crate::gpu_renderer) struct Binding {
    exposure: ExposureOverride,
    pub(in crate::gpu_renderer) group: wgpu::BindGroup,
    constants: wgpu::Buffer,
    pub(in crate::gpu_renderer) fitted_shadow: Option<wgpu::BindGroup>,
    pub(in crate::gpu_renderer) cas: bool,
}
impl Binding {
    pub(super) fn apply_display_exposure(&self, uploads: &super::super::frame_uploads::FrameUploads, enabled: bool) {
        // Stamp.material[7], sh[9], attributes[2].z.
        self.exposure.apply(uploads, &self.constants, (7 + 9 + 2) * 16 + 8, enabled);
    }
}
#[path = "skin_atlas.rs"]
mod skin_atlas;

pub(super) struct Pipelines {
    skin_atlas: std::sync::OnceLock<wgpu::TextureView>,
    layout: wgpu::BindGroupLayout,
    normal_sampler: wgpu::Sampler,
    surface_sampler: wgpu::Sampler,
    shadow_sampler: wgpu::Sampler,
    world_sampler: wgpu::Sampler,
    default: wgpu::RenderPipeline,
    ghost: [wgpu::RenderPipeline; 2],
    plain: wgpu::RenderPipeline,
    plain_ghost: [wgpu::RenderPipeline; 2],
    character: wgpu::RenderPipeline,
    character_ghost: [wgpu::RenderPipeline; 2],
    hair: [wgpu::RenderPipeline; 3],
    hair_ropa: [wgpu::RenderPipeline; 3],
    cas: wgpu::RenderPipeline,
    cas_ghost: [wgpu::RenderPipeline; 2],
    cas_hair: [wgpu::RenderPipeline; 3],
    /// livingworld_stamp's `crowd` technique (programs 0 and 4), which
    /// `CrowdImposterTarget::RenderPresEntity` 0x827e9298 selects for the imposter atlas.
    crowd: wgpu::RenderPipeline,
}
pub(super) const VERTEX_ATTRIBUTES: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
    0=>Float32x3,1=>Float32x2,2=>Uint8x4,3=>Uint8x4,4=>Float32x3,5=>Float32x3];
pub(super) fn vectors(
    geometry: &NativeMeshGeometry,
) -> Result<(&[[f32; 3]], &[[f32; 3]]), CharacterGpuError> {
    let vector = |semantic| {
        let value = attribute(geometry, semantic)?;
        match &value.values {
            NativeVertexAttributeValues::Float3(values) => Ok(values.as_slice()),
            _ => Err(CharacterGpuError::UnsupportedAttributeFormat(
                semantic,
                value.original_format,
            )),
        }
    };
    Ok((
        vector(VertexSemantic::Tangent(0))?,
        vector(VertexSemantic::Other { usage: 7, index: 0 })?,
    ))
}
impl Pipelines {
    pub(super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        sample_count: u32,
        objects: &wgpu::BindGroupLayout,
        textures: &wgpu::BindGroupLayout,
        rows: &wgpu::BindGroupLayout,
    ) -> Self {
        let uniform = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let texture = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let sampler = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("livingworld_stamp constants, normal and actual shadow maps"),
            entries: &[
                uniform(0),
                texture(1),
                sampler(2),
                texture(3),
                texture(4),
                sampler(5),
                uniform(6),
                sampler(7),
                texture(8),
                sampler(9),
                texture(10),
                texture(11),
                uniform(12),
                crate::gpu_renderer::cloud_volume::Volume::layout(13),
                sampler(14),
                crate::gpu_renderer::lamp_shadows::layout(15),
                texture(16),
                texture(17),
            ],
        });
        // No sampler declarations in the manifest: original pass reset is wrap,
        // linear min/mag, point mip. Shadows use their original clamp sampler.
        let normal_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let world_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        // defaultcharacter/defaulthair manifests override both diffuse and
        // normal to ANISOTROPIC4 with LINEAR mip; alpha keeps pass defaults.
        let surface_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: skate2_core::ui::graphics::active().anisotropy(),
            ..Default::default()
        });
        let border = device
            .features()
            .contains(wgpu::Features::ADDRESS_MODE_CLAMP_TO_BORDER);
        let address = if border {
            wgpu::AddressMode::ClampToBorder
        } else {
            wgpu::AddressMode::ClampToEdge
        };
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: address,
            address_mode_v: address,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            border_color: border.then_some(wgpu::SamplerBorderColor::TransparentBlack),
            ..Default::default()
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("character, hair, CAS and livingworld_stamp GPU programs"),
            source: wgpu::ShaderSource::Wgsl(
                // SKATE2_CHARACTER_LIGHT_VIEW (diagnostic): the CAS and defaultcharacter programs show
                // 1 = (self shadow, world shadow, N.L); CAS 2 = the key light, 3 = ambient plus rim;
                // defaultcharacter 4 = (inside the world map, its uncovered channel, height test),
                // 5 = (world map u, v, height).
                format!("{}{SKINNING}{GARMENT_FIT}{SHADER}{}{}", crate::gpu_renderer::colour::configure(crate::gpu_renderer::colour::SAMPLE), surface::SHADER, cas::SHADER.replace(
                    "const CHARACTER_LIGHT_VIEW:u32=0u;",
                    &format!("const CHARACTER_LIGHT_VIEW:u32={}u;", std::env::var("SKATE2_CHARACTER_LIGHT_VIEW")
                        .ok().and_then(|view| view.parse::<u32>().ok()).unwrap_or(0)),
                )).into(),
            ),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("livingworld_stamp"),
            bind_group_layouts: &[Some(objects), Some(textures), Some(rows), Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |pass| {
            character_pipeline(
                device,
                &shader,
                &pipeline_layout,
                format,
                sample_count,
                pass,
            )
        };
        Self {
            skin_atlas: std::sync::OnceLock::new(),
            crowd: pipeline(CharacterPass {
                label: "livingworld_stamp crowd",
                vertex: "vs_stamp",
                fragment: "fs_stamp_crowd",
                cull: CullMode::None,
                ..DEFAULT_PASS
            }),
            default: pipeline(CharacterPass {
                label: "livingworld_stamp default",
                vertex: "vs_stamp",
                fragment: "fs_stamp",
                cull: CullMode::None,
                ..DEFAULT_PASS
            }),
            plain: pipeline(CharacterPass {
                label: "defaultlivingworld final",
                vertex: "vs_plain",
                fragment: "fs_plain",
                ..DEFAULT_PASS
            }),
            plain_ghost: [
                pipeline(CharacterPass {
                    vertex: "vs_plain",
                    fragment: "fs_plain",
                    ..GHOST_DEPTH
                }),
                pipeline(CharacterPass {
                    vertex: "vs_plain",
                    fragment: "fs_plain_ghost",
                    ..GHOST_BLEND
                }),
            ],
            ghost: [
                pipeline(CharacterPass {
                    vertex: "vs_stamp",
                    fragment: "fs_stamp",
                    ..GHOST_DEPTH
                }),
                pipeline(CharacterPass {
                    vertex: "vs_stamp",
                    fragment: "fs_stamp_ghost",
                    ..GHOST_BLEND
                }),
            ],
            character: pipeline(CharacterPass {
                vertex: "vs_stamp",
                fragment: "fs_surface",
                ..DEFAULT_PASS
            }),
            character_ghost: [
                pipeline(CharacterPass {
                    vertex: "vs_stamp",
                    fragment: "fs_surface",
                    ..GHOST_DEPTH
                }),
                pipeline(CharacterPass {
                    vertex: "vs_stamp",
                    fragment: "fs_surface_ghost",
                    ..GHOST_BLEND
                }),
            ],
            hair: HAIR_PASSES.map(|pass| {
                pipeline(CharacterPass {
                    vertex: "vs_surface_hair",
                    fragment: "fs_surface_hair",
                    ..pass
                })
            }),
            hair_ropa: HAIR_PASSES.map(|pass| {
                pipeline(CharacterPass {
                    label: "defaulthair_ropa final",
                    vertex: "vs_surface_hair",
                    fragment: "fs_surface_hair_ropa",
                    ..pass
                })
            }),
            cas: pipeline(CharacterPass {
                vertex: "vs_cas",
                fragment: "fs_cas",
                ..DEFAULT_PASS
            }),
            cas_ghost: [
                pipeline(CharacterPass {
                    vertex: "vs_cas",
                    fragment: "fs_cas",
                    ..GHOST_DEPTH
                }),
                pipeline(CharacterPass {
                    vertex: "vs_cas",
                    fragment: "fs_cas_ghost",
                    ..GHOST_BLEND
                }),
            ],
            cas_hair: HAIR_PASSES.map(|pass| {
                pipeline(CharacterPass {
                    vertex: "vs_cas",
                    fragment: "fs_cas",
                    ..pass
                })
            }),
            layout,
            normal_sampler,
            surface_sampler,
            shadow_sampler,
            world_sampler,
        }
    }
    pub(super) fn crowd_technique(&self) -> &[wgpu::RenderPipeline] {
        std::slice::from_ref(&self.crowd)
    }
    pub(super) fn technique(&self, ghosted: bool) -> &[wgpu::RenderPipeline] {
        if ghosted {
            &self.ghost
        } else {
            std::slice::from_ref(&self.default)
        }
    }
    pub(super) fn cas_technique(
        &self,
        family: CharacterShaderFamily,
        ghosted: bool,
    ) -> &[wgpu::RenderPipeline] {
        if family == CharacterShaderFamily::Hair {
            &self.cas_hair
        } else if ghosted {
            &self.cas_ghost
        } else {
            std::slice::from_ref(&self.cas)
        }
    }
    pub(super) fn surface_technique(
        &self,
        family: CharacterShaderFamily,
        ghosted: bool,
    ) -> &[wgpu::RenderPipeline] {
        match family {
            CharacterShaderFamily::LivingWorld if ghosted => &self.plain_ghost,
            CharacterShaderFamily::LivingWorld => std::slice::from_ref(&self.plain),
            CharacterShaderFamily::Hair => &self.hair,
            CharacterShaderFamily::HairRopa => &self.hair_ropa,
            CharacterShaderFamily::Character | CharacterShaderFamily::Ropa if ghosted => &self.character_ghost,
            CharacterShaderFamily::Character | CharacterShaderFamily::Ropa => std::slice::from_ref(&self.character),
            _ => self.technique(ghosted),
        }
    }
}
impl GpuRenderer {
    pub(crate) fn bind_living_world_lighting(
        &self,
        object: &mut GpuObject,
        diffuse: &GpuTexture,
        inputs: &Inputs,
    ) -> RenderResult<()> {
        if object
            .character
            .as_ref()
            .is_none_or(|c| c.family != CharacterShaderFamily::LivingWorld)
        {
            return Err("livingworld binding on other effect".into());
        }
        // Plain entrypoints never sample the normal/alpha slots. Reuse the
        // resident diffuse solely to satisfy the shared bind-group layout.
        self.bind_character_lighting(object, diffuse, None, inputs)
    }
    pub(crate) fn bind_character_stamp(
        &self,
        object: &mut GpuObject,
        normal: &GpuTexture,
        inputs: &Inputs,
    ) -> RenderResult<()> {
        if object
            .character
            .as_ref()
            .is_none_or(|c| c.family != CharacterShaderFamily::LivingWorldStamp)
        {
            return Err("stamp binding on other effect".into());
        }
        self.bind_character_lighting(object, normal, None, inputs)
    }
    pub(super) fn bind_character_lighting(
        &self,
        object: &mut GpuObject,
        normal: &GpuTexture,
        alpha: Option<&GpuTexture>,
        inputs: &Inputs,
    ) -> RenderResult<()> {
        self.bind_character_lighting_custom(object, normal, alpha, None, None, inputs, None, None)
    }
    pub(super) fn bind_character_lighting_custom(
        &self,
        object: &mut GpuObject,
        normal: &GpuTexture,
        alpha: Option<&GpuTexture>,
        decal: Option<&GpuTexture>,
        decal2: Option<&GpuTexture>,
        inputs: &Inputs,
        custom: Option<[[f32; 4]; 22]>,
        reference: Option<&GpuTexture>,
    ) -> RenderResult<()> {
        if normal.cube {
            return Err("livingworld_stamp normal must be 2D".into());
        }
        let character = object
            .character
            .as_mut()
            .ok_or(CharacterGpuError::NotCharacterObject)?;
        if alpha.is_some_and(|t| t.cube) {
            return Err("character alpha must be 2D".into());
        }
        let constants = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("character original constants"),
                contents: &inputs.bytes_custom(custom.unwrap_or([[0.; 4]; 22])),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            });
        let pipelines = &self.character_pipelines.stamp;
        let normal_sampler = if custom.map(|c| c[4][0] != 4.).unwrap_or(matches!(
            character.family,
            CharacterShaderFamily::Character | CharacterShaderFamily::Hair | CharacterShaderFamily::HairRopa
        )) {
            &pipelines.surface_sampler
        } else {
            &pipelines.normal_sampler
        };
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("livingworld_stamp original bindings"),
            layout: &pipelines.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: constants.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&normal.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(normal_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(self.shadows.atlas()),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(self.shadows.world_map()),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&pipelines.shadow_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: self.shadows.world_rows().as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: wgpu::BindingResource::Sampler(&pipelines.world_sampler),
                },
                // Non-hair entrypoints never sample binding8. Reuse an actual
                // resident texture to satisfy the shared layout, no new raster.
                wgpu::BindGroupEntry {
                    binding: 8,
                    resource: wgpu::BindingResource::TextureView(&alpha.unwrap_or(normal).view),
                },
                wgpu::BindGroupEntry {
                    binding: 9,
                    resource: wgpu::BindingResource::Sampler(&pipelines.normal_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 10,
                    resource: wgpu::BindingResource::TextureView(&decal.unwrap_or(normal).view),
                },
                wgpu::BindGroupEntry {
                    binding: 11,
                    resource: wgpu::BindingResource::TextureView(&decal2.unwrap_or(normal).view),
                },
                wgpu::BindGroupEntry {
                    binding: 12,
                    resource: self.camera.as_entire_binding(),
                },
                self.clouds.texture(13),
                self.clouds.sampler(14),
                crate::gpu_renderer::lamp_shadows::binding(15, &self.shadows.street.depth),
                wgpu::BindGroupEntry {
                    binding: 17,
                    resource: wgpu::BindingResource::TextureView(&reference.unwrap_or(normal).view),
                },
                wgpu::BindGroupEntry {
                    binding: 16,
                    resource: wgpu::BindingResource::TextureView(
                        if custom.is_some_and(|c| matches!(c[4][0], 1. | 2.)) {
                            pipelines.skin_atlas.get_or_init(|| skin_atlas::bake(&self.device, &self.queue))
                        } else { &normal.view }
                    ),
                },
            ],
        });
        character.stamp = Some(Binding {
            exposure: ExposureOverride::new(inputs.attributes[2][2]),
            group,
            fitted_shadow: Some(self.shadows.bind_fit(&self.device, &constants)),
            constants,
            cas: custom.is_some(),
        });
        Ok(())
    }
    pub(crate) fn update_character_stamp(
        &self,
        object: &GpuObject,
        inputs: &Inputs,
    ) -> RenderResult<()> {
        let binding = object
            .character
            .as_ref()
            .and_then(|c| c.stamp.as_ref())
            .ok_or("pedestrian stamp binding absent")?;
        self.character_uploads
            .write(&binding.constants, 0, &inputs.bytes());
        binding.exposure.supplied(inputs.attributes[2][2]);
        Ok(())
    }
    /// PC port: a character surface's constants with its custom rows, which `character_surface`
    /// reads a deck's griptape colour from (`update_character_stamp` leaves them zero).
    pub(crate) fn update_character_surface_constants(
        &self,
        object: &GpuObject,
        inputs: &Inputs,
        custom: [[f32; 4]; 22],
    ) -> RenderResult<()> {
        let binding = object
            .character
            .as_ref()
            .and_then(|c| c.stamp.as_ref())
            .ok_or("character surface binding absent")?;
        if binding.cas {
            return Err("surface constants on a CAS character".into());
        }
        let mut custom=custom;
        if let Some(c) = object.character.as_ref().filter(|c| c.trouser_motion.is_some() || c.drop_fraction > 0.) {
            let [lt,ls,rt,rs,left,right] = c.trouser_motion.unwrap_or_default();
            // Ear rows are unused by pants. Keep both gauge enables zero.
            custom[17] = [lt,ls,left,0.];
            custom[18] = [rt,rs,right,0.];
            custom[19] = [c.drop_fraction,0.,-707.,0.];
        }
        if custom[20][3]==9. && let Some(c)=&object.character {
            custom[21][..2].copy_from_slice(&c.chain_swing);
        }
        if let Some(c)=&object.character && c.deck_break.broken {
            let p=c.deck_break;
            custom[17]=p.pieces[0];
            custom[18]=p.pieces[1];
            custom[19]=p.angles;
            custom[20]=[p.split,0.,0.,6.];
        }
        if custom[12][3] == 3. && let Some(c) = &object.character {
            custom[20][1] = c.deck_break.wear;
        }
        self.character_uploads
            .write(&binding.constants, 0, &inputs.bytes_with_injuries(custom, object.character.as_ref().and_then(|c| c.injuries.as_deref()),
                object.character.as_ref().map_or([0.;2], |c| c.chain_swing)));
        binding.exposure.supplied(inputs.attributes[2][2]);
        Ok(())
    }
    pub(crate) fn update_character_cas_constants(
        &self,
        object: &GpuObject,
        inputs: &Inputs,
        custom: [[f32; 4]; 22],
    ) -> RenderResult<()> {
        let binding = object
            .character
            .as_ref()
            .and_then(|c| c.stamp.as_ref())
            .ok_or("CAS lighting binding absent")?;
        if !binding.cas {
            return Err("CAS constants on other character".into());
        }
        let mut custom=custom;
        if let Some(c) = object.character.as_ref().filter(|c| c.trouser_motion.is_some() || c.drop_fraction > 0.) {
            let [lt,ls,rt,rs,left,right] = c.trouser_motion.unwrap_or_default();
            // Ear rows are unused by pants. Keep both gauge enables zero.
            custom[17] = [lt,ls,left,0.];
            custom[18] = [rt,rs,right,0.];
            custom[19] = [c.drop_fraction,0.,-707.,0.];
        }
        if custom[20][3]==9. && let Some(c)=&object.character {
            custom[21][..2].copy_from_slice(&c.chain_swing);
        }
        if let Some(c)=&object.character && c.deck_break.broken {
            let p=c.deck_break;
            custom[17]=p.pieces[0];
            custom[18]=p.pieces[1];
            custom[19]=p.angles;
            custom[20]=[p.split,0.,0.,6.];
        }
        if custom[12][3] == 3. && let Some(c) = &object.character {
            custom[20][1] = c.deck_break.wear;
        }
        self.character_uploads
            .write(&binding.constants, 0, &inputs.bytes_with_injuries(custom, object.character.as_ref().and_then(|c| c.injuries.as_deref()),
                object.character.as_ref().map_or([0.;2], |c| c.chain_swing)));
        binding.exposure.supplied(inputs.attributes[2][2]);
        Ok(())
    }
}

pub(in crate::gpu_renderer) const GARMENT_FIT: &str = concat!(include_str!("garment_fit.wgsl"), include_str!("injuries.wgsl"));
const SHADER: &str = concat!(include_str!("injury_surface.wgsl"), include_str!("local_lights.wgsl"),include_str!("cloud_volume.wgsl"),r"
// Mirror the time and local-light fields of Globals in the shared camera buffer.
struct LampFrame {
    @size(64) reserved:vec4<f32>,
    @size(64) view_position:vec4<f32>,
    @size(128) envattributes2:vec4<f32>,
    @size(208) animation_time:vec4<f32>,
    solar:vec4<f32>,
    lamps:array<vec4<f32>,256>,
    light_grid: array<vec4<u32>,576>,
}
@group(3) @binding(12) var<uniform> globals:LampFrame;
@group(3) @binding(13) var cloud_volume:texture_3d<f32>;
@group(3) @binding(14) var cloud_sampler:sampler;
@group(3) @binding(15) var street_depth: texture_depth_2d;
fn street_tile_size()->i32 {return i32(textureDimensions(street_depth).x)/4;}
fn street_fetch(pixel:vec2<i32>)->f32 {return textureLoad(street_depth,pixel,0);}
struct Object { world_to_clip:mat4x4<f32>, color:vec4<f32> }
struct WorldShadow {rows:array<vec4<f32>,3>}
@group(0) @binding(0) var<uniform> object:Object;
@group(1) @binding(0) var diffuse:texture_2d<f32>;
@group(1) @binding(1) var diffuse_sampler:sampler;
@group(2) @binding(0) var<uniform> palette:Palette;
@group(3) @binding(0) var<uniform> stamp:Stamp;
@group(3) @binding(1) var normal_map:texture_2d<f32>;
@group(3) @binding(2) var normal_sampler:sampler;
@group(3) @binding(3) var shadow_csm:texture_2d<f32>;
@group(3) @binding(4) var shadow_world:texture_2d<f32>;
@group(3) @binding(5) var shadow_sampler:sampler;
@group(3) @binding(6) var<uniform> world_shadow:WorldShadow;
@group(3) @binding(7) var world_sampler:sampler;
// Centroid: with MSAA an edge pixel whose centre lies off the triangle keeps its attributes
// inside it, so silhouettes never sample beyond the surface (texture, normal, shadow lookup).
struct Output { @builtin(position) @invariant position:vec4<f32>,@location(0) @interpolate(perspective, centroid) uv:vec4<f32>,
    @location(1) @interpolate(perspective, centroid) tangent:vec3<f32>,@location(2) @interpolate(perspective, centroid) binormal:vec3<f32>,
    @location(3) @interpolate(perspective, centroid) normal:vec3<f32>,@location(4) @interpolate(perspective, centroid) relative:vec3<f32>,
    @location(5) @interpolate(perspective, centroid) fog:vec4<f32>,
    @location(6) @interpolate(perspective, centroid) bind_position:vec3<f32>, @location(7) fracture:f32, @location(8) bore:vec3<f32> }
@vertex fn vs_stamp(@builtin(instance_index) piece:u32,@location(0) position:vec3<f32>,@location(1) uv:vec2<f32>,
    @location(2) stored_weights:vec4<u32>,@location(3) stored_indices:vec4<u32>,
    @location(4) tangent:vec3<f32>,@location(5) binormal:vec3<f32>)->Output {
    return surface_vertex(position,uv,stored_weights,stored_indices,tangent,binormal,piece);
}
fn gauge_stretch(gauge:vec4<f32>)->f32 {
    return clamp(abs(gauge.w)-1.,0.,(50.8/9.1-1.)/1.65);
}

fn gauge_scale(gauge:vec4<f32>)->f32 {
    return 1.+1.65*gauge_stretch(gauge);
}

fn gauge_drop(gauge:vec4<f32>)->f32 {
    let stretch=gauge_stretch(gauge);
    // The top stays seated on the lobe as the lower edge grows.
    return .006*stretch+.0025*max(stretch-1.,0.);
}

fn gauge_depth(gauge:vec4<f32>)->f32 {
    return 1.+.35*min(1.,gauge_stretch(gauge));
}

fn gauge_center(gauge:vec4<f32>)->vec3<f32> {
    // Move the large flare away from the jaw as the disc widens.
    let extra=max(0.,gauge_stretch(gauge)-1.);
    return gauge.xyz+vec3<f32>(sign(gauge.x)*.004*extra,-gauge_drop(gauge),0.);
}

// The sleeve has been seated in the ear by beta_piercing_fit::Transform.
fn ear_axis(center:vec3<f32>)->vec3<f32> {
    return vec3<f32>(sign(center.x)*.921061,0.,.389418);
}

// Deck fittings use a reserved constant UV for each material.
fn hardware_light(input:Output,key:vec3<f32>,ambient:vec3<f32>,rim:vec3<f32>,spec:vec3<f32>,base:vec3<f32>)->vec3<f32>{
 if abs(input.uv.y-16.)<.01 && input.uv.x>16.5 && input.uv.x<22.5 {
    var rail=vec3<f32>(.8,.79,.73);
    switch u32(round(input.uv.x-16.)) {
      case 2u: {rail=vec3<f32>(.025,.026,.03);}
      case 3u: {rail=vec3<f32>(.77,.024,.012);}
      case 4u: {rail=vec3<f32>(.42,.86,.025);}
      case 5u: {rail=vec3<f32>(.015);}
      case 6u: {rail=vec3<f32>(.32,.34,.35);}
      default: {}
    }
    return rail*(key+ambient+rim)+spec*select(.16,1.,input.uv.x>21.5);
 }
 return base;
}

// Head controls operate in character bind space, before skeletal animation.
// Anchor the sockets around the independent eye meshes. Hair, beard
// and accessory vertices use the same transform as the surrounding skin.
fn skull_position(p:vec3<f32>)->vec3<f32> {
    var code=0.;
    if stamp.custom[12].w==1. {code=stamp.custom[20].z;}
    else if stamp.custom[18].z== -42. {code=stamp.custom[18].x;}
    if code<=0. {return p;}
    let bits=u32(code-1.);
    let axes=vec3<f32>(vec3<u32>(bits,bits>>7u,bits>>14u)&vec3<u32>(127u))*.02-vec3<f32>(1.);
    let socket=smoothstep(.048,.071,p.z)*(1.-smoothstep(.012,.041,abs(p.y-1.644)))
        *(1.-smoothstep(.044,.070,abs(p.x)));
    let base=smoothstep(1.515,1.597,p.y)*(1.-socket);
    let crown=smoothstep(1.65,1.76,p.y);
    return p+axes*vec3<f32>(p.x*.078*base,.013*crown,(p.z-.015)*.073*base);
}

// Rotate the flesh and hardware together around the front attachment.
// The bore uses this same bend to locate the rim in the posed ear.
fn ear_position(p:vec3<f32>,bind:vec3<f32>,ear_vertex:bool)->vec3<f32> {
    let head=stamp.custom[12].w==1.;
    let jewel=stamp.custom[13].w == -11. || stamp.custom[13].w == -12.;
    if (head && !ear_vertex) || (!head && !jewel) {return p;}
    let side=sign(bind.x);
    let amount=select(stamp.custom[14].w,stamp.custom[20].y,head);
    if amount<=0. {return p;}
    let ear=select(stamp.custom[18],stamp.custom[17],side>0.);
    let gauge=select(ear,stamp.custom[19],jewel);
    let sleeve=jewel && gauge.w!=0.;
    let extra=max(gauge_stretch(gauge)-1.,0.);
    // The stretched skin immediately around a sleeve must rotate about
    // the very same hinge as its hardware, including at grazing angles.
    let site=select(bind,stamp.custom[20].xyz,jewel && stamp.custom[20].w==5.);
    var follow=select(0.,1.,sleeve);
    if head && gauge.w!=0. {
        follow=(1.-smoothstep(.005,.016,bind.y-gauge.y))*
            (1.-smoothstep(.009,.017,length(bind.xz-gauge.xz)));
    }
    let attachment=mix(site,gauge.xyz,follow);
    let d=abs(attachment.x);
    let mask=mix(smoothstep(.062,.075,d),step(.055,d),select(follow,1.,jewel))
        *(1.-smoothstep(.024,.047,abs(attachment.z+.005)))*(1.-smoothstep(.026,.045,abs(attachment.y-1.631)));
    let bend=amount*mask;
    let helix=smoothstep(1.612,1.649,attachment.y);
    let a=bend*mix(1.08,.51,helix);
    let pivot=vec2<f32>(.070,mix(-.003,-.017,helix));
    let v=vec2<f32>(side*p.x,p.z)-pivot;
    let r=vec2<f32>(v.x*cos(a)-v.y*sin(a),v.x*sin(a)+v.y*cos(a));
    // Clear the jaw as the disc turns broadside to the face.
    let clearance=.006*extra*follow*bend;
    return vec3<f32>(side*(pivot.x+r.x+mix(.007,.001,helix)*bend+clearance),p.y,pivot.y+r.y);
}
fn gauge_position(bind:vec3<f32>,ear_vertex:bool)->vec3<f32> {
    if stamp.custom[20].w==6. {return bind;}
    let jewelry=stamp.custom[19];
    let ear=select(stamp.custom[18],stamp.custom[17],bind.x>0.);
    let gauge=select(ear,jewelry,jewelry.w!=0.);
    if gauge.w==0. {return bind;}
    let axis=ear_axis(gauge.xyz);
    let delta=bind-gauge.xyz;
    let depth=dot(delta,axis);
    let radial=delta-axis*depth;
    let stretch=gauge_stretch(gauge);
    let center=gauge_center(gauge);
    if jewelry.w!=0. {
        return center+axis*depth*gauge_depth(gauge)+radial*gauge_scale(gauge);
    }
    if !ear_vertex {return bind;}
    // Leave the cheek and the upper helix anchored. Stretch a little
    // more skin than the plug diameter to retain a rim at maximum size.
    let r=length(radial);
    let lobe=(1.-smoothstep(.0005,.007,delta.y))*(1.-smoothstep(.008,.015,abs(radial.z)));
    let local=lobe*smoothstep(-.008,-.003,depth)*(1.-smoothstep(.006,.011,depth));
    let extension=min(1.83*r,.010)*stretch;
    let pull=radial*(extension/max(.0001,r));
    let stretched=bind+local*(vec3<f32>(pull.x,min(pull.y,.002*stretch),pull.z)+center-gauge.xyz);
    // Roll the outer lobe around the flare instead of extruding a flat
    // triangle fan. Keep a narrow lip of skin and the upper ear root.
    let offset=stretched-center;
    let plane=offset-axis*dot(offset,axis);
    let limit=.0049*gauge_scale(gauge)+.0034;
    let excess=max(0.,length(plane)-limit);
    let roll=smoothstep(1.,1.8,stretch)*(1.-smoothstep(.003,.010,delta.y));
    // At full size the flare moves farther out than the lobe is thick.
    // Bring the reverse side along too, or a wedge crosses the bore from behind.
    let back=dot(offset,axis);
    let edge=clamp(back,-.0034,.0034);
    return stretched+roll*(axis*(edge-back)-plane*(excess/max(.0001,length(plane))));
}

fn fractured(input:Output)->bool {
    return split_discard(input.fracture,input.bind_position.x);
}
// Express the posed lobe in the rigid sleeve's plane. Its outer vertices
// blend toward the upper ear and do not turn as far as the hardware.
// Only interpolate the opening over triangles belonging to the ear.
fn ear_bore(pos:vec3<f32>,bind:vec3<f32>,ear_vertex:bool)->vec3<f32> {
    if stamp.custom[12].w!=1. || abs(bind.x)<.035 {return vec3<f32>(0.);}
    let gauge=select(stamp.custom[18],stamp.custom[17],bind.x>0.);
    if gauge.w==0. {return vec3<f32>(0.);}
    let center=gauge_center(gauge);
    let origin=ear_position(center,gauge.xyz,true);
    let edge=ear_position(center+ear_axis(gauge.xyz),gauge.xyz,true);
    let axis=edge-origin;
    let delta=pos-origin;
    return vec3<f32>(delta.y,delta.z*axis.x-delta.x*axis.z,select(0.,1.,ear_vertex));
}

fn gauge_opening(input:Output)->bool {
    let bind=input.bind_position;
    if stamp.custom[20].w==6. {return false;}
    let jewelry=stamp.custom[19];
    let ear=select(stamp.custom[18],stamp.custom[17],bind.x>0.);
    let gauge=select(ear,jewelry,jewelry.w!=0.);
    if gauge.w==0. || (jewelry.w!=0. && gauge.w>0.) {return false;}
    let delta=bind-gauge_center(gauge);
    let axis=ear_axis(gauge.xyz);
    let depth=dot(delta,axis);
    let plane=delta-depth*axis;
    let radius=select(.00438,.00353,jewelry.w!=0.)*gauge_scale(gauge);
    // A triangle across the root seam can have only one marked corner.
    // Keep the close sleeve cut on the seam, and extend through the
    // reverse side only where the face belongs to the posed lobe.
    if jewelry.w==0. && input.bore.z>.06 && dot(input.bore.xy,input.bore.xy)<radius*radius {
        return true;
    }
    let near=select(-.0036-.002*smoothstep(1.,2.,gauge_stretch(gauge)),-.006,jewelry.w!=0.);
    return depth>near && depth<.009 && dot(plane,plane)<radius*radius;
}

fn surface_vertex(position:vec3<f32>,uv:vec2<f32>,stored_weights:vec4<u32>,stored_indices:vec4<u32>,
    tangent:vec3<f32>,binormal:vec3<f32>,piece:u32)->Output {
    var weights=vec4<f32>(stored_weights)/255.;weights.w=1.-dot(vec3<f32>(1.),weights.xyz);
    let indices=stored_indices*3u;
    let a=blend_row(indices,weights,0u).xyz;let b=blend_row(indices,weights,1u).xyz;let c=blend_row(indices,weights,2u).xyz;
    let t=vec3<f32>(dot(tangent,a),dot(tangent,b),dot(tangent,c));
    let n=vec3<f32>(dot(binormal,a),dot(binormal,b),dot(binormal,c));
    let bind=position*2.+vec3<f32>(0.,.8,0.);
    let shaped=fit_pants(gauge_position(bind,stored_weights.w==255u),uv);
    var drape=shaped;
    let ce=stamp.custom[6];
    if (ce.w == -77. || ce.w == -78.) && ce.z!=0. {
        // The item defines compliance, not a retail Ropa binding. Pin the
        // top, move the hem with the remote palette spring, and shorten
        // the hanging length as it swings to keep the arc bounded.
        let drop=max(ce.x-bind.y,0.);
        let h=clamp(drop*ce.y,0.,1.);
        let k=select(h*h,h,ce.z<0.);
        let sway=stamp.drape.xy*(2.*abs(ce.z)*k);
        let lift=min(.4*drop,dot(sway,sway)/max(.02,2.*drop));
        drape+=vec3<f32>(sway.x,lift,sway.y);
    }
    let bent=ear_position(drape,bind,stored_weights.w==255u);
    let fitted=skull_position(bent);
    var world=fitted_world(position,bind,fitted,uv,stored_weights,stored_indices);
    let fragment_pose=deck_piece(world,fitted,uv,piece,stored_weights,stored_indices);
    world=fragment_pose.world;
    let fracture=fragment_pose.fracture;
    let k=palette.living_world[2];let amount=pow(clamp(length(world.xyz)*k.x+k.y,0.,1.),k.z);
    var t_world=t;
    var n_world=n;
    if piece>0u && stamp.injuries[0].z>0. {
        t_world=debris_rotation(26u+5u*(piece-1u))*tangent;
        n_world=debris_rotation(26u+5u*(piece-1u))*binormal;
    }
    if stamp.custom[20].w>=15. && stamp.custom[20].w<=16. && stamp.injuries[46].w>=27. {
        let basis=shoe_basis(stamp.injuries[47]);
        t_world=basis*tangent;
        n_world=basis*binormal;
    }
    if stamp.custom[20].w==12. && stamp.injuries[shoe_row(bind)].w==26. {
        let basis=shoe_basis(stamp.injuries[shoe_row(bind)+1u]);
        t_world=basis*tangent;
        n_world=basis*binormal;
    }
    let wound_bind=stamp.injuries[50].w>0. && bind.y>1.50 && stored_weights.w!=255u && stamp.custom[19].w==0.;
    return Output(object.world_to_clip*world,vec4<f32>(sock_uv(uv),0.,0.),t_world,n_world,cross(t_world,n_world),world.xyz,
        palette.living_world[3]*amount+vec4<f32>(0.,0.,0.,1.),select(shaped,bind,wound_bind),fracture,ear_bore(bent,bind,stored_weights.w==255u));
}

fn iris_finish(rgb:vec3<f32>,uv:vec2<f32>,x:f32)->vec3<f32> {
    if stamp.custom[20].w==9. || stamp.custom[20].w==20. || stamp.custom[12].w!=0. || stamp.custom[20].w==2. || stamp.custom[20].w==7. || stamp.custom[20].w==3. || stamp.custom[20].w==18. {return rgb;}
    let tint=select(stamp.custom[7],stamp.custom[8],x>0. && stamp.custom[8].a>0. && stamp.custom[12].w==0.);
    if tint.a==0. {return rgb;}
    let radius=length(uv-vec2<f32>(.5));
    // Both retail eye textures place their iris in the middle of a 64px square.
    let iris=smoothstep(.058,.085,radius)*(1.-smoothstep(.151,.177,radius));
    let shade=clamp(dot(rgb,vec3<f32>(.2126,.7152,.0722))/.12,.15,1.35);
    return mix(rgb,tint.rgb*shade,iris*tint.a);
}

fn face_finish(rgb:vec3<f32>,p:vec3<f32>)->vec3<f32> {
    if stamp.custom[12].w!=1. {return rgb;}
    let freckles=stamp.custom[8]; let brow=stamp.custom[9];
    let blush=stamp.custom[13]; let lips=stamp.custom[16]; let beard=stamp.custom[14];
    let liner=stamp.custom[10]; let paint=stamp.custom[11];
    let shadow_tint=stamp.custom[7]; let moustache=stamp.custom[15];
    let goatee=stamp.custom[21]; let sideburns=vec4<f32>(stamp.custom[12].xyz,stamp.custom[20].x);
    if freckles.a+brow.a+liner.a+paint.a+blush.a+lips.a+beard.a+shadow_tint.a+moustache.a+goatee.a+sideburns.a==0. {return rgb;}
    let x=abs(p.x); let y=p.y;
    let front=smoothstep(.062,.079,p.z);
    let cheek=vec2<f32>((x-.038)/.028,(y-1.622-.19*(x-.038))/.016);
    let cheeks=exp(-dot(cheek,cheek)*.87);
    let spots=p.xy*310.; let ID=floor(spots);
    let random=fract(sin(dot(ID,vec2<f32>(17.71,43.37)))*4375.75);
    let jitter=fract(sin(dot(ID,vec2<f32>(55.17,31.73)))*1283.63);
    let dot_size=mix(.09,.22,random);
    let spot=1.-smoothstep(dot_size,dot_size+.10,length(fract(spots)-vec2<f32>(.23+random*.54,.23+jitter*.54)));
    var result=mix(rgb,freckles.rgb,front*cheeks*spot*step(.33,random)*freckles.a*.82);
    let arch=1.666-.005*pow(abs((x-.031)/.022),2.);
    let browmask=(1.-smoothstep(.0015,.0045,abs(y-arch)))*(1.-smoothstep(.015,.024,abs(x-.031)));
    result=mix(result,brow.rgb,brow.a*browmask*front*.85);
    let luminance=dot(rgb,vec3<f32>(.2126,.7152,.0722));
    let tint=blush.rgb/max(.12,dot(blush.rgb,vec3<f32>(.2126,.7152,.0722)));
    result=mix(result,rgb*mix(vec3<f32>(1.),tint,.43),blush.a*front*cheeks*(.49+.08*jitter));
    let mouth=length(vec2<f32>(x/.023,(y-1.584+abs(x-.008)*.1)/.006));
    let jaw=smoothstep(1.536,1.554,y)*(1.-smoothstep(1.585,1.608,y-.29*x));
    let speckle=fract(sin(dot(floor(p*880.),vec3<f32>(32.1,11.7,64.2)))*1845.6);
    let mask=jaw*smoothstep(.025,.071,p.z)*smoothstep(.98,1.45,mouth);
    result=mix(result,beard.rgb,mask*beard.a*(.17+.52*smoothstep(.63,.94,speckle)));
    result=mix(result,lips.rgb,lips.a*front*(1.-smoothstep(.62,1.12,mouth))*.66);
    let eye=vec2<f32>((x-.031)/.017,(y-1.648+(x-.031)*.20)/.0065);
    let lid=length(eye);
    let shadow_mask=smoothstep(.73,1.,lid)*(1.-smoothstep(1.02,1.75,lid))*smoothstep(-.1,.63,eye.y);
    result=mix(result,shadow_tint.rgb,front*shadow_tint.a*shadow_mask*.75);
    let flow=dot(vec2<f32>(x,p.z),vec2<f32>(.46,.89))+.22*(y-1.60)+.001*sin(115.*y+24.*x);
    let strand=sin(2540.*flow+2.*sin(flow*512.))*.5+.5;
    let hair=clamp(.31+.34*strand+.24*speckle,0.,1.);
    let root=.55+.86*sqrt(max(0.,luminance));
    let upper=1.-smoothstep(.003,.008,abs(y-1.597+.009*smoothstep(.005,.025,x)));
    let lip_gap=smoothstep(.84,1.24,mouth);
    result=mix(result,moustache.rgb*root,hair*front*upper*lip_gap*(1.-smoothstep(.019,.026,x))*moustache.a);
    let chin=(1.-smoothstep(.013,.024,x))*smoothstep(1.532,1.55,y)*(1.-smoothstep(1.568,1.59,y));
    result=mix(result,goatee.rgb*root,hair*chin*lip_gap*smoothstep(.035,.074,p.z)*goatee.a);
    let width=.009+.009*smoothstep(1.59,1.666,y);
    let temple=smoothstep(.050,.068,x)*(1.-smoothstep(.28*width,width,abs(p.z-.024+.16*(y-1.62)+.002*strand)));
    result=mix(result,sideburns.rgb*root,hair*temple*smoothstep(1.577,1.608,y+.005*speckle)*(1.-smoothstep(1.645,1.674,y))*sideburns.a);
    let line=smoothstep(.70,.86,lid)*(1.-smoothstep(1.02,1.22,lid))*smoothstep(-.88,-.25,eye.y);
    result=mix(result,liner.rgb,front*line*liner.a);
    let stripe=y-1.617+(x-.031)*.29;
    let stripe_mask=max(1.-smoothstep(.0020,.0031,abs(stripe)),1.-smoothstep(.0016,.0027,abs(stripe-.008)));
    let stripe_ends=smoothstep(.016,.021,x)*(1.-smoothstep(.047,.055,x));
    return mix(result,paint.rgb,front*stripe_mask*stripe_ends*paint.a*.88);
}

fn in_finish_rectangle(uv:vec2<f32>,rect:vec4<f32>)->bool {
    return all(rect.zw>rect.xy) && all(uv>=rect.xy) && all(uv<=rect.zw);
}

fn grip_cutout(pattern:u32,st:vec2<f32>)->f32 {
    let u=st.x-.5;
    let v=st.y-.5;
    switch pattern {
        case 1u: {return 1.-smoothstep(.033,.041,abs(v));}
        case 2u: {return smoothstep(-.004,.004,u);}
        case 3u: {
            let cell=vec2<u32>(floor((st+vec2<f32>(1.))*vec2<f32>(24.,6.)));
            return f32((cell.x+cell.y)%2u);
        }
        case 4u: {return 1.-smoothstep(.95,1.04,abs(u)*8.+abs(v)*4.4);}
        case 5u: {
            let zig=select(-.044,.044,v>0.);
            return (1.-smoothstep(.027,.033,abs(u-v*.30-zig)))*(1.-smoothstep(.27,.30,abs(v)));
        }
        case 6u: {return 1.-smoothstep(.012,.019,abs(abs(v)-.24));}
        case 7u: {return 1.-smoothstep(.015,.020,abs(u+abs(v)*.27));}
        case 8u: {return (1.-smoothstep(.12,.18,abs(fract((u+abs(v)*.19)*9.)-.5)))*step(.04,abs(v));}
        case 9u: {return smoothstep(.18,.25,sin(atan2(v,4.*u+.0001)*12.));}
        case 10u: {return 1.-smoothstep(.016,.024,abs(abs(v)-.38));}
        case 11u: {return 1.-smoothstep(.025,.038,abs(v-.20*sin(u*19.))); }
        case 12u: {
            let crosscut=abs(fract(vec2<f32>(4.*u+v,4.*u-v)*2.5)-.5);
            return 1.-smoothstep(.045,.065,min(crosscut.x,crosscut.y));
        }
        case 13u: {
            let r=length(vec2<f32>(4.*u,v));
            return (1.-smoothstep(.38,.40,r))*(1.-smoothstep(.15,.21,abs(fract(r*8.)-.5)));
        }
        case 14u: {return 1.-smoothstep(.008,.012,min(abs(u-.21-v*.12),abs(u-.25-v*.12)));}
        case 15u: {
            let cell=vec2<f32>(u*16.+.5*floor(v*4.),v*4.);
            return 1.-smoothstep(.16,.20,length(fract(cell)-.5));
        }
        default: {return 0.;}
    }
}

fn deck_bolt_mask(uv:vec2<f32>,source:vec3<f32>)->f32 {
    // Skate 2 and Skate 3 deck atlases bake eight heads into the top diffuse.
    // Restrict the source highlight to the two mounting patterns to exclude grip logos.
    let front=uv.x<.45;
    let columns=select(vec2<f32>(.650,.708),vec2<f32>(.196,.255),front);
    let rows=select(vec2<f32>(.194,.300),vec2<f32>(.197,.307),front);
    let dx=min(abs(uv.x-columns.x),abs(uv.x-columns.y));
    let dy=min(abs(uv.y-rows.x),abs(uv.y-rows.y));
    let window=1.-smoothstep(.70,1.,length(vec2<f32>(dx/.017,dy/.026)));
    let luminance=dot(source,vec3<f32>(.2126,.7152,.0722));
    return window*smoothstep(.34,.48,luminance);
}

fn wear_hash(p:vec2<f32>)->f32 {
    var h=fract(p.xyx*vec3<f32>(.1031,.1030,.0973));
    h+=dot(h,h.yzx+33.33);
    return fract((h.x+h.y)*h.z);
}
fn wear_noise(p:vec2<f32>)->f32 {
    let i=floor(p);
    let f=fract(p);
    let w=f*f*(3.-2.*f);
    return mix(mix(wear_hash(i),wear_hash(i+vec2<f32>(1.,0.)),w.x),
               mix(wear_hash(i+vec2<f32>(0.,1.)),wear_hash(i+vec2<f32>(1.)),w.x),w.y);
}

fn board_finish(rgb:vec3<f32>,uv:vec2<f32>,source:vec3<f32>,bind:vec3<f32>,art:texture_2d<f32>,art_sampler:sampler)->vec3<f32> {
    if stamp.custom[12].w==6. {return rgb;}
    let base=board_unworn(rgb,uv,source,bind,art,art_sampler);
    return deck_abrasion(base,uv,bind,deck_wear(0.),0.);
}

fn deck_wear(dirt:f32)->f32 {
    let preset=stamp.custom[21].y;
    return clamp(select(max(stamp.custom[20].y,dirt), (preset-1.)*.25, preset>0.),0.,1.);
}

fn deck_abrasion(base:vec3<f32>,uv:vec2<f32>,bind:vec3<f32>,wear:f32,mask:f32)->vec3<f32> {
    if stamp.custom[12].w!=3. || wear<=0. {return base;}
    // Keep the original graphic and damage decals. Do not cut grooves in
    // the grip. The rail islands receive chips but no wheel or slide wear.
    if in_finish_rectangle(uv,stamp.custom[3]) {return base;}
    let rail=in_finish_rectangle(uv,stamp.custom[14]) || in_finish_rectangle(uv,stamp.custom[15]);
    let q=bind.xz;
    let grit=wear_hash(floor(q*820.));
    let chips=wear_noise(q*94.)*.58+wear_noise(q*257.)*.27+grit*.15;
    let edge=smoothstep(.092,.106,abs(q.x)+.018*(chips-.5));
    let end=smoothstep(.403-.045*wear,.424,abs(q.y)+.049*(chips-.48)+select(0.,.018,q.y<0.));
    // Two crossing families of interrupted scratches through a rubbed belly.
    let drag=wear_noise(vec2<f32>(q.x*13.,(q.y+q.x*.21)*425.));
    let tear=wear_noise(vec2<f32>(q.x*22.,(q.y-q.x*.34)*161.));
    let mottle=wear_noise(q*23.+vec2<f32>(.9,4.2));
    let belly=1.-smoothstep(.012,.065+.092*wear,abs(q.y+.13*q.x+.052*(mottle-.42)));
    let scrape=belly*(.26+drag*.56+tear*.32+.63*(chips-.5)+.41*(mottle-.5));
    // Four short, curved wheel-contact patches flanking the truck mounts.
    let wheel=vec2<f32>(abs(q.x)-.079,abs(q.y)-.192);
    let arc=length(wheel*vec2<f32>(1.55,1.));
    let bite=(1.-smoothstep(.005,.019,abs(arc-.023)+.009*(chips-.5)))*
        smoothstep(.052,.083,abs(q.x))*(.54+.61*mottle);
    let abrasion=max(select(max(scrape,bite),0.,rail),max(edge*.73,end)*(.54+chips));
    // The original CAS dirty layer shapes the boundaries of exposed paint.
    let depth=abrasion*wear*(.92+.35*mask);
    let wood=stamp.custom[13].rgb*(.72+.26*grit+.13*sin(q.x*872.+mottle*6.));
    let faded=mix(base,base*.64+wood*.34,smoothstep(.0,.48,depth));
    return mix(faded,wood,smoothstep(.32,.76,depth));
}
// Derive the sign of each atlas axis from the original island. This keeps
// mirrored decks upright and uses the changed width only for the silhouette.
fn grip_coordinates(uv:vec2<f32>,p:vec3<f32>)->vec2<f32> {
    let top=stamp.custom[3];
    let st=(uv-top.xy)/(top.zw-top.xy);
    if stamp.custom[21].x==0. {return st;}
    return vec2<f32>(.5)+sign(st-vec2<f32>(.5))*abs(p.zx)/vec2<f32>(.84,.21);
}
fn grip_uv(uv:vec2<f32>,p:vec3<f32>)->vec2<f32> {
    let top=stamp.custom[3];
    if stamp.custom[12].w!=3. || stamp.custom[21].x==0. || !in_finish_rectangle(uv,top) {return uv;}
    // Mirror the grain at oversize rails instead of reading the adjacent
    // sidewall island. Bolt holes stay at their original atlas locations.
    let st=grip_coordinates(uv,p);
    let folded=vec2<f32>(1.)-abs(abs(st)-vec2<f32>(1.));
    let q=mix(top.xy,top.zw,clamp(folded,vec2<f32>(.008),vec2<f32>(.992)));
    let hardware=1.-smoothstep(.024,.045,abs(abs(p.z)-.212));
    return mix(q,uv,hardware*(1.-smoothstep(.03,.055,abs(abs(p.x)-.023))));
}
// Preserve the 2:1 gallery canvas, including transparent margins.
fn gallery_print(base:vec3<f32>,plane:vec2<f32>,mirror:f32,art:texture_2d<f32>,s:sampler)->vec3<f32> {
    let offset=(plane-stamp.custom[7].xy)*stamp.custom[8].xy;
    let xy=offset*vec2<f32>(mirror,-1.)+vec2<f32>(.5);
    if any(xy<vec2<f32>(0.)) || any(xy>vec2<f32>(1.)) {return base;}
    let pixel=textureSampleLevel(art,s,xy,1.);
    return mix(base,pixel.rgb*pixel.rgb,pixel.a);
}

fn board_unworn(rgb:vec3<f32>,uv:vec2<f32>,source:vec3<f32>,bind:vec3<f32>,art:texture_2d<f32>,art_sampler:sampler)->vec3<f32> {
    // Print bounds use the packed mesh positions. Undo surface_vertex's
    // bind-space transform before projecting onto those bounds.
    let mesh=(bind-vec3<f32>(0.,.8,0.))*.5;
    if stamp.custom[12].w==2. {
        let idx=select(13u,15u,bind.z<0.)+select(0u,1u,bind.x>0.);
        let tint=stamp.custom[idx];
        let light=clamp(dot(rgb,vec3<f32>(.2126,.7152,.0722))/.53,.12,1.38);
        let rim=mix(rgb,tint.rgb*light,tint.a);
        if stamp.custom[12].z>0. {
            let mirror=select(-1.,1.,bind.x*bind.z>0.);
            let p=(vec3<f32>(abs(mesh.z),mesh.y,abs(mesh.x))-stamp.custom[7].xyz)*stamp.custom[8].xyz;
            // Full circular sidewalls. Two repeats around the running surface
            // meet at the rounded shoulder without squeezing the side design.
            let side=clamp(p.xy*vec2<f32>(mirror,-1.)+.5,vec2<f32>(.001),vec2<f32>(.999));
            // Put the artwork centre at the crown and contact patch. A
            // transparent canvas margin then falls on the front/rear arcs.
            let tread=vec2<f32>(fract(atan2(p.y,p.x*mirror+.00001)/3.14159265),clamp(.5+p.z,.001,.999));
            let roll=smoothstep(.38,.48,length(p.xy))*(1.-smoothstep(.32,.48,abs(p.z)));
            let ink=mix(textureSampleLevel(art,art_sampler,side,0.),textureSampleLevel(art,art_sampler,tread,0.),roll);
            return mix(rim,ink.rgb*ink.rgb*clamp(light,.65,1.13),ink.a);
        }
        return rim;
    }
    if stamp.custom[12].w==8. {
        let local=vec3<f32>(mesh.x,abs(mesh.z),mesh.y);
        let p=clamp((local-stamp.custom[7].xyz)*stamp.custom[8].xyz+.5,vec3<f32>(.001),vec3<f32>(.999));
        // Project on all three axes, weighting the projection facing each
        // triangle. Hanger sides, ends and baseplates retain readable ink.
        let n=abs(cross(dpdx(local),dpdy(local)));
        let w=pow(n/max(max(n.x,n.y),max(n.z,1e-15)),vec3<f32>(4.));
        let ink=(textureSampleLevel(art,art_sampler,p.yz,0.)*w.x+
            textureSampleLevel(art,art_sampler,p.xz,0.)*w.y+
            textureSampleLevel(art,art_sampler,p.xy,0.)*w.z)/max(dot(w,vec3<f32>(1.)),.00001);
        return mix(rgb,ink.rgb*ink.rgb,ink.a);
    }
    if stamp.custom[12].w==9. && mesh.z>=stamp.custom[7].z {
        // Keep the lower edge above the brim of a fitted cap.
        let crown=vec2<f32>(mesh.x, mesh.y - .17/stamp.custom[8].y);
        return gallery_print(rgb,crown,1.,art,art_sampler);
    }
    if stamp.custom[12].w!=3. {return rgb;}
    let top=stamp.custom[3];
    let pattern=u32(stamp.custom[12].x);
    let ply=stamp.custom[13];
    let rail=stamp.custom[14];
    let rail2=stamp.custom[15];
    if ply.a>0. && (in_finish_rectangle(uv,rail) || in_finish_rectangle(uv,rail2)) {
        let grain=clamp(dot(rgb,vec3<f32>(.31,.57,.12))/.25,.22,1.3);
        return ply.rgb*grain;
    }
    let bolts=stamp.custom[16];
    if !in_finish_rectangle(uv,top) || (pattern==0u && stamp.custom[12].z==0. && stamp.custom[12].y==0. && bolts.a==0. && stamp.custom[2].w==0.) {return rgb;}
    var deck=rgb;
    // Evaluate cuts and artwork in the final deck plane. Hardware still uses the
    // original atlas, so asymmetric noses and tails cannot drag the bolt masks.
    let st=grip_coordinates(uv,bind);
    if pattern!=0u {
        let grain=.94+.06*sin(st.x*220.+sin(st.y*93.));
        // The deck edge and the wood exposed through the grip use the same ply tint.
        let wood=ply.rgb;
        deck=mix(deck,wood*grain,grip_cutout(pattern,st));
    }
    let mode=stamp.custom[12].z;
    if mode>0. {
        let xy=(st-vec2<f32>(.5))*vec2<f32>(1.9,1.)+vec2<f32>(.5);
        if all(xy>=vec2<f32>(0.)) && all(xy<=vec2<f32>(1.)) {
            let pixel=textureSampleLevel(art,art_sampler,xy,1.);
            let grain=.94+.06*sin(st.x*220.+sin(st.y*93.));
            deck=mix(deck,select(pixel.rgb*pixel.rgb,ply.rgb*grain,mode>8.),pixel.a);
        }
    }
    let stock=source*source;
    let shade=clamp(dot(stock,vec3<f32>(.2126,.7152,.0722))/.28,.35,1.45);
    let bolt=select(stock,bolts.rgb*shade,bolts.a>0.);
    let cap=u32(stamp.custom[12].y);
    if cap==0u{return mix(deck,bolt,deck_bolt_mask(uv,source));}
    let x=select(select(.708,.650,uv.x<.679),select(.255,.196,uv.x<.225),uv.x<.45);
    let y=select(select(.300,.194,uv.y<.247),select(.307,.197,uv.y<.252),uv.x<.45);
    let d=abs(uv-vec2<f32>(x,y))*vec2<f32>(95.,54.);
    let cross_cut=min(d.x,d.y)<.12 && max(d.x,d.y)<.68;
    let hex=max(d.x,d.x*.5+d.y*.866)<.47;
    let cut=(cap==1u && cross_cut)||(cap==2u && d.y<.12)||(cap==3u && hex)||cap==4u;
    return mix(deck,select(bolt,vec3<f32>(.018),cut),1.-smoothstep(.81,1.,length(d)));

}

fn shadow_uv(world:vec4<f32>)->vec3<f32>{
    let first=vec2<f32>(dot(stamp.csm[0],world),dot(stamp.csm[2],world));
    let second=first*stamp.csm[1].xy+stamp.csm[1].zw;
    var uv=vec2<f32>(-1.);
    if max(abs(second.x),abs(second.y))<.99 {uv=second*vec2<f32>(.25,-.5)+vec2<f32>(.75,.5);}
    if max(abs(first.x),abs(first.y))<.99 {uv=first*vec2<f32>(.25,-.5)+vec2<f32>(.25,.5);}
    return vec3<f32>(uv,dot(stamp.csm[3],world));
}
fn tap(uv:vec2<f32>,depth:f32)->f32{
    let moments=textureSample(shadow_csm,shadow_sampler,uv).xy;
    return select(0.,1.,depth>=moments.x && moments.y!=0.);
}
fn csm_shadow_parameters(world:vec4<f32>,bias:f32,radius:f32)->f32{
    let projected=shadow_uv(world);
    // Two cascades share one atlas. Confine all nine bilinear samples to
    // their own tile, even when the dressing room widens the filter.
    let texel=1./vec2<f32>(textureDimensions(shadow_csm));
    let pad=min(vec2<f32>(.249,.499),(abs(radius)+.5)*texel);
    let corner=vec2<f32>(select(0.,.5,projected.x>=.5),0.);
    let coord=vec3<f32>(clamp(projected.xy,corner+pad,corner+vec2<f32>(.5,1.)-pad),projected.z);
    let depth=coord.z-bias;
    let u=radius*texel.x;let v=radius*texel.y;
    var sum=tap(coord.xy+vec2<f32>(-u,-v),depth);
    sum+=tap(coord.xy+vec2<f32>(0.,-v),depth);sum+=tap(coord.xy+vec2<f32>(u,-v),depth);
    sum+=tap(coord.xy+vec2<f32>(-u,0.),depth);sum+=tap(coord.xy,depth);sum+=tap(coord.xy+vec2<f32>(u,0.),depth);
    sum+=tap(coord.xy+vec2<f32>(-u,v),depth);sum+=tap(coord.xy+vec2<f32>(0.,v),depth);sum+=tap(coord.xy+vec2<f32>(u,v),depth);
    return select(1.,1.-sum*.111111112,projected.x>=0.);
}
fn csm_shadow(world:vec4<f32>)->f32{
    return csm_shadow_parameters(world,stamp.attributes[0].x,stamp.attributes[0].z);
}
fn world_shadow_value(world:vec4<f32>)->f32{
    if palette.city_shadow[2].w == 0x5331484du {
        let sun = normalize(vec3<f32>(-0.79771, -0.443888, -0.408195));
        let right = cross(sun, vec3<f32>(0.0, 1.0, 0.0));
        let up = cross(sun, right);
        let position = vec2<f32>(dot(right, world.xyz), dot(up, world.xyz));
        let cell = vec2<i32>(floor((position - bitcast<vec2<f32>>(palette.city_shadow[1].zw)) * 5.0));
        if all(cell >= vec2<i32>(0)) && all(cell < vec2<i32>(12, 16)) {
            let index = u32(cell.y * 12 + cell.x);
            let word = palette.city_shadow[index / 128u][(index / 32u) % 4u];
            return f32(1u - ((word >> (index % 32u)) & 1u));
        }
    }
    let p=vec2<f32>(dot(world_shadow.rows[0],world),dot(world_shadow.rows[1],world));
    let depth=dot(world_shadow.rows[2],world);
    let moments=textureSample(shadow_world,world_sampler,p*vec2<f32>(.5,-.5)+vec2<f32>(.5)).xy;
    return select(0.,1.,max(abs(p.x),abs(p.y))<.99)*clamp(moments.y*select(0.,1.,moments.x>=depth),0.,1.);
}
// Final defaultlivingworld_defaultPS pc18..23, unlike its older UPDB text,
// multiplies gain by m_params[5].w and saturate(worldShadow+m_params[7].w).
struct PlainOutput { @builtin(position) @invariant position:vec4<f32>,
    @location(0) @interpolate(perspective, centroid) uv:vec2<f32>,@location(1) @interpolate(perspective, centroid) relative:vec3<f32>,@location(2) @interpolate(perspective, centroid) fog:vec4<f32> }
@vertex fn vs_plain(@location(0) position:vec3<f32>,@location(1) uv:vec2<f32>,
    @location(2) weights:vec4<u32>,@location(3) indices:vec4<u32>)->PlainOutput {
    let world=skin_world(position,weights,indices);
    let k=palette.living_world[2];let amount=pow(clamp(length(world.xyz)*k.x+k.y,0.,1.),k.z);
    return PlainOutput(object.world_to_clip*world,uv,world.xyz,
        palette.living_world[3]*amount+vec4<f32>(0.,0.,0.,1.));
}
// The skater's otherwise white RGB modulation carries the local travel
// phase and the camera-relative pelvis height. The threshold moves upwards.
fn dust_cut(relative:vec3<f32>){
    if object.color.x>=0. {return;}
    let phase=-object.color.x;
    let p=floor((relative+stamp.camera_lod.xyz)*86.);
    let grain=fract(sin(dot(p,vec3(17.13,81.57,31.7)))*24901.3);
    let edge=(relative.y-object.color.y+1.08)*.30+.14*grain;
    if phase>=.86 || phase>edge {discard;}
}
fn plain_colour(input:PlainOutput)->vec4<f32>{
    dust_cut(input.relative);
    let sampled=albedo_sample(diffuse,diffuse_sampler,input.uv).xyz;
    var colour=sampled;
    if colour.y<.001225 {colour=colour.x*palette.living_world[0].xyz+colour.z*palette.living_world[1].xyz;}
    let parameters=palette.living_world[4];
    let world=vec4<f32>(input.relative+stamp.camera_lod.xyz,1.);
    let gain=(parameters.x*parameters.z)*clamp(world_shadow_value(world)+parameters.w,0.,1.);
    if CHARACTER_LIGHT_VIEW==1u {return vec4<f32>(1.,world_shadow_value(world),parameters.w,object.color.a);}
    let raw=cross(dpdx(input.relative),dpdy(input.relative));
    let normal=select(raw,-raw,dot(raw,input.relative)>0.)*inverseSqrt(max(dot(raw,raw),1.e-20));
    let x=((colour*gain+artificial_light(world.xyz,normal,colour))*input.fog.a+input.fog.xyz)*parameters.y;
    return vec4<f32>(max(x,vec3<f32>(0.)),object.color.a);
}
@fragment fn fs_plain(input:PlainOutput)->@location(0) vec4<f32>{return plain_colour(input);}
@fragment fn fs_plain_ghost(input:PlainOutput)->@location(0) vec4<f32>{
    let colour=plain_colour(input);if object.color.a<.0039215689 {discard;}return colour;
}
// The dynamic clock bypasses stock automatic exposure. Fade the key at
// twilight and keep headroom for local lights on bright skin and fabrics.
fn character_key(world:vec3<f32>)->f32{
    if globals.solar.w<=0. {return 1.;}
    return mix(.18,.64,smoothstep(.0,.30,abs(globals.solar.y)))*cloud_transmission(world,stamp.light.xyz);
}
fn irradiance(n:vec3<f32>)->vec3<f32>{
    var value=stamp.sh[0].xyz;
    value+=stamp.sh[1].xyz*n.x;value+=stamp.sh[2].xyz*n.y;value+=stamp.sh[3].xyz*n.z;
    value+=stamp.sh[4].xyz*(n.x*n.z);value+=stamp.sh[5].xyz*(n.z*n.y);value+=stamp.sh[6].xyz*(n.y*n.x);
    value+=stamp.sh[7].xyz*(3.*n.z*n.z-1.);value+=stamp.sh[8].xyz*(n.x*n.x-n.y*n.y);
    let night=select(0.,1.-smoothstep(-.34,.025,globals.solar.y),globals.solar.w>0.);
    let bounce=vec3<f32>(.105,.119,.144)*night*(1.+globals.envattributes2.w)*clamp(.8+.2*n.y,0.,1.);
    return max(value,vec3<f32>(.036,.040,.042))+bounce;
}
// CE's linear material channels share the two spare texture bindings.
// Do the lighting in scene space, before each program's fog and tone curve.
fn ce_lighting(base:vec3<f32>, packed:vec4<f32>, extra:vec4<f32>, n:vec3<f32>, v:vec3<f32>,
               key:vec3<f32>, ambient:vec3<f32>, rim:vec3<f32>, world:vec3<f32>)->vec3<f32>{
    let rough=max(.08,packed.r);
    let metal=packed.b;
    let h=normalize(v+stamp.light.xyz);
    let nh=max(dot(n,h),0.);
    let nv=max(dot(n,v),.001);
    let nl=max(dot(n,stamp.light.xyz),.001);
    let a2=max(.0005,rough*rough*rough*rough);
    let d=nh*nh*(a2-1.)+1.;
    let k=(rough+1.)*(rough+1.)*.125;
    let visibility=.25/(mix(nl,1.,k)*mix(nv,1.,k));
    let f0=mix(vec3<f32>(.04),base,metal);
    let f=mix(f0,vec3<f32>(1.),pow(1.-clamp(dot(h,v),0.,1.),5.));
    let spec=min(8.,a2*visibility/(3.141593*d*d))*f;
    let diffuse=base*(1.-metal)*(vec3<f32>(1.)-f);
    let bounce=irradiance(reflect(-v,n))*mix(f0,vec3<f32>(1.-rough),pow(1.-min(1.,nv),5.));
    return (diffuse+spec)*key+(ambient*diffuse+bounce*(1.-.65*rough))*extra.a
           +rim*mix(base,f0,metal)+artificial_light(world,n,base)+extra.rgb*extra.rgb;
}
fn stamp_colour(input:Output)->vec4<f32>{
    dust_cut(input.relative);
    let sample=albedo_sample(diffuse,diffuse_sampler,input.uv.xy);
    var colour=sample.xyz;
    if colour.y<.001225 {colour=colour.x*palette.living_world[0].xyz+colour.z*palette.living_world[1].xyz;}
    let normal=textureSample(normal_map,normal_sampler,input.uv.xy).xyz*2.-vec3<f32>(1.);
    let n=normalize(normal.x*input.tangent+normal.y*input.binormal+normal.z*input.normal);
    let view=normalize(-input.relative);let light=stamp.light.xyz;
    let rim=normalize(light*vec3<f32>(-1.,.2,-1.)-view);
    let world=vec4<f32>(input.relative+stamp.camera_lod.xyz,1.);
    let world_shadow=world_shadow_value(world);let shadow=csm_shadow(world)*world_shadow;
    if CHARACTER_LIGHT_VIEW==1u {return vec4<f32>(csm_shadow(world),world_shadow,stamp.camera_lod.w,object.color.a);}
    let facing=1.-clamp(dot(n,view),0.,1.);
    let key_fresnel=pow(facing,stamp.material[1].w);let rim_fresnel=pow(facing,stamp.material[0].z);
    let key_diffuse=character_key(input.relative+stamp.camera_lod.xyz)*clamp(dot(n,light),0.,1.)*stamp.material[1].xyz*shadow;
    let rim_diffuse=clamp(dot(n,rim)*rim_fresnel,0.,1.)*stamp.material[6].xyz;
    let ambient=irradiance(n)*stamp.material[5].w;
    let key_spec=pow(clamp(dot(view,reflect(-light,n)),0.,1.),stamp.material[2].w)*shadow;
    let rim_spec=pow(clamp(dot(view,reflect(-rim,n)),0.,1.),stamp.material[3].w);
    let spec=clamp((key_spec*stamp.material[2].xyz*key_fresnel+rim_spec*stamp.material[3].xyz*rim_fresnel)*normal.y,vec3<f32>(0.),vec3<f32>(1.));
    let lit=hardware_light(input,key_diffuse,ambient,rim_diffuse,spec,colour*(key_diffuse+ambient+rim_diffuse)+spec);
    let far=colour*.3*clamp(world_shadow+.1,0.,1.);
    let blended=lit+(far-lit)*stamp.camera_lod.w+artificial_light(world.xyz,n,colour);
    let x=(blended*(stamp.material[0].y*input.fog.a)+input.fog.xyz)*stamp.attributes[2].z;
    return vec4<f32>(max(x,vec3<f32>(0.)),object.color.a);
}
@fragment fn fs_stamp(input:Output)->@location(0) vec4<f32>{return stamp_colour(input);}
@fragment fn fs_stamp_ghost(input:Output)->@location(0) vec4<f32>{
    let colour=stamp_colour(input);
    if object.color.a<.0039215689 {discard;}return colour;
}
// Final livingworld_stamp_crowdPS: the default lighting with only the CSM self-shadow, no
// colorize, LOD blend, gain, fog or tone; alpha marks a texel's colorize green as 0, else 1.
fn stamp_crowd_colour(input:Output)->vec4<f32>{
    let sample=albedo_sample(diffuse,diffuse_sampler,input.uv.xy);
    let colour=sample.xyz;
    let normal=textureSample(normal_map,normal_sampler,input.uv.xy).xyz*2.-vec3<f32>(1.);
    let n=normalize(normal.x*input.tangent+normal.y*input.binormal+normal.z*input.normal);
    let view=normalize(-input.relative);let light=stamp.light.xyz;
    let rim=normalize(light*vec3<f32>(-1.,.2,-1.)-view);
    let shadow=csm_shadow(vec4<f32>(input.relative+stamp.camera_lod.xyz,1.));
    let facing=1.-clamp(dot(n,view),0.,1.);
    let key_fresnel=pow(facing,stamp.material[1].w);let rim_fresnel=pow(facing,stamp.material[0].z);
    let key_diffuse=character_key(input.relative+stamp.camera_lod.xyz)*clamp(dot(n,light),0.,1.)*stamp.material[1].xyz*shadow;
    let rim_diffuse=clamp(dot(n,rim)*rim_fresnel,0.,1.)*stamp.material[6].xyz;
    let ambient=irradiance(n)*stamp.material[5].w;
    let key_spec=pow(clamp(dot(view,reflect(-light,n)),0.,1.),stamp.material[2].w)*shadow;
    let rim_spec=pow(clamp(dot(view,reflect(-rim,n)),0.,1.),stamp.material[3].w);
    let spec=clamp((key_spec*stamp.material[2].xyz*key_fresnel+rim_spec*stamp.material[3].xyz*rim_fresnel)*normal.y,vec3<f32>(0.),vec3<f32>(1.));
    let local=artificial_light(input.relative+stamp.camera_lod.xyz,n,colour);
    return vec4<f32>(colour*(key_diffuse+ambient+rim_diffuse)+spec+local,trunc(colour.y+.998775));
}
@fragment fn fs_stamp_crowd(input:Output)->@location(0) vec4<f32>{return stamp_crowd_colour(input);}
");

#[cfg(test)]
mod tests {
    #[test]
    fn the_programs_validate() {
        let source = format!("{}{}{}{}{}{}", crate::gpu_renderer::colour::SAMPLE, super::SKINNING, super::GARMENT_FIT, super::SHADER, super::surface::SHADER, super::cas::SHADER);
        let module = wgpu::naga::front::wgsl::parse_str(&source).expect("livingworld_stamp WGSL");
        wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all())
            .validate(&module)
            .expect("livingworld_stamp WGSL validation");
    }
}
