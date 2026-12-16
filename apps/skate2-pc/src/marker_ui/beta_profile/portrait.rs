//! Capture the stock Edit Skater room with an isolated copy of the existing appearance.
use crate::gpu_renderer::RenderResult as Result;
use skate2_core::texture::NativeTexture;
use skate2_formats::material::{LinearTextureLevel, TextureEndian, TextureType, PIXEL_FORMAT_A8R8G8B8};
use skate2_formats::skater_profile::{FrameRateCap, PcDisplaySettings, SkaterProfile};
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Mutex,
    thread,
    time::{Duration, Instant, SystemTime},
};

pub(super) const TEXTURE: &str = "october_profile_portrait.texture";
const CAPTURE_PROCESS: &str = "SKATE2_BETA_PROFILE_CAPTURE_PROCESS";
const WIDTH: u32 = 224;
const HEIGHT: u32 = 400;
const BYTES: usize = (WIDTH * HEIGHT * 4) as usize;
const CACHE_VERSION: u32 = 1;

enum State {
    Empty,
    Working(u64),
    Ready(u64, Vec<u8>),
}

static STATE: Mutex<State> = Mutex::new(State::Empty);

fn image() -> Option<(u64, NativeTexture)> {
    let state = STATE.lock().ok()?;
    let State::Ready(key, pixels) = &*state else {
        return None;
    };
    Some((
        *key,
        NativeTexture {
            dictionary_index: 0, guid: *key, name: TEXTURE.to_owned(),
            texture_type: TextureType::TwoDimensional, endian: TextureEndian::None,
            width: WIDTH, height: HEIGHT, depth: 1, mip_levels: 1,
            pixel_format: PIXEL_FORMAT_A8R8G8B8, packed_mips: false, mip_data_offset: 0,
            encoded_data: Vec::new(),
            linear_levels: vec![LinearTextureLevel {
                level: 0, face: 0, width: WIDTH, height: HEIGHT, width_in_blocks: WIDTH,
                height_in_blocks: HEIGHT, bytes_per_block: 4, row_pitch: WIDTH * 4,
                data: pixels.clone(),
            }],
        },
    ))
}

pub(in crate::marker_ui) fn upload(previous: Option<u64>) -> Option<(u64, NativeTexture)> {
    let current = {
        let state = STATE.lock().ok()?;
        let State::Ready(key, _) = *state else { return None };
        key
    };
    (Some(current) != previous).then(image).flatten()
}

pub(in crate::marker_ui) fn refresh() -> Result<()> {
    if std::env::var_os(CAPTURE_PROCESS).is_some() {
        return Ok(());
    }
    let path = std::env::var_os("SKATE2_SAVE_ROOT").map(PathBuf::from)
        .unwrap_or(std::env::current_dir()?.join("saves"));
    let bytes = fs::read(path.join("SKATER.P"))?;
    let profile = SkaterProfile::parse(&bytes)?;
    let save_root = path.as_path();
    let Some(record) = profile.cac_record()? else {
        return Ok(());
    };
    let live_config = if std::env::var_os("SKATE2_SAVE_ROOT").is_some() {
        save_root.join("config.json")
    } else {
        std::env::current_dir()?.join("config.json")
    };
    let config = fs::read(live_config).unwrap_or_default();
    let mut hash = DefaultHasher::new();
    CACHE_VERSION.hash(&mut hash);
    // The portrait cache also accepts outfits larger than the native recipe.
    record.data.recipe.hash(&mut hash);
    let mut base = record.clone();
    base.data.recipe.clear();
    base.encode()?.hash(&mut hash);
    config.hash(&mut hash);
    std::env::var_os("SKATE2_GAME_ROOT").hash(&mut hash);
    let key = hash.finish();
    let cache = save_root.join("Beta Skate Profile Preview.bgra");
    let mut state = STATE.lock().map_err(|_| "skater portrait lock")?;
    if matches!(*state, State::Working(previous) | State::Ready(previous, _) if key == previous) {
        return Ok(());
    }
    if let Ok(bytes) = fs::read(&cache)
        && bytes.len() == 8 + BYTES
        && bytes[..8] == key.to_le_bytes()
    {
        *state = State::Ready(key, bytes[8..].to_vec());
        return Ok(());
    }
    *state = State::Working(key);
    if let Err(error) = thread::Builder::new().name("skate.Profile portrait".into()).spawn(move || {
        let result = capture(profile, &config);
        if let Ok(mut state) = STATE.lock()
            && matches!(*state, State::Working(current) if current == key)
        {
            match result {
                Ok(pixels) => {
                    let write = || -> std::io::Result<()> {
                        let pending = cache.with_extension(format!("{}.tmp", std::process::id()));
                        let mut file = fs::File::create(&pending)?;
                        file.write_all(&key.to_le_bytes())?;
                        file.write_all(&pixels)?;
                        drop(file);
                        let result = fs::rename(&pending, &cache);
                        if result.is_err() { let _ = fs::remove_file(pending); }
                        result
                    };
                    if let Err(error) = write() {
                        eprintln!("Beta Skate Profile: could not cache the portrait ({error})");
                    }
                    *state = State::Ready(key, pixels);
                    if super::trace() {
                        eprintln!("Beta Skate Profile: captured Edit Skater portrait");
                    }
                }
                Err(error) => {
                    *state = State::Empty;
                    eprintln!("Beta Skate Profile: could not render the Edit Skater portrait ({error})");
                }
            }
        }
    }) {
        *state = State::Empty;
        return Err(error.into());
    }
    Ok(())
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn capture(mut profile: SkaterProfile, config: &[u8]) -> Result<Vec<u8>> {
    let nonce = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_nanos();
    let root = std::env::temp_dir().join(format!("skate2-profile-{}-{nonce}", std::process::id()));
    fs::create_dir(&root)?;
    let scratch = Scratch(root);
    let root = &scratch.0;
    let shot = root.join("preview.bmp");
    let exe = std::env::current_exe()?;
    let cwd = std::env::current_dir()?;
    let mut audio = profile.settings()?.unwrap_or_default();
    audio.sfx_volume = 0.;
    audio.music_volume = 0.;
    audio.dialogue_volume = 0.;
    profile.set_settings(&audio)?;
    profile.set_display_settings(PcDisplaySettings {
        fisheye: false,
        frame_rate_cap: FrameRateCap::Fps60,
        ..PcDisplaySettings::default()
    })?;
    // The renderer is a second instance of the already installed game. All writes,
    // including normal game saves or config updates, go to the disposable root.
    fs::write(root.join("config.json"), config)?;
    fs::write(root.join("SKATER.P"), profile.encode()?)?;
    let mut command = Command::new(exe);
    for (name, _) in std::env::vars_os() {
        let name_text = name.to_string_lossy();
        if name_text.starts_with("SKATE2_DIAGNOSTIC_") || name_text.starts_with("SKATE2_TRACE_") {
            command.env_remove(name);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = command
        .current_dir(cwd)
        .env(CAPTURE_PROCESS, "1")
        .env("SKATE2_SAVE_ROOT", root)
        .env("SKATE2_DIAGNOSTIC_BACKGROUND_WINDOW", "1")
        .env("SKATE2_DIAGNOSTIC_WINDOW_SIZE", "960x540")
        .args([
            "--live-skating",
            "--live-controls-demo",
            "edit-skater",
            "--live-completions",
            "20000",
            "--live-capture",
        ])
        .arg(&shot)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                // The stock diagnostic exits after its editor timer and writes the
                // capture, even with a nonzero status for the gameplay frame cap.
                return crop(&fs::read(&shot).map_err(|error| {
                    format!("Edit Skater exited with {status}, capture {error}")
                })?);
            }
            Ok(None) if start.elapsed() < Duration::from_secs(90) => {
                thread::sleep(Duration::from_millis(100))
            }
            other => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(other
                    .err()
                    .map_or_else(|| "Edit Skater capture timed out".into(), Into::into));
            }
        }
    }
}

fn crop(bmp: &[u8]) -> Result<Vec<u8>> {
    let word = |at: usize| -> Result<u32> {
        Ok(u32::from_le_bytes(
            bmp.get(at..at + 4)
                .ok_or("short portrait BMP")?
                .try_into()?,
        ))
    };
    if bmp.get(..2) != Some(b"BM") || word(28)? & 0xffff != 32 {
        return Err("unsupported portrait BMP".into());
    }
    let at = word(10)? as usize;
    let width = word(18)? as usize;
    let height = word(22)? as i32;
    let rows = height.unsigned_abs() as usize;
    if width == 0 || rows == 0 || width > 8192 || rows > 8192 || bmp.len() < at + width * rows * 4 {
        return Err("invalid portrait dimensions".into());
    }
    // The editor's camera and clip use the centered, aspect-correct 16:9 viewport.
    // Frame the avatar's head through the knees, clear of both UI panels.
    let viewport = width.min(rows * 16 / 9);
    let view_height = rows.min(width * 9 / 16);
    let mut pixels = Vec::with_capacity(BYTES);
    for y in 0..HEIGHT as usize {
        let row = (rows - view_height) / 2 + (70 + y * 380 / HEIGHT as usize) * view_height / 450;
        let source_row = if height > 0 { rows - 1 - row } else { row };
        for x in 0..WIDTH as usize {
            let column = (width - viewport) / 2 + (345 + x * 218 / WIDTH as usize) * viewport / 800;
            let position = at + (source_row * width + column) * 4;
            pixels.extend_from_slice(&bmp[position..position + 3]);
            pixels.push(255);
        }
    }
    Ok(pixels)
}
