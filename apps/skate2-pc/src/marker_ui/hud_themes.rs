//! HUD placement on the full output surface, independent of the menu safe area.
use super::Batch;

pub(super) fn extra(size:(u32,u32))->f32 {
    if size.1==0 || size.0 as u64*9<=size.1 as u64*16
        || !skate2_core::hud_theme::current().screen_edges() {return 0.}
    (360.*size.0 as f32/size.1 as f32-640.).floor()
}

pub(super) fn offset(size:(u32,u32))->f32 {
    let inset=extra(size);
    inset/(640.+inset)
}

// Move an entire side panel, including its mask. Leave the map, central
// messages, full-stage backdrops and two-column layouts in their own frame.
pub(super) fn panel(batches:&mut [Batch],size:(u32,u32)) {
    let margin=offset(size);
    if batches.is_empty() || margin==0. { return; }
    let (mut lo,mut hi)=(1.0f32,-1.0f32);
    for v in batches.iter().flat_map(|b| &b.vertices) {
        if v[3]<=0. {return;}
        let x=v[0]/v[3];
        lo=lo.min(x);
        hi=hi.max(x);
    }
    let limit=1.-margin;
    if lo < -0.58*limit && hi < 0.10*limit {
        edge(batches,size,-1.);
    } else if hi > 0.58*limit && lo > -0.10*limit {
        edge(batches,size,1.);
    }
}

pub(super) fn edge(batches: &mut [Batch], size: (u32, u32), side: f32) {
    let shift=offset(size)*side;
    if shift == 0. {
        return;
    }
    for vertex in batches.iter_mut().flat_map(|batch| &mut batch.vertices) {
        let w = vertex[3];
        vertex[0] += shift * w;
    }
}

/// Ranges in draw order. Dock after interface scaling so smaller UI sizes
/// cannot reintroduce a margin. Clip-space offsets preserve perspective.
#[derive(Default)]
pub(super) struct Dock {
    pub navigation: std::ops::Range<usize>,
    pub phone: std::ops::Range<usize>,
    pub clock: std::ops::Range<usize>,
    pub session: std::ops::Range<usize>,
    pub pop: std::ops::Range<usize>,
    pub events: std::ops::Range<usize>,
    pub score: std::ops::Range<usize>,
    pub objectives: std::ops::Range<usize>,
    pub pulse: std::ops::Range<usize>,
    pub bail: std::ops::Range<usize>,
    pub compass: bool,
    pub timer: std::ops::Range<usize>,
    pub history: std::ops::Range<usize>,
    pub board: std::ops::Range<usize>,
    pub lobby: bool,
}

#[derive(Default)]
pub(super) struct Attention {
    radar: Option<std::time::Instant>,
    roster: Option<std::time::Instant>,
    last_room: Vec<(u8,String,bool,&'static str)>,
}
pub(super) fn passive_alpha(mode:usize,seconds:f32)->f32{
    let (delay,floor)=match mode {1=>(6.,0.28),2=>(2.5,0.),_=>return 1.};
    let t=((seconds-delay)/0.65).clamp(0.,1.);
    1.-(1.-floor)*t*t*(3.-2.*t)
}
impl Attention {
    pub fn room(&mut self,people:&[skate2_core::challenge::leaderboard_hud::LobbyMember]) {
        let changed=people.len()!=self.last_room.len() || people.iter().zip(&self.last_room)
            .any(|(p,old)|p.slot!=old.0||p.name!=old.1||p.host!=old.2||p.client!=old.3);
        if changed {
            self.last_room=people.iter().map(|p|(p.slot,p.name.clone(),p.host,p.client)).collect();
            self.roster=None;
        }
    }
    pub fn wake(&mut self){self.radar=None;self.roster=None;}
    pub fn fade(&mut self,dock:&Dock,batches:&mut [Batch],mode:usize) {
        if mode==0 {self.wake();return;}
        let now=std::time::Instant::now();
        let mut dim=|range:std::ops::Range<usize>,clock:&mut Option<std::time::Instant>| {
            if range.is_empty(){return;}
            let elapsed=now.duration_since(*clock.get_or_insert(now)).as_secs_f32();
            let alpha=passive_alpha(mode,elapsed);
            for vertex in batches[range].iter_mut().flat_map(|b|&mut b.vertices){vertex[9]*=alpha;}
        };
        dim(dock.navigation.clone(),&mut self.radar);
        dim(dock.clock.clone(),&mut self.radar);
        if dock.lobby {dim(dock.board.clone(),&mut self.roster);}
        else {self.roster=None;}
    }
}

// The Skate 1 movie already supplies its safe-area registration. Retain
// explicit Studio placements, scaling and edge docking as user overrides.
pub(super) fn skate1_stage(prefs: skate2_core::hud_theme::Preferences) -> bool {
    use skate2_core::hud_theme::{Setting::*, layout};
    prefs.index(MinimapStyle) == 3
        && prefs.index(RadarPosition) == 0
        && !prefs.screen_edges()
        && prefs.index(Scale) == 0
        && prefs.index(HudScale) == 0
        && (prefs.index(Menus) != 0 || layout::layout().get(RadarPosition).is_none())
}

// Reserve through the lower edge of the fixed radar box for other widgets.
// A taller clock above it still takes priority over the native inset.
fn stage_bottom(batches: &[Batch], inset: f32) -> Option<f32> {
    let mut bottom = 0_f32;
    for v in bounds(batches).iter().flat_map(|b| &b.vertices) {
        if v[3] <= 0. {
            continue;
        }
        let down = 1. - v[1] / v[3];
        if !(inset..=2.).contains(&down) {
            return None;
        }
        bottom = bottom.max(down);
    }
    (bottom > 0.).then_some(bottom)
}

impl Dock {
    pub fn apply(self, batches: &mut [Batch]) {
        use skate2_core::hud_theme::{Setting::*, current};
        let prefs = current();
        if !prefs.menus() {
            if !prefs.screen_edges() {
                return;
            }
            let phone = snap(&mut batches[self.phone], -1., 1., 0.);
            snap(&mut batches[self.events], -1., 1., phone);
            let clock = snap(&mut batches[self.clock], 1., 1., 0.);
            let map = snap(&mut batches[self.navigation], 1., 1., clock);
            let bar = snap(&mut batches[self.session], 0., -1., 0.);
            snap(&mut batches[self.pop], 0., -1., bar);
            snap_group(&mut batches[self.score], -1., -1., 0., true);
            snap(&mut batches[self.objectives], 1., 1., map + clock);
            return;
        }
        let edge = if prefs.screen_edges() { 0. } else { 0.055 };
        let mut heights = [edge; 9];
        let score = self.score.clone();
        let layout=if prefs.index(Menus)==0 {skate2_core::hud_theme::layout::layout()} else {Default::default()};
        let mut trick_height=0.;
        let mut board_height=0.;
        for (range, key, default) in [
            (self.phone, PhonePosition, 1),
            (self.clock, ClockPosition, 3),
            (self.navigation, RadarPosition, if self.compass { 2 } else { 3 }),
            (self.session, BarPosition, 8),
            (self.pop, HelperPosition, 8),
            (self.bail, BailScorePosition, 7),
            (self.pulse, PulsePosition, 9),
            (self.score, TrickPosition, 7),
            (self.history, TrickPosition, 7),
            (self.board, if self.lobby { LobbyStyle } else { GoalPosition }, 9),
            (self.objectives, GoalPosition, 9),
            (self.timer, TimerPosition, if prefs.index(TimerStyle)==0 {2} else {8}),
            (self.events, EventsPosition, 1),
        ] {
            if range.is_empty() {
                continue;
            }
            if let Some(p) = layout.get(key) {
                let inset=match key { TrickPosition=>trick_height,GoalPosition=>board_height,_=>0. };
                let height=place(&mut batches[range],p,edge,inset);
                match key { TrickPosition=>trick_height=height+0.012,GoalPosition=>board_height=height+0.012,_=>{} }
                continue;
            }
            if key == RadarPosition
                && skate1_stage(prefs)
                && let Some(bottom) = stage_bottom(&batches[range.clone()], heights[2])
            {
                heights[2] = bottom + 0.012;
                continue;
            }
            let slot = match prefs.index(if key==LobbyStyle {GoalPosition}else{key}) {
                0 => default,
                n => n,
            } - 1;
            let dx = (slot % 3) as f32 - 1.;
            let dy = 1. - (slot / 3) as f32;
            let fixed = bounds(&batches[range.clone()]).len() < range.len() || range == score || (key == RadarPosition && matches!(prefs.index(MinimapStyle), 3|4));
            let height = snap_group(&mut batches[range.clone()], dx, dy, heights[slot], fixed);
            if height > 0. {
                heights[slot] += height + 0.012;
                for v in batches[range].iter_mut().flat_map(|b| &mut b.vertices) {
                    v[0] -= dx * edge * 0.56 * v[3];
                }
            }
        }
    }
}

/// Translate the entire display list in projected space. Never reflow a
/// label, mask or effect separately from its stage. A position of 1000
/// aligns the far edge, even when the module's dimensions have changed.
pub(super) fn place(batches:&mut [Batch],p:skate2_core::hud_theme::layout::Placement,edge:f32,inset:f32)->f32 {
    let mut lo=[f32::INFINITY;2];
    let mut hi=[f32::NEG_INFINITY;2];
    for v in bounds(batches).iter().flat_map(|b|&b.vertices).filter(|v|v[3]>0.) {
        for i in 0..2 {
            let x=v[i]/v[3];
            lo[i]=lo[i].min(x);
            hi[i]=hi[i].max(x);
        }
    }
    let w=hi[0]-lo[0];
    let h=hi[1]-lo[1];
    if !(w>0. && h>0.) {return 0.;}
    let width=2.-edge*1.12;
    let height=2.-edge*2.;
    let scale=(f32::from(p.scale)*0.01).min(width/w).min(height/h);
    let x=-width*0.5+(width-w*scale)*f32::from(p.x)*0.001;
    let top=height*0.5-(height-h*scale)*f32::from(p.y)*0.001;
    let y=if inset==0. {top} else if top+inset<=height*0.5 {top+inset}
        else {top-inset}.clamp(-height*0.5+h*scale,height*0.5+0.00001);
    for v in batches.iter_mut().flat_map(|b|&mut b.vertices) {
        v[0]=(v[0]-lo[0]*v[3])*scale+x*v[3];
        v[1]=(v[1]-hi[1]*v[3])*scale+y*v[3];
    }
    h*scale
}

fn snap(batches: &mut [Batch], horizontal: f32, vertical: f32, inset: f32) -> f32 {
    snap_group(batches, horizontal, vertical, inset, false)
}

// The classic score emits its fixed stage rectangle first. Ignore animated
// overhang (ink, shake and glow) when measuring both preview and live docks.
pub(super) fn bounds(batches: &[Batch]) -> &[Batch] {
    if batches.first().is_some_and(|b| b.texture.is_none() && b.vertices.len()==6
        && b.vertices.iter().all(|v|v[9]==0.)) {
        &batches[..1]
    }else{batches}
}

fn snap_group(batches: &mut [Batch], horizontal: f32, vertical: f32, inset: f32, include_transparent: bool) -> f32 {
    let mut low = [f32::INFINITY; 2];
    let mut high = [f32::NEG_INFINITY; 2];
    let measured=if include_transparent {bounds(batches)} else {&*batches};
    for v in measured.iter().flat_map(|b| &b.vertices) {
        if v[3] <= 0. {
            return 0.;
        }
        if !include_transparent && v[9] <= 0. {
            continue;
        }
        for i in 0..2 {
            let p = v[i] / v[3];
            low[i] = low[i].min(p);
            high[i] = high[i].max(p);
        }
    }
    let height = high[1] - low[1];
    if !(0.0..=2.).contains(&height) || high[0] - low[0] > 2. {
        return 0.;
    }
    let x = if horizontal < 0. {
        -1. - low[0]
    } else if horizontal > 0. {
        1. - high[0]
    } else {
        -(low[0] + high[0]) * 0.5
    };
    let y = if vertical > 0. {
        1. - high[1] - inset
    } else if vertical < 0. {
        -1. - low[1] + inset
    } else {
        -(high[1] + low[1]) * 0.5 - inset
            + if skate2_core::hud_theme::current().screen_edges() {
                0.
            } else {
                0.055
            }
    };
    for v in batches.iter_mut().flat_map(|b| &mut b.vertices) {
        v[0] += x * v[3];
        v[1] += y * v[3];
    }
    height
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel() -> Batch {
        Batch {texture:None, wrapped:false, vertices:vec![
            [-0.5,0.25,0.,1.,0.,0.,1.,1.,1.,1.],
            [0.5,-0.5,0.,2.,0.,0.,1.,1.,1.,1.],
        ]}
    }

    #[test]
    fn skate1_dock_reserves_caption_space_and_yields_to_overlapping_widgets() {
        let mut radar = panel();
        radar.vertices[0][1] = 1. - 73.4 / 360.;
        radar.vertices[1][1] = 2. * (1. - 299.4 / 360.);
        let group = [radar];
        assert!((stage_bottom(&group, 0.055).unwrap() * 360. - 299.4).abs() < 0.001);
        assert!(stage_bottom(&group, 0.25).is_none());
    }

    #[test]
    fn passive_fade_protects_the_reading_window(){
        assert_eq!(passive_alpha(0,3600.),1.);
        assert_eq!(passive_alpha(1,6.),1.);
        assert!((passive_alpha(1,8.)-0.28).abs()<0.0001);
        assert_eq!(passive_alpha(2,5.),0.);
        assert!((passive_alpha(2,2.825)-0.5).abs()<0.0001);
    }
    #[test]
    fn custom_placement_scales_perspective_and_clamps_to_the_viewport() {
        use skate2_core::hud_theme::layout::Placement;
        for x in [0,333,500,1000] {
            for scale in [40,100,200] {
                let mut group=[panel()];
                let h=place(&mut group,Placement{x,y:1000,scale},0.,0.);
                let v=&group[0].vertices;
                assert!((v[1][1]/2.+1.).abs()<0.0001);
                assert!((h-0.005*f32::from(scale)).abs()<0.0001);
                assert!((v[0][0]+1.-(2.-1.5*h)*f32::from(x)*0.001).abs()<0.0001);
            }
        }
    }

    #[test]
    fn corners_and_center_use_physical_edges_after_projection() {
        for side in [-1.,0.,1.] {
            for vertical in [-1.,1.] {
                let mut group=[panel()];
                assert_eq!(snap(&mut group,side,vertical,0.),0.5);
                let v=&group[0].vertices;
                assert_eq!(v[0][0], if side<0. {-1.} else if side>0. {0.25} else {-0.375});
                assert_eq!(v[1][0]/2.-v[0][0],0.75);
                assert_eq!(v[0][1],if vertical>0. {1.} else {-0.5});
            }
        }
    }
    #[test]
    fn original_meter_parks_hidden_wedges_outside_the_screen() {
        for x in [-1.3, -2.1] {
            let mut stage = panel();
            stage.vertices = vec![[-0.8,-0.9,0.,1.,0.,0.,0.,0.,0.,0.];6];
            stage.vertices[1][0] = -0.4;
            stage.vertices[1][1] = -0.5;
            let mut group = [stage, panel(), panel()];
            group[2].vertices[0][0] = x;
            snap_group(&mut group,-1.,-1.,0.,true);
            assert!((group[1].vertices[0][0]+0.7).abs()<0.0001);
            assert!(group[2].vertices[0][0] < -1.);
        }
    }

    #[test]
    fn hiding_the_stance_tag_does_not_recenter_the_score() {
        for side in [-1., 0., 1.] {
            let position = |alpha| {
                let mut group = [panel(), panel()];
                for v in &mut group[0].vertices {
                    v[0] -= 0.125 * v[3];
                    v[9] = alpha;
                }
                snap_group(&mut group, side, -1., 0., true);
                group[1].vertices[0][0]
            };
            assert_eq!(position(0.), position(1.));
        }
    }

    #[test]
    fn map_stacks_below_clock_and_empty_panels_take_no_space(){
        let mut group=[panel()];
        let height=snap(&mut [panel()],1.,1.,0.);
        snap(&mut group,1.,1.,height);
        assert_eq!(group[0].vertices[0][1],1.-height);
        assert_eq!(snap(&mut [],1.,1.,0.),0.);
    }
}
