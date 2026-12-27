//! Unlimited's visual body proportions for the local custom skater.
use crate::animation::AnimationMatrix;
use skate2_formats::andale::AndaleHierarchy;
use std::{fs, io, path::PathBuf};

// Hundredths of a percent preserve the native slider's small normalized steps.
const STOCK: u16 = 10_000;

#[derive(Clone, Copy)]
pub(crate) enum Dimension {
    Height,
    Width,
    Depth,
    Head,
    Shoulders,
    LeftArm,
    RightArm,
    LeftThigh,
    RightThigh,
    Muscle,
}

const DIMENSIONS: [Dimension; 10] = [
    Dimension::Height,
    Dimension::Width,
    Dimension::Depth,
    Dimension::Head,
    Dimension::Shoulders,
    Dimension::LeftArm,
    Dimension::RightArm,
    Dimension::LeftThigh,
    Dimension::RightThigh,
    Dimension::Muscle,
];

impl Dimension {
    fn limits(self) -> (u16, u16) {
        match self {
            Self::LeftArm | Self::RightArm => (9_500,10_500),
            Self::Shoulders | Self::LeftThigh | Self::RightThigh | Self::Muscle => (9_200,10_800),
            Self::Height => (9_400, 10_600),
            Self::Width | Self::Depth | Self::Head => (9_000, 11_000),
        }
    }

    pub(crate) fn slider_value(self, percent: u16) -> i32 {
        let (min, max) = self.limits();
        i32::from(percent - min) * 100 / i32::from(max - min)
    }

    fn parse(self, value: Option<&str>) -> u16 {
        let (min, max) = self.limits();
        value
            .and_then(|word| word.parse::<f32>().ok())
            .map(|percent| (percent * 100.0).round())
            .filter(|scaled| (f32::from(min)..=f32::from(max)).contains(scaled))
            .map_or(STOCK, |scaled| scaled as u16)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Scales([u16; 10]);

impl Default for Scales {
    fn default() -> Self {
        Self([STOCK; 10])
    }
}

impl Scales {
    pub(crate) fn values(self) -> [u16; 10] { self.0 }
    pub(crate) fn checked(values: [u16; 10]) -> Option<Self> {
        DIMENSIONS.into_iter().zip(values).all(|(dim, value)| {
            let (min, max) = dim.limits();
            (min..=max).contains(&value)
        }).then_some(Self(values))
    }

    pub(crate) fn get(self, dimension: Dimension) -> u16 {
        self.0[dimension as usize]
    }

    pub(crate) fn adjust(&mut self, dimension: Dimension, normalized_delta: f32) -> (bool, bool) {
        let (min, max) = dimension.limits();
        let value = &mut self.0[dimension as usize];
        let step = f32::from(max - min) * normalized_delta;
        let requested = f32::from(*value) + step;
        let next = requested.clamp(f32::from(min), f32::from(max)).round() as u16;
        let changed = next != *value;
        *value = next;
        (changed, !(f32::from(min)..=f32::from(max)).contains(&requested))
    }

    fn delta(self, dimension: Dimension) -> f32 {
        (f32::from(self.get(dimension)) - f32::from(STOCK)) / 10_000.0
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Preferences([Scales; 3]);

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
            for scales in &mut result.0[..2] {
                scales.0[Dimension::Height as usize] = Dimension::Height.parse(heights.next());
            }
        }
        result
    }

    pub(crate) fn save(self) -> io::Result<()> {
        let root = save_root();
        fs::create_dir_all(&root)?;
        let temporary = root.join("skate2-body-scale.tmp");
        let [male, female, skate3_female] = self
            .0
            .map(|Scales(values)| {
                values.map(|value|format!("{:.2}",f32::from(value)/100.)).join(" ")
            });
        fs::write(&temporary, format!("{male}\n{female}\n{skate3_female}\n"))?;
        fs::rename(temporary, root.join("skate2-body-scale.txt"))
    }

    pub(crate) fn get(self, male: bool) -> Scales {
        self.0[usize::from(!male)]
    }

    pub(crate) fn for_appearance(self, male: bool, skate3_female: bool) -> Scales {
        if skate3_female { self.0[2] } else { self.get(male) }
    }

    pub(crate) fn for_appearance_mut(&mut self, male: bool, skate3_female: bool) -> &mut Scales {
        let index = if skate3_female { 2 } else { usize::from(!male) };
        &mut self.0[index]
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
    limbs: Vec<Option<(usize,Anchor,Anchor)>>,
    toes: [Option<Anchor>; 2],
    head: Option<Anchor>,
    horizontal: Option<[Point; 2]>,
}

impl Rig {
    pub(crate) fn new(hierarchy: &AndaleHierarchy, inverse: &[AnimationMatrix]) -> Self {
        Self::from_bones(&hierarchy.bone_names, &hierarchy.parents, inverse)
    }
    pub(crate) fn from_bones(names: &[String], parents: &[i32], inverse: &[AnimationMatrix]) -> Self {
        let find = |name: &str| {
            names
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
        let regions:Vec<Region> = names
            .iter()
            .enumerate()
            .map(|(index, _)| {
                let mut joint = Some(index);
                // Resolve the recorded parents once per rig, including separate
                // animation parts for the face and hair.
                for _ in 0..parents.len() {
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
                    joint = parents
                        .get(bone)
                        .and_then(|&parent| usize::try_from(parent).ok());
                }
                Region::Body
            })
            .collect();
        // Track the proximal joint and the current bone, including twist bones.
        let roots=["LeftArm","RightArm","LeftUpLeg","RightUpLeg"].map(find);
        let limbs=(0..regions.len()).map(|index|{
            let mut bone=index;
            for _ in 0..parents.len(){
                if let Some(side)=roots.iter().position(|&root|root==Some(bone)){
                    return Some((side,anchor(bone)?,anchor(index)?));
                }
                bone=usize::try_from(*parents.get(bone)?).ok()?;
            }
            None
        }).collect();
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
            limbs,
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
        let shoulder_center = [0,1].map(|side|self.limbs.iter().flatten()
            .find(|(s,_,_)| *s==side).and_then(|(_,a,_)|a.posed(pose)));
        let muscle=scales.delta(Dimension::Muscle);
        for (index,(matrix, region)) in output.iter_mut().zip(&self.regions).enumerate() {
            if let Some((side,root,local))=self.limbs[index]
                && let Some(pivot)=root.posed(pose)
                && let Some(joint)=local.posed(pose)
                && *region!=Region::Foot {
                let delta=scales.delta([Dimension::LeftArm,Dimension::RightArm,Dimension::LeftThigh,Dimension::RightThigh][side]);
                let shift:Point=if side<2 && let Some(other)=shoulder_center[1-side]{
                    std::array::from_fn(|i|(pivot[i]-other[i])*0.5*scales.delta(Dimension::Shoulders))
                }else{[0.;3]};
                // Limb length follows the animated shoulder. Thigh volume uses
                // local joints, leaving both ankles and the board contacts fixed.
                let length=if side<2{delta}else{0.};
                // Scale thigh girth about the full leg axis. Scaling the Y
                // column as well lengthens the femur and pulls at the knee.
                if side>=2 {
                    let (axis,bulk)=if *region==Region::Body {
                        (root.bind,muscle+delta)
                    }else{
                        (local.bind,muscle*0.32)
                    };
                    for i in 0..3 {
                        let dx=matrix[i]*bulk;
                        let dz=matrix[8+i]*bulk;
                        matrix[i]+=dx;
                        matrix[8+i]+=dz;
                        matrix[12+i]-=axis[0]*dx+axis[2]*dz;
                    }
                }
                let bulk=if side>=2 {0.}else{muscle*if local.bone==root.bone{1.}else{0.32}};
                for (column,lanes) in matrix.chunks_exact_mut(4).enumerate(){
                    for i in 0..3{
                        let translated=column==3;
                        lanes[i]+=(lanes[i]-if translated{pivot[i]}else{0.})*length
                            +(lanes[i]-if translated{joint[i]}else{0.})*bulk
                            +if translated{shift[i]}else{0.};
                    }
                }
            }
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
