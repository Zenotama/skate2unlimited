//! World-space light lists for the moving clock. Each 16 m cell carries
//! four bit masks. Fragments visit only intersecting sources, even when
//! distant lamps are visible down a long avenue.
pub(super) const COUNT: usize = 128;
// Distant lenses are depth-tested sprites only. They never consume a
// near light, shadow tile or cell bit, and carry no surface irradiance.
pub(super) const DISTANT: usize = 384;
pub(super) const DISTANT_BYTES: usize = DISTANT * 16;

pub(super) fn distant_lenses(
    eye: [f32; 3],
    sources: &[[f32; 3]],
    nearby: &Lamps,
    scale: f32,
    bytes: &mut [u8],
) -> usize {
    let limit = 350. * scale;
    let mut candidates: Vec<_> = sources.iter().filter_map(|&p| {
        let d = separation(eye, p).sqrt();
        if !d.is_finite() || d >= limit { return None; }
        let local = nearby.chunks_exact(2).skip(32)
            .find(|slot| slot[0][3] == 3. && separation(p, [slot[0][0], slot[0][1], slot[0][2]]) <= 1.44)
            .map_or(0., |slot| slot[1][0]);
        (local < 1.).then_some((d, p, 1. - local))
    }).collect();
    candidates.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut heads = Vec::with_capacity(candidates.len().min(DISTANT + 1));
    for (d, p, gain) in candidates {
        if !heads.iter().any(|&(_, q, _)| separation(p, q) <= 1.44) {
            heads.push((d, p, gain));
            if heads.len() > DISTANT { break; }
        }
    }
    let edge = heads.get(DISTANT).map_or(limit, |head| head.0);
    for (dst, &(d, [x, y, z], gain)) in bytes.chunks_exact_mut(16).zip(&heads) {
        let t = ((edge - d) / (edge * 0.22).max(1.)).clamp(0., 1.);
        let power = gain * t * t * (3. - 2. * t) / (1. + (d / 480.).powi(2));
        for (out, value) in dst.chunks_exact_mut(4).zip([x, y, z, power]) {
            out.copy_from_slice(&value.to_ne_bytes());
        }
    }
    heads.len().min(DISTANT)
}

#[test]
fn distant_lenses_do_not_duplicate_or_displace_near_lights() {
    let mut lamps = [[0.; 4]; COUNT * 2];
    lamps[64] = [12., 5., 0., 3.];
    lamps[65][0] = 1.;
    let sources = [[12., 5., 0.], [412., 0., 0.], [412.2, 0., 0.], [1300., 0., 0.]];
    let mut data = [0; DISTANT_BYTES];
    assert_eq!(distant_lenses([0.; 3], &sources, &lamps, 1., &mut data), 0);
    assert_eq!(distant_lenses([0.; 3], &sources, &lamps, 3., &mut data), 1);
    assert_eq!(f32::from_ne_bytes(data[..4].try_into().unwrap()), 412.);
    lamps[65][0] = 0.5;
    assert_eq!(distant_lenses([0.; 3], &sources, &lamps, 3., &mut data), 2);
    assert!((0.49..0.51).contains(&f32::from_ne_bytes(data[12..16].try_into().unwrap())));
}

const WIDTH: usize = 24;
const CELL: f32 = 16.;
pub(super) const GRID_BYTES: usize = WIDTH * WIDTH * 16;
pub(super) type Lamps = [[f32; 4]; COUNT * 2];

pub(super) fn grid(eye: [f32; 3], lights: &Lamps) -> [[u32; 4]; WIDTH * WIDTH] {
    let mut cells = [[0; 4]; WIDTH * WIDTH];
    for (slot, light) in lights.chunks_exact(2).enumerate() {
        if light[0][3] == 0. {
            continue;
        }
        let range = light[1][3] + 0.05;
        let axis = |k: usize, offset: f32| {
            (((light[0][k] - eye[k] + offset) / CELL + 12.).floor() as usize).min(WIDTH - 1)
        };
        for z in axis(2, -range)..=axis(2, range) {
            for x in axis(0, -range)..=axis(0, range) {
                cells[z * WIDTH + x][slot / 32] |= 1 << (slot % 32);
            }
        }
    }
    cells
}

/// Keep world-space lamp heads while a neighbouring sector replaces a map
/// generation. Never feed the held entries back as fresh observations.
#[derive(Default)]
pub(super) struct FixtureHistory {
    location: String,
    last: Option<(std::time::Instant, [f32; 3])>,
    heads: Vec<([f32; 3], f32)>,
    edge: Option<f32>,
}

impl FixtureHistory {
    pub(super) fn reset(&mut self) {
        self.last = None;
        self.heads.clear();
        self.edge = None;
    }

    pub(super) fn update(
        &mut self,
        location: &str,
        eye: [f32; 3],
        sources: &[[f32; 3]],
        lamps: &mut Lamps,
        now: std::time::Instant,
    ) {
        let dt = self.last.map_or(0., |(then, _)| now.saturating_duration_since(then).as_secs_f32());
        if location != self.location || dt > 3. || self.last.is_some_and(|(_, p)| separation(p, eye) > 96.*96.) {
            self.reset();
            location.clone_into(&mut self.location);
        }
        self.last = Some((now, eye));
        for (_, age) in &mut self.heads { *age += dt; }
        self.heads.retain(|&(p, age)| age < 2. && range(eye, p) < 180.);
        // Work only on nearby sources. Keep one representative of coincident
        // hood and bulb geometry so LOD changes do not move shadow origins.
        let incoming = nearby(eye, sources);
        for (_, p) in incoming {
            if let Some((_, age)) = self.heads.iter_mut().find(|(q, _)| separation(p, *q) <= 1.44) {
                *age = 0.;
            } else {
                self.heads.push((p, 0.));
            }
        }
        self.heads.sort_unstable_by(|(a,_),(b,_)| range(eye,*a).total_cmp(&range(eye,*b)));
        self.heads.truncate(COUNT);
        let limit = self.heads.get(COUNT-32).map_or(170., |(p,_)| range(eye,*p).min(170.));
        // The budget can shrink immediately. Ease its recovery when a dense
        // block leaves the window, rather than flashing distant lights on.
        let edge = self.edge.map_or(limit, |old| limit.min(old + dt*90.));
        self.edge = Some(edge);
        write_fixtures(eye, &self.heads, edge, lamps);
    }
}

fn separation(a: [f32;3], b: [f32;3]) -> f32 {
    (a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)
}

fn range(eye:[f32;3], p:[f32;3]) -> f32 {
    // A high fly-in used to turn off an entire street at 42 m.
    let height = ((p[1]-eye[1]).abs()-24.).max(0.);
    ((p[0]-eye[0]).powi(2)+(p[2]-eye[2]).powi(2)+height*height).sqrt()
}

fn nearby(eye:[f32;3], sources:&[[f32;3]]) -> Vec<(f32,[f32;3])> {
    let mut near: Vec<_> = sources.iter().filter_map(|&p| {
        let d = range(eye,p);
        (d < 170.).then_some((d,p))
    }).collect();
    near.sort_unstable_by(|a,b| a.0.total_cmp(&b.0));
    near
}

pub(super) fn streetlights(eye:[f32;3], sources:&[[f32;3]], lamps:&mut Lamps) {
    FixtureHistory::default().update("", eye, sources, lamps, std::time::Instant::now());
}

fn write_fixtures(eye:[f32;3], fixtures:&[([f32;3],f32)], edge:f32, lamps:&mut Lamps) {
    let soft = (edge * 0.25).clamp(6.,36.);
    for (slot, &(p, age)) in lamps.chunks_exact_mut(2).skip(32).zip(fixtures) {
        let t = ((edge-range(eye,p))/soft).clamp(0.,1.);
        let hold = ((2.-age)/0.8).clamp(0.,1.);
        slot[0] = [p[0],p[1],p[2],3.];
        slot[1] = [t*t*(3.-2.*t)*hold*hold*(3.-2.*hold),-1.,0.,18.];
    }
}

#[test]
fn fixtures_survive_partial_refresh_and_fade_only_when_absent() {
    let mut history=FixtureHistory::default();
    let now=std::time::Instant::now();
    let a=[0.,7.,0.];
    let b=[15.,7.,0.];
    let mut draw=|ms, name, y, sources:&[[f32;3]]| {
        let mut lights=[[0.;4];256];
        history.update(name,[0.,y,0.],sources,&mut lights,now+std::time::Duration::from_millis(ms));
        [lights[65][0],lights[67][0]]
    };
    assert_eq!(draw(0,"plaza",1.,&[a,b]),[1.,1.]);
    assert_eq!(draw(200,"plaza",60.,&[b]),[1.,1.]);
    assert_eq!(draw(800,"plaza",1.,&[]),[1.,1.]);
    let held=draw(1600,"plaza",1.,&[b]);
    assert!((0.45..0.55).contains(&held[0]));
    assert_eq!(held[1],1.);
    assert_eq!(draw(2100,"plaza",1.,&[b]),[1.,0.]);
    assert_eq!(draw(2110,"waterfront",1.,&[]),[0.,0.]);
}

// Four columns per row. Only allocate rows the selected range can use.
pub(super) const TILES: usize = 16;
pub(super) fn tile_budget() -> usize {
    let distance = skate2_core::ui::graphics::active().distance();
    ((8. * distance) as usize).min(TILES)
}
#[derive(Default)]
pub(super) struct LampPlan {
    pub positions: [[f32; 3]; TILES],
    /// The same fixture and tile handoff fades used on the pavement.
    pub mist_weights: [f32; TILES],
    pub count: usize,
}

pub(super) fn shadow_plan(eye: [f32; 3], lamps: &mut Lamps) -> LampPlan {
    let mut plan = LampPlan::default();
    let distance = |p: &[f32;4]| (p[0]-eye[0]).hypot(p[2]-eye[2]);
    let limit = 48. * skate2_core::ui::graphics::active().distance();
    // Start fading before the next omitted lamp, keeping the handoff smooth.
    let budget = tile_budget();
    let edge = lamps.chunks_exact(2).skip(32).filter(|l| l[0][3]==3.)
        .nth(budget).map_or(limit, |l| distance(&l[0]).min(limit));
    for l in lamps.chunks_exact_mut(2).skip(32).filter(|l| l[0][3]==3.).take(budget) {
        let t = ((edge-distance(&l[0])) / (edge*0.22).clamp(1.5,9.)).clamp(0.,1.);
        if t <= 0. {break;}
        plan.positions[plan.count].copy_from_slice(&l[0][..3]);
        l[1][1] = plan.count as f32;
        l[1][2] = t*t*(3.-2.*t);
        plan.mist_weights[plan.count] = l[1][0] * l[1][2];
        plan.count += 1;
    }
    plan
}

// Downward, +X to the right, +Z at the top. Match street_visibility
// in local_lights.wgsl. Start below the lamp's own housing.
const NEAR: f32 = 0.4;
const RANGE: f32 = 18.;
const SLOPE: f32 = 1.9;
pub(super) fn lamp_clip([x,y,z]: [f32;3]) -> [f32;16] {
    let q = 1./SLOPE;
    let a = RANGE/(RANGE-NEAR);
    [q,0.,0.,0., 0.,0.,-a,-1., 0.,q,0.,0., -x*q,-z*q,(y-NEAR)*a,y]
}

pub(super) fn in_cone(p:[f32;3], [lo,hi]:[[f32;3];2]) -> bool {
    let far = p[1]-lo[1];
    let near = (p[1]-hi[1]).max(NEAR);
    if far < near || near >= RANGE {return false;}
    let gap = |k:usize| (lo[k]-p[k]).max(p[k]-hi[k]).max(0.);
    let dx = gap(0);
    let dz = gap(2);
    dx.max(dz) <= SLOPE*far && dx*dx+dz*dz+near*near <= RANGE*RANGE
}

#[test]
fn lamp_tiles_fade_at_handoff_and_ignore_mobile_lights() {
    let mut lights = [[0.;4]; COUNT*2];
    lights[0]=[1.,1.,0.,1.];
    let sources: [[f32;3];TILES+2] = std::array::from_fn(|i| [i as f32*2.,8.,0.]);
    streetlights([0.;3],&sources,&mut lights);
    let plan = shadow_plan([0.;3],&mut lights);
    let budget = tile_budget();
    assert_eq!(plan.count,budget);
    assert_eq!(plan.positions[..budget], sources[..budget]);
    assert_eq!(lights[1],[0.;4]);
    assert_eq!(lights[65][2],1.);
    let omitted = 64 + 2*budget;
    assert!((0.01..0.99).contains(&lights[omitted-1][2]));
    assert_eq!(lights[omitted+1][2],0.);
    assert_eq!(plan.mist_weights[budget-1],lights[omitted-1][2]);
    assert!(plan.mist_weights[budget..].iter().all(|&x| x == 0.));
    assert_eq!(lights[omitted][3],3.);
}

#[test]
fn street_clip_matches_light_space_depth_and_culling() {
    let p=[11.,8.,32.];
    let m=lamp_clip(p);
    for h in [0.4,2.,8.,18.] {
        let y=p[1]-h;
        let w=m[7]*y+m[15];
        assert!(((m[6]*y+m[14])/w - 18./17.6*(1.-0.4/h)).abs()<0.00001);
    }
    assert!(in_cone(p,[[10.,0.,31.],[12.,2.,33.]]));
    assert!(!in_cone(p,[[10.,7.8,31.],[12.,8.2,33.]]));
    assert!(!in_cone(p,[[27.,7.,31.],[28.,8.,33.]]));
    assert!(!in_cone(p,[[10.,-23.,31.],[12.,-15.,33.]]));
}

// A batch can span several intersections, at different elevations. Find
// local maxima above the traffic signs, then fit the underside of each
// overhanging light. A thin pole cap fails the minimum width check.
pub(super) fn mast_lamps(vertices: &[[f32;3]]) -> Vec<[f32;3]> {
    let mut points = vertices.iter().copied().filter(|v|v.iter().all(|x|x.is_finite())).collect::<Vec<_>>();
    points.sort_unstable_by(|a,b|b[1].total_cmp(&a[1]));
    let mut peaks = Vec::<[f32;3]>::new();
    let mut lights = Vec::new();
    for (index,&p) in points.iter().enumerate() {
        let d2=|q:[f32;3]|(p[0]-q[0]).powi(2)+(p[2]-q[2]).powi(2);
        if peaks.iter().any(|&q|d2(q)<3.8*3.8){continue;}
        peaks.push(p);
        let mut sum=[0.;2];
        let mut low=p[1];
        let mut wide=false;
        let mut count=0;
        for &q in &points[index..] {
            if p[1]-q[1] > 0.34 {break;}
            let d=d2(q);
            if d>0.75*0.75 {continue;}
            wide |= d>0.33*0.33;
            low=low.min(q[1]);
            sum[0]+=q[0];
            sum[1]+=q[2];
            count+=1;
        }
        if count>=6 && wide && low<p[1]-0.09 {
            lights.push([sum[0]/count as f32,low-0.018,sum[1]/count as f32]);
        }
    }
    lights
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picks_overhanging_lenses_at_different_street_heights() {
        let mut vertices=vec![[0.,0.,0.],[0.,8.,0.],[22.,-1.,0.]];
        for (x,y) in [(3.,8.3),(18.,4.0)] {
            for offset in [-0.24,0.,0.24] {
                vertices.extend([[x+offset,y,0.],[x+offset,y-0.2,0.1]]);
            }
        }
        let lights=mast_lamps(&vertices);
        assert_eq!(lights.len(),2);
        assert!((lights[0][0]-3.).abs()<0.01 && (lights[1][1]-3.782).abs()<0.01);
    }
    #[test]
    fn a_distant_light_fades_and_survives_traffic() {
        let mut lamps = [[0.; 4]; COUNT * 2];
        for pair in lamps.chunks_exact_mut(2).take(32) {
            pair[0][3] = 1.;
        }
        streetlights(
            [0.; 3],
            &[[0., 7., 85.], [0., 8., 151.], [0., 7., 172.]],
            &mut lamps,
        );
        assert_eq!(lamps[65][0], 1.);
        assert!((0.01..0.99).contains(&lamps[67][0]));
        assert_eq!(lamps[68][3], 0.);
        let cells = grid([0.; 3], &lamps);
        assert_eq!(cells[17 * WIDTH + 12][1], 1);
        assert_eq!(cells[12 * WIDTH + 12][1], 0);
    }
}

pub(super) fn glow(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    samples: u32,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let label = Some("City light lens glow");
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label,
        source: wgpu::ShaderSource::Wgsl(include_str!("lamp_glow.wgsl").into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label,
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label,
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                write_mask: wgpu::ColorWrites::RED
                    | wgpu::ColorWrites::GREEN
                    | wgpu::ColorWrites::BLUE,
                blend: Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::One,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent::REPLACE,
                }),
            })],
        }),
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: super::DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: samples,
            ..Default::default()
        },
        cache: None,
        multiview_mask: None,
    })
}
