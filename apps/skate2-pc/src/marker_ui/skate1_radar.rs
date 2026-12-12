//! Skate 1's local radar movie, map tiles and painted districts.
use super::{
    Batch, Colour, assets::{Assets, textures}, clips::Clip, flatten_projected,
};
use crate::gpu_renderer::RenderResult;
use skate2_core::{hud_theme::Map, ui::minimap::Frame};
use skate2_formats::{apt::Matrix, mount::MountedBig};
use std::{collections::BTreeMap, time::{Duration, Instant}};

const TILE: f32 = 128.;
const SCALE: f32 = 1.0562;
const RADIUS: f32 = TILE * SCALE / 2.;
const FEATHER: f32 = 5.;
const MOVIE_TICK: Duration = Duration::from_millis(16);

const ARROW: &str = "skate1_minimap_arrow.texture";
const NORTH: &str = "skate1_minimap_north.texture";
type Tiles = BTreeMap<[i32; 2], String>;
type Districts = BTreeMap<[i32; 2], (Vec<u8>, Vec<u8>)>;

pub(super) struct Radar {
    movie: usize,
    tiles: Tiles,
    districts: Districts,
    english: BTreeMap<&'static str, Vec<u16>>,
}

impl Radar {
    pub(super) fn load(assets: &mut Assets, pack: &MountedBig, movie: usize, tiles: Tiles) -> RenderResult<Self> {
        for mut icon in textures(&pack.read_path(r"data\maps\minimap.rx2")?)? {
            let key = icon.name.to_ascii_lowercase();
            let name = match key.rsplit(['\\', '/']).next() {
                Some("mini_icon_arrow.texture") => ARROW,
                Some("mini_icon_north.texture") => NORTH,
                _ => continue,
            };
            icon.name = name.into();
            assets.textures.insert(name.into(), icon);
        }
        let mut districts = BTreeMap::new();
        let bytes = pack.read_path(r"data\skate1hud\districts.bin")?;
        let mut rows = bytes.as_slice();
        while !rows.is_empty() {
            let header = rows.get(..16).ok_or("truncated radar district record")?;
            let x = i32::from_be_bytes(header[..4].try_into()?);
            let z = i32::from_be_bytes(header[4..8].try_into()?);
            let tree = u32::from_be_bytes(header[8..12].try_into()?) as usize;
            let dictionary = u32::from_be_bytes(header[12..16].try_into()?) as usize;
            let end = 16 + tree;
            let next = end + dictionary;
            let record = rows.get(..next).ok_or("truncated radar district tile")?;
            districts.insert([x, z], (record[16..end].to_vec(), record[end..].to_vec()));
            rows = &rows[next..];
        }
        let mut english = BTreeMap::new();
        for key in [
            "ID_DISTRICT_SUBURBS", "ID_DISTRICT_URBAN", "ID_DISTRICT_FINANCIAL",
            "ID_DISTRICT_OLDTOWN", "ID_DISTRICT_OUTSKIRTS",
        ] {
            if let Ok(text) = pack.read_path(&format!(r"data\skate1hud\english\{key}.txt")) {
                english.insert(key, std::str::from_utf8(&text)?.encode_utf16().collect());
            }
        }
        Ok(Self { movie, tiles, districts, english })
    }

    pub(super) fn draw(
        &self, assets: &Assets, clock: &mut Option<RadarClock>, frame: &Frame,
        heading: f32, hiding: bool, mode: Map, matrix: Matrix, size: (u32, u32),
        out: &mut Vec<Batch>,
    ) -> RenderResult<bool> {
        let position = frame.position;
        if size.0 == 0 || size.1 == 0
            || !position.into_iter().chain(frame.velocity).chain([heading]).all(f32::is_finite)
        {
            return Ok(false);
        }
        let radius = RADIUS / (SCALE * 0.6);
        let [x, z] = position;
        let in_range = (grid(z - radius)..=grid(z + radius)).any(|row| {
            (grid(x - radius)..=grid(x + radius)).any(|column| self.tiles.contains_key(&[column, row]))
        });
        if !in_range {
            *clock = None;
            return Ok(true);
        }
        let speed = frame.velocity.into_iter().map(|v| v * v).sum::<f32>().sqrt();
        let (frame, zoom, transition) = advance(clock, hiding, speed);
        if frame == 19 { return Ok(true); }
        let mut clip = Clip::static_frame(assets, self.movie, 0, frame, 0)?;
        let Some(map) = clip.children.values().find(|child| child.entry.name.as_deref() == Some("mcMiniMap")) else {
            return Ok(false);
        };
        let [x, y] = [map.entry.matrix.tx, map.entry.matrix.ty];
        let aspect = size.0 as f32 / size.1 as f32;
        let view = RadarView {
            player: position,
            center: [matrix.a * x + matrix.c * y + matrix.tx, matrix.b * x + matrix.d * y + matrix.ty],
            heading,
            zoom,
            fit: [((16. / 9.) / aspect).min(1.), (aspect / (16. / 9.)).min(1.)],
            alpha: (map.entry.colour_scale >> 24) as f32 / 255.,
            square: mode == Map::Square,
        };
        let tiles = view.tiles(&self.tiles, out);
        if tiles == 0 { return Ok(true); }
        view.compass(out);
        for name in ["mcMiniMap", "mcFilmindicator"] {
            if let Ok(child) = clip.named(&[name]) { child.visible = false; }
        }
        let district = (!view.square).then(|| self.district(position)).flatten();
        if let Ok(name) = clip.named(&["mcDistrictName"]) {
            name.visible = district.is_some();
            if let (Some(label), Ok(text)) = (district, name.named(&["districtText"])) {
                text.text = Some(label.to_vec());
            }
        }
        flatten_projected(assets, &clip, matrix, Colour::default(), size, out, true, None)?;
        if transition && std::env::var_os("SKATE1_HUD_TRACE").is_some() {
            eprintln!("Skate 1 radar: frame {frame}, position {position:?}, heading {heading:.3}, speed {speed:.2}, zoom {zoom:.3}, {tiles} tiles, district {:?}",
                district.map(String::from_utf16_lossy));
        }
        Ok(true)
    }

    fn district(&self, position: [f32; 2]) -> Option<&[u16]> {
        let region = self.districts.get(&position.map(grid)).and_then(|(tree, dictionary)| {
            skate2_core::skate1_city::radar_district_region(tree, dictionary, position)
        });
        let key = match region {
            Some(0x2e) => "ID_DISTRICT_SUBURBS",
            Some(0x35) => "ID_DISTRICT_URBAN",
            Some(0x2d | 0x8f) => "ID_DISTRICT_FINANCIAL",
            Some(0x33 | 0x90) => "ID_DISTRICT_OLDTOWN",
            _ => "ID_DISTRICT_OUTSKIRTS",
        };
        self.english.get(key).map(Vec::as_slice)
    }
}

fn grid(value: f32) -> i32 {
    (value / TILE).floor() as i32
}

pub(super) struct RadarClock {
    started: Instant,
    last: Instant,
    hiding: bool,
    zoom: f32,
}

fn zoom_target(speed: f32) -> f32 {
    let progress = ((speed - 2.8) / (7.5 - 2.8)).clamp(0., 1.);
    1. - 0.2 * (1. - (progress * std::f32::consts::PI).cos())
}

fn advance(clock: &mut Option<RadarClock>, hiding: bool, speed: f32) -> (usize, f32, bool) {
    let now = Instant::now();
    let new = clock.is_none();
    let clock = clock.get_or_insert_with(|| RadarClock {
        started: now,
        last: now,
        hiding,
        zoom: 1.,
    });
    let elapsed = now - clock.last;
    let transition = new || hiding != clock.hiding || elapsed > Duration::from_millis(400);
    if transition {
        clock.hiding = hiding;
        clock.started = now;
    }
    clock.last = now;
    clock.zoom += (zoom_target(speed) - clock.zoom) * (0.8 * elapsed.as_secs_f32()).min(1.);
    let frame = ((now - clock.started).as_millis() / MOVIE_TICK.as_millis()) as usize;
    (
        if hiding {
            10 + frame.min(9)
        } else {
            1 + frame.min(8)
        },
        clock.zoom,
        transition,
    )
}

#[derive(Clone, Copy, Default)]
struct Sample {
    world: [f32; 2],
    alpha: f32,
}

impl Sample {
    fn mix(self, rhs: Self, amount: f32) -> Self {
        Self {
            world: std::array::from_fn(|i| self.world[i] + (rhs.world[i] - self.world[i]) * amount),
            alpha: self.alpha + (rhs.alpha - self.alpha) * amount,
        }
    }
}

fn clip_edge(
    input: &[Sample],
    output: &mut [Sample; 8],
    axis: usize,
    edge: f32,
    sign: f32,
) -> usize {
    let Some(&last) = input.last() else { return 0 };
    let mut count = 0;
    let mut previous = last;
    for &next in input {
        let a = (previous.world[axis] - edge) * sign;
        let b = (next.world[axis] - edge) * sign;
        if (a >= 0.) != (b >= 0.) {
            output[count] = previous.mix(next, a / (a - b));
            count += 1;
        }
        if b >= 0. {
            output[count] = next;
            count += 1;
        }
        previous = next;
    }
    count
}

fn rotate([x, y]: [f32; 2], (sin, cos): (f32, f32)) -> [f32; 2] {
    [cos * x - sin * y, sin * x + cos * y]
}

struct RadarView {
    player: [f32; 2],
    center: [f32; 2],
    heading: f32,
    zoom: f32,
    fit: [f32; 2],
    alpha: f32,
    square: bool,
}

impl RadarView {
    fn vertex(&self, [x, y]: [f32; 2], [u, v]: [f32; 2], alpha: f32) -> [f32; 10] {
        [
            ((x + self.center[0]) / 640. - 1.) * self.fit[0],
            (1. - (y + self.center[1]) / 360.) * self.fit[1],
            0.,
            1.,
            u,
            v,
            1.,
            1.,
            1.,
            self.alpha * alpha,
        ]
    }

    fn tiles(&self, tiles: &Tiles, out: &mut Vec<Batch>) -> usize {
        const SEGMENTS: usize = 64;
        const STEPS: usize = 5;
        let units = SCALE * self.zoom;
        let radius = RADIUS
            * if self.square {
                std::f32::consts::SQRT_2
            } else {
                1.
            }
            / units;
        let projected_heading = self.heading.sin_cos();
        let mut rings = [[Sample::default(); SEGMENTS]; STEPS + 1];
        for (ring, vertices) in rings.iter_mut().enumerate().filter(|_| !self.square) {
            let progress = ring as f32 / STEPS as f32;
            let r = (RADIUS - FEATHER * (1. - progress)) / units;
            let alpha = 1. - progress * progress * (3. - 2. * progress);
            for (i, vertex) in vertices.iter_mut().enumerate() {
                // World-space disc, so UVs stay registered when the stage rotates.
                let a = i as f32 * std::f32::consts::TAU / SEGMENTS as f32;
                let (sin, cos) = a.sin_cos();
                *vertex = Sample {
                    world: [self.player[0] + r * cos, self.player[1] + r * sin],
                    alpha,
                };
            }
        }
        let [px, pz] = self.player;
        let quad = [
            [-RADIUS, -RADIUS],
            [RADIUS, -RADIUS],
            [RADIUS, RADIUS],
            [-RADIUS, RADIUS],
        ];
        let square = quad.map(|point| {
            let [x, z] = rotate(point, (-projected_heading.0, projected_heading.1));
            Sample {
                world: [px + x / units, pz + z / units],
                alpha: 0.67,
            }
        });
        if self.square {
            let vertices = [0, 1, 2, 0, 2, 3]
                .map(|i| {
                    let mut vertex = self.vertex(quad[i], [0.; 2], 0.8);
                    vertex[6..9].fill(0.);
                    vertex
                })
                .to_vec();
            out.push(Batch {
                texture: None,
                wrapped: false,
                vertices,
            });
        }
        let mut drawn = 0;
        for z in grid(pz - radius)..=grid(pz + radius) {
            for x in grid(px - radius)..=grid(px + radius) {
                let Some(texture) = tiles.get(&[x, z]) else {
                    continue;
                };
                let [left, top] = [x as f32 * TILE, z as f32 * TILE];
                let mut vertices = Vec::new();
                let emit = |triangle: [Sample; 3], vertices: &mut Vec<[f32; 10]>| {
                    let mut first = [Sample::default(); 8];
                    let mut second = [Sample::default(); 8];
                    let n = clip_edge(&triangle, &mut first, 0, left, 1.);
                    let n = clip_edge(&first[..n], &mut second, 0, left + TILE, -1.);
                    let n = clip_edge(&second[..n], &mut first, 1, top, 1.);
                    let n = clip_edge(&first[..n], &mut second, 1, top + TILE, -1.);
                    let vertex = |p: Sample| {
                        let [x, z] = p.world;
                        let xy = rotate([(x - px) * units, (z - pz) * units], projected_heading);
                        self.vertex(xy, [(x - left) / TILE, (z - top) / TILE], p.alpha)
                    };
                    for i in 1..n.saturating_sub(1) {
                        vertices.extend([
                            vertex(second[0]),
                            vertex(second[i]),
                            vertex(second[i + 1]),
                        ]);
                    }
                };
                if self.square {
                    emit([square[0], square[1], square[2]], &mut vertices);
                    emit([square[0], square[2], square[3]], &mut vertices);
                }
                for i in (0..SEGMENTS).filter(|_| !self.square) {
                    let j = (i + 1) % SEGMENTS;
                    emit(
                        [
                            Sample {
                                world: self.player,
                                alpha: 1.,
                            },
                            rings[0][i],
                            rings[0][j],
                        ],
                        &mut vertices,
                    );
                    for pair in rings.windows(2) {
                        let [inner, outer] = [&pair[0], &pair[1]];
                        emit([inner[i], outer[i], outer[j]], &mut vertices);
                        emit([inner[i], outer[j], inner[j]], &mut vertices);
                    }
                }
                if !vertices.is_empty() {
                    drawn += 1;
                    out.push(Batch {
                        texture: Some(texture.clone()),
                        wrapped: false,
                        vertices,
                    });
                }
            }
        }
        drawn
    }

    fn icon(
        &self,
        out: &mut Vec<Batch>,
        texture: &str,
        offset: [f32; 2],
        half: f32,
        angle: f32,
        alpha: f32,
    ) {
        let corners = [[-half, -half], [half, -half], [half, half], [-half, half]];
        let uv = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
        let rotation = angle.sin_cos();
        let vertices = [0, 1, 2, 0, 2, 3]
            .into_iter()
            .map(|i| {
                let [x, y] = rotate(corners[i], rotation);
                self.vertex([offset[0] + x, offset[1] + y], uv[i], alpha)
            })
            .collect();
        out.push(Batch {
            texture: Some(texture.into()),
            wrapped: false,
            vertices,
        });
    }

    fn compass(&self, out: &mut Vec<Batch>) {
        let delta = rotate(
            [-self.player[0], -4500. - self.player[1]],
            self.heading.sin_cos(),
        );
        let angle = delta[0].atan2(-delta[1]);
        let rim = rotate(
            [46. - 32. * 0.33; 2],
            (angle + std::f32::consts::PI).sin_cos(),
        );
        let alpha = ((delta[0].hypot(delta[1]) * self.zoom - 5.) / 45.).clamp(0., 1.);
        self.icon(
            out,
            NORTH,
            rim,
            32. * 0.33,
            angle + std::f32::consts::PI + 2.1627,
            alpha,
        );
        self.icon(out, ARROW, [0.; 2], 8., 0., 1.);
    }
}
