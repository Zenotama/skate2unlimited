//! Optional placement at the screen edge on ultrawide displays.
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
