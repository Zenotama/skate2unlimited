//! Transient Hall of Meat presentation. The game scores 25 regions in
//! EBoneIndex order. A row is emitted only for an affected region.
use skate2_core::character::material_admission::CharacterMaterialView;

pub type Rows = [[f32; 4]; 154];

const JOINTS: [&str; 25] = [
    "Neck1",
    "Neck",
    "LeftHand",
    "LeftForeArm",
    "LeftArm",
    "LeftShoulder",
    "RightHand",
    "RightForeArm",
    "RightArm",
    "RightShoulder",
    "Spine3",
    "Spine2",
    "Spine1",
    "Spine",
    "LeftToeBase",
    "LeftFoot",
    "LeftLeg",
    "LeftUpLeg",
    "RightToeBase",
    "RightFoot",
    "RightLeg",
    "RightUpLeg",
    "Hips",
    "Head",
    "Hips",
];

#[derive(Debug)]
pub struct Frame {
    pub headwear: [[[f32;4];2];2],
    pub footwear: [[[f32; 4]; 2]; 2],
    pub separated: [[[f32; 4]; 3]; 6],
    levels: [u8; 25],
    joints: [Option<[f32; 3]>; 25],
    soft_drawn:[bool;2],
    emitted: [bool; 25],
    pub pelvis_legs:[[f32;4];6],
    pub soft:[[f32;4];32],
    pub spray: [[[f32;4];2];32],
}

// Invert the rigid model-to-bone transform to get its centre in the
// same coordinates as the character vertex shader's unpacked positions.
fn origin(m: &[f32; 16]) -> [f32; 3] {
    std::array::from_fn(|i| -(m[i * 4] * m[12] + m[i * 4 + 1] * m[13] + m[i * 4 + 2] * m[14]))
}

impl Frame {
    pub fn new(levels: [u8; 25], footwear: [[[f32; 4]; 2]; 2], headwear: [[[f32;4];2];2], separated: [[[f32; 4]; 3]; 6],spray:[[[f32;4];2];32],soft:[[f32;4];32],pelvis_legs:[[f32;4];6]) -> Option<Self> {
        if !spray.iter().any(|s|s[0][3]>0.) && levels == [0; 25] && !separated.iter().any(|p| p[0][3] > 0.) && !footwear.iter().chain(&headwear).any(|p| p[0][3] > 0.) {
            return None;
        }
        Some(Self {
            headwear,
            footwear,
            pelvis_legs,
            soft,
            spray,
            separated,
            levels,
            joints: [None; 25],
            soft_drawn:[false;2],
            emitted: [false; 25],
        })
    }

    pub fn relative_to(&mut self, camera: [f32;3]) {
        for row in self.pelvis_legs.iter_mut()
            .chain(self.soft.iter_mut().filter(|r| r[3] > 0.))
            .chain(self.spray.iter_mut().filter(|d| d[0][3] > 0.).map(|d| &mut d[0]))
            .chain(self.footwear.iter_mut().chain(&mut self.headwear).map(|d| &mut d[0]))
            .chain(self.separated.iter_mut().map(|d| &mut d[0]))
        {
            for k in 0..3 { row[k] -= camera[k]; }
        }
    }

    pub fn observe(&mut self, view: &CharacterMaterialView<'_>) {
        for &i in &view.geometry.skin_palette {
            let i = usize::from(i);
            let Some(name) = view.bone_names.get(i) else {
                continue;
            };
            let Some(m) = view.inverse_bind_pose.get(i) else {
                continue;
            };
            for (j, key) in JOINTS.iter().enumerate() {
                if self.joints[j].is_none() && name.eq_ignore_ascii_case(key) {
                    let v = origin(m);
                    if v[1] > -0.12
                        && v[1] < 2.1
                        && v[0].abs() < 1.
                        && v[2].abs() < 0.7
                        && v != [0.; 3]
                    {
                        self.joints[j] = Some(v);
                    }
                }
            }
        }
    }

    fn site(&self, i: usize) -> [f32; 3] {
        let side = if matches!(i,6..=9|18..=21) { -1. } else { 1. };
        let fallback = match i {
            0 => [0., 1.505, 0.035],
            1 => [0., 1.48, 0.02],
            2 | 6 => [0.59 * side, 0.98, 0.15],
            3 | 7 => [0.45 * side, 1.10, 0.08],
            4 | 8 => [0.27 * side, 1.29, 0.01],
            5 | 9 => [0.17 * side, 1.41, 0.],
            10..=13 => [0., 1.39 - 0.11 * (i - 10) as f32, -0.04],
            14 | 18 => [0.10 * side, 0.042, 0.16],
            15 | 19 => [0.10 * side, 0.076, 0.06],
            16 | 20 => [0.10 * side, 0.30, 0.01],
            17 | 21 => [0.09 * side, 0.69, 0.03],
            22 => [0., 0.94, 0.],
            23 => [0., 1.63, 0.095],
            _ => [0., 0.84, 0.092],
        };
        let Some(a) = self.joints[i] else {
            return fallback;
        };
        match i {
            3..=5 | 7..=9 | 15..=17 | 19..=21 => self.joints[i - 1].map_or(fallback, |b| {
                let t = if matches!(i, 5 | 9) { 0.84 } else { 0.5 };
                std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
            }),
            2 | 6 => [a[0] + 0.038 * side, a[1] - 0.031, a[2] + 0.027],
            23 | 24 => fallback,
            _ => a,
        }
    }

    pub fn for_mesh(&mut self, view: &CharacterMaterialView<'_>, component:&str) -> Rows {
        let mut rows = [[0.; 4]; 154];
        let mut cuts=0;
        rows[148..154].copy_from_slice(&self.pelvis_legs);
        let waist=skate2_core::gore::split_height((self.separated[5][0][3].fract()*16.).round() as u8);
        rows[147][3]=waist;
        if component=="Organ" {
            rows[135..147].copy_from_slice(&self.soft[20..]);
            rows[147][2]=1.;
        }
        // Publish each strip once on an actual torso/head skin palette.
        if view.cpu_rows.is_none() && matches!(view.effect,"cacstamp_face"|"cacstamp_cloth"|"cacstamp_skin"|"cacstamp_shift") {
            for (slot,part) in [(0,13),(1,23)] {
                if (slot==1 && !matches!(component,"Rostral"|"Hair"|"Organ"|"Torso")) || self.soft_drawn[slot] || (slot==0 && self.soft[0][3]==0.)
                    || (slot==1 && self.soft[20][3]<2. && self.soft[26][3]<2. && self.soft[16][3]!=3.) {continue;}
                if let Some(index)=view.geometry.skin_palette.iter().position(|&n|
                    view.bone_names.get(usize::from(n)).is_some_and(|s|s.eq_ignore_ascii_case(JOINTS[part]))) {
                    rows[147][slot]=(index+1) as f32;
                    rows[115..147].copy_from_slice(&self.soft);
                    self.soft_drawn[slot]=true;
                }
            }
        }
        // One CAS draw owns the world-space droplet stream. All other
        // materials still receive their own cut and injury data.
        if matches!(view.effect,"cacstamp_skin"|"cacstamp_cloth"|"cacstamp_face"|"cacstamp_shift"|"cacstamp_cloth_ropa") {
            for drop in &mut self.spray {
                if drop[0][3]<=0. {continue;}
                let row=51+2*rows[0][3] as usize;
                rows[row..row+2].copy_from_slice(drop);
                rows[0][3]+=1.;
                drop[0][3]=0.;
            }
        }
        for pose in &self.separated {
            let cut=pose[0][3] as usize;
            if cut==0 {continue;}
            // A backpack or a loose shirt can cross the neck plane.
            // Only split material belonging to this part of the rig.
            let relevant=match cut {
                1 => matches!(component,"Rostral"|"Hair"|"Hat"|"Piercings"|"Glasses"|"Organ"|"Beard"|"Torso"|"OuterTorso"|"InnerTorso"),
                14=>matches!(component,"Leg"|"Pants"|"Underwear"|"Sock"|"Feet"|"Torso"|"OuterTorso"|"InnerTorso"|"Belt"),
                3..=9 => matches!(component,"Arm"|"WristItem"|"Torso"|"OuterTorso"|"InnerTorso"|"Accessory"),
                _ => matches!(component,"Leg"|"Pants"|"Underwear"|"Sock"|"Feet"),
            };
            if !relevant {continue;}
            let base=26+5*cuts;
            cuts+=1;
            let part = cut - 1;
            let mut centre = self.site(part);
            let side = if matches!(part, 6..=8 | 19..=21) { -1. } else { 1. };
            if part == 0 {
                // The head pivot sits behind the jaw. Locate the seam on
                // the neck and slope it down slightly under the chin.
                centre[1] = centre[1].clamp(1.485, 1.505);
            }
            if matches!(part,15|19) {centre[1]=0.16;}
            let mut dir=if part==0 {[0.,0.990268,0.139173]} else if part<10 {[0.62*side,-0.72,0.30]} else {[0.,-1.,0.]};
            // Follow the authored wrist/elbow axis, including bind-pose lean.
            if matches!(part,2..=4|6..=8) {
                let proximal=if matches!(part,2|6) {part+1} else {part};
                if let (Some(a),Some(b))=(self.joints[proximal],self.joints[proximal-1]) {
                    let v:[f32;3]=std::array::from_fn(|i| b[i]-a[i]);
                    let length=v.iter().map(|x|x*x).sum::<f32>().sqrt();
                    if length>0.04 {dir=v.map(|x|x/length);}
                }
                if matches!(part,2|6) && let Some(wrist)=self.joints[part] {
                    centre=std::array::from_fn(|i|wrist[i]+0.014*dir[i]);
                }
            }
            if part==13 {
                centre=[0.,waist,0.012];
                dir=[0.,-1.,0.];
            }
            let style=(pose[0][3].fract()*16.).round();
            if style>0. {
                // Keep the jaw clear and vary limb bevels about both axes.
                let tilt=if part==0 {0.} else if part==13 {0.19} else {0.32};
                if matches!(part,3|4|7|8|16|17|20|21) {
                    // Vary the plane along the bone as well as its bevel.
                    let shift=(style-3.5)*if part<10 {0.012}else{0.019};
                    centre=std::array::from_fn(|k|centre[k]+dir[k]*shift);
                }
                dir[0]+=tilt*(style*2.41).cos();
                dir[2]+=tilt*(style*2.41).sin();
                let len=dir.iter().map(|x|x*x).sum::<f32>().sqrt().max(0.001);
                dir=dir.map(|x|x/len);
            }
            // Long hair and head accessories travel whole, including strands
            // below the neck. These meshes have no body-side cut surface.
            let whole_head=part==0 && matches!(component,"Hair"|"Hat"|"Beard"|"Piercings"|"Glasses"|"Organ");
            rows[base]=[centre[0],centre[1],centre[2],0.];
            rows[base+1]=[dir[0],dir[1],dir[2],if whole_head {2.}else{side}];
            rows[base+2..base+5].copy_from_slice(pose);
            rows[base+2][3]=cut as f32;
            rows[base+4][0]=style;
            if part==13 && matches!(component,"Torso"|"OuterTorso"|"InnerTorso"){rows[base+1][3]=3.;}
            if !whole_head && view.cpu_rows.is_none()
                && matches!(view.effect, "cacstamp_face" | "cacstamp_skin" | "cacstamp_cloth" | "cacstamp_cloth_ropa" | "cacstamp_shift")
                && let Some(joint) = view.geometry.skin_palette.iter().position(|&n|
                    view.bone_names.get(usize::from(n)).is_some_and(|s| s.eq_ignore_ascii_case(JOINTS[part])))
            {
                rows[base][3] = (joint+1) as f32;
            }
        }
        // These two components can only contain leg cuts (rows 26..36).
        if matches!(component, "Feet" | "Sock") {
            for (side,pose) in self.footwear.iter().enumerate() {
                let index = 46 + side * 2;
                rows[index..index+2].copy_from_slice(pose);
            }
        }
        if matches!(component,"Hat"|"Hair"|"Glasses") {
            rows[46..48].copy_from_slice(&self.headwear[usize::from(component=="Glasses")]);
        }
        rows[0][2]=cuts as f32;
        let mut count = 0;
        let mut exposed = 0;
        for (i, &level) in self.levels.iter().enumerate() {
            if level == 0 {
                continue;
            }
            let [x, y, z] = self.site(i);
            // Recovered contact stain. Reserve a fractional component for
            // the variation so integer region and bone indices stay intact.
            let (level, stain) = if i != 23 && level >= 128 {
                (4 + ((level >> 6) & 1), f32::from((level & 63) + 1) / 128.)
            } else { (level, 0.) };
            if i==23 && level>=7 {
                let code=level-7;
                let yaw=f32::from(code%8)*std::f32::consts::FRAC_PI_4;
                let pitch=(f32::from(code%40/8)-2.)*0.67;
                rows[50]=[yaw.sin()*pitch.cos(),pitch.sin(),yaw.cos()*pitch.cos(),if code>=40 {2.}else{1.}];
            }
            let joint = if level == 6 && !self.separated.iter().any(|p| p[0][3] as usize==i+1)
                && matches!(i, 3 | 4 | 7 | 8 | 16 | 17 | 20 | 21)
                && !self.emitted[i]
                && view.cpu_rows.is_none()
                && matches!(
                    view.effect,
                    "cacstamp_skin" | "cacstamp_cloth" | "cacstamp_cloth_ropa" | "cacstamp_shift"
                ) {
                view.geometry.skin_palette.iter().position(|&n| {
                    view.bone_names
                        .get(usize::from(n))
                        .is_some_and(|name| name.eq_ignore_ascii_case(JOINTS[i]))
                })
            } else {
                None
            };
            count += 1;
            // First rows also supply one mesh-local skinning joint per exposed
            // long bone, never repeated on a second clothing or skin layer.
            let dst = if joint.is_some() {
                self.emitted[i] = true;
                exposed += 1;
                rows[count] = rows[exposed];
                exposed
            } else {
                count
            };
            rows[dst] = [
                x,
                y,
                z,
                (joint.unwrap_or(0) * 256 + i * 8 + usize::from(level.min(7))) as f32 + stain,
            ];
        }
        if exposed > 0 && std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some() {
            eprintln!("HoM exposed {} {:?}", view.effect, &rows[1..=exposed]);
        }
        rows[0][0] = count as f32;
        rows[0][1] = exposed as f32;
        rows
    }
}
