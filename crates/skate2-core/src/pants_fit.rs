//! Optional waist fits for retail and October-beta bottoms with separate boxer geometry.
use crate::{
    character::{CharacterScene, CharacterTextureAsset},
    custom_graphics::{self, Image},
    texture::NativeTexture,
};
use skate2_formats::{
    material::{PIXEL_FORMAT_A8R8G8B8, TextureEndian, TextureType},
    mount::MountSet,
    recipe::{CharacterCustomizations, customizations::Colour},
};

pub(crate) const PANTS: usize = 15;
const HEIGHT_KEY: i32 = -3468;
const STYLE_KEY: i32 = -3470;
const CUFF_KEY: i32 = -3472;
// The previous 17% setting sits just above the flare into the thighs.
// Keep the stored 0..1 range and remap it for every supported cut.
const LOW_WAIST: f32 = 0.856;
pub(crate) const HIGH_WAIST: f32 = 1.033; // 80% of the previous range.
pub(crate) const SWATCH_ID: u64 = 0xf392_28a6_e608_24c1;
const RETAIL_CAMO: u64 = 0x0000_220a_03e3_87e6;
const BETA_CAMO: u64 = 0x8e14_09cd_9dcb_a06e;
const RETAIL_PLAID: u64 = 0x0000_6c8f_03e3_87e6;
pub(crate) const STYLES: [&str; 9] = [
    "#Original",
    "#Black and White",
    "#Blue Plaid",
    "#Solid Black",
    "#Heather Gray",
    "#Hearts",
    "#Pinstripes",
    "#Polka Dots",
    "#Gingham",
];

#[derive(Clone, Copy)]
pub(crate) struct Fit {
    waist: f32,
    low: f32,
}

pub(crate) fn is_slim(model: u64) -> bool {
    matches!(model, 0xa73c_86be_25b7_126d | 0xf26a_fa94_bce8_7eb7 | 0xe47d_a438_4aa7_1459 | 0xfbd1_78f2_d716_711a)
}

pub(crate) fn is_shorts(model: u64) -> bool {
    matches!(model, 0x9a9c_dfc0_d551_7af8 | 0xf3f8_a5e0_ff4d_841d | 0xd72e_a250_b9a9_ef34 | 0x88f5_0204_09e2_8677)
}

impl Fit {
    pub(crate) fn of(model: u64) -> Option<Self> {
        // Highest outer rim in bind space. Do not include the sewn boxer strip.
        let waist = match model {
            0xa9d4_c98f_5c94_c86b => 1.0122,
            0x9193_faeb_2596_688f => 0.9854,
            0xdda1_23e2_0d7d_7eb8 | 0xb247_aa16_f59e_37e3 => 1.0167,
            0xa9be_3285_6faa_a8cb | 0xe375_2bfb_853f_abd0 => 0.9856,
            0xa73c_86be_25b7_126d | 0xf26a_fa94_bce8_7eb7 => 1.0155,
            0xe47d_a438_4aa7_1459 => 0.9864,
            0xfbd1_78f2_d716_711a => 0.9889,
            0x9a9c_dfc0_d551_7af8 | 0xf3f8_a5e0_ff4d_841d => 1.013,
            0xd72e_a250_b9a9_ef34 => 1.015,
            0x88f5_0204_09e2_8677 => 1.0047,
            _ => return None,
        };
        Some(Self {
            waist,
            low: LOW_WAIST,
        })
    }

    pub(crate) fn waist(self) -> f32 {
        self.waist
    }

    pub(crate) fn default_position(self) -> f32 {
        1.0
    }

    pub(crate) fn position(self, colours: &[Colour], male: bool, model: u64) -> f32 {
        let Some(marker) = marker(colours, HEIGHT_KEY, male, model) else {
            return self.default_position();
        };
        let position = f32::from_bits(marker.base_rgb_bits[0]);
        if position.is_finite() {
            position.clamp(0., 1.)
        } else {
            self.default_position()
        }
    }

    pub(crate) fn shader(self, colours: &[Colour], male: bool, model: u64) -> [[f32; 4]; 2] {
        let position = self.position(colours, male, model);
        static TRACE: std::sync::Once = std::sync::Once::new();
        TRACE.call_once(|| {
            if std::env::var_os("SKATE2_TRACE_SOCKS").is_some() {
                eprintln!("Garment waist {position} model {model:x}");
            }
        });
        // The stock waistband is below the separate sewn-in strip.
        // The high stop must reproduce this cut without lifting either.
        let height = self.waist + (self.low - self.waist) * (1. - position);
        [[height - self.waist, self.waist, height, 1.], [0.; 4]]
    }
}

fn marker(colours: &[Colour], bank: i32, male: bool, model: u64) -> Option<&Colour> {
    let key = bank - i32::from(!male);
    colours
        .iter()
        .find(|c| c.key == key && c.model_id == model && c.material_id == 0)
}

fn write(custom: &mut CharacterCustomizations, bank: i32, model: u64, bits: u32) {
    let key = bank - i32::from(!custom.is_male);
    if let Some(item) = custom
        .colours
        .iter_mut()
        .find(|c| c.key == key && c.model_id == model && c.material_id == 0)
    {
        item.base_rgb_bits[0] = bits;
    } else {
        custom.colours.push(Colour {
            key,
            model_id: model,
            material_id: 0,
            base_rgb_bits: [bits, 0, 0],
            highlight_rgb_bits: [0; 3],
        });
        custom.colour_capacity = custom.colour_capacity.max(custom.colours.len() as u32);
    }
}

pub(crate) fn is_marker(colour: &Colour) -> bool {
    ((STYLE_KEY - 1..=HEIGHT_KEY).contains(&colour.key) && colour.material_id == 0)
        || is_cuff_marker(colour)
}

pub(crate) fn is_cuff_marker(colour: &Colour) -> bool {
    (CUFF_KEY - 1..=CUFF_KEY).contains(&colour.key)
        && colour.material_id == 0
        && crate::pants_cuffs::supported(colour.model_id)
}

pub(crate) fn reset_fit(custom: &mut CharacterCustomizations, model: u64) {
    custom.colours.retain(|colour| {
        colour.model_id != model
            || colour.material_id != 0
            || !matches!(colour.key, HEIGHT_KEY | CUFF_KEY)
    });
}

pub(crate) fn cuffs(colours: &[Colour], male: bool, model: u64) -> [u8; 2] {
    if !male || !crate::pants_cuffs::supported(model) {
        return [0; 2];
    }
    let bits = marker(colours, CUFF_KEY, male, model).map_or(0, |c| c.base_rgb_bits[0]);
    [(bits & 3) as u8, ((bits >> 2) & 3) as u8]
}

pub(crate) fn write_cuffs(
    custom: &mut CharacterCustomizations,
    model: u64,
    [left, right]: [u8; 2],
) {
    write(
        custom,
        CUFF_KEY,
        model,
        u32::from(left) | (u32::from(right) << 2),
    );
}

pub(crate) fn write_position(custom: &mut CharacterCustomizations, model: u64, position: f32) {
    write(custom, HEIGHT_KEY, model, position.clamp(0., 1.).to_bits());
}

pub(crate) fn underwear(colours: &[Colour], male: bool) -> u8 {
    marker(colours, STYLE_KEY, male, 0).map_or(0, |c| {
        if c.base_rgb_bits[0] < STYLES.len() as u32 {
            c.base_rgb_bits[0] as u8
        } else {
            0
        }
    })
}

pub(crate) fn write_underwear(custom: &mut CharacterCustomizations, style: u8) {
    write(custom, STYLE_KEY, 0, u32::from(style));
}

/// Only the standalone item needs exposed thigh clearance.
pub(crate) fn standalone(scene: &CharacterScene) -> bool {
    scene.customizations.as_ref().is_some_and(|c| c.is_male)
        && scene
            .components
            .iter()
            .filter(|p| p.name == "Pants")
            .filter_map(|p| p.models.first())
            .any(|m| m.asset_id == crate::underwear::MODEL)
}

/// Both existing fabric strips share one small texture so the editor can switch
/// styles live. When the beta pack is absent, use a stock blue plaid strip.
pub(crate) fn add_swatches(mounts: &MountSet, scene: &mut CharacterScene) {
    if scene.customizations.is_none()
        || !scene
            .components
            .iter()
            .filter(|c| c.name == "Pants")
            .flat_map(|c| &c.models)
            .any(|model| model.asset_id == crate::underwear::MODEL)
    {
        return;
    }
    let read = |id| {
        custom_graphics::artwork::read_logo(mounts, id)
            .ok()
            .filter(|image| image.width == 512 && image.height == 512)
    };
    let Some(retail) = read(RETAIL_CAMO) else {
        return;
    };
    let beta = read(BETA_CAMO);
    let (plaid, plaid_last) = if let Some(beta) = beta {
        (beta, 48)
    } else {
        let Some(plaid) = read(RETAIL_PLAID) else {
            return;
        };
        (plaid, 34)
    };
    let mut pixels = Vec::with_capacity(512 * 128);
    for (source, last) in [(&retail, 34), (&plaid, plaid_last)] {
        for row in 0_usize..64 {
            // Two duplicated rows at each edge protect the strips at small mips.
            let y = 5 + row.saturating_sub(2).min(59) * (last - 5) / 59;
            pixels.extend(
                source.pixels[y * 512..(y + 1) * 512]
                    .iter()
                    .map(|&[b, g, r, _]| [b, g, r, 255]),
            );
        }
    }
    let mut texture = NativeTexture {
        dictionary_index: 0,
        guid: SWATCH_ID,
        name: "underwear swatches".into(),
        texture_type: TextureType::TwoDimensional,
        endian: TextureEndian::None,
        width: 512,
        height: 128,
        depth: 1,
        mip_levels: 1,
        pixel_format: PIXEL_FORMAT_A8R8G8B8,
        packed_mips: false,
        mip_data_offset: 0,
        encoded_data: Vec::new(),
        linear_levels: Vec::new(),
    };
    custom_graphics::replace_texture(
        &mut texture,
        Image {
            gif: None,
            width: 512,
            height: 128,
            pixels,
        },
    );
    texture.linear_levels.truncate(4);
    texture.mip_levels = texture.linear_levels.len() as u32;
    scene.textures.push(CharacterTextureAsset {
        ce_motion: None, ce_maps: None,
        animation: None,
        source_asset_id: SWATCH_ID,
        loaded_asset_id: SWATCH_ID,
        entry_path: "underwear swatches".into(),
        texture,
    });
}
