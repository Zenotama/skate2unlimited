//! Read only the Windows system's selected session. No network or disk cache.
use skate2_core::phone_music;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Default)]
pub struct NowPlaying {
    pub artist: String,
    pub title: String,
    pub cover: Option<Arc<image::RgbaImage>>,
}
impl NowPlaying {
    pub fn label(&self) -> String {
        if self.title.is_empty() {
            return "No media playing".into();
        }
        if self.artist.is_empty() {
            return self.title.clone();
        }
        if skate2_core::hud_theme::current().index(skate2_core::hud_theme::Setting::SongOrder) == 0 {
            format!("{} - {}", self.artist, self.title)
        } else {
            format!("{} - {}", self.title, self.artist)
        }
    }
}
pub fn current() -> NowPlaying {
    if !phone_music::custom() {
        return NowPlaying::default();
    }
    static DATA: OnceLock<Arc<Mutex<NowPlaying>>> = OnceLock::new();
    DATA.get_or_init(|| {
        let data = Arc::new(Mutex::new(NowPlaying::default()));
        #[cfg(windows)]
        {
            let slot = Arc::clone(&data);
            let _ = std::thread::Builder::new()
                .name("Windows media".into())
                .spawn(move || worker(&slot));
        }
        data
    })
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner)
    .clone()
}

#[cfg(windows)]
fn worker(slot: &Mutex<NowPlaying>) {
    use std::time::{Duration, Instant};
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;
    let mut last = Instant::now()
        .checked_sub(Duration::from_secs(2))
        .unwrap_or_else(Instant::now);
    let mut manager = None;
    let mut previous = NowPlaying::default();
    let mut source = None;
    let mut art_checked = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(90));
        if !phone_music::custom() {
            manager = None;
            source = None;
            previous = NowPlaying::default();
            *slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = previous.clone();
            std::thread::sleep(Duration::from_millis(400));
            continue;
        }
        let cmd = phone_music::take_request();
        if cmd == 0 && last.elapsed() < Duration::from_millis(800) {
            continue;
        }
        last = Instant::now();
        let read = || -> windows::core::Result<NowPlaying> {
            if manager.is_none() {
                manager = Some(Manager::RequestAsync()?.join()?);
            }
            let session = manager.as_ref().unwrap().GetCurrentSession()?;
            match cmd {
                4 => {
                    session.TrySkipPreviousAsync()?.join()?;
                }
                8 => {
                    session.TrySkipNextAsync()?.join()?;
                }
                2 => {
                    session.TryTogglePlayPauseAsync()?.join()?;
                }
                _ => {}
            }
            let props = session.TryGetMediaPropertiesAsync()?.join()?;
            let artist = props.Artist()?.to_string_lossy();
            let title = props.Title()?.to_string_lossy();
            let identity = (
                session.SourceAppUserModelId().ok(),
                props.AlbumTitle().ok(),
                props.TrackNumber().ok(),
            );
            let same = source.as_ref() == Some(&identity) && title == previous.title && artist == previous.artist;
            let refresh = if previous.cover.is_some() { 12 } else { 2 };
            let cover = if same && cmd == 0 && art_checked.elapsed() < Duration::from_secs(refresh) {
                previous.cover.clone()
            } else {
                source = Some(identity);
                art_checked = Instant::now();
                thumbnail(&props).map(|art| {
                    if let Some(old) = previous.cover.as_ref().filter(|old| old.as_ref() == &art) {
                        return old.clone();
                    }
                    Arc::new(art)
                })
            };
            Ok(NowPlaying { artist, title, cover })
        };
        let mut read = read;
        previous = read().unwrap_or_else(|_| {
            source = None;
            manager = None;
            NowPlaying::default()
        });
        *slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = previous.clone();
    }
}
#[cfg(windows)]
fn thumbnail(
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<image::RgbaImage> {
    use windows::Storage::Streams::DataReader;
    let stream = props.Thumbnail().ok()?.OpenReadAsync().ok()?.join().ok()?;
    let len = u32::try_from(stream.Size().ok()?).ok()?;
    if !(1..=12_582_912).contains(&len) {
        return None;
    }
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?).ok()?;
    if reader.LoadAsync(len).ok()?.join().ok()? != len {
        return None;
    }
    let mut bytes = vec![0; len as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    let mut decoder = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(96 * 1024 * 1024);
    decoder.limits(limits);
    Some(decoder.decode().ok()?.thumbnail(320, 158).into_rgba8())
}
