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
                rfd::FileDialog::new()
                    .set_title("Choose a custom graphic")
                    .add_filter("Image files", &[
                        "png", "jpg", "jpeg", "jfif", "bmp", "gif", "tif", "tiff", "webp", "ico",
                        "heic", "avif", "dds",
                    ])
                    .add_filter("All files", &["*"])
                    .pick_file()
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
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut header = [0; 6];
    if file.read_exact(&mut header).is_ok() && matches!(&header, b"GIF87a" | b"GIF89a") {
        let mut bytes = header.to_vec();
        file.by_ref().take(skate2_core::custom_graphics::GIF_LIMIT as u64).read_to_end(&mut bytes)?;
        return super::animated_graphics::poster(bytes.into());
    }
    #[cfg(windows)]
    if let Ok(image) = decode_windows(path) {
        return Ok(image);
    }
    decode_portable(path)
}

fn canvas_fit(width: u32, height: u32) -> (u32, u32) {
    let (canvas_width, canvas_height) = (WIDTH as u32, HEIGHT as u32);
    // The imported canvas has four times the previous pixel density. Preserve
    // the existing on-board size of small artwork and accept detail up to the new limit.
    if width <= canvas_width / 4 && height <= canvas_height / 4 {
        (width * 4, height * 4)
    } else if u64::from(width) * u64::from(canvas_height) >= u64::from(height) * u64::from(canvas_width) {
        (canvas_width, (height * canvas_width / width).max(1))
    } else {
        ((width * canvas_height / height).max(1), canvas_height)
    }
}

/// Use Windows Imaging's Fant filter and first-frame decode, as the ASI did with WIC.
#[cfg(windows)]
fn decode_windows(path: &Path) -> Result<Image, Box<dyn std::error::Error>> {
    use windows::{
        Graphics::Imaging::{
            BitmapAlphaMode, BitmapDecoder, BitmapInterpolationMode, BitmapPixelFormat,
            BitmapTransform, ColorManagementMode, ExifOrientationMode,
        },
        Storage::StorageFile,
        core::HSTRING,
    };

    let path = std::path::absolute(path)?;
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str()))?.join()?;
    let stream = file.OpenReadAsync()?.join()?;
    let decoder = BitmapDecoder::CreateAsync(&stream)?.join()?;
    let frame = decoder.GetFrameAsync(0)?.join()?;
    let dimensions = (frame.PixelWidth()?, frame.PixelHeight()?);
    if dimensions.0 == 0 || dimensions.1 == 0
        || u64::from(dimensions.0) * u64::from(dimensions.1) > 100_000_000
    {
        return Err("Image dimensions are out of range".into());
    }
    let (width, height) = canvas_fit(dimensions.0, dimensions.1);
    let transform = BitmapTransform::new()?;
    transform.SetScaledWidth(width)?;
    transform.SetScaledHeight(height)?;
    transform.SetInterpolationMode(BitmapInterpolationMode::Fant)?;
    let unscaled = (width, height) == dimensions;
    let mode = if unscaled { BitmapAlphaMode::Premultiplied } else { BitmapAlphaMode::Straight };
    let bytes = frame.GetPixelDataTransformedAsync(
        BitmapPixelFormat::Bgra8,
        mode,
        &transform,
        ExifOrientationMode::IgnoreExifOrientation,
        ColorManagementMode::DoNotColorManage,
    )?.join()?.DetachPixelData()?;

    let (width, height) = (width as usize, height as usize);
    if bytes.len() != width * height * 4 {
        return Err("Windows image decoder returned an unexpected pixel count".into());
    }
    let mut canvas = vec![[0; 4]; WIDTH * HEIGHT];
    let left = (WIDTH - width) / 2;
    let top = (HEIGHT - height) / 2;
    for (y, row) in bytes.chunks_exact(width * 4).enumerate() {
        let start = (top + y) * WIDTH + left;
        for (target, source) in canvas[start..start + width].iter_mut().zip(row.chunks_exact(4)) {
            target.copy_from_slice(source);
            if unscaled {
                // WinRT skips the scaler on a 1:1 transform. Mirror the ASI's
                // premultiplied-to-straight WIC conversion in that case.
                let alpha = u32::from(target[3]);
                let reciprocal = (255 << 16) / alpha.max(1);
                for channel in &mut target[..3] {
                    *channel = if alpha == 0 { 0 } else { ((u32::from(*channel) * reciprocal) >> 16) as u8 };
                }
            }
        }
    }
    Image::imported(canvas).ok_or_else(|| "Could not fit image to the graphics canvas".into())
}

fn decode_portable(path: &Path) -> Result<Image, Box<dyn std::error::Error>> {
    use image::{ImageReader, Limits};
    let mut reader = ImageReader::open(path)?.with_guessed_format()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    fit_frame(reader.decode()?.into_rgba8())
}

pub(crate) fn fit_frame(source: image::RgbaImage) -> Result<Image, Box<dyn std::error::Error>> {
    use image::{RgbaImage, imageops::{self, FilterType}};
    let (width, height) = source.dimensions();
    if width == 0 || height == 0 {
        return Err("Image has no pixels".into());
    }
    let fit = canvas_fit(width, height);
    let resized = if fit == (width, height) {
        source
    } else {
        // Filter premultiplied colour to keep transparent edges clean.
        let (width, height) = fit;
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
