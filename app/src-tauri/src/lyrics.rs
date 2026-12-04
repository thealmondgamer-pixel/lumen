//! Finds lyrics for the current song: from the song's own files first, then from LRCLIB.
//! Results are cached on disk, so each song is looked up once.

use crate::player::Player;
use metadata::lrc::{self, Lyrics};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::{Mutex, PoisonError},
    thread,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};

const INTERVAL: Duration = Duration::from_millis(500);
/// Offsets are kept within ±10 seconds.
const MAX_OFFSET_MS: i64 = 10_000;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SongLyrics {
    /// Artist and title, to match lyrics to the song.
    pub key: String,
    pub lyrics: Option<Lyrics>,
    /// Added to the song position. Positive shows lines sooner.
    pub offset_ms: i64,
}

#[derive(Default)]
pub struct LyricsState(Mutex<SongLyrics>);

impl LyricsState {
    fn get(&self) -> SongLyrics {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn set(&self, value: SongLyrics) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = value;
    }
}

pub fn has_lyrics(app: &AppHandle) -> bool {
    let state = app.state::<LyricsState>().get();
    state.lyrics.is_some_and(|l| !l.lines.is_empty())
}

#[tauri::command]
pub fn get_lyrics(app: AppHandle) -> SongLyrics {
    app.state::<LyricsState>().get()
}

fn key(artist: &str, title: &str) -> String {
    format!(
        "{}\u{1f}{}",
        artist.trim().to_lowercase(),
        title.trim().to_lowercase()
    )
}

/// FNV-1a. It names cache files, so it must stay the same between versions.
fn file_name(key: &str) -> String {
    let hash = key.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}.json")
}

fn cache_dir(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_cache_dir()
        .ok()
        .map(|dir| dir.join("lyrics"))
}

fn offsets_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join("lyric-offsets.json"))
}

fn read_offsets(app: &AppHandle) -> BTreeMap<String, i64> {
    offsets_path(app)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Moves the lyrics of the current song sooner (positive) or later, and remembers it.
#[tauri::command]
pub fn change_lyrics_offset(app: AppHandle, delta_ms: i64) -> Result<SongLyrics, String> {
    let state = app.state::<LyricsState>();
    let mut now = state.get();
    if now.key.is_empty() {
        return Ok(now);
    }
    now.offset_ms = (now.offset_ms + delta_ms).clamp(-MAX_OFFSET_MS, MAX_OFFSET_MS);
    let mut offsets = read_offsets(&app);
    if now.offset_ms == 0 {
        offsets.remove(&now.key);
    } else {
        offsets.insert(now.key.clone(), now.offset_ms);
    }
    let path = offsets_path(&app).ok_or("no data folder")?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(&offsets).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())?;
    state.set(now.clone());
    app.emit("lyrics", &now).map_err(|e| e.to_string())?;
    Ok(now)
}

#[derive(Serialize, serde::Deserialize)]
struct Cached {
    /// `None` means LRCLIB had nothing. That is cached too, to avoid asking again.
    lyrics: Option<CachedLyrics>,
}

#[derive(Serialize, serde::Deserialize)]
struct CachedLyrics {
    lines: Vec<(u64, String)>,
    synced: bool,
}

fn to_cache(lyrics: &Option<Lyrics>) -> Cached {
    Cached {
        lyrics: lyrics.as_ref().map(|l| CachedLyrics {
            lines: l
                .lines
                .iter()
                .map(|line| (line.at_ms, line.text.clone()))
                .collect(),
            synced: l.synced,
        }),
    }
}

fn from_cache(cached: Cached) -> Option<Lyrics> {
    cached.lyrics.map(|l| Lyrics {
        lines: l
            .lines
            .into_iter()
            .map(|(at_ms, text)| lrc::Line { at_ms, text })
            .collect(),
        synced: l.synced,
    })
}

/// `None` when nothing was found or the lookup failed.
fn find(
    app: &AppHandle,
    artist: &str,
    title: &str,
    album: &str,
    duration_ms: u64,
) -> Option<Lyrics> {
    let key = key(artist, title);
    let path = cache_dir(app).map(|dir| dir.join(file_name(&key)));
    if let Some(cached) = path
        .as_ref()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|text| serde_json::from_str::<Cached>(&text).ok())
    {
        return from_cache(cached);
    }
    if !crate::config(app).lyrics_online {
        return None;
    }
    match metadata::lrclib::find(artist, title, album, duration_ms) {
        Ok(found) => {
            if let Some(path) = path {
                let saved = path
                    .parent()
                    .map(fs::create_dir_all)
                    .transpose()
                    .and_then(|_| {
                        fs::write(
                            &path,
                            serde_json::to_vec(&to_cache(&found)).unwrap_or_default(),
                        )
                    });
                if let Err(error) = saved {
                    eprintln!("could not cache lyrics: {error}");
                }
            }
            found
        }
        Err(error) => {
            // Not cached, so the next play tries again.
            eprintln!("{error}");
            None
        }
    }
}

pub fn start(app: AppHandle) {
    app.manage(LyricsState::default());
    thread::spawn(move || {
        let mut current = String::new();
        loop {
            let song = app.state::<Player>().song();
            let next = song
                .as_ref()
                .map_or_else(String::new, |s| key(&s.artist, &s.title));
            if next != current {
                current = next.clone();
                let lyrics = song.filter(|s| !s.title.is_empty()).and_then(|s| {
                    s.lyrics
                        .as_deref()
                        .map(lrc::parse)
                        .filter(|l| !l.lines.is_empty())
                        .or_else(|| find(&app, &s.artist, &s.title, &s.album, s.duration_ms))
                });
                // The song may have changed during a slow lookup.
                let still = app
                    .state::<Player>()
                    .song()
                    .is_some_and(|s| key(&s.artist, &s.title) == next);
                if still || next.is_empty() {
                    let value = SongLyrics {
                        offset_ms: read_offsets(&app).get(&next).copied().unwrap_or(0),
                        key: next,
                        lyrics,
                    };
                    app.state::<LyricsState>().set(value.clone());
                    if let Err(error) = app.emit("lyrics", &value) {
                        eprintln!("could not send lyrics: {error}");
                    }
                } else {
                    current.clear();
                }
            }
            thread::sleep(INTERVAL);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_names_are_stable() {
        assert_eq!(file_name(&key(" A ", "B")), file_name(&key("a", "b")));
        assert_eq!(file_name(""), "cbf29ce484222325.json");
        assert_ne!(file_name(&key("a", "bc")), file_name(&key("ab", "c")));
    }

    #[test]
    fn cache_round_trips() {
        let lyrics = Some(lrc::parse("[00:01]a\n[00:02]b"));
        let json = serde_json::to_string(&to_cache(&lyrics)).unwrap();
        assert_eq!(from_cache(serde_json::from_str(&json).unwrap()), lyrics);
        let none = serde_json::to_string(&to_cache(&None)).unwrap();
        assert_eq!(from_cache(serde_json::from_str(&none).unwrap()), None);
    }
}
