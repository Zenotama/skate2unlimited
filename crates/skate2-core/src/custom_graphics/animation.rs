//! Immutable local sources and placement instructions shared by a character scene.
//! The desktop renderer owns the clock and decoders, never the profile or simulation.
use super::{DecalUpdate, Image, mip_levels};
use std::sync::Arc;

type Paint = dyn Fn(&[Arc<Image>]) -> DecalUpdate + Send + Sync;

#[derive(Clone)]
pub struct Animation {
    sources: Vec<Arc<[u8]>>,
    paint: Arc<Paint>,
}

impl PartialEq for Animation {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.paint, &other.paint)
    }
}

impl std::fmt::Debug for Animation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Animation")
            .field("streams", &self.sources.len())
            .finish()
    }
}

impl Animation {
    /// The gallery uses only the full-resolution frame. Do not build a
    /// character mip chain or allocate a new graphics worker every UI tick.
    pub fn preview(bytes: Arc<[u8]>) -> Self {
        Self::new(vec![bytes], |frames| {
            let frame = &frames[0];
            DecalUpdate {
                asset: 0, origin: [0, 0],
                levels: mip_levels((**frame).clone(), [frame.width, frame.height]),
            }
        })
    }

    pub(super) fn single(bytes: Arc<[u8]>) -> Self {
        Self::new(vec![bytes], |frames| DecalUpdate {
            asset: super::GRIP_ART,
            origin: [0, 0],
            levels: mip_levels((*frames[0]).clone(), [1, 1]),
        })
    }

    pub(crate) fn new(
        sources: Vec<Arc<[u8]>>,
        paint: impl Fn(&[Arc<Image>]) -> DecalUpdate + Send + Sync + 'static,
    ) -> Self {
        Self {
            sources,
            paint: Arc::new(paint),
        }
    }

    pub fn sources(&self) -> &[Arc<[u8]>] {
        &self.sources
    }

    pub fn paint(&self, frames: &[Arc<Image>]) -> DecalUpdate {
        (self.paint)(frames)
    }
}
