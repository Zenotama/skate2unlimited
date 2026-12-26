//! Select matching streams for the original city's gate geometry and collision.

use super::settings::{self, Setting};
use skate2_formats::mount::{MountSet, MountedBig};
use std::sync::{Arc, Mutex, OnceLock, Weak};

struct GateMount {
    mounts: Weak<MountSet>,
    active: Arc<MountedBig>,
    source: MountedBig,
    closed: bool,
}

static GATES: OnceLock<Mutex<GateMount>> = OnceLock::new();

fn view(archive: &MountedBig, closed: bool) -> MountedBig {
    archive.mapped_names(|name| {
        if let Some(base) = name.strip_suffix(".xsf.closed") {
            return closed.then(|| format!("{base}.xsf"));
        }
        if closed && name.ends_with(".xsf") && archive.archive().find_name(&format!("{name}.closed")).is_some() {
            return None;
        }
        Some(name.to_owned())
    })
}

pub(super) fn mount(mounts: &Arc<MountSet>, archive: &MountedBig) {
    let closed = settings::value(Setting::Gates) == 1;
    let active = mounts.push_dlc(view(archive, closed));
    trace(closed);
    let _ = GATES.set(Mutex::new(GateMount { mounts: Arc::downgrade(mounts), active, source: archive.clone(), closed }));
}

pub(crate) fn apply_outside_city() {
    if let Some(data) = crate::skate1::linked() {
        let closed = settings::value(Setting::Gates) == 1;
        data.stream.set_gates_closed(closed);
        trace(closed);
        return;
    }
    let Some(mount) = GATES.get() else { return; };
    let mut mount = mount.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let closed = settings::value(Setting::Gates) == 1;
    if mount.closed == closed { return; }
    let Some(mounts) = mount.mounts.upgrade() else { return; };
    let replacement = Arc::new(view(&mount.source, closed));
    if mounts.replace_dlc(&mount.active, Arc::clone(&replacement)) {
        mount.active = replacement;
        mount.closed = closed;
        trace(closed);
    }
}

fn trace(closed: bool) {
    if std::env::var_os("SKATE2_TRACE_SKATE1_CITY").is_some() {
        eprintln!("Skate 1 San Vanelona: gate geometry and collision set to {}", if closed { "closed" } else { "open" });
    }
}
