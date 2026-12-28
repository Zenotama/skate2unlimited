//! Loop local custom graphics without rebuilding skaters or retaining a decoded movie.
use crate::custom_graphics_picker::fit_frame;
use image::{AnimationDecoder, ImageDecoder, codecs::gif::GifDecoder};
use skate2_core::custom_graphics::{Animation, DecalUpdate, GIF_LIMIT, Image};
use std::{
    io::Cursor,
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn frames(bytes: Arc<[u8]>) -> Result<image::Frames<'static>> {
    if bytes.len() > GIF_LIMIT {
        return Err("GIF exceeds 16 MiB".into());
    }
    let mut decoder = GifDecoder::new(Cursor::new(bytes))?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 << 20);
    decoder.set_limits(limits)?;
    Ok(decoder.into_frames())
}

/// Validate the whole stream on the picker thread before touching a slot.
pub(crate) fn poster(bytes: Arc<[u8]>) -> Result<Image> {
    let mut iter = frames(bytes.clone())?;
    let first = iter.next().ok_or("GIF has no frames")??.into_buffer();
    let area = u64::from(first.width()) * u64::from(first.height());
    let mut poster = fit_frame(first)?;
    for (i, frame) in iter.enumerate() {
        frame?;
        if i >= 1999 || area * (i as u64 + 2) > 512_000_000 {
            return Err("GIF is too long or too large to animate".into());
        }
        if i == 0 {
            poster.gif = Some(bytes.clone());
        }
    }
    Ok(poster)
}

struct Stream {
    bytes: Arc<[u8]>,
    frames: image::Frames<'static>,
    due: Duration,
}

impl Stream {
    fn new(bytes: &Arc<[u8]>) -> Result<Self> {
        Ok(Self {
            bytes: bytes.clone(),
            frames: frames(bytes.clone())?,
            due: Duration::ZERO,
        })
    }

    #[cfg(test)]
    fn advance(&mut self, now: Duration) -> Result<Arc<Image>> {
        Ok(Arc::new(fit_frame(self.compose(now)?)?))
    }

    fn compose(&mut self, now: Duration) -> Result<image::RgbaImage> {
        // Compose deltas and disposal in order. Only resize the last due frame.
        for skip in 0..4 {
            let frame = match self.frames.next() {
                Some(frame) => frame?,
                None => {
                    self.frames = frames(self.bytes.clone())?;
                    self.frames.next().ok_or("empty GIF")??
                }
            };
            let (num, den) = frame.delay().numer_denom_ms();
            // Match CE's browser-style fallback for missing or 10 ms delays.
            let ms = num / den.max(1);
            let delay = Duration::from_millis(if ms < 20 { 100 } else { u64::from(ms) });
            self.due += delay;
            if self.due > now || skip == 3 {
                if self.due <= now {
                    self.due = now + delay;
                }
                return Ok(frame.into_buffer());
            }
        }
        unreachable!()
    }
}

pub(crate) struct Playback {
    clock: mpsc::SyncSender<Instant>,
    ready: Mutex<mpsc::Receiver<Arc<DecalUpdate>>>,
}

impl Playback {
    pub(crate) fn start(plan: Animation) -> Option<Arc<Self>> {
        let (clock, ticks) = mpsc::sync_channel::<Instant>(1);
        let (send, ready) = mpsc::sync_channel(1);
        let run = move || -> Result<()> {
            let mut streams = plan
                .sources()
                .iter()
                .map(Stream::new)
                .collect::<Result<Vec<_>>>()?;
            // Short online loops revisit the same small source frames. Reuse the
            // painted patches and mip chains within this one immutable placement.
            // The bounded cache never aliases different skaters or texture assets.
            let mut cache: Vec<(Vec<Arc<image::RgbaImage>>, Arc<DecalUpdate>)> = Vec::new();
            let mut raw = vec![None; streams.len()];
            let mut remaining = 12 * 1024 * 1024usize;
            let mut current: Vec<Option<Arc<Image>>> = vec![None; streams.len()];
            let mut first_tick = None;
            for tick in ticks {
                let start = *first_tick.get_or_insert(tick);
                let elapsed = tick.saturating_duration_since(start);
                let mut changed = false;
                for (i, stream) in streams.iter_mut().enumerate() {
                    if elapsed < stream.due {
                        continue;
                    }
                    // Check the composed source before fit_frame expands even a
                    // 48px remote preview into a full 1024x512 canvas.
                    let image = stream.compose(elapsed)?;
                    if image.len() <= 64 * 1024 {
                        raw[i] = Some(Arc::new(image));
                        current[i] = None;
                    } else {
                        raw[i] = None;
                        current[i] = Some(Arc::new(fit_frame(image)?));
                    }
                    changed = true;
                }
                if !changed { continue; }
                let key = raw.iter().cloned().collect::<Option<Vec<_>>>();
                let hit = key.as_ref().and_then(|k| cache.iter().find(|(held, _)| k == held));
                let update = if let Some((_, hit)) = hit {
                    hit.clone()
                } else {
                    let mut inputs = Vec::with_capacity(streams.len());
                    for (source, fitted) in raw.iter().zip(&mut current) {
                        if fitted.is_none() {
                            let pixels = source.as_deref().ok_or("missing animation source")?;
                            *fitted = Some(Arc::new(fit_frame(pixels.clone())?));
                        }
                        inputs.push(fitted.as_ref().ok_or("missing animation frame")?.clone());
                    }
                    let update = Arc::new(plan.paint(&inputs));
                    if cache.is_empty() && std::env::var_os("SKATE2_TRACE_TATTOOS").is_some() {
                        eprintln!("Graphic playback: {} streams, {} bytes per upload, small={}",
                            streams.len(), update.levels.iter().map(|l| l.data.len()).sum::<usize>(), key.is_some());
                    }
                    if let Some(key) = key && cache.len() < 12 {
                        let bytes = key.iter().map(|image| image.len()).sum::<usize>()
                            + update.levels.iter().map(|level| level.data.len()).sum::<usize>();
                        if bytes <= remaining {
                            remaining -= bytes;
                            cache.push((key, update.clone()));
                        }
                    }
                    update
                };
                if send.send(update).is_err() { break; }
            }
            Ok(())
        };
        std::thread::Builder::new()
            .name("Graphic playback".into())
            .spawn(move || {
                if let Err(error) = run() {
                    eprintln!("Graphic playback: {error}");
                }
            })
            .map_err(|error| eprintln!("Graphic playback: {error}"))
            .ok()?;
        Some(Arc::new(Self {
            clock,
            ready: Mutex::new(ready),
        }))
    }

    pub(crate) fn poll(&self) -> Option<Arc<DecalUpdate>> {
        // Stop requesting work. Keep the last texture (or the initial poster) bound.
        if !skate2_core::ui::components::Component::Animated.enabled() {
            return None;
        }
        let _ = self.clock.try_send(Instant::now());
        self.ready.lock().ok()?.try_recv().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Delay, Frame, Rgba, RgbaImage, codecs::gif::GifEncoder};

    fn sample(colours: &[[u8; 4]]) -> Arc<[u8]> {
        let mut bytes = Vec::new();
        {
            let mut gif = GifEncoder::new(&mut bytes);
            for (i, rgba) in colours.iter().enumerate() {
                gif.encode_frame(Frame::from_parts(
                    RgbaImage::from_pixel(4, 2, Rgba(*rgba)),
                    0,
                    0,
                    Delay::from_numer_denom_ms(if i == 0 { 80 } else { 210 }, 1),
                ))
                .unwrap();
            }
        }
        bytes.into()
    }

    #[test]
    fn repeated_small_frames_reuse_updates_after_disposal() {
        let gif = sample(&[[255,0,0,255], [0,255,0,255]]);
        let playback = Playback::start(Animation::preview(gif)).unwrap();
        // The first frame is due immediately, even before the worker has started.
        let tick = Instant::now();
        let next = |time| {
            playback.clock.send(time).unwrap();
            playback.ready.lock().unwrap().recv_timeout(Duration::from_secs(5)).unwrap()
        };
        let first = next(tick);
        let second = next(tick + Duration::from_millis(160));
        let third = next(tick + Duration::from_millis(320));
        assert!(!Arc::ptr_eq(&first, &second));
        assert!(Arc::ptr_eq(&first, &third));
    }

    #[test]
    fn playback_obeys_delays_and_rewinds_with_transparency() {
        let gif = sample(&[[255, 0, 0, 255], [0; 4]]);
        let image = poster(gif.clone()).unwrap();
        assert_eq!(image.gif.as_deref(), Some(gif.as_ref()));
        let centre = image.width * image.height / 2 + image.width / 2;
        let mut stream = Stream::new(&gif).unwrap();
        assert_eq!(
            stream.advance(Duration::ZERO).unwrap().pixels[centre],
            [0, 0, 255, 255]
        );
        assert_eq!(stream.due, Duration::from_millis(80));
        assert_eq!(stream.advance(stream.due).unwrap().pixels[centre][3], 0);
        assert_eq!(stream.due, Duration::from_millis(290));
        assert_eq!(stream.advance(stream.due).unwrap().pixels, image.pixels);
    }

    #[test]
    fn gallery_keeps_full_size_pixels_and_disposal_without_mips() {
        let gif = sample(&[[255, 0, 0, 255], [0; 4]]);
        let preview = Animation::preview(gif.clone());
        let mut stream = Stream::new(&preview.sources()[0]).unwrap();
        for now in [0, 80, 290] {
            let frame = stream.advance(Duration::from_millis(now)).unwrap();
            let update = preview.paint(std::slice::from_ref(&frame));
            assert_eq!(update.levels.len(), 1);
            let level = &update.levels[0];
            assert_eq!(level.row_pitch as usize, frame.width * 4);
            assert_eq!(level.height as usize, frame.height);
            assert_eq!(level.data.as_slice(), frame.pixels.as_flattened());
        }
    }

    #[test]
    fn reject_invalid_streams_and_leave_stills_static() {
        let still = sample(&[[0, 100, 20, 255]]);
        assert!(poster(still.clone()).unwrap().gif.is_none());
        assert!(poster(Arc::from(&still[..12])).is_err());
        assert!(poster(vec![0; GIF_LIMIT + 1].into()).is_err());
    }
}
