//! Unlimited tattoos occupy independent UV squares. CE samples both limbs
//! from one sheet. Project the local brush onto the corresponding island
//! before compression, including each frame of a moving design.
use super::Image;
use crate::unlimited_tattoos::placement::{Ink, Placement};

#[derive(Clone, Copy, Debug)]
pub(super) struct Chart {
    pub zone: u8,
    pub pose: Placement,
}

impl Chart {
    // Centres and extents from the secondary UVs of bicep-down and
    // thigh-down meshes. Include a small guard band around each island.
    pub fn transform(self) -> [f32; 3] {
        match self.zone {
            0 => [1. / 0.344, 0.244, -0.334],
            1 => [1. / 0.344, -0.244, -0.334],
            2 => [1. / 0.46, 0.255, 0.29],
            4 => [1. / 0.49, 0.25, -0.247],
            5 => [1. / 0.49, -0.25, -0.247],
            _ => unreachable!(),
        }
    }

    fn local(self, [x, y]: [f32; 2]) -> Option<[f32; 2]> {
        let [scale, dx, dy] = self.transform();
        let u = 0.5 - dx + (x - 0.5) / scale;
        let v = 0.5 - dy + (y - 0.5) / scale;
        // Fits between corresponding bind-space points on the two games'
        // average meshes. The circumferential seams differ on each arm.
        let (u, v) = match self.zone {
            0 => (1.619 - 3.917 * u, 2.994 * v - 2.016),
            1 => (3.732 * u - 2.145, 2.983 * v - 1.979),
            // Whole-torso secondary UVs to surface::upper_body's
            // normalized bind-space square. Front is the upper left island.
            2 => return Some([2.176 * u - 0.033, 2.235 * v + 0.076]),
            4 => (2.94 * u - 0.23, 2.30 * v - 1.204),
            5 => (2.94 * (1. - u) - 0.23, 2.29 * v - 1.184),
            _ => unreachable!(),
        };
        if !(0.0..=1.).contains(&v) {
            return None;
        }
        let u = if self.zone < 2 {
            if !(-0.1..1.22).contains(&u) {
                return None;
            }
            (u - 0.043).rem_euclid(0.93) + 0.043
        } else {
            if !(0.0..=1.).contains(&u) {
                return None;
            }
            u
        };
        Some([u, v])
    }

    pub fn render(self, image: Image, side: usize) -> Option<Image> {
        let ink = Ink::new(image)?;
        let brush = ink.brush(self.pose, [None, None]);
        let mut pixels = Vec::with_capacity(side * side);
        for y in 0..side {
            for x in 0..side {
                let st = [x, y].map(|i| (i as f32 + 0.5) / side as f32);
                pixels.push(self.local(st).map_or([0; 4], &brush));
            }
        }
        Some(Image {
            width: side,
            height: side,
            pixels,
            gif: None,
        })
    }

    // Same centered 2:1 canvas as Edit Skater's fit_frame, at page resolution.
    pub fn moving(self, frame: &image::RgbaImage, side: usize) -> Option<Image> {
        let mut canvas = Image {
            width: side * 2,
            height: side,
            pixels: vec![[0; 4]; 2 * side * side],
            gif: Some([].into()),
        };
        let left = (canvas.width - frame.width() as usize) / 2;
        let top = (canvas.height - frame.height() as usize) / 2;
        for (x, y, p) in frame.enumerate_pixels() {
            let [r, g, b, a] = p.0;
            canvas.pixels[(top + y as usize) * canvas.width + left + x as usize] = [b, g, r, a];
        }
        self.render(canvas, side)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chest_uses_the_front_island_and_preserves_placement() {
        let chart = Chart { zone: 2, pose: Placement::default() };
        let [gain, x, y] = chart.transform();
        assert!(x > 0.5 / gain && y > 0.5 / gain);
        let [u, v] = chart.local([0.5, 0.5]).unwrap();
        assert!((u - 0.5).abs() < 0.01 && (v - 0.5).abs() < 0.05);
        let frame = image::RgbaImage::from_pixel(128, 128, image::Rgba([80, 10, 90, 255]));
        let im = chart.moving(&frame, 128).unwrap();
        assert!(im.pixels[64 * 128 + 64][3] > 0);
        assert_eq!(im.pixels[0][3], 0);
    }

    #[test]
    fn full_sleeve_reaches_both_ends_without_touching_the_other_arm() {
        for zone in [0, 1] {
            let mut chart = Chart {
                zone,
                pose: Placement::default(),
            };
            let frame = image::RgbaImage::from_pixel(128, 128, image::Rgba([100, 50, 75, 255]));
            let coverage = |chart: Chart| {
                let im = chart.moving(&frame, 128).unwrap();
                im.pixels
                    .chunks_exact(128)
                    .filter(|row| row.iter().any(|p| p[3] != 0))
                    .count()
            };
            assert!(coverage(chart) < 50);
            chart.pose.scale = 268;
            assert!(coverage(chart) > 105);
            let [gain, x, _] = chart.transform();
            assert!(x.abs() > 0.5 / gain);
        }
    }
}
