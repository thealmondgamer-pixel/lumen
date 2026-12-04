//! Follows the music and holds the one shared copy of the current song.

use media_sources::{MediaSource, NowPlaying, fake::Fake};
use std::{
    path::PathBuf,
    sync::{Mutex, PoisonError},
    thread,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, ipc::Response};

// shortcut: asks once a second, switch to media events if idle CPU use becomes measurable.
const INTERVAL: Duration = Duration::from_secs(1);
/// A bigger jump than normal playback means the user moved inside the song.
const SEEK_MS: u64 = 1_500;

#[derive(Default)]
pub struct Player(Mutex<Option<NowPlaying>>);

impl Player {
    pub fn song(&self) -> Option<NowPlaying> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn set(&self, song: Option<NowPlaying>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = song;
    }
}

#[tauri::command]
pub fn get_song(app: AppHandle) -> Option<NowPlaying> {
    app.state::<Player>().song()
}

/// The cover as file bytes. Empty when there is none.
#[tauri::command]
pub fn get_art(app: AppHandle) -> Response {
    let art = app.state::<Player>().song().and_then(|song| song.art);
    Response::new(art.map_or_else(Vec::new, |bytes| bytes.to_vec()))
}

fn open_source() -> Result<Box<dyn MediaSource>, media_sources::Error> {
    match std::env::var_os("LUMEN_FAKE_SOURCE") {
        Some(path) => Ok(Box::new(Fake::open(&PathBuf::from(path))?)),
        None => media_sources::system(),
    }
}

/// True when the UI cannot work out the new state by itself.
fn changed(old: Option<&NowPlaying>, new: Option<&NowPlaying>, passed_ms: u64) -> bool {
    let (Some(old), Some(new)) = (old, new) else {
        return old.is_some() != new.is_some();
    };
    let expected = old.position_ms + if old.is_playing { passed_ms } else { 0 };
    !old.same_track(new)
        || old.is_playing != new.is_playing
        || old.duration_ms != new.duration_ms
        || old.art != new.art
        || new.position_ms.abs_diff(expected) > SEEK_MS
}

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let mut source: Option<Box<dyn MediaSource>> = None;
        let mut last_error = String::new();
        let mut announced: Option<NowPlaying> = None;
        let mut announced_at = std::time::Instant::now();
        loop {
            let result = match &mut source {
                Some(source) => source.now_playing(),
                None => open_source().and_then(|new| source.insert(new).now_playing()),
            };
            let song = result.unwrap_or_else(|error| {
                let text = error.to_string();
                if text != last_error {
                    eprintln!("{text}");
                    last_error = text;
                }
                source = None;
                None
            });
            app.state::<Player>().set(song.clone());
            let passed = announced_at.elapsed().as_millis() as u64;
            if changed(announced.as_ref(), song.as_ref(), passed) {
                if let Err(error) = app.emit("song", &song) {
                    eprintln!("could not announce the song: {error}");
                }
                announced = song;
                announced_at = std::time::Instant::now();
            }
            thread::sleep(INTERVAL);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn announces_only_real_changes() {
        let old = NowPlaying {
            title: "a".into(),
            is_playing: true,
            position_ms: 1_000,
            ..Default::default()
        };
        let at = |position_ms| NowPlaying {
            position_ms,
            ..old.clone()
        };
        assert!(!changed(Some(&old), Some(&at(6_000)), 5_000));
        assert!(changed(Some(&old), Some(&at(60_000)), 5_000));
        assert!(changed(Some(&old), None, 0));
        assert!(!changed(None, None, 0));
        let paused = NowPlaying {
            is_playing: false,
            ..old.clone()
        };
        assert!(changed(Some(&old), Some(&paused), 0));
        assert!(!changed(Some(&paused), Some(&paused), 60_000));
        let covered = NowPlaying {
            art: Some(vec![1].into()),
            ..old.clone()
        };
        assert!(changed(Some(&old), Some(&covered), 0));
    }
}
