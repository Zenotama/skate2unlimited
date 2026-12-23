//! PC diagnostic. Keep a minute of pre-trigger history even with FPS hidden.
//! Sample once per second and never collect names, saves or replay payloads.
use std::{
    collections::VecDeque,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering::Relaxed},
    time::{Duration, Instant},
};

use crate::gpu_renderer::GpuRenderer;
use skate2_core::ui::replay_editor::Snapshot;

const MIB: u64 = 1 << 20;
const LIMIT: u64 = 8192;
const HISTORY: usize = 60;
static BUILDS: AtomicU64 = AtomicU64::new(0);
static MESHES: AtomicU64 = AtomicU64::new(0);
static TEXTURES: AtomicU64 = AtomicU64::new(0);
pub(crate) fn streamed(meshes: usize, textures: usize) {
    MESHES.fetch_add(meshes as u64, Relaxed);
    TEXTURES.fetch_add(textures as u64, Relaxed);
    BUILDS.fetch_add(1, Relaxed);
}

#[cfg(windows)]
pub(crate) fn read() -> Option<(u64, u64, u64)> {
    use windows::System::Diagnostics::ProcessDiagnosticInfo;
    let report = ProcessDiagnosticInfo::GetForCurrentProcess()
        .ok()?
        .MemoryUsage()
        .ok()?
        .GetReport()
        .ok()?;
    Some((
        report.PageFileSizeInBytes().ok()? / MIB,
        report.WorkingSetSizeInBytes().ok()? / MIB,
        report.PeakPageFileSizeInBytes().ok()? / MIB,
    ))
}

#[cfg(not(windows))]
pub(crate) fn read() -> Option<(u64, u64, u64)> {
    None
}

#[derive(Default)]
pub(crate) struct Meter {
    sampled: Option<Instant>,
    value: Option<u64>,
    recent: VecDeque<String>,
    active: bool,
    peak: u64,
    limit: Option<u64>,
    last_gpu: Option<Instant>,
    gpu: Option<(usize, u64, u64)>,
    replay: Option<(skate2_core::ui::replay_editor::Mode, f32, i32)>,
    max_parts: usize,
}

impl Meter {
    pub(crate) fn editor(&mut self, editor: Option<&Snapshot>) {
        self.replay = editor.map(|s| (s.mode, s.parameter, s.frames));
    }

    pub(crate) fn parts(&mut self, count: usize) {
        self.max_parts = self.max_parts.max(count);
    }

    pub(crate) fn sample(&mut self, renderer: &GpuRenderer) -> Option<u64> {
        let now = Instant::now();
        if self
            .sampled
            .is_some_and(|last| now.duration_since(last) < Duration::from_secs(1))
        {
            return self.value;
        }
        self.sampled = Some(now);
        let Some((private, rss, peak)) = read() else {
            self.value = None;
            return None;
        };
        self.value = Some(private);
        let limit = *self.limit.get_or_insert_with(|| {
            std::env::var("SKATE2_DIAGNOSTIC_MEMORY_MIB")
                .ok()
                .and_then(|value| value.parse().ok())
                .filter(|v| (1..=LIMIT).contains(v))
                .unwrap_or(LIMIT)
        });
        let high = private.max(rss) >= limit || (peak >= limit && peak > self.peak);
        self.peak = self.peak.max(peak);
        if high && !self.active
            || self
                .last_gpu
                .is_none_or(|last| now.duration_since(last) >= Duration::from_secs(10))
        {
            self.gpu = renderer.memory_allocations();
            self.last_gpu = Some(now);
        }
        let mut line = format!(
            "{} commit_mib={private} rss_mib={rss} peak_commit_mib={peak} fps={} size={:?} editor={:?} max_parts={} city_builds={} meshes_uploaded={} textures_uploaded={} gpu_live_used_reserved_bytes={:?}\n",
            chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            renderer.render_fps(),
            renderer.dimensions(),
            self.replay,
            std::mem::take(&mut self.max_parts),
            BUILDS.load(Relaxed),
            MESHES.load(Relaxed),
            TEXTURES.load(Relaxed),
            self.gpu,
        );
        if !high && (!self.active || private.max(rss) < limit * 3 / 4) {
            self.active = false;
            if self.recent.len() == HISTORY {
                self.recent.pop_front();
            }
            self.recent.push_back(line);
            return self.value;
        }
        if !self.active {
            line = format!(
                "--- Skate 2 Unlimited {} pid={} threshold_mib={limit} prehistory={} ---\n{}{}",
                env!("CARGO_PKG_VERSION"),
                std::process::id(),
                self.recent.len(),
                self.recent.iter().cloned().collect::<String>(),
                line
            );
        }
        match append(&line) {
            Ok(()) => {
                self.active = true;
                self.recent.clear();
            }
            Err(error) => eprintln!("Memory diagnostic could not be saved: {error}"),
        }
        self.value
    }
}

fn append(line: &str) -> io::Result<()> {
    let root =
        std::env::var_os("SKATE2_SAVE_ROOT").map_or_else(|| PathBuf::from("saves"), PathBuf::from);
    fs::create_dir_all(&root)?;
    let log = root.join("unlimited-memory.log");
    if log
        .metadata()
        .is_ok_and(|m| m.len() + line.len() as u64 > 2 * MIB)
    {
        fs::rename(&log, root.join("unlimited-memory.previous.log"))?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)?
        .write_all(line.as_bytes())
}
