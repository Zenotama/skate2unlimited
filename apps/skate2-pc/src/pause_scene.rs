//! One speculative scene during boot or pause navigation. The worker owns
//! only creation resources. It never changes the active scene or the surface.
use super::{Inspection, LiveSkatingView, StudioBackdrop, load_pair, studio_camera};
use crate::{
    edit_skater_room::EditSkaterRoomView,
    gpu_renderer::{
        GpuRenderer, GpuResourceBuilder, GpuScene, RenderResult, final_pass::FisheyeParameters,
    },
};
use skate2_core::ui::pause_menu::{PauseMenuOption, PauseMenuSnapshot};
use skate2_formats::mount::{MountSet, MountedBig};
use std::{
    sync::{Arc, Weak, mpsc},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Target {
    Studio(usize),
    Park([f32; 3]),
    Editor,
}

pub(super) enum Ready {
    Studio(StudioBackdrop),
    Park(Inspection, GpuScene),
    Editor(EditSkaterRoomView, GpuScene),
}

struct Pending {
    target: Target,
    generation: u64,
    dimensions: (u32, u32),
    archives: Vec<Weak<MountedBig>>,
    linked: Option<Weak<skate2_core::skate3::Skate3Data>>,
    result: mpsc::Receiver<Box<Ready>>,
    last_focus: Instant,
}

#[derive(Default)]
pub(super) struct Preview {
    hover: Option<(Target, Instant)>,
    pending: Option<Pending>,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl Preview {
    pub(super) fn pending_reset(&mut self) {
        self.hover = None;
        self.pending = None;
    }

    pub(super) fn take(
        &mut self,
        target: Target,
        renderer: &GpuRenderer,
        mounts: &MountSet,
    ) -> Option<Box<Ready>> {
        self.hover = None;
        let job = self.pending.take()?;
        if job.target != target
            || job.generation != renderer.graphics_generation
            || job.dimensions != renderer.dimensions()
            || job.linked.as_ref().map(Weak::as_ptr)
                != skate2_core::skate3::linked().as_ref().map(Arc::as_ptr)
        {
            return None;
        }
        let archives = mounts.dlc_archives();
        if archives.len() != job.archives.len()
            || !archives
                .iter()
                .zip(&job.archives)
                .all(|(a, b)| Arc::as_ptr(a) == b.as_ptr())
        {
            return None;
        }
        let start = Instant::now();
        // Only wait once the player commits. A late job replaces exactly
        // the same synchronous work and a failed job falls back to it.
        let prepared = job.result.recv().ok()?;
        if tracing() {
            eprintln!("Menu prepare {target:?} wait {:?}", start.elapsed());
        }
        Some(prepared)
    }
}

fn tracing() -> bool {
    std::env::var_os("SKATE2_PROFILE_REDRAW").is_some()
}

fn studio_target() -> Option<Target> {
    let style = skate2_core::hud_theme::current();
    (style.menus() && !(style.menu_game() == 3 && skate2_core::skate3::is_linked()))
        .then(|| Target::Studio(style.index(skate2_core::hud_theme::Setting::Backdrop)))
}

impl LiveSkatingView {
    /// Start only after the first display setup. The initial covered draws
    /// can overlap the district load with the controlled world boot.
    pub(crate) fn prepare_boot<L>(
        &mut self,
        renderer: &GpuRenderer,
        now: Instant,
        locations: impl FnOnce() -> L,
    ) where
        L: FnOnce() -> Vec<studio_camera::Destination> + Send + 'static,
    {
        if self.preview.pending.is_none()
            && let Some(target) = studio_target()
        {
            self.start_preview(renderer, now, target, locations, || false);
        }
    }

    // The inactive world is already retained after the first switch.
    // Only prepare the other family while the theme controls are open.
    pub(crate) fn prepare_theme<L>(
        &mut self,
        renderer: &GpuRenderer,
        now: Instant,
        focus: [f32; 3],
        options: &skate2_core::ui::options::Snapshot,
        locations: impl FnOnce() -> L,
    ) where
        L: FnOnce() -> Vec<studio_camera::Destination> + Send + 'static,
    {
        use skate2_core::hud_theme::{self, Setting};
        use skate2_core::ui::options::Row;

        let target = if !options.page.theme() {
            None
        } else if self.studio_active && self.studio_scene.as_ref().is_some_and(|s| s.standby.is_none()) {
            Some(Target::Park(focus))
        } else if !self.studio_active && self.studio_scene.is_none() {
            Some(Target::Studio(options.hud_theme.index(Setting::Backdrop)))
        } else if matches!(options.rows().get(options.selected), Some(Row::Theme(Setting::Menus))) {
            // Beta and Dev Kit force the base city. While cycling styles,
            // prepare the other backdrop family for the next boundary.
            // Resolve Studio without writing through the package overrides.
            let next = match options.hud_theme.index(Setting::Menus) {
                2 | 3 => Some(1),
                4 | 5 => Some(hud_theme::with_studio_map(hud_theme::current).index(Setting::Backdrop)),
                _ => None,
            };
            next.filter(|&index| self.studio_scene.as_ref().is_some_and(|s| s.index != index))
                .map(Target::Studio)
        } else {
            None
        };
        match target {
            None => self.preview.pending_reset(),
            Some(t) if self.preview.pending.as_ref().is_none_or(|p| p.target != t) => {
                self.start_preview(renderer, now, t, locations, || false);
            }
            _ => {}
        }
    }

    pub(crate) fn prepare_pause<L>(
        &mut self,
        renderer: &GpuRenderer,
        now: Instant,
        pause: PauseMenuSnapshot,
        locations: impl FnOnce() -> L,
        male: impl FnOnce() -> bool,
    ) where
        L: FnOnce() -> Vec<studio_camera::Destination> + Send + 'static,
    {
        let preview = &mut self.preview;
        if !pause.visible && preview.hover.is_none() && preview.pending.is_none() {
            return;
        }
        let target = if pause.visible && (!pause.screen_hidden || pause.popup.is_some()) {
            match pause.options().get(pause.selected) {
                Some(PauseMenuOption::Quit) => studio_target(),
                Some(PauseMenuOption::EditSkater) => Some(Target::Editor),
                _ => None,
            }
        } else {
            None
        };
        let Some(target) = target else {
            preview.hover = None;
            // A confirmation can close before the covered screen is ready.
            if preview.pending.as_ref().is_some_and(|job| {
                now.saturating_duration_since(job.last_focus) > Duration::from_secs(2)
            }) {
                preview.pending = None;
            }
            return;
        };
        if let Some(job) = &mut preview.pending
            && job.target == target
        {
            job.last_focus = now;
            return;
        }
        if preview.hover.is_none_or(|(old, _)| old != target) {
            preview.hover = Some((target, now));
        }
        if pause.popup.is_none()
            && now.saturating_duration_since(preview.hover.expect("selected target").1)
                < Duration::from_millis(75)
        {
            return;
        }
        self.start_preview(renderer, now, target, locations, male);
    }

    fn start_preview<L>(
        &mut self,
        renderer: &GpuRenderer,
        now: Instant,
        target: Target,
        locations: impl FnOnce() -> L,
        male: impl FnOnce() -> bool,
    ) where
        L: FnOnce() -> Vec<studio_camera::Destination> + Send + 'static,
    {
        let preview = &mut self.preview;
        preview.pending = None;
        if preview
            .worker
            .as_ref()
            .is_some_and(|worker| !worker.is_finished())
        {
            return;
        }

        let mounts = Arc::clone(&self.mounts);
        let archives = mounts.dlc_archives().iter().map(Arc::downgrade).collect();
        let linked = skate2_core::skate3::linked().as_ref().map(Arc::downgrade);
        let gpu = renderer.resource_builder();
        let dimensions = renderer.dimensions();
        let (send, result) = mpsc::sync_channel(0);
        let choices = matches!(target, Target::Studio(_)).then(locations);
        let male = target == Target::Editor && male();
        let worker = std::thread::Builder::new()
            .name("menu-scene".into())
            .spawn(move || {
                gpu.profile.bind();
                let start = Instant::now();
                let prepared = match target {
                    Target::Studio(index) => studio(
                        &mounts,
                        &gpu,
                        dimensions,
                        index,
                        choices.expect("Studio locations")(),
                    )
                    .map(Ready::Studio),
                    Target::Park(focus) => park(&mounts, &gpu, dimensions, focus)
                        .map(|(menu, scene)| Ready::Park(menu, scene))
                        .map_err(|e| eprintln!("Park prepare failed: {e}"))
                        .ok(),
                    Target::Editor => {
                        let load = || -> RenderResult<_> {
                            let mut editor = EditSkaterRoomView::load(&mounts, male, start)?;
                            let scene = editor
                                .room_for_upload()
                                .initialize_resident(&gpu, dimensions)?;
                            Ok(Ready::Editor(editor, scene))
                        };
                        load()
                            .map_err(|e| eprintln!("Editor prepare failed: {e}"))
                            .ok()
                    }
                };
                if tracing() {
                    eprintln!("Menu prepare {target:?} built {:?}", start.elapsed());
                }
                if let Some(prepared) = prepared {
                    // A zero-capacity handoff drops cancelled resources here.
                    let _ = send.send(Box::new(prepared));
                }
            });
        if let Ok(worker) = worker {
            preview.worker = Some(worker);
            preview.pending = Some(Pending {
                target,
                generation: renderer.graphics_generation,
                dimensions,
                archives,
                linked,
                result,
                last_focus: now,
            });
        }
    }
}

pub(super) fn park(
    mounts: &MountSet,
    gpu: &GpuResourceBuilder,
    dimensions: (u32, u32),
    focus: [f32; 3],
) -> RenderResult<(Inspection, GpuScene)> {
    let (presentation, textures) = load_pair(
        || crate::load_runtime_presentation_scene_at(mounts, "frontend", focus),
        || crate::load_runtime_texture_scene_at(mounts, "frontend", focus),
    )?;
    let mut menu = Inspection::from_assets(
        mounts, presentation, textures, crate::render_environment::EnvironmentLighting::load(mounts)?,
    )?;
    let mut scene = menu.initialize_resident(gpu, dimensions)?;
    scene.postfx_overlay = Some(menu.resident_texture(gpu, "xray.Texture")?);
    scene.final_blit = Some((
        FisheyeParameters::load(mounts)?,
        menu.resident_texture(gpu, "vignette_gradient.Texture")?,
    ));
    Ok((menu, scene))
}

pub(super) fn studio(
    mounts: &MountSet,
    gpu: &GpuResourceBuilder,
    dimensions: (u32, u32),
    index: usize,
    locations: Vec<studio_camera::Destination>,
) -> Option<StudioBackdrop> {
    for candidate in studio_camera::choices(index, locations) {
        let focus = candidate.focus;
        let load = || -> RenderResult<_> {
            let (presentation, textures) = load_pair(
                || crate::load_menu_presentation(mounts, "frontend", focus, &candidate.world),
                || crate::load_menu_texture(mounts, "frontend", focus, &candidate.world),
            )?;
            if presentation.collections.is_empty() {
                return Err("empty presentation stream".into());
            }
            let mut shot = Inspection::from_assets(
                mounts,
                presentation,
                textures,
                crate::render_environment::EnvironmentLighting::load(mounts)?,
            )?;
            if candidate.world != "BAM" {
                shot.set_additional_world(Some(candidate.world.clone()));
                shot.set_world_render_location(mounts, candidate.render)?;
            }
            let mut target = shot.initialize_resident(gpu, dimensions)?;
            target.postfx_overlay = Some(shot.resident_texture(gpu, "xray.Texture")?);
            let parameters = FisheyeParameters::load(mounts)?;
            target.final_blit = Some((
                parameters,
                shot.resident_texture(gpu, "vignette_gradient.Texture")?,
            ));
            Ok((shot, target))
        };
        match load() {
            Ok(pair) => {
                return Some(StudioBackdrop {
                    index,
                    standby: Some(pair),
                    start: Instant::now(),
                    candidate,
                });
            }
            Err(e) => eprintln!("Studio skipped {} {focus:?}: {e}", candidate.world),
        }
    }
    None
}
