//! Player-selected Skate 1 data. Conversion runs off the render thread.
//! The main thread owns config updates, mounts, and the DLC list.
use skate2_core::{
    skate1_import,
    ui::{dlc_menu::Pack, game_config::GameConfig},
};
use skate2_formats::mount::MountSet;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
};

pub(crate) enum Event {
    Cancel,
    Progress(u8),
    Done(Result<PathBuf, String>),
}

pub(crate) struct Skate1Link {
    stock: PathBuf,
    mounts: Arc<MountSet>,
    picker: Option<mpsc::Receiver<Event>>,
}

fn save(source: Option<&Path>) -> Result<(), String> {
    let mut config = GameConfig::load();
    config.skate1_data = match source {
        Some(path) => path
            .to_str()
            .ok_or("The Skate 1 path must be valid Unicode")?
            .to_owned(),
        None => String::new(),
    };
    config
        .save()
        .map_err(|e| format!("Could not save the Skate 1 link ({e})"))
}

pub(crate) fn import(file: &Path, stock: &Path) -> Result<(), String> {
    let last = std::cell::Cell::new(0);
    let source = skate1_import::prepare(file, stock, &|n| {
        if last.replace(n) != n && n % 5 == 0 {
            std::eprintln!("Skate 1 import {n}%");
        }
    })
    .map_err(|e| e.to_string())?;
    save(Some(&source))?;
    verify(stock)?;
    Ok(())
}

fn verify(stock: &Path) -> Result<(), String> {
    let cache = skate1_import::linked_cache(stock).ok_or("Missing Skate 1 cache")?;
    let mounts = Arc::new(MountSet::new());
    let custom = cache.as_path();
    skate2_core::beta_wardrobe::mount_skate1(&mounts, custom, Some(&cache))
        .map_err(|e| e.to_string())?;
    skate2_core::skate1_city::mount(&mounts, custom, Some(&cache));
    if !skate2_core::skate1_city::installed() {
        return Err("City validation failed".into());
    }
    Ok(())
}

pub(crate) fn pack() -> Option<Pack> {
    let source = skate1_import::source()?;
    Some(Pack {
        title: "Skate 1 Data".into(),
        description: format!(
            "San Vanelona and Edit Skater clothing.\n{}",
            source.display()
        ),
        requires: None,
    })
}

pub(crate) fn unlink() -> String {
    match save(None) {
        Ok(()) => String::from(
            "#Skate 1 unlinked. Restart to unload the city and clothing. The local cache is kept for relinking.",
        ),
        Err(error) => format!("#{error}"),
    }
}

impl Skate1Link {
    pub(crate) fn new(stock: &Path, mounts: &Arc<MountSet>) -> Self {
        Self {
            stock: stock.to_owned(),
            mounts: Arc::clone(mounts),
            picker: None,
        }
    }
    pub(crate) fn open_picker(&mut self) {
        if self.picker.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.picker = Some(rx);
        let stock = self.stock.clone();
        if let Err(e) = std::thread::Builder::new()
            .name("Skate 1 import".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                let Some(file) = rfd::FileDialog::new()
                    .set_title("Link Skate 1 Data — choose a Skate 1 disc image or game executable")
                    .add_filter("Skate 1 Xbox 360 disc image or executable", &["iso", "xex"])
                    .pick_file()
                else {
                    let _ = tx.send(Event::Cancel);
                    return;
                };
                let last = std::cell::Cell::new(0);
                let _ = tx.send(Event::Progress(0));
                let result = skate1_import::prepare(&file, &stock, &|percent| {
                    if last.replace(percent) != percent {
                        let _ = tx.send(Event::Progress(percent));
                    }
                })
                .map_err(|e| e.to_string());
                let _ = tx.send(Event::Done(result));
            })
        {
            eprintln!("Skate 1 picker failed: {e}");
        }
    }
    pub(crate) fn poll(&mut self) -> Option<Event> {
        let msg = match self.picker.as_ref()?.try_recv() {
            Ok(msg) => msg,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Event::Done(Err("The import worker stopped.".into()))
            }
        };
        if !matches!(msg, Event::Progress(_)) {
            self.picker = None;
        }
        Some(msg)
    }

    pub(crate) fn finish(&self, source: PathBuf) -> Result<bool, String> {
        save(Some(&source))?;
        // A loaded city owns process-wide animation and collision tables. A first
        // link can join live. Swapping an active city needs a clean launch.
        if skate2_core::skate1_city::installed() {
            return Ok(false);
        }
        let cache = skate1_import::linked_cache(&self.stock).ok_or("Missing Skate 1 cache")?;
        skate2_core::beta_wardrobe::mount_skate1(&self.mounts, &cache, Some(&cache))
            .map_err(|e| e.to_string())?;
        skate2_core::skate1_city::mount(&self.mounts, &cache, Some(&cache));
        if !skate2_core::skate1_city::installed() {
            return Err("City validation failed".into());
        }
        Ok(true)
    }
}
