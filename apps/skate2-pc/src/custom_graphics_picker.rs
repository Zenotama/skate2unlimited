//! Pick and decode local graphic files without blocking the editor.
use std::{path::Path, sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc, Arc}};

use skate2_core::custom_graphics::{Image, HEIGHT, WIDTH};

type Picked = Option<Result<Image, String>>;

#[derive(Default)]
pub(crate) struct GraphicPicker {
    work: Option<(usize, mpsc::Receiver<Picked>, Arc<AtomicBool>)>,
}

impl GraphicPicker {
    pub(crate) fn open(&mut self, slot: usize) {
        if self.work.is_some() {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        let importing = Arc::new(AtomicBool::new(false));
        let worker_state = Arc::clone(&importing);
        self.work = Some((slot, receiver, importing));
        let work = move || {
            // The legacy importer also accepts a fixture path for isolated editor playtests.
            let fixture = std::env::var_os("SKATE2_SAVE_ROOT")
                .and_then(|_| std::env::var_os("SKATE2_DIAGNOSTIC_CUSTOM_GRAPHICS_IMAGE"));
            let file = fixture.map(std::path::PathBuf::from).or_else(|| {
                rfd::FileDialog::new().set_title("Import Custom Graphic").pick_file()
            });
            let result = file.map(|path| {
                worker_state.store(true, Relaxed);
                decode(&path).map_err(|error| error.to_string())
            });
            let _ = sender.send(result);
        };
        if cfg!(target_os = "macos") {
            work();
        } else if let Err(error) = std::thread::Builder::new().name("Custom Graphic import".into()).spawn(work) {
            eprintln!("Custom Graphics: {error}");
        }
    }

    pub(crate) fn converting(&self) -> bool {
        self.work.as_ref().is_some_and(|(_, _, converting)| converting.load(Relaxed))
    }

    pub(crate) fn poll(&mut self) -> Option<(usize, Picked)> {
        let (slot, receiver, _) = self.work.as_ref()?;
        let result = match receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err("Could not start image import".into())),
        };
        let slot = *slot;
        self.work = None;
        Some((slot, result))
    }
}

fn decode(path: &Path) -> Result<Image, Box<dyn std::error::Error>> {
    use image::{ImageReader, Limits, RgbaImage, imageops::{self, FilterType}};
    let mut reader = ImageReader::open(path)?.with_guessed_format()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let source = reader.decode()?.into_rgba8();
    let (width, height) = source.dimensions();
    if width == 0 || height == 0 {
        return Err("Image has no pixels".into());
    }
    let (canvas_width, canvas_height) = (WIDTH as u32, HEIGHT as u32);
    let resized = if width <= canvas_width && height <= canvas_height {
        source
    } else {
        // Follow the legacy canvas fit and filter premultiplied colour to keep transparent edges clean.
        let (width, height) = if width * canvas_height >= height * canvas_width {
            (canvas_width, (height * canvas_width / width).max(1))
        } else {
            ((width * canvas_height / height).max(1), canvas_height)
        };
        let mut source = source;
        for pixel in source.pixels_mut() {
            let alpha = u16::from(pixel.0[3]);
            for channel in &mut pixel.0[..3] {
                *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
            }
        }
        let mut resized = imageops::resize(&source, width, height, FilterType::Triangle);
        for pixel in resized.pixels_mut() {
            let alpha = u16::from(pixel.0[3]);
            for channel in &mut pixel.0[..3] {
                *channel = if alpha == 0 {
                    0
                } else {
                    ((u16::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8
                };
            }
        }
        resized
    };
    let (width, height) = resized.dimensions();
    let mut canvas = RgbaImage::new(WIDTH as u32, HEIGHT as u32);
    imageops::replace(&mut canvas, &resized, i64::from((WIDTH as u32 - width) / 2), i64::from((HEIGHT as u32 - height) / 2));
    let pixels = canvas.pixels().map(|pixel| {
        let [r, g, b, a] = pixel.0;
        [b, g, r, a]
    }).collect();
    Image::imported(pixels).ok_or_else(|| "Could not fit image to the graphics canvas".into())
}
