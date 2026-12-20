//! Presentation rate for the Sidekick and diagnostics. Count presents, not simulation ticks.
use std::time::Instant;

#[derive(Default)]
pub(super) struct Fps {
    start: Option<Instant>,
    frames: u32,
    pub(super) value: u32,
}
impl Fps {
    pub(super) fn presented(&mut self) {
        let now = Instant::now();
        let Some(start) = self.start else {
            self.start = Some(now);
            return;
        };
        self.frames += 1;
        let seconds = now.duration_since(start).as_secs_f64();
        if seconds >= 0.5 {
            let fps = (f64::from(self.frames) / seconds).round().min(9999.0) as u32;
            self.value = fps;
            self.start = Some(now);
            self.frames = 0;
        }
    }
}
