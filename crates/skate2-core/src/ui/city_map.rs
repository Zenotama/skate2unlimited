//! New San Vanelona survey. Read only BAM's static simulation tiles, never the
//! live streaming pool. The same one-metre cells drive rendering and picking.
use super::pause_menu::PauseMenuInput;
use crate::{
    decoded_arena_asset::DecodedArenaAsset, simulation_collision_asset::SimulationCollisionAsset,
};
use skate2_formats::{
    mount::MountSet,
    rw4::Arena,
    stream::{AssetToc, CollectionMap, StreamFile, decode_arena},
};
use std::sync::{Arc, Once, OnceLock};

const BASE: &str = r"data\content\world\stream\BAM";
static SURVEY: OnceLock<Option<Survey>> = OnceLock::new();
static START: Once = Once::new();
pub const SIZE: usize = 4096;
const HALF: i32 = SIZE as i32 / 2;
const EMPTY: i16 = i16::MIN;
pub const IMAGE: &str = "unlimited_bam_relief.texture";

pub fn start(mounts: Arc<MountSet>) {
    START.call_once(|| {
        if std::thread::Builder::new()
            .name("City survey".into())
            .spawn(move || {
                let chart = Survey::read(&mounts);
                let _ = SURVEY.set(chart);
            })
            .is_err()
        {
            let _ = SURVEY.set(None);
        }
    });
}
pub fn survey() -> Option<&'static Survey> {
    SURVEY.get()?.as_ref()
}

pub struct Survey {
    height: Vec<i16>,
    material: Vec<u8>,
}
impl Survey {
    fn read(mounts: &MountSet) -> Option<Self> {
        let toc = AssetToc::parse(&mounts.read_path(&format!(r"{BASE}\BAM_Sim.xst")).ok()?).ok()?;
        let index =
            CollectionMap::parse(&mounts.read_path(&format!(r"{BASE}\BAM_Sim.xsm")).ok()?).ok()?;
        let lookup: std::collections::HashMap<_, _> =
            toc.assets.iter().map(|a| (a.id, a)).collect();
        let mut chart = Self {
            height: vec![EMPTY; SIZE * SIZE],
            material: vec![0; SIZE * SIZE],
        };
        let mut tiles = 0;
        for entry in &index.collections {
            let name = &entry.filename;
            if !name.to_ascii_lowercase().ends_with("_high") {
                continue;
            }
            let Ok(bytes) = mounts.read_path(&format!(r"{BASE}\{name}.xsf")) else {
                continue;
            };
            let Ok(stream) = StreamFile::parse(&bytes, entry.asset_count) else {
                continue;
            };
            tiles += 1;
            for block in &stream.assets {
                let Some(meta) = lookup.get(&block.id) else {
                    continue;
                };
                let Ok(resources) = decode_arena(&bytes[block.data_range.clone()]) else {
                    continue;
                };
                let Ok(arena) = Arena::parse(&resources.resources) else {
                    continue;
                };
                let Ok(asset) = SimulationCollisionAsset::from_decoded(DecodedArenaAsset {
                    asset_id: block.id,
                    asset_type: meta.asset_type,
                    asset_resource_descriptors: meta.resources,
                    resources,
                    arena,
                }) else {
                    continue;
                };
                for mesh in &asset.collision.meshes {
                    let Ok(tris) =
                        crate::static_ground_pool::mesh_trajectory_triangles_in_native_order(
                            mesh,
                            &OnceLock::new(),
                            mesh.bounding_box_min,
                            mesh.bounding_box_max,
                        )
                    else {
                        continue;
                    };
                    for t in tris {
                        chart.stamp(t.vertices, ((t.surface_id.unwrap_or_default() >> 7) & 31) as u8)
                    }
                }
            }
        }
        let cells = chart.height.iter().filter(|&&y| y != EMPTY).count();
        eprintln!("city survey: {tiles} tiles, {cells} square metres");
        (cells > 0).then_some(chart)
    }
    fn stamp(&mut self, v: [[f32; 3]; 3], mat: u8) {
        let [a, b, c] = v;
        let n = crate::static_ground_pool::triangle_normal(v);
        if n[1] < 0.45 {
            return;
        }
        let det = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
        let bounds = |i: usize| {
            (a[i].min(b[i]).min(c[i]).ceil().max(-HALF as f32) as i32)
                ..=(a[i].max(b[i]).max(c[i]).floor().min((HALF - 1) as f32) as i32)
        };
        for z in bounds(2) {
            for x in bounds(0) {
                let (u, w) = (x as f32 - a[0], z as f32 - a[2]);
                let p = (u * (c[2] - a[2]) - w * (c[0] - a[0])) / det;
                let q = (w * (b[0] - a[0]) - u * (b[2] - a[2])) / det;
                if p.min(q) < -0.00001 || p + q > 1.00001 {
                    continue;
                }
                let y = ((a[1] + p * (b[1] - a[1]) + q * (c[1] - a[1])) * 64.).round() as i16;
                let i = (z + HALF) as usize * SIZE + (x + HALF) as usize;
                if y > self.height[i] {
                    self.height[i] = y;
                    self.material[i] = mat
                }
            }
        }
    }
    pub fn pixels(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(SIZE * SIZE * 4);
        for (i, &y) in self.height.iter().enumerate() {
            if y == EMPTY {
                out.extend([52, 38, 23, 255]);
                continue;
            }
            if matches!(self.material[i], 6 | 12) {
                out.extend([78, 58, 27, 255]);
                continue;
            }
            let shade = |offset| {
                self.height
                    .get(i.wrapping_sub(offset))
                    .filter(|v| **v != EMPTY)
                    .map_or(-38., |h| ((y as f32 - *h as f32) * 0.9).clamp(-43., 38.))
            };
            let light = 109.
                + (y as f32 / 100.).clamp(-12., 54.)
                + shade(1)
                + shade(SIZE)
                + f32::from(self.material[i] % 7) * 4.;
            out.extend([
                (light + 9.) as u8,
                (light + 6.) as u8,
                (light - 12.) as u8,
                255,
            ]);
        }
        out
    }
    fn landing(&self, [x, z]: [f32; 2]) -> Option<[f32; 3]> {
        let (x, z) = (x.round() as i32, z.round() as i32);
        if x.abs() >= HALF - 1 || z.abs() >= HALF - 1 {
            return None;
        }
        let i = (z + HALF) as usize * SIZE + (x + HALF) as usize;
        let y = self.height[i];
        if y == EMPTY || matches!(self.material[i], 6 | 12)
            || [i - 1, i + 1, i - SIZE, i + SIZE, i-SIZE-1, i-SIZE+1, i+SIZE-1, i+SIZE+1]
                .iter()
                .any(|&j| matches!(self.material[j], 6 | 12) || self.height[j].abs_diff(y) > 31)
        {
            return None;
        }
        Some([x as f32, y as f32 / 64. + 0.18, z as f32])
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cursor {
    pub player: [f32; 2],
    pub at: [f32; 2],
    pub preview: Option<[f32; 3]>,
    pub radius: f32,
    pub layer: u8,
    pub classic: bool,
    pub rejected: bool,
}
impl Cursor {
    pub fn new(player: [f32; 2]) -> Self {
        Self {
            player,
            at: player,
            preview: None,
            radius: 520.,
            layer: 0,
            classic: false,
            rejected: false,
        }
    }
    pub fn status(self) -> &'static str {
        if self.preview.is_some() {
            "Confirm destination"
        } else if SURVEY.get().is_none() {
            "Surveying city..."
        } else if survey().is_none() {
            "Survey unavailable"
        } else if self.rejected || survey().and_then(|s| s.landing(self.at)).is_none() {
            "Choose flatter ground"
        } else {
            "Preview destination"
        }
    }
    pub(crate) fn update(&mut self, input: PauseMenuInput) -> Option<[f32; 3]> {
        if input.misc {
            self.layer = (self.layer + 1)
                % if crate::cut_activities::stops().is_empty() {
                    3
                } else {
                    4
                };
        }
        if input.right_click {
            self.at = self.player;
            self.preview = None;
            self.radius = 520.;
            return None;
        }
        self.radius = (self.radius * (1. + 0.036 * (input.triggers[0] - input.triggers[1])))
            .clamp(28., HALF as f32);
        if input.cancel {
            self.preview = None;
            return None;
        }
        let mut moved = false;
        for (i, value) in [input.morph_axis, -input.left_stick_y]
            .into_iter()
            .enumerate()
        {
            if value.abs() > 0.19 {
                self.at[i] =
                    (self.at[i] + value.powi(3) * self.radius * 0.017).clamp(2.-HALF as f32, HALF as f32-2.);
                moved = true;
            }
        }
        if moved {
            self.preview = None;
            self.rejected = false;
        } else if input.select {
            if let Some(pos) = self.preview.take() {
                return Some(pos);
            }
            self.preview = survey()?.landing(self.at);
            if let Some([x, _, z]) = self.preview {
                self.at = [x, z];
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landing_requires_dry_level_ground_around_the_center() {
        let mut chart = Survey {
            height: vec![0; SIZE * SIZE],
            material: vec![0; SIZE * SIZE],
        };
        let i = HALF as usize * (SIZE + 1);
        assert_eq!(chart.landing([0.1, -0.2]), Some([0., 0.18, 0.]));
        for water in [6, 12] {
            for index in [i, i - SIZE + 1, i + 1] {
                chart.material[index] = water;
                assert!(chart.landing([0., 0.]).is_none());
                chart.material[index] = 0;
            }
        }
        chart.height[i + SIZE] = 32;
        assert!(chart.landing([0., 0.]).is_none());
        chart.height[i + SIZE] = EMPTY;
        assert!(chart.landing([0., 0.]).is_none());
        assert!(chart.landing([-2048., 0.]).is_none());
    }

    #[test]
    fn cancel_move_and_recenter_invalidate_confirmation() {
        for input in [
            PauseMenuInput { cancel: true, ..Default::default() },
            PauseMenuInput { morph_axis: 1., select: true, ..Default::default() },
            PauseMenuInput { right_click: true, ..Default::default() },
        ] {
            let mut cursor = Cursor::new([100., 250.]);
            cursor.preview = Some([10., -24., 20.]);
            assert_eq!(cursor.update(input), None);
            assert!(cursor.preview.is_none());
        }
    }
}
