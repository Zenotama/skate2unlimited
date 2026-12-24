//! Bail-only joint limits, contact-driven injuries and surface deposits.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Release {
    pub drive: f32,
    pub swing: f32,
    pub twist: f32,
}

pub(crate) fn release(levels: &[u8; 25], part: usize) -> Option<Release> {
    if !crate::gore::on(crate::gore::Setting::Breaks) {return None;}
    // Each four-part chain is numbered distal to proximal. Release the
    // damaged part's parent joint and soften its immediate child as well.
    let base = match part {
        3..=6 => 3,
        7..=10 => 7,
        15..=18 => 15,
        19..=22 => 19,
        _ => return None,
    };
    let own = levels[part - 1];
    let adjacent = if part < base + 3 { levels[part] } else { 0 };
    let mut r = match own.max(adjacent) {
        6 => Release {
            drive: 0.17,
            swing: 1.06,
            twist: 0.64,
        },
        5 => Release {
            drive: 0.40,
            swing: 0.78,
            twist: 0.42,
        },
        _ => return None,
    };
    if adjacent > own {
        r.drive = r.drive.sqrt();
        r.swing *= 0.78;
        r.twist *= 0.78;
    }
    Some(r)
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Impact {
    pub direct_ratio: f32,
    pub world: bool,
    pub point: [f32; 3],
    pub normal: [f32; 3],
    pub force: f32,
    pub acceleration: f32,
}
pub(crate) type Contacts = [Option<Impact>; 25];

#[path = "bail_flow.rs"]
mod flow;

#[derive(Default)]
pub(crate) struct Spatter {
    pub(crate) spray: flow::Spray,
    pub(crate) soft: [[f32;4];32],
    previous_soft: [[f32;3];32],
    tick: u32,
    bleeding: [u16;25],
    origins:[[Option<[f32;3]>;25];2],
    last: Contacts,
    previous: [u8; 25],
    struck: [bool; 25],
    // Retain the full trail for both live rendering and replay.
    sites: Vec<([[f32; 4]; 2], u16)>,
    bailing: bool,
    last_bail: Option<[f32; 3]>,
    stains: [u8; 25],
    contact_strength: [f32; 25],
}

impl Spatter {
    // A bail owns one trail. Walking past it or respawning nearby keeps it.
    // Never use the camera (including a remote replay camera) for eviction.
    pub fn observe_bail(&mut self, p: [f32; 4], bailing: bool) {
        let at = [p[0], p[1], p[2]];
        if bailing {
            if !self.bailing {
                if std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some() {
                    eprintln!("HoM bail start, cleared {} sites",self.sites.len());
                }
                *self = Self::default();
                self.bailing = true;
            }
            self.last_bail = Some(at);
        } else if let Some(last) = self.last_bail {
            if self.bailing && std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some() {
                eprintln!("HoM recovery, retained {} sites",self.sites.len());
            }
            self.bailing = false;
            let far = |q: &[f32]| (0..3).map(|k| (q[k]-at[k]).powi(2)).sum::<f32>() > 120. * 120.;
            let gone = if self.sites.is_empty() { far(&last) }
                else { self.sites.iter().all(|(site,_)| far(&site[0])) };
            if gone {
                if std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some() {
                    eprintln!("HoM travel, cleared {} sites",self.sites.len());
                }
                *self = Self::default();
            }
        }
    }

    // Only surface colour survives recovery. Never carry a broken joint,
    // face deformation or exposed-bone draw into a new life.
    pub fn cosmetics(&mut self, levels: [u8; 25]) -> [u8; 25] {
        if self.bailing { return levels; }
        // Only the strongest direct hits survive. The high bit is a dry
        // cosmetic mark in the replay byte, never a new fracture level.
        let mut result = [0; 25];
        for _ in 0..3 {
            let Some((i, _)) = self.contact_strength.iter().enumerate()
                .filter(|&(i, &strength)| result[i] == 0 && strength > 0.)
                .max_by(|a,b| a.1.total_cmp(b.1)) else { break };
            result[i] = self.stains[i];
        }
        result
    }

    pub fn rows(&self) -> [[f32; 4]; 384] {
        let mut rows = [[0.; 4]; 384];
        for (pair, &(site, ticks)) in rows.chunks_exact_mut(2).zip(&self.sites) {
            pair.copy_from_slice(&site);
            pair[1][3] += (ticks as f32 / 480.).min(0.999);
        }
        rows
    }

    pub fn visible(&self, levels: [u8; 25]) -> [u8; 25] {
        // Scoring propagates through the skeleton. Keep the fracture rig
        // intact but prevent ordinary propagated bruises becoming wounds.
        std::array::from_fn(|i| {
            if self.struck[i] || levels[i] == 6 {
                levels[i]
            } else {
                levels[i].min(3)
            }
        })
    }
    pub fn update(&mut self, levels: [u8; 25], hits: Contacts) {
        // The scorer reports the previous step. Match that impact first.
        // Once bleeding, transfer again on a fresh strike, never at rest.
        self.tick=self.tick.wrapping_add(1);
        for (_, age) in &mut self.sites {
            *age = (*age + 1).min(480);
        }
        for (i, &level) in levels.iter().enumerate() {
            if level == 0 {
                self.struck[i] = false;
            }
            if level < 4 {
                continue;
            }
            let hit = if level > self.previous[i] {
                self.last[i].or(hits[i])
            } else if self.last[i].is_none() && level >= 2 {
                hits[i].filter(|h| h.acceleration >= 5.0 && h.direct_ratio >= 0.2)
            } else {
                None
            };
            if let Some(h) = hit {
                if h.direct_ratio >= 0.26 && h.acceleration >= 3. {
                    self.struck[i] = true;
                    let strength = h.direct_ratio * h.acceleration;
                    // Byte 23 has its own skull pose encoding. Do not persist
                    // its deformation or copy propagated skeletal damage.
                    if i != 23 && strength > self.contact_strength[i] && h.direct_ratio >= 0.42 {
                        let seed = h.point.into_iter().chain(h.normal)
                            .fold(i as u32, |n, x| n.rotate_left(7) ^ x.to_bits());
                        self.contact_strength[i] = strength;
                        self.stains[i] = 128 | (seed.wrapping_mul(0x9e37_79b9) >> 26) as u8
                            | if level >= 5 { 64 } else { 0 };
                    }
                    self.bleeding[i] = 48 * u16::from(level-3);
                }
                self.deposit(h, i, level);
            }
        }
        self.previous = levels;
        self.last = hits;
    }

    fn deposit(&mut self, hit: Impact, region: usize, level: u8) {
        if !hit.world || hit.direct_ratio < 0.26 || hit.acceleration < 3. {
            return;
        }
        let Impact {
            point: [x, y, z],
            normal,
            acceleration,
            force,
            ..
        } = hit;
        let len = normal.iter().map(|v| v * v).sum::<f32>().sqrt();
        if ![x, y, z, len, acceleration, force]
            .iter()
            .all(|f| f.is_finite())
            || len < 0.25
        {
            return;
        }
        // Initial contact leaves a small print. Further growth requires
        // a new physical impact or a simulated droplet landing here.
        self.land([x,y,z],normal,0.061+0.022*f32::from(level-4),region);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery_only_retains_local_contacts() {
        let mut s = Spatter::default();
        s.observe_bail([0.;4], true);
        let mut hits = [None;25];
        hits[4] = Some(Impact { direct_ratio: 0.86, world: false, point: [1.,2.,3.],
            normal: [0.,1.,0.], acceleration: 7., force: 90. });
        s.update([5;25], hits);
        assert_eq!(s.cosmetics([5;25]), [5;25]);
        s.observe_bail([0.;4], false);
        let stains = s.cosmetics([0;25]);
        assert_eq!(stains.iter().filter(|&&x| x != 0).count(), 1);
        assert!(stains[4] >= 128);
        assert_eq!(stains, s.cosmetics([0;25]));
        s.observe_bail([0.;4], true);
        s.observe_bail([0.;4], false);
        assert_eq!(s.cosmetics([0;25]), [0;25]);
    }
    #[test]
    fn release_stays_on_injured_chain() {
        let mut levels = [0; 25];
        levels[3] = 6;
        levels[20] = 5;
        assert_eq!(
            (0..24)
                .filter(|&i| release(&levels, i).is_some())
                .collect::<Vec<_>>(),
            [3, 4, 20, 21]
        );
        assert!(release(&levels, 4).unwrap().drive < release(&levels, 21).unwrap().drive);
        assert!((0..24).all(|i| release(&[4; 25], i).is_none()));
    }

    #[test]
    fn delayed_contact_has_no_timeout() {
        let mut state = Spatter::default();
        let mut hits = [None; 25];
        hits[5] = Some(Impact {
            direct_ratio: 1.0,
            world: true,
            point: [5., 3., 1.],
            normal: [2., 0., 0.],
            force: 2.,
            acceleration: 10.,
        });
        state.update([0; 25], hits);
        assert_eq!(state.rows()[0][3], 0.);
        let mut levels = [0; 25];
        levels[5] = 6;
        state.update(levels, [None; 25]);
        assert_eq!(&state.rows()[1][..3], &[1., 0., 0.]);
        assert!((0.09..0.12).contains(&state.rows()[0][3]));
        for _ in 0..72000 {
            state.update(levels, hits);
        }
        assert!(state.rows()[0][3] > 0.);
    }
}

// One independent debris body per extremity. Pending contacts stay keyed
// by source region so propagation cannot substitute a different impact.
#[derive(Default)]
pub(crate) struct Separation {
    pending: [Option<(Impact, u8)>; 25],
    bodies: [Debris; 6],
    centres: [Option<[f32;3]>;25],
    pub(crate) legs: [[f32;4];6],
    leg_previous: [[f32;3];6],
    roll: f32,
    pub(crate) crushed: bool,
    pub(crate) crush_code:u8,
    pub(crate) eye_modes:[u8;2],
    pub(crate) head_axes:Option<[[f32;3];2]>,
    damage:[u8;25],
    styles: [u8;6],
    travel: [f32;3],
    pub(crate) passive:bool,
    shoes: [Debris; 2],
    gear: [Debris; 2],
    pub pose: [[[f32; 4]; 3]; 6],
}
#[derive(Default)]
struct Debris {
    strike:Option<([f32;3],f32)>,
    velocity: [f32; 3],
    floor: [f32; 3],
    spin: f32,
    pose: [[f32; 4]; 2],
    age: f32,
}
const SEVER_RATIO: f32 = 1.8;
type Sweep = Result<Option<([f32; 3], f32)>, ()>;
// Some head entries have no BreakAll denominator. Never interpret a
// propagated score, height or a nearby torso collision as head contact.
fn hard_head(g:usize,h:&Impact)->bool {
    g==4 && h.world && h.direct_ratio==0. && h.acceleration>=17. && h.force>=0.25
}
// The two contact producers use different force scales. Require a
// concentrated torso hit and a large velocity change in the same tick.
fn waist_hit(g:usize,h:&Impact)->bool {
    g==5 && h.world && ((h.acceleration>=18. && h.direct_ratio>=1.45)
        || (h.acceleration>=13.9 && h.direct_ratio>=0.415 && h.force>=1.45)
        || (h.force>=5.0 && h.acceleration>=11.9 && h.direct_ratio>=0.315))
}
fn skull_hit(g:usize,h:&Impact)->bool {
    g==4 && h.world && h.acceleration>=12.9 && h.force>=2.0
}
fn high_energy(h: &Impact) -> bool {
    h.world
        && ((h.direct_ratio >= 0.66 && h.acceleration >= 16.0)
            || (h.direct_ratio >= 1.0 && h.acceleration >= 14.8))
}
fn group(i: usize) -> Option<usize> {
    match i {
        2..=5 => Some(0),
        6..=9 => Some(1),
        14..=17 => Some(2),
        18..=21 => Some(3),
        0 | 1 | 23 => Some(4),
        11..=13 | 22 | 24 => Some(5),
        _ => None,
    }
}
fn limb(i: usize) -> Option<usize> {
    match i {
        0 | 1 | 23 => Some(0),
        11..=13 | 22 | 24 => Some(13),
        2..=4 | 6..=8 | 15..=17 | 19..=21 => Some(i),
        5 | 9 => Some(i - 1),
        14 | 18 => Some(i + 1),
        _ => None,
    }
}

impl Separation {
    // Carry a small deterministic cut variant in the fractional part
    // of the replay tag. Physics lookup and scoring keep integer tags.
    pub(crate) fn render_pose(&self)->[[[f32;4];3];6] {
        let mut pose=self.pose;
        for (row,style) in pose.iter_mut().zip(self.styles) {
            if row[0][3]>0. {row[0][3]+=f32::from(style)/16.;}
        }
        pose
    }
    // Limit the energy of a released chain, including its hidden solver
    // bodies. Do not alter joints elsewhere or damp translational motion.
    pub(crate) fn apply_options(&mut self, prefs:crate::gore::Preferences) {
        use crate::gore::Setting as G;
        if !prefs.on(G::Shoes) { self.shoes=Default::default(); }
        if !prefs.on(G::Hats) { self.gear[0]=Default::default(); }
        if !prefs.on(G::Glasses) { self.gear[1]=Default::default(); }
        if !prefs.on(G::Head) { self.crush_code=0; self.crushed=false; }
        if !prefs.on(G::Eyes) { self.eye_modes=[0;2]; }
        for i in 0..6 {
            if !prefs.on(if i==5 {G::Split}else{G::Dismember}) {
                self.bodies[i]=Default::default();
                self.pose[i]=[[0.;4];3];
            }
        }
        if !prefs.on(G::Split) {self.legs=[[0.;4];6];}
    }
    // Bound runaway joint impulses relative to the travelling ragdoll.
    // Never brake a normal fall or anchor any bone to world space.
    pub(crate) fn limit_motion(&self,part:usize,v:&mut [f32;3],mut w:[f32;3])->[f32;3] {
        if !(1..=23).contains(&part) {return w;}
        let missing=self.missing(part-1);
        if !self.passive && !missing && release(&self.damage,part).is_none(){return w;}
        let cap=|a:[f32;3],max:f32| {
            let speed=a.iter().map(|v|v*v).sum::<f32>().sqrt();
            if !speed.is_finite(){[0.;3]} else if speed>max {a.map(|x|x*max/speed)} else {a}
        };
        let relative=std::array::from_fn(|k|v[k]-self.travel[k]);
        let delta=cap(relative,if missing {4.}else{7.5});
        *v=std::array::from_fn(|k|self.travel[k]+delta[k]);
        v[1]=v[1].min(8.);
        w=cap(w,if missing {7.}else{12.});
        if self.passive && v.iter().map(|x|x*x).sum::<f32>()<0.12 {w=w.map(|x|x*0.75);}
        w
    }
    fn missing(&self,r:usize)->bool {
        if self.pose[5][0][3]>0. && matches!(r,13..=22|24) {return true;}
        group(r).is_some_and(|g|{
            let id=self.pose[g][0][3] as usize;
            id>0 && (g==4 || r<id)
        })
    }
    #[cfg(test)]
    fn advance(&mut self, velocity: Option<[f32; 4]>, levels: [u8; 25], hits: &Contacts) {
        self.advance_with_world(velocity, levels, hits, |_, _, _| Err(()));
    }
    pub(crate) fn advance_with_world(
        &mut self,
        velocity: Option<[f32; 4]>,
        levels: [u8; 25],
        hits: &Contacts,
        mut sweep: impl FnMut([f32; 3], [f32; 3], f32) -> Sweep,
    ) {
        let Some(v) = velocity else {
            *self = Self::default();
            return;
        };
        if !v[..3].iter().all(|x| x.is_finite()) {
            return;
        }
        let previous_centres = self.centres;
        self.centres=[None;25];
        self.travel=[v[0],v[1],v[2]];
        self.damage=levels;
        use crate::gore::Setting as G;
        let prefs=crate::gore::current();
        let mut candidates: [Option<(usize, Impact)>; 6] = [None; 6];
        for (i, &hit) in hits.iter().enumerate() {
            let Some(g) = group(i) else { continue };
            if self.bodies[g].pose[0][3] > 0. || (g==5 && !prefs.on(G::Split)) || (g<4 && !prefs.on(G::Dismember)) {
                continue;
            }
            if g==4 && let Some(h)=hit && h.acceleration>4. && std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some(){
                eprintln!("HoM head contact {i} {h:?}");
            }
            let pending = self.pending[i].take();
            let fresh = hit.filter(|h| {
                (g!=5 || waist_hit(g,h))
                    && (h.force > 0. || h.acceleration > 0.)
                    && h.direct_ratio.is_finite()
                    && (h.direct_ratio >= SEVER_RATIO || high_energy(h) || hard_head(g,h) || skull_hit(g,h) || waist_hit(g,h))
                    && h.point.iter().all(|x| x.is_finite())
            });
            if let Some((h, t)) = pending {
                if levels[i] == 6 || (levels[i] >= 4 && (high_energy(&h) || waist_hit(g,&h)))
                    || hard_head(g,&h) || skull_hit(g,&h) {
                    if candidates[g].is_none_or(|(_, old)| old.direct_ratio < h.direct_ratio) {
                        candidates[g] = Some((i, h));
                    }
                } else if t > 1 {
                    self.pending[i] = Some((h, t - 1));
                }
            }
            if let Some(h) = fresh {
                self.pending[i] = Some((h, 6));
            }
        }
        for (g, b) in self.bodies.iter_mut().enumerate() {
            if b.pose[0][3] > 0. {
                b.fly(&mut sweep);
                if g==4 && let Some((normal,speed))=b.strike.take() && prefs.on(G::Head)
                    && (self.crush_code<47 || speed>18.) {
                    let seed=speed.to_bits() ^ b.age.to_bits();
                    let code=flow::head_sector(Some(flow::loose_axes(b.pose[1])),normal,seed,speed*1.45);
                    self.crushed=true;
                    self.crush_code=code;
                    let new=flow::eye_modes(code,seed,speed*1.45);
                    for (a,b) in self.eye_modes.iter_mut().zip(new) {*a=(*a).max(b);}
                }
                b.age += 1. / 60.;
            } else if let Some((i, h)) = candidates[g] {
                let seed=h.point.iter().chain(&v).fold(i as u32,|s,x|s.rotate_left(9)^x.to_bits());
                let roll=flow::noise(seed);
                // A direct face contact can compress the face instead of
                // releasing the head. Neck-only blows keep the old route.
                if g==4 && prefs.on(G::Head) && !self.crushed && (i==23 || (i==0 && h.acceleration>12.)) && h.acceleration>8.
                    && ((h.acceleration>=18. && roll<0.87) || !prefs.on(G::Dismember) || (skull_hit(g,&h) && h.acceleration<17.) || roll<if i==23 {0.68}else{0.32}) {
                    let code=flow::head_sector(self.head_axes,h.normal,seed,h.acceleration);
                    self.crush_code=code;
                    self.eye_modes=flow::eye_modes(code,seed,h.acceleration);
                    if std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some(){
                        eprintln!("HoM skull sector {} eyes {:?} from region {i} impulse {h:?}",code,self.eye_modes);
                    }
                    self.crushed=true;
                    if h.acceleration<18. || roll<0.4 {continue;}

                }
                if !prefs.on(G::Dismember) || (g==4 && self.crushed && h.acceleration<15.) {continue;}
                if g==5 && roll>if h.acceleration>=18. {0.90}else{0.75} {continue;}
                let deep=h.acceleration>16. || h.direct_ratio>2.35;
                self.styles[g]=1+(flow::noise(seed^0x905a)*if deep {7.}else{4.}) as u8;
                if g==5 {
                    self.styles[g]=match i {
                        11=>7, 12=>5+u8::from(roll>0.4), 13=>2+u8::from(roll>0.45),
                        _=>1,
                    };
                }
                b.launch(i, h, v);
                if g==5 {
                    b.spin*=0.48;
                    if std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some() {
                        eprintln!("HoM torso region {i} height {}",crate::gore::split_height(self.styles[g]));
                    }
                }
            }
            self.pose[g] = [
                b.pose[0],
                b.pose[1],
                [b.velocity[0], b.velocity[1], b.velocity[2], b.age],
            ];
        }
        if self.pose[5][0][3]>0. {
            self.step_legs(previous_centres,&mut sweep);
        }
    }
}
impl Debris {
    fn launch(&mut self, i: usize, h: Impact, v: [f32; 4]) {
        let Some(mut part) = limb(i) else { return };
        // Carry a severe distal impact into the adjoining long bone.
        // Retain its original scoring index and side.
        if high_energy(&h) || h.direct_ratio>=SEVER_RATIO {
            part=match part {2|6|15|19=>part+1,_=>part};
        }
        let [x, y, z] = h.point;
        if ![x, y, z, v[0], v[1], v[2]].iter().all(|f| f.is_finite()) {
            return;
        }
        let [a, b, c] = h.normal;
        let n = if h.world && b > 0.55 && (a * a + b * b + c * c - 1.).abs() < 0.05 {
            h.normal
        } else {
            [0., 1., 0.]
        };
        self.floor = h.point;
        if !h.world || b <= 0.55 {
            self.floor[1] -= 0.72;
        }
        let side = if matches!(part,2..=4|15..=17) {
            1.0
        } else {
            -1.0
        };
        let energy = h.direct_ratio.clamp(0.,4.);
        // Preserve the player's travel along the struck surface. Vertical
        // falls redirect only their inward component into the rebound.
        let along=(v[0]*n[0]+v[1]*n[1]+v[2]*n[2]).min(0.);
        let seed=x.to_bits()^z.to_bits().rotate_left(11)^part as u32;
        let carry=0.75+0.19*flow::noise(seed);
        self.velocity=std::array::from_fn(|k| ((v[k]-along*n[k])*carry+
            n[k]*(0.55+energy*0.30-0.092*along)).clamp(-32.,32.));
        self.velocity[0]+=side*(0.35+flow::noise(seed^65));
        self.velocity[2]+=1.8*(flow::noise(seed^17)-0.5);
        self.spin=side*(3.+energy+flow::noise(seed^81)*5.);
        self.pose = [
            [x, y + 0.13, z, (part + 1) as f32],
            [n[0], n[1], n[2], self.velocity[2].atan2(self.velocity[0])],
        ];
        if std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some() {
            eprintln!(
                "HoM severed part {part} from direct region {i} ratio {}",
                h.direct_ratio
            );
        }
    }
    fn size(&self)->(f32,f32,f32) {
        match self.pose[0][3] as i32 {
            27=>(0.082,0.,0.14),
            28=>(0.031,0.,0.05),
            26=>(0.056,0.09,0.38), // shoe, centred 9 cm forward of the heel
            1=>(0.12,0.,4.6),
            14=>(0.152,0.,26.), // Only the pelvis. Legs have their own swept constraints.
            3|7=>(0.05,0.08,0.55),
            4|8=>(0.064,0.13,1.7),
            5|9=>(0.072,0.25,3.4),
            16|20=>(0.085,0.09,1.2),
            17|21=>(0.096,0.19,4.2),
            _=>(0.112,0.34,9.2),
        }
    }
    fn fly(&mut self, sweep: &mut impl FnMut([f32; 3], [f32; 3], f32) -> Sweep) {
        let (radius,reach,_)=self.size();
        let flesh=self.pose[0][3]<26.;
        let [p, n] = &mut self.pose;
        let v = &mut self.velocity;
        if *v == [0.; 3] {
            return;
        }
        v[1] -= 9.81 / 60.;
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let up = [n[0], n[1], n[2]];
        let mut best = None;
        let mut time = 1.;
        // The pose origin is the cut. Sweep toward the distal end.
        for off in [0., reach, 2. * reach] {
            let endpoint = |dt: f32| {
                let yaw = n[3] + dt * self.spin;
                let axis = [yaw.cos(), 0., yaw.sin()];
                let d = dot(axis, up);
                std::array::from_fn(|k| p[k] + v[k] * dt + off * (axis[k] - d * up[k]))
            };
            let a = endpoint(0.);
            let b = endpoint(1. / 60.);
            match sweep(a, b, radius) {
                Ok(Some((normal, t)))
                    if (0.0..=time).contains(&t)
                        && dot(normal, normal) > 0.8
                        && dot(normal, normal) < 1.2 =>
                {
                    let delta = std::array::from_fn(|k| b[k] - a[k]);
                    if dot(delta, normal) < 0. {
                        time = t;
                        best = Some((normal, 0.001));
                    }
                }
                Err(()) => {
                    let depth = radius - dot(up, std::array::from_fn(|k| b[k] - self.floor[k]));
                    if depth > 0. {
                        best = Some((up, depth));
                    }
                }
                _ => {}
            }
            if reach == 0. {
                break;
            }
        }
        for k in 0..3 {
            p[k] += v[k] * time / 60.;
        }
        if let Some((normal, bias)) = best {
            let incoming = dot(*v, normal).min(0.);
            if p[3]==1. && self.age>0.05 && incoming< -9. && bias==0.001 {
                self.strike=Some((normal,-incoming));
            }
            for k in 0..3 {
                p[k] += normal[k] * bias;
                if flesh {
                    let tangent=v[k]-incoming*normal[k];
                    let drag=if reach>0.28 {0.986} else {0.992};
                    v[k]=tangent*drag-0.22*incoming*normal[k];
                } else {
                    v[k] = (v[k] - 1.28 * incoming * normal[k]) * 0.87;
                }
            }
            if flesh {
                // A sweep can hit immediately on a slope. Advance the remaining
                // tangential distance instead of pinning the piece at t=0.
                let speed=dot(*v,*v).sqrt().max(0.001);
                let loss=(0.23*(-incoming).min(1.4)/speed).min(1.);
                let step=std::array::from_fn(|k|v[k]*(1.-loss)*(1.-time)/60.);
                let from=[p[0],p[1],p[2]];
                let to=std::array::from_fn(|k|from[k]+step[k]);
                let safe=if dot(step,step)>0.000025 {
                    match sweep(from,to,radius*0.95) {
                        Ok(Some((face,t))) if dot(face,step)<0. =>t.clamp(0.,1.),
                        _=>1.,
                    }
                }else{1.};
                for k in 0..3 {v[k]*=1.-loss;p[k]+=step[k]*safe;}
                self.spin*=0.965;
            } else { self.spin *= 0.83; }
            if normal[1] > 0.55 {
                n[..3].copy_from_slice(&normal);
                if dot(*v, *v) < 0.07 && (!flesh || normal[1]>0.966) {
                    *v = [0.; 3];
                    self.spin = 0.;
                }
            }
        }
        n[3] += self.spin / 60.;
        if *v == [0.; 3] && std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some() {
            eprintln!("HoM debris settled {:?} at {}s", p, self.age);
        }
    }
}

#[cfg(test)]
mod separation_tests {
    use super::*;
    fn impact(ratio: f32) -> Option<Impact> {
        Some(Impact {
            point: [1., 2., 3.],
            normal: [0., 1., 0.],
            force: ratio,
            acceleration: 3.,
            direct_ratio: ratio,
            world: true,
        })
    }
    #[test]
    fn direct_threshold_per_region_and_recovery() {
        for (i, r, l, yes) in [
            (10, 4., 6, false),
            (3, 1.79, 6, false),
            (3, 2., 5, false),
            (3, 1.8, 6, true),
            (23, 1.8, 6, true),
            (1, 1.79, 6, false),
        ] {
            let mut s = Separation::default();
            let mut hits = [None; 25];
            hits[i] = impact(r);
            s.advance(Some([0.; 4]), [0; 25], &hits);
            for _ in 0..120 {
                s.advance(Some([0.; 4]), [l; 25], &[None; 25]);
            }
            assert_eq!(s.pose.iter().any(|p| p[0][3] > 0.), yes);
            if yes && i == 3 {
                assert!((s.pose[0][0][1] - 2.064).abs() < 0.001);
            }
            s.advance(None, [0; 25], &hits);
            assert_eq!(s.pose, [[[0.; 4]; 3]; 6]);
        }
    }
    #[test]
    fn loose_head_can_take_a_second_impact() {
        let mut parts=Separation::default();
        let b=&mut parts.bodies[4];
        b.pose=[[0.,1.,0.,1.],[0.,1.,0.,0.]];
        b.velocity=[0.,-17.,0.];
        b.age=0.3;
        parts.advance_with_world(Some([0.;4]),[0;25],&[None;25],|_,_,_|Ok(Some(([0.,1.,0.],0.5))));
        assert!(parts.crushed && parts.crush_code>=47);
        assert_eq!(parts.pose[4][0][3],1.);
    }

    #[test]
    fn violent_joint_motion_is_bounded_without_stopping_descent() {
        let mut parts=Separation::default();
        parts.passive=true;
        parts.travel=[1.,-22.,0.];
        let mut velocity=[1.,-22.,0.];
        let spin=parts.limit_motion(1,&mut velocity,[40.,0.,0.]);
        assert_eq!(velocity,parts.travel);
        assert_eq!(spin,[12.,0.,0.]);
        velocity[1]=120.;
        parts.limit_motion(1,&mut velocity,spin);
        assert!(velocity[1]<0.);
    }

    #[test]
    fn direct_head_fallback_only_accepts_hard_world_impacts(){
        let mut h=impact(0.).unwrap();
        h.force=0.34;
        h.acceleration=18.;
        assert!(hard_head(4,&h));
        assert!(!hard_head(1,&h));
        assert!(!hard_head(4,&Impact{world:false,..h}));
        assert!(!hard_head(4,&Impact{acceleration:11.,..h}));
    }

    #[test]
    fn falling_piece_exchanges_momentum_and_can_be_woken(){
        let mut s=Separation::default();
        let b=&mut s.bodies[0];
        b.launch(2, impact(2.).unwrap(),[0.;4]);
        assert_eq!(b.pose[0][3],4.);
        b.pose[0][..3].copy_from_slice(&[0.,0.,0.]);
        b.pose[1][3]=0.;
        b.age=1.;
        b.velocity=[0.;3];
        b.spin=0.;
        let mut v=[0.,0.,-3.];
        assert!(!s.collide(Some(3),[0.13,0.,0.09],&mut v,0.5));
        assert!(s.collide(Some(12),[0.13,0.,0.09],&mut v,0.5));
        assert!((s.bodies[0].velocity[2]*1.7+v[2]*2.+6.).abs()<0.0001);
        let mut prop=[0.,0.,0.];
        assert!(s.collide(None,[0.13,0.,-0.09],&mut prop,1.));
        assert!(prop[2]<0.);
    }
    #[test]
    fn delayed_scores_expire_and_do_not_cross_regions() {
        for delay in [4, 8] {
            let mut s = Separation::default();
            let mut hits = [None; 25];
            hits[18] = impact(2.1);
            s.advance(Some([0.; 4]), [0; 25], &hits);
            let mut levels = [0; 25];
            levels[19] = 6;
            for _ in 1..delay {
                s.advance(Some([0.; 4]), levels, &[None; 25]);
            }
            levels[18] = 6;
            s.advance(Some([0.; 4]), levels, &[None; 25]);
            assert_eq!(s.pose[3][0][3], if delay == 4 { 21. } else { 0. });
        }
    }
    #[test]
    fn sweeps_hit_walls_and_leave_unsupported_edges() {
        let mut b = Debris::default();
        b.launch(0, impact(2.).unwrap(), [0.; 4]);
        b.fly(&mut |_, _, r| {
            assert_eq!(r, 0.12);
            Ok(Some(([-1., 0., 0.], 0.4)))
        });
        assert!(b.velocity[0] < 0.);
        for _ in 0..90 {
            b.fly(&mut |_, _, _| Ok(None));
        }
        assert!(b.pose[0][1] < 0.);
    }
    #[test]
    fn contact_gate_and_stain_retention() {
        let mut blood = Spatter::default();
        let mut h = impact(0.68).unwrap();
        h.acceleration = 17.;
        let mut hits = [None; 25];
        hits[18] = Some(h);
        let mut detached = Separation::default();
        let mut levels = [0; 25];
        levels[18] = 1;
        blood.update(levels, hits);
        assert_eq!(blood.rows()[0][3], 0.);
        detached.advance(Some([0.; 4]), levels, &hits);
        levels[18] = 4;
        detached.advance(Some([0.; 4]), levels, &[None; 25]);
        assert!(detached.pose[3][0][3] > 0.);
        for i in 0..24 {
            h.point = [i as f32, 0., 0.];
            blood.deposit(h, 18, 4);
            blood.deposit(h, 18, 4);
        }
        assert_eq!(blood.sites.len(), 24);

        assert!(blood.rows().chunks_exact(2).any(|site| site[0][0] == 0.));

        assert!(blood.rows().chunks_exact(2).any(|site| site[0][0] == 23.));
    }
    #[test]
    fn simultaneous_and_later_hits() {
        let mut s = Separation::default();
        let mut hits = [None; 25];
        hits[22] = impact(8.);
        hits[3] = impact(1.7);
        hits[15] = impact(2.);
        hits[8] = impact(2.2);
        s.advance(Some([0.; 4]), [0; 25], &hits);
        s.advance(Some([0.; 4]), [6; 25], &[None; 25]);
        assert_eq!(s.pose.map(|p| p[0][3]), [0., 9., 17., 0., 0., 0.]);
        hits[3] = impact(2.);
        hits[7] = impact(5.);
        hits[23] = impact(2.);
        hits[21] = impact(2.);
        s.advance(Some([0.; 4]), [6; 25], &hits);
        s.advance(Some([0.; 4]), [6; 25], &[None; 25]);
        assert_eq!(s.pose.map(|p| p[0][3]), [4., 9., 17., 22., 1., 0.]);
        assert!(s.pose[1][2][3] > s.pose[0][2][3]);
    }
}


// Unlimited: compare whole-skater momentum over the preceding tenth of a
// second. The landing can precede the wipeout flag by more than one tick.
#[derive(Default)]
pub(crate) struct ShoeMotion {
    history: [Option<[f32; 3]>; 6],
    last: Option<[f32; 3]>,
    contact: u8,
}

#[derive(Clone, Copy)]
pub(crate) struct Stop {
    incoming: [f32; 3],
    change: [f32; 3],
    strength: f32,
}

impl ShoeMotion {
    pub(crate) fn observe(&mut self, pos: [f32; 3], velocity: [f32; 3], bail: bool, hit: bool) -> Option<Stop> {
        let dot = |a: [f32; 3], b: [f32; 3]| a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
        if !pos.into_iter().chain(velocity).all(f32::is_finite) {
            *self = Self::default();
            return None;
        }
        if let Some(last) = self.last {
            let delta = std::array::from_fn(|k| pos[k]-last[k]);
            if dot(delta,delta) > 4. { *self = Self::default(); }
        }
        self.last = Some(pos);
        self.contact = if hit { 4 } else { self.contact.saturating_sub(1) };
        let mut best: Option<Stop> = None;
        if bail && self.contact > 0 {
            for &incoming in self.history.iter().flatten() {
                let speed = dot(incoming,incoming).sqrt();
                if !(8.0..=95.).contains(&speed) { continue; }
                let change = std::array::from_fn(|k| incoming[k]-velocity[k]);
                let loss = dot(change,incoming)/speed;
                let strength = dot(change,change).sqrt();
                // A hard deflection counts too. Acceleration along the current
                // path or a gradual runout cannot throw a shoe.
                if loss >= 4. && strength >= 6. && best.is_none_or(|old| strength > old.strength) {
                    best = Some(Stop { incoming, change, strength });
                }
            }
        }
        if best.is_some() {
            // Consume this collision once even if the solver reports it for several ticks.
            self.history = [None; 6];
            self.contact = 0;
        }
        self.history.rotate_right(1);
        self.history[0] = Some(velocity);
        best
    }
}

// Contact proxies for the native dynamic bodies. The world sweep handles the
// detailed static mesh. A closing contact exchanges equal and opposite impulses.
impl Separation {
    pub(crate) fn footwear(&self) -> [[[f32; 4]; 2]; 2] {
        Self::accessory_poses(&self.shoes)
    }

    pub(crate) fn headwear(&self) -> [[[f32;4];2];2] {
        Self::accessory_poses(&self.gear)
    }

    fn accessory_poses(items:&[Debris;2]) -> [[[f32;4];2];2] {
        std::array::from_fn(|i| {
            let b=&items[i];
            let mut pose = b.pose;
            // Roll about the length of the capsule while airborne. The
            // support normal controls the sole again as it comes to rest.
            let speed = b.velocity[1].abs().min(2.) * 0.5;
            if speed > 0. && b.age > 0. {
                let [_,_,_,yaw] = pose[1];
                let roll = (b.age * b.spin).sin() * 1.4 * speed;
                let (s,c) = roll.sin_cos();
                pose[1] = [-yaw.sin()*s, c, yaw.cos()*s, yaw];
            }
            pose
        })
    }

    // Start at the live foot, even if the surface stopped a shoulder or the
    // torso. Do not apply an injury or relaunch from a missing foot.
    pub(crate) fn advance_shoes(
        &mut self,
        stop: Option<Stop>,
        feet: Option<[[f32; 3]; 2]>,
        mut sweep: impl FnMut([f32; 3], [f32; 3], f32) -> Sweep,
    ) {
        for shoe in &mut self.shoes {
            if shoe.pose[0][3] > 0. {
                shoe.fly(&mut sweep);
                shoe.age += 1. / 60.;
            }
        }
        let (Some(stop), Some(feet)) = (stop, feet) else { return };
        if !feet.iter().flatten().all(|v| v.is_finite()) { return; }
        let lead = (0..3).map(|k| (feet[1][k]-feet[0][k])*stop.change[k]).sum::<f32>();
        let first = usize::from(lead > 0.);
        for (side, shoe) in self.shoes.iter_mut().enumerate() {
            if self.pose[side+2][0][3] > 0. || shoe.pose[0][3] > 0. { continue; }
            if side != first && stop.strength < 11. { continue; }
            let sign = if side == 0 { 1. } else { -1. };
            let energy = stop.strength.min(21.);
            let [x,y,z] = feet[side];
            let v = stop.incoming;
            let heading = v[2].atan2(v[0]);
            let (s,c) = heading.sin_cos();
            shoe.floor = [x,y-0.09,z];
            shoe.velocity = [
                (v[0]*0.57).clamp(-9.,9.) - sign*s*1.65,
                0.9 + energy*0.12,
                (v[2]*0.57).clamp(-9.,9.) + sign*c*1.65,
            ];
            shoe.spin = sign*(6. + 0.35*energy);
            shoe.pose = [
                [x, y+0.045, z, 26.],
                [0.,1.,0.,shoe.velocity[2].atan2(shoe.velocity[0])],
            ];
            if std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some() {
                eprintln!("HoM shoe released side {side} entering {v:?} change {:?} foot {:?}",stop.change,feet[side]);
            }
        }
    }

    pub(crate) fn advance_headwear(&mut self, stop:Option<Stop>, head:Option<[f32;3]>,
        worn:[bool;2], mut sweep:impl FnMut([f32;3],[f32;3],f32)->Sweep) {
        for (i,item) in self.gear.iter_mut().enumerate() {
            if item.pose[0][3]>0. {
                item.fly(&mut sweep);
                item.age+=1./60.;
                continue;
            }
            let (Some(stop),Some([x,y,z]))=(stop,head) else {continue};
            if !worn[i] || self.bodies[4].age>0. || ![x,y,z].iter().all(|v|v.is_finite()) {continue;}
            let [vx,_,vz]=stop.incoming;
            let (s,c)=vz.atan2(vx).sin_cos();
            let side=if i==0 {-1.}else{1.};
            let carry=if i==0 {0.36}else{0.58};
            item.velocity=[(vx*carry).clamp(-9.,9.)-side*s,
                if i==0 {2.25}else{0.8},(vz*carry).clamp(-9.,9.)+side*c];
            item.floor=[x,y-1.55,z];
            item.spin=side*(5.+0.32*stop.strength.min(20.));
            item.pose=[[x,y+if i==0 {0.11}else{0.01},z,27.+i as f32],
                [0.,1.,0.,item.velocity[2].atan2(item.velocity[0])]];
            if std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some(){
                eprintln!("HoM loose headwear {i} at {head:?}");
            }
        }
    }

    // A manual effect bypasses impact thresholds only on this edge. Existing
    // debris keeps its transform, age and contacts. Never fabricate scores.
    pub(crate) fn burst(&mut self, v:[f32;4], anchors:[[f32;3];4]) {
        let [hip,head,left,right]=anchors;
        if !anchors.iter().flatten().chain(&v).all(|x|x.is_finite()) {return;}
        for (g,i) in [4,8,17,21,0,13].into_iter().enumerate() {
            if g==5 && !crate::gore::on(crate::gore::Setting::Split) {continue;}
            let b=&mut self.bodies[g];
            if b.pose[0][3]>0. {continue;}
            let side=if g%2==0 {1.}else{-1.};
            let lateral=[side*0.866,0.,if g<2 {0.5}else{-0.5}];
            let point=match g {
                0|1=>std::array::from_fn(|k|hip[k]+0.65*(head[k]-hip[k])+0.19*lateral[k]),
                2|3=>std::array::from_fn(|k|hip[k]+0.23*(anchors[g][k]-hip[k])),
                5=>std::array::from_fn(|k|hip[k]+0.13*(head[k]-hip[k])),
                _=>head,
            };
            b.launch(i,Impact{point,normal:[0.,1.,0.],direct_ratio:3.,force:0.,acceleration:0.,world:false},v);
            b.floor[1]=left[1].min(right[1]).min(hip[1])-0.09;
            b.pose[0][1]=point[1];
            b.velocity=[v[0]*0.45+lateral[0]*4.,if g==4 {5.6}else if g<2 {3.8}else{2.4},v[2]*0.45+lateral[2]*4.];
            b.pose[1][3]=lateral[2].atan2(lateral[0]);
            b.spin=side*(8.+g as f32);
            self.styles[g]=1+(flow::noise(point[0].to_bits()^point[2].to_bits()^i as u32)*7.) as u8;
            if g==5 {b.velocity=b.velocity.map(|a|a*0.41); b.spin*=0.31;}
            self.pose[g]=[b.pose[0],b.pose[1],[b.velocity[0],b.velocity[1],b.velocity[2],0.]];
        }
    }

    pub(crate) fn collide(&mut self, local:Option<usize>, centre:[f32;3], velocity:&mut [f32;3], inverse_mass:f32)->bool {
        if let Some(i)=local && (1..=23).contains(&i) && centre.iter().all(|x|x.is_finite()) {
            if self.centres[i-1].is_none(){ self.centres[i-1]=Some(centre); }
            if self.missing(i-1){return false;}
        }
        if let Some(i)=local && i>0 && let Some(g)=group(i-1) {
            let cut=self.bodies[g].pose[0][3] as usize;
            if cut>0 && (g==4 || i<=cut) {return false;}
        }
        if local.is_some_and(|i|i>0 && self.missing(i-1)) {return false;}
        let other=match local {
            Some(1|11..=14|23)=>0.123,
            Some(2..=10)=>0.058,
            Some(_)=>0.087,
            None=>(0.067/inverse_mass.cbrt()).clamp(0.042,0.29),
        };
        if !inverse_mass.is_finite() || inverse_mass <= 0.
            || !centre.into_iter().chain(*velocity).all(f32::is_finite) { return false; }
        let mut touched=self.contact_legs(centre,velocity,inverse_mass,other);
        for (id,b) in self.bodies.iter_mut().chain(&mut self.shoes).chain(&mut self.gear).enumerate() {
            let p=b.pose[0];
            if p[3]==0. || (local.is_some() && b.age<0.09) {continue;}
            let (radius,reach,mass)=b.size();
            let yaw=b.pose[1][3];
            let axis=[yaw.cos(),0.,yaw.sin()];
            let dot=|a:[f32;3],b:[f32;3]|a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
            let d=std::array::from_fn(|k|centre[k]-p[k]);
            let at=dot(d,axis).clamp(0.,reach*2.);
            let n=std::array::from_fn(|k|d[k]-axis[k]*at);
            let d2=dot(n,n);
            if !(0.000001..(radius+other).powi(2)).contains(&d2) {continue;}
            let normal=n.map(|v|v/d2.sqrt());
            let tangent=[-axis[2],0.,axis[0]];
            let lever=(at-reach)*dot(tangent,normal);
            let closing=dot(std::array::from_fn(|k|b.velocity[k]-velocity[k]),normal)+lever*b.spin;
            if closing<0.14 {continue;}
            let angular=3./(mass*(reach*reach+3.*radius*radius));
            let impulse=(1.22*closing/(inverse_mass+1./mass+lever*lever*angular)).min(8.*mass);
            for k in 0..3 {
                let j=impulse*normal[k];
                velocity[k]+=j*inverse_mass;
                b.velocity[k]-=j/mass;
            }
            b.spin=(b.spin-impulse*lever*angular).clamp(-16.,16.);
            if let Some(pose) = self.pose.get_mut(id) { pose[2]=[b.velocity[0],b.velocity[1],b.velocity[2],b.age]; }
            touched=true;
            if std::env::var_os("SKATE2_TRACE_HOM_INJURIES").is_some(){
                eprintln!("HoM exchange body {local:?} piece {id} impulse {impulse}");
            }
        }
        touched
    }

}


#[cfg(test)]
mod shoe_tests {
    use super::*;

    const FEET: [[f32; 3]; 2] = [[0.,0.09,0.2],[0.,0.09,-0.2]];

    #[test]
    fn speed_and_contact_both_required() {
        for (before, after, contact, bail) in [(5.,0.,true,true),(12.,11.,true,true),
            (11.,15.,true,true),(12.,0.,false,true),(12.,0.,true,false)] {
            let mut m = ShoeMotion::default();
            m.observe([0.;3],[before,0.,0.],false,false);
            assert!(m.observe([0.;3],[after,0.,0.],bail,contact).is_none());
        }
        let mut m = ShoeMotion::default();
        m.observe([0.;3],[18.,0.,0.],false,false);
        assert!(m.observe([40.,0.,0.],[0.;3],true,true).is_none());
    }

    #[test]
    fn one_stop_one_shoe_with_intact_feet() {
        let mut m = ShoeMotion::default();
        let mut sim = Separation::default();
        m.observe([0.;3],[0.,0.,-10.],false,false);
        let stop = m.observe([0.;3],[0.;3],true,true);
        sim.advance_shoes(stop,Some(FEET),|_,_,_|Err(()));
        assert_eq!(sim.footwear()[0][0][3],0.);
        assert_eq!(sim.footwear()[1][0][3],26.);
        assert_eq!(sim.pose,[[[0.;4];3];6]);
        assert!(m.observe([0.;3],[0.;3],true,true).is_none());
        for _ in 0..240 { sim.advance_shoes(None,None,|_,_,_|Err(())); }
        assert_eq!(sim.shoes[1].velocity,[0.;3]);
        sim.advance(None,[0;25],&[None;25]);
        assert_eq!(sim.footwear(),[[[0.;4];2];2]);
    }

    #[test]
    fn sharp_redirect_can_release_both_but_never_from_missing_foot() {
        let mut m = ShoeMotion::default();
        m.observe([0.;3],[10.,0.,0.],false,false);
        let stop = m.observe([0.;3],[0.,0.,10.],true,true);
        let mut sim = Separation::default();
        sim.advance_shoes(stop,Some(FEET),|_,_,_|Err(()));
        assert!(sim.footwear().iter().all(|p| p[0][3]==26.));
        let mut sim = Separation::default();
        sim.pose[2][0][3] = 17.;
        sim.advance_shoes(stop,Some(FEET),|_,_,_|Err(()));
        assert_eq!(sim.footwear()[0][0][3],0.);
        assert_eq!(sim.footwear()[1][0][3],26.);
    }
}

#[cfg(test)]
mod gear_tests {
    use super::*;
    #[test]
    fn burst_all_and_reset() {
        let mut sim = Separation::default();
        let p = [[0., 1., 0.], [0., 1.65, 0.], [0.1, 0., 0.], [-0.1, 0., 0.]];
        sim.burst([0.; 4], p);
        assert_eq!(sim.pose.map(|v| v[0][3]), [5., 9., 18., 22., 1., 14.]);
        let frame = sim.pose;
        sim.burst([1.; 4], p);
        assert_eq!(frame, sim.pose);
        sim.advance(None, [0; 25], &[None; 25]);
        assert_eq!(sim.pose, [[[0.; 4]; 3]; 6]);
    }
    #[test]
    fn airborne_accessory_lifetime() {
        for mask in 0..4 {
            let mut sim = Separation::default();
            let p = Some([0., 1.65, 0.]);
            let stop = Some(Stop {
                incoming: [12., 0., 0.],
                change: [12., 0., 0.],
                strength: 12.,
            });
            let worn = [mask & 1 != 0, mask & 2 != 0];
            sim.advance_headwear(None, p, worn, |_, _, _| Ok(None));
            assert!(sim.headwear().iter().all(|r| r[0][3] == 0.));
            sim.advance_headwear(stop, p, worn, |_, _, _| Ok(None));
            for (i, row) in sim.headwear().iter().enumerate() {
                assert_eq!(row[0][3], if worn[i] { 27. + i as f32 } else { 0. });
            }
            sim.advance_headwear(None, p, worn, |_, _, _| Ok(None));
            sim.advance(None, [0; 25], &[None; 25]);
            assert_eq!(sim.headwear(), [[[0.; 4]; 2]; 2]);
        }
    }
}
