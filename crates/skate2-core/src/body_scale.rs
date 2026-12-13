//! Unlimited's visual body proportions for the local custom skater.
use crate::animation::AnimationMatrix;
use skate2_formats::andale::AndaleHierarchy;
use std::{fs, io, path::PathBuf};

const STOCK: u8 = 100;

#[derive(Clone, Copy)]
pub(crate) enum Dimension {
    Height,
    Width,
    Depth,
    Head,
}

const DIMENSIONS: [Dimension; 4] = [
    Dimension::Height,
    Dimension::Width,
    Dimension::Depth,
    Dimension::Head,
];

impl Dimension {
    fn limits(self) -> (u8, u8) {
        match self {
            Self::Height => (94, 106),
            Self::Width | Self::Depth | Self::Head => (90, 110),
        }
    }

    pub(crate) fn slider_value(self, percent: u8) -> i32 {
        let (min, max) = self.limits();
        i32::from(percent - min) * 100 / i32::from(max - min)
    }

    fn parse(self, value: Option<&str>) -> u8 {
        let (min, max) = self.limits();
        value
            .and_then(|word| word.parse::<u8>().ok())
            .filter(|value| (min..=max).contains(value))
            .unwrap_or(STOCK)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Scales([u8; 4]);

impl Default for Scales {
    fn default() -> Self {
        Self([STOCK; 4])
    }
}

impl Scales {
    pub(crate) fn get(self, dimension: Dimension) -> u8 {
        self.0[dimension as usize]
    }

    pub(crate) fn step(&mut self, dimension: Dimension, forward: bool) {
        let (min, max) = dimension.limits();
        let value = &mut self.0[dimension as usize];
        *value = if forward {
            (*value + 1).min(max)
        } else {
            (*value - 1).max(min)
        };
    }

    fn delta(self, dimension: Dimension) -> f32 {
        f32::from(i16::from(self.get(dimension)) - i16::from(STOCK)) / 100.0
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Preferences([Scales; 2]);

impl Preferences {
    pub(crate) fn load() -> Self {
        let root = save_root();
        let mut result = Self::default();
        if let Ok(contents) = fs::read_to_string(root.join("skate2-body-scale.txt")) {
            for (scales, line) in result.0.iter_mut().zip(contents.lines()) {
                let mut fields = line.split_whitespace();
                scales.0 = DIMENSIONS.map(|dimension| dimension.parse(fields.next()));
            }
        } else if let Ok(contents) = fs::read_to_string(root.join("skate2-body-height.txt")) {
            let mut heights = contents.split_whitespace();
            for scales in &mut result.0 {
                scales.0[Dimension::Height as usize] = Dimension::Height.parse(heights.next());
            }
        }
        result
    }

    pub(crate) fn save(self) -> io::Result<()> {
        let root = save_root();
        fs::create_dir_all(&root)?;
        let temporary = root.join("skate2-body-scale.tmp");
        let [male, female] = self
            .0
            .map(|Scales([height, width, depth, head])| format!("{height} {width} {depth} {head}"));
        fs::write(&temporary, format!("{male}\n{female}\n"))?;
        fs::rename(temporary, root.join("skate2-body-scale.txt"))
    }

    pub(crate) fn get(self, male: bool) -> Scales {
        self.0[usize::from(!male)]
    }

    pub(crate) fn get_mut(&mut self, male: bool) -> &mut Scales {
        &mut self.0[usize::from(!male)]
    }
}

fn save_root() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT").map_or_else(|| PathBuf::from("saves"), PathBuf::from)
}

type Point = [f32; 3];

#[derive(Clone, Copy)]
struct Anchor {
    bone: usize,
    bind: Point,
}

impl Anchor {
    fn posed(self, pose: &[AnimationMatrix]) -> Option<Point> {
        let matrix = pose.get(self.bone)?;
        let [x, y, z] = self.bind;
        Some(std::array::from_fn(|i| {
            x * matrix[i] + y * matrix[4 + i] + z * matrix[8 + i] + matrix[12 + i]
        }))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Region {
    Body,
    Shin,
    Foot,
    Head,
}

#[derive(Clone)]
pub(crate) struct Rig {
    regions: Vec<Region>,
    toes: [Option<Anchor>; 2],
    head: Option<Anchor>,
    horizontal: Option<[Point; 2]>,
}

impl Rig {
    pub(crate) fn new(hierarchy: &AndaleHierarchy, inverse: &[AnimationMatrix]) -> Self {
        let find = |name: &str| {
            hierarchy
                .bone_names
                .iter()
                .position(|bone| bone.eq_ignore_ascii_case(name))
        };
        let anchor = |bone: usize| {
            Some(Anchor {
                bone,
                bind: crate::board_size::bind_origin(inverse.get(bone)?)?,
            })
        };
        let head = find("Head");
        let feet = [find("LeftFoot"), find("RightFoot")];
        let shins = [find("LeftLeg"), find("RightLeg")];
        let regions = hierarchy
            .bone_names
            .iter()
            .enumerate()
            .map(|(index, _)| {
                let mut joint = Some(index);
                // Resolve the recorded parents once per rig, including separate
                // animation parts for the face and hair.
                for _ in 0..hierarchy.parents.len() {
                    let Some(bone) = joint else { break };
                    if joint == head {
                        return Region::Head;
                    }
                    if feet.contains(&joint) {
                        return Region::Foot;
                    }
                    if shins.contains(&joint) {
                        return Region::Shin;
                    }
                    joint = hierarchy
                        .parents
                        .get(bone)
                        .and_then(|&parent| usize::try_from(parent).ok());
                }
                Region::Body
            })
            .collect();
        let horizontal = find("Hips")
            .and_then(|bone| inverse.get(bone))
            .and_then(|hips| {
                // Model bind space is X across the body and Z front to back. The
                // inverse hips rotation puts those axes in the published pose's space.
                Some([
                    unit([hips[0], hips[1], hips[2]])?,
                    unit([hips[8], hips[9], hips[10]])?,
                ])
            });
        Self {
            regions,
            toes: [
                find("LeftToeBase").or(feet[0]).and_then(anchor),
                find("RightToeBase").or(feet[1]).and_then(anchor),
            ],
            head: head.and_then(anchor),
            horizontal,
        }
    }

    pub(crate) fn deform(
        &self,
        scales: Scales,
        pose: &[AnimationMatrix],
        hips: &AnimationMatrix,
    ) -> Option<Vec<AnimationMatrix>> {
        if scales == Scales::default() {
            return None;
        }
        let up = [hips[1], hips[5], hips[9]];
        let height = active(scales.delta(Dimension::Height)).and_then(|delta| {
            let anchor = self
                .toes
                .iter()
                .flatten()
                .filter_map(|toe| toe.posed(pose))
                .map(|toe| dot(up, toe))
                .reduce(f32::min)?;
            Some(Stretch {
                axis: up,
                anchor,
                delta,
            })
        });
        let planar = self.horizontal.map_or([None, None], |axes| {
            [Dimension::Width, Dimension::Depth].map(|dimension| {
                let axis = axes[usize::from(matches!(dimension, Dimension::Depth))];
                active(scales.delta(dimension)).map(|delta| Stretch {
                    axis,
                    anchor: 0.0,
                    delta,
                })
            })
        });
        let head_pivot = self.head.and_then(|anchor| anchor.posed(pose));
        let head_delta = scales.delta(Dimension::Head);
        let head_offset: Option<Point> = head_pivot.map(|pivot| {
            std::array::from_fn(|i| {
                planar
                    .iter()
                    .flatten()
                    .map(|axis| axis.offset(pivot) * axis.axis[i])
                    .sum()
            })
        });
        let mut output = pose.to_vec();
        for (matrix, region) in output.iter_mut().zip(&self.regions) {
            match region {
                Region::Head => {
                    if let Some(pivot) = head_pivot {
                        for (column, lanes) in matrix.chunks_exact_mut(4).enumerate() {
                            for i in 0..3 {
                                let origin = if column == 3 { pivot[i] } else { 0.0 };
                                lanes[i] += (lanes[i] - origin) * head_delta;
                            }
                        }
                    }
                    if let Some(offset) = head_offset {
                        for (lane, shift) in matrix[12..15].iter_mut().zip(offset) {
                            *lane += shift;
                        }
                    }
                }
                Region::Body | Region::Shin => {
                    // Taper to the unchanged foot pose so a wider stance mesh
                    // does not slide the shoes away from the board contacts.
                    let weight = if *region == Region::Shin { 0.5 } else { 1.0 };
                    for axis in planar.iter().flatten() {
                        axis.apply(matrix, weight);
                    }
                }
                Region::Foot => {}
            }
            if let Some(height) = &height {
                height.apply(matrix, 1.0);
            }
        }
        Some(output)
    }
}

fn active(delta: f32) -> Option<f32> {
    (delta != 0.0).then_some(delta)
}

struct Stretch {
    axis: Point,
    anchor: f32,
    delta: f32,
}

impl Stretch {
    fn offset(&self, point: Point) -> f32 {
        (dot(self.axis, point) - self.anchor) * self.delta
    }

    fn apply(&self, matrix: &mut AnimationMatrix, weight: f32) {
        for (column, lanes) in matrix.chunks_exact_mut(4).enumerate() {
            let direction = [lanes[0], lanes[1], lanes[2]];
            let offset = if column == 3 {
                self.offset(direction)
            } else {
                dot(self.axis, direction) * self.delta
            };
            for (lane, axis) in lanes.iter_mut().zip(self.axis) {
                *lane += axis * offset * weight;
            }
        }
    }
}

fn dot(a: Point, b: Point) -> f32 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}

fn unit(v: Point) -> Option<Point> {
    let length = dot(v, v).sqrt();
    (length.is_finite() && length > 0.0).then(|| v.map(|lane| lane / length))
}
