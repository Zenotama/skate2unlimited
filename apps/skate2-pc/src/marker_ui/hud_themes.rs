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
            snap(&mut batches[self.score], -1., -1., 0.);
            snap(&mut batches[self.objectives], 1., 1., map + clock);
            return;
        }
        let edge = if prefs.screen_edges() { 0. } else { 0.055 };
        let mut heights = [edge; 9];
        let score = self.score.clone();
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
            (self.board, GoalPosition, 9),
            (self.objectives, GoalPosition, 9),
            (self.timer, TimerPosition, if prefs.index(TimerStyle)==0 {2} else {8}),
            (self.events, EventsPosition, 1),
        ] {
            if range.is_empty() {
                continue;
            }
            let slot = match prefs.index(key) {
                0 => default,
                n => n,
            } - 1;
            let dx = (slot % 3) as f32 - 1.;
            let dy = 1. - (slot / 3) as f32;
            let fixed = range == score || (key == RadarPosition && matches!(prefs.index(MinimapStyle), 3|4));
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

fn snap(batches: &mut [Batch], horizontal: f32, vertical: f32, inset: f32) -> f32 {
    snap_group(batches, horizontal, vertical, inset, false)
}

// The classic score emits its fixed stage rectangle first. Ignore animated
// overhang (ink, shake and glow) when measuring both preview and live docks.
pub(super) fn bounds(batches: &[Batch]) -> &[Batch] {
    use skate2_core::hud_theme::{current,Setting};
    if batches.first().is_some_and(|b| b.texture.is_none() && b.vertices.len()==6
        && b.vertices.iter().all(|v|v[9]==0.)) && (matches!(current().index(Setting::TrickStyle),5..=7)
            || matches!(current().index(Setting::MinimapStyle),3|4)) {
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
