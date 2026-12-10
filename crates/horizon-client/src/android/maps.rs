//! The Maps page's search and download: CurseForge Worlds, installed into the single-player
//! `saves/` folder. The ZIP picker for maps you already have lives in `documents.rs`.
use crate::browser::{curseforge::{CurseForge, WorldHit}, download};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Clone, Default)]
pub struct View {
    pub status: String,
    pub results: Vec<WorldHit>,
    pub busy: bool,
    pub searched: bool,
    pub progress: f32,
    /// Index of the map being downloaded.
    pub downloading: Option<usize>,
}

static STATE: Mutex<View> = Mutex::new(View {
    status: String::new(),
    results: Vec::new(),
    busy: false,
    searched: false,
    progress: 0.0,
    downloading: None,
});

fn with<R>(f: impl FnOnce(&mut View) -> R) -> R {
    f(&mut STATE.lock().unwrap_or_else(|e| e.into_inner()))
}

pub fn view() -> View {
    with(|v| v.clone())
}

fn run(name: &str, job: impl FnOnce() + Send + 'static) {
    let spawned = std::thread::Builder::new().name(name.into()).spawn(move || {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
        with(|v| {
            v.busy = false;
            v.downloading = None;
            if outcome.is_err() {
                v.status = "Something went wrong inside the map download.".into();
            }
        });
    });
    if let Err(e) = spawned {
        with(|v| {
            v.busy = false;
            v.status = format!("Could not start the worker: {e}");
        });
    }
}

/// Searches CurseForge's maps; an empty text lists the most downloaded.
pub fn search(text: String) {
    let started = with(|v| {
        if v.busy {
            return false;
        }
        v.busy = true;
        v.searched = true;
        v.status = "Searching maps...".into();
        true
    });
    if !started {
        return;
    }
    run("maps-search", move || {
        match CurseForge::volt().search_worlds(&text, 0) {
            Ok(found) => with(|v| {
                v.status = if found.is_empty() {
                    "No maps found. Try another word.".into()
                } else {
                    String::new()
                };
                v.results = found;
            }),
            Err(e) => with(|v| v.status = e),
        }
    });
}

/// Downloads result `index` and unpacks it into `saves`.
pub fn download(index: usize, saves: PathBuf) {
    let picked = with(|v| {
        if v.busy {
            return None;
        }
        let hit = v.results.get(index)?.clone();
        v.busy = true;
        v.downloading = Some(index);
        v.progress = 0.0;
        v.status = format!("Finding {}...", hit.title);
        Some(hit)
    });
    let Some(hit) = picked else { return };
    run("maps-download", move || {
        let result = (|| -> Result<String, String> {
            let cf = CurseForge::volt();
            let file = cf.world_file(&hit.id)?;
            let cache = crate::platform::cache_dir()
                .ok_or("Could not reach the app's cache folder")?
                .join("map-downloads");
            let _ = std::fs::remove_dir_all(&cache);
            with(|v| v.status = format!("Downloading {}...", hit.title));
            let zip = download::fetch(&file, &cache, &|p| with(|v| v.progress = p.clamp(0.0, 1.0)))?;
            with(|v| v.status = "Unpacking the map...".into());
            let done = horizon_client::world_zip::install(&zip, &saves, &hit.title);
            let _ = std::fs::remove_dir_all(&cache);
            let done = done?;
            Ok(format!(
                "Installed \"{}\". Open Singleplayer to play it.",
                done.folder
            ))
        })();
        with(|v| v.status = result.unwrap_or_else(|e| e));
    });
}

/// Shows a message on the page (an import's result, say).
pub fn say(text: impl Into<String>) {
    with(|v| v.status = text.into());
}
