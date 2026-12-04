//! Follows the music and holds the one shared copy of the current song.

use crate::{config::Source, local::Local};
use media_sources::{Command, MediaSource, NowPlaying, browser::Bridge, fake::Fake};
use palette::Rgb;
use std::{
    path::PathBuf,
    sync::{
        Mutex, MutexGuard, PoisonError,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager, ipc::Response};
use tauri_plugin_opener::OpenerExt;

// shortcut: asks once a second, switch to media events if idle CPU use becomes measurable.
const INTERVAL: Duration = Duration::from_secs(1);
/// A bigger jump than normal playback means the user moved inside the song.
const SEEK_MS: u64 = 1_500;

#[derive(Default)]
struct State {
    song: Option<NowPlaying>,
    palette: Vec<Rgb>,
}

pub struct Player {
    state: Mutex<State>,
    commands: Mutex<Sender<Command>>,
}

impl Player {
    pub fn new() -> (Self, Receiver<Command>) {
        let (sender, receiver) = mpsc::channel();
        let player = Self {
            state: Mutex::default(),
            commands: Mutex::new(sender),
        };
        (player, receiver)
    }

    pub fn song(&self) -> Option<NowPlaying> {
        self.state().song.clone()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set(&self, song: Option<NowPlaying>) {
        let new = song.as_ref().and_then(|s| s.art.clone());
        let old = self.song().and_then(|s| s.art);
        // Keep the last colors when music stops, so the light can fade out in them.
        let palette = (song.is_some() && new != old).then(|| {
            new.and_then(|bytes| palette::extract(&bytes))
                .unwrap_or_default()
        });
        let mut state = self.state();
        state.song = song;
        if let Some(palette) = palette {
            state.palette = palette;
        }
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

/// Colors from the cover. Empty when there is no cover.
#[tauri::command]
pub fn get_palette(app: AppHandle) -> Vec<Rgb> {
    app.state::<Player>().state().palette.clone()
}

/// The cover's main color, or warm white without a cover.
pub fn accent(app: &AppHandle) -> Rgb {
    app.state::<Player>()
        .state()
        .palette
        .first()
        .copied()
        .unwrap_or([242, 180, 90])
}

/// A button press from a window.
#[tauri::command]
pub fn control(app: AppHandle, command: Command) -> Result<(), String> {
    let player = app.state::<Player>();
    let sender = player
        .commands
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    sender.send(command).map_err(|e| e.to_string())
}

/// The web address that searches the chosen source.
fn search_url(source: Source, query: &str) -> String {
    let query = encode(query.trim());
    match source {
        Source::AppleMusic => format!("https://music.apple.com/search?term={query}"),
        Source::Browser => format!("https://music.youtube.com/search?q={query}"),
        // The Spotify app opens its own search for this address.
        Source::Auto | Source::Spotify | Source::Local => format!("spotify:search:{query}"),
    }
}

/// Percent-encodes everything except letters, digits and `-_.~`.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Opens the source's search. Apps without a public play-by-search option show results instead.
#[tauri::command]
pub fn search(app: AppHandle, query: String) -> Result<(), String> {
    if query.trim().is_empty() || query.len() > 500 {
        return Err("search text is empty or too long".into());
    }
    let url = search_url(crate::config(&app).source, &query);
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

fn open_source() -> Result<Box<dyn MediaSource>, media_sources::Error> {
    match std::env::var_os("LUMEN_FAKE_SOURCE") {
        Some(path) => Ok(Box::new(Fake::open(&PathBuf::from(path))?)),
        None => media_sources::system(),
    }
}

/// Picks the browser tab or the system player. `true` means the browser.
fn use_browser(source: Source, system: Option<&NowPlaying>, browser: Option<&NowPlaying>) -> bool {
    match (source, browser) {
        (_, None) => false,
        (Source::Browser, Some(_)) => true,
        (Source::Auto, Some(tab)) => system.is_none_or(|s| tab.is_playing && !s.is_playing),
        _ => false,
    }
}

/// The built-in player wins when chosen, or in Auto while it plays.
fn use_local(source: Source, local: Option<&NowPlaying>) -> bool {
    source == Source::Local || (source == Source::Auto && local.is_some_and(|s| s.is_playing))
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

pub fn start(app: AppHandle, commands: Receiver<Command>, bridge: Option<Bridge>) {
    thread::spawn(move || {
        let mut source: Option<Box<dyn MediaSource>> = None;
        let mut last_error = String::new();
        let mut announced: Option<NowPlaying> = None;
        let mut announced_at = Instant::now();
        let mut report = |error: &dyn std::fmt::Display| {
            let text = error.to_string();
            if text != last_error {
                eprintln!("{text}");
                last_error = text;
            }
        };
        loop {
            if source.is_none() {
                source = open_source().map_err(|e| report(&e)).ok();
            }
            let chosen = crate::config(&app).source;
            let system = match source.as_mut() {
                Some(source) if !matches!(chosen, Source::Browser | Source::Local) => {
                    source.prefer(chosen.apps());
                    source.now_playing().unwrap_or_else(|error| {
                        report(&error);
                        None
                    })
                }
                _ => None,
            };
            let browser = bridge.as_ref().and_then(Bridge::now_playing);
            let from_browser = use_browser(chosen, system.as_ref(), browser.as_ref());
            let local = app.state::<Local>();
            let local_song = local.now_playing();
            let from_local = use_local(chosen, local_song.as_ref());
            let song = if from_local {
                local_song
            } else if from_browser {
                browser
            } else {
                system
            };
            app.state::<Player>().set(song.clone());
            let passed = announced_at.elapsed().as_millis() as u64;
            if changed(announced.as_ref(), song.as_ref(), passed) {
                if let Err(error) = app.emit("song", &song) {
                    report(&error);
                }
                announced = song;
                announced_at = Instant::now();
            }
            // A button press wakes the loop at once, so the new state shows quickly.
            match commands.recv_timeout(INTERVAL) {
                Ok(command) if from_local => {
                    local.control(command);
                    thread::sleep(Duration::from_millis(100));
                }
                Ok(command) if from_browser => {
                    if let Some(bridge) = &bridge {
                        bridge.control(command);
                    }
                    thread::sleep(Duration::from_millis(300));
                }
                Ok(command) => {
                    if let Some(source) = source.as_mut()
                        && let Err(error) = source.control(command)
                    {
                        report(&error);
                    }
                    // Apps need a moment before they report the new state.
                    thread::sleep(Duration::from_millis(150));
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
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

    #[test]
    fn picks_browser_or_system() {
        let song = |is_playing| NowPlaying {
            is_playing,
            ..Default::default()
        };
        let (on, off) = (song(true), song(false));
        assert!(use_browser(Source::Browser, Some(&on), Some(&off)));
        assert!(use_browser(Source::Auto, Some(&off), Some(&on)));
        assert!(!use_browser(Source::Auto, Some(&on), Some(&on)));
        assert!(use_browser(Source::Auto, None, Some(&off)));
        assert!(!use_browser(Source::Spotify, None, Some(&on)));
        assert!(!use_browser(Source::Browser, Some(&on), None));
        assert!(use_local(Source::Local, Some(&off)));
        assert!(use_local(Source::Auto, Some(&on)));
        assert!(!use_local(Source::Auto, Some(&off)));
        assert!(!use_local(Source::Spotify, Some(&on)));
    }

    #[test]
    fn search_addresses_are_safe() {
        assert_eq!(
            search_url(Source::Spotify, " Bad Bunny & co "),
            "spotify:search:Bad%20Bunny%20%26%20co"
        );
        assert_eq!(
            search_url(Source::AppleMusic, "día?x=1"),
            "https://music.apple.com/search?term=d%C3%ADa%3Fx%3D1"
        );
        assert!(search_url(Source::Browser, "a").starts_with("https://music.youtube.com/"));
    }
}
