//! The built-in player for music files on this computer.
//! The sound device belongs to one thread; windows talk to it through orders.

use media_sources::{Command, NowPlaying};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};

pub const SOURCE_ID: &str = "lumen-local";
const KINDS: [&str; 6] = ["mp3", "flac", "m4a", "ogg", "wav", "aac"];
/// Stops a scan of a huge or looping folder tree.
const MAX_TRACKS: usize = 20_000;
const MAX_DEPTH: usize = 12;
const TICK: Duration = Duration::from_millis(250);
/// Previous goes back to the start of the song after this much of it played.
const RESTART_MS: u64 = 3_000;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Library {
    pub folders: Vec<String>,
    pub tracks: Vec<Track>,
    pub current: Option<usize>,
    pub scanning: bool,
}

#[derive(Default)]
struct Shared {
    library: Library,
    playing: bool,
    position_ms: u64,
    art: Option<Arc<[u8]>>,
    lyrics: Option<Arc<str>>,
}

enum Order {
    Play(usize),
    Control(Command),
}

pub struct Local {
    shared: Arc<Mutex<Shared>>,
    orders: Mutex<Sender<Order>>,
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Local {
    fn shared(&self) -> MutexGuard<'_, Shared> {
        lock(&self.shared)
    }

    fn send(&self, order: Order) {
        let _ = self
            .orders
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(order);
    }

    pub fn control(&self, command: Command) {
        self.send(Order::Control(command));
    }

    /// The song, while a file is loaded (playing or paused).
    pub fn now_playing(&self) -> Option<NowPlaying> {
        let shared = self.shared();
        let track = shared.library.tracks.get(shared.library.current?)?;
        Some(NowPlaying {
            title: track.title.clone(),
            artist: track.artist.clone(),
            album: track.album.clone(),
            duration_ms: track.duration_ms,
            position_ms: shared.position_ms,
            is_playing: shared.playing,
            source_id: SOURCE_ID.into(),
            art: shared.art.clone(),
            lyrics: shared.lyrics.clone(),
        })
    }
}

/// Every music file under the folders, sorted by path.
pub fn scan(folders: &[String]) -> Vec<Track> {
    let mut paths = Vec::new();
    for folder in folders {
        collect(Path::new(folder), 0, &mut paths);
    }
    paths.sort();
    paths.dedup();
    paths.into_iter().map(|path| read_tags(&path)).collect()
}

fn collect(folder: &Path, depth: usize, paths: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        if paths.len() >= MAX_TRACKS {
            return;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        // Links are skipped, so a folder that links to itself cannot loop.
        if kind.is_dir() && depth < MAX_DEPTH {
            collect(&path, depth + 1, paths);
        } else if kind.is_file() && is_music(&path) {
            paths.push(path);
        }
    }
}

fn is_music(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| KINDS.contains(&e.to_ascii_lowercase().as_str()))
}

/// The file's tags. A file without tags is named after the file.
pub fn read_tags(path: &Path) -> Track {
    use lofty::prelude::*;
    let mut track = Track {
        path: path.to_path_buf(),
        title: path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
        ..Track::default()
    };
    if let Ok(file) = lofty::read_from_path(path) {
        track.duration_ms = file.properties().duration().as_millis() as u64;
        if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
            if let Some(title) = tag.title().filter(|t| !t.trim().is_empty()) {
                track.title = title.into_owned();
            }
            track.artist = tag.artist().map(|a| a.into_owned()).unwrap_or_default();
            track.album = tag.album().map(|a| a.into_owned()).unwrap_or_default();
        }
    }
    track
}

/// The cover: inside the file, or a cover picture in the same folder.
fn read_art(path: &Path) -> Option<Arc<[u8]>> {
    use lofty::{picture::PictureType, prelude::*};
    let inside = lofty::read_from_path(path).ok().and_then(|file| {
        let tag = file.primary_tag().or_else(|| file.first_tag())?;
        let pictures = tag.pictures();
        pictures
            .iter()
            .find(|p| p.pic_type() == PictureType::CoverFront)
            .or_else(|| pictures.first())
            .map(|p| Arc::from(p.data()))
    });
    inside.or_else(|| {
        let folder = path.parent()?;
        ["cover.jpg", "cover.png", "folder.jpg", "front.jpg"]
            .iter()
            .find_map(|name| fs::read(folder.join(name)).ok())
            .map(Arc::from)
    })
}

/// Lyrics from a `.lrc` file next to the song, or from the song's tags.
fn read_lyrics(path: &Path) -> Option<Arc<str>> {
    use lofty::{prelude::*, tag::ItemKey};
    if let Ok(text) = fs::read_to_string(path.with_extension("lrc")) {
        return Some(text.into());
    }
    let file = lofty::read_from_path(path).ok()?;
    let tag = file.primary_tag().or_else(|| file.first_tag())?;
    tag.get_string(ItemKey::Lyrics)
        .or_else(|| tag.get_string(ItemKey::UnsyncLyrics))
        .map(Into::into)
}

#[tauri::command]
pub fn get_library(app: AppHandle) -> Library {
    app.state::<Local>().shared().library.clone()
}

#[tauri::command]
pub fn play_track(app: AppHandle, index: usize) {
    app.state::<Local>().send(Order::Play(index));
}

/// Adds dropped or picked folders. Files and missing folders are ignored.
#[tauri::command]
pub fn add_folders(app: AppHandle, paths: Vec<String>) -> Result<(), String> {
    let mut config = crate::config(&app);
    let before = config.local_folders.len();
    config
        .local_folders
        .extend(paths.into_iter().filter(|p| Path::new(p).is_dir()));
    let config = config.cleaned();
    if config.local_folders.len() == before {
        return Ok(());
    }
    crate::save_config(&app, config)?;
    rescan(&app);
    Ok(())
}

#[tauri::command]
pub fn remove_folder(app: AppHandle, path: String) -> Result<(), String> {
    let mut config = crate::config(&app);
    config.local_folders.retain(|f| *f != path);
    crate::save_config(&app, config)?;
    rescan(&app);
    Ok(())
}

fn announce(app: &AppHandle) {
    if let Err(error) = app.emit("library", get_library(app.clone())) {
        eprintln!("could not send the library: {error}");
    }
}

/// Reads the folders again in the background. The playing song keeps playing.
fn rescan(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let folders = crate::config(&app).local_folders;
        let local = app.state::<Local>();
        local.shared().library.scanning = true;
        announce(&app);
        let tracks = scan(&folders);
        {
            let mut shared = local.shared();
            let playing = shared
                .library
                .current
                .and_then(|i| shared.library.tracks.get(i))
                .map(|t| t.path.clone());
            let current = playing.and_then(|path| tracks.iter().position(|t| t.path == path));
            shared.library = Library {
                folders,
                tracks,
                current,
                scanning: false,
            };
        }
        announce(&app);
    });
}

pub fn start(app: AppHandle) {
    let (sender, orders) = mpsc::channel();
    let shared = Arc::new(Mutex::new(Shared::default()));
    app.manage(Local {
        shared: shared.clone(),
        orders: Mutex::new(sender),
    });
    rescan(&app);
    let announcer = app.clone();
    thread::spawn(move || run(&shared, &orders, || announce(&announcer)));
}

/// The sound thread. The device opens at the first play, so idle Lumen holds no audio device.
fn run(shared: &Mutex<Shared>, orders: &Receiver<Order>, announce: impl Fn()) {
    let mut device: Option<(rodio::MixerDeviceSink, rodio::Player)> = None;
    loop {
        let order = match orders.recv_timeout(TICK) {
            Ok(order) => Some(order),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let current = lock(shared).library.current;
        let finished = device
            .as_ref()
            .is_some_and(|(_, player)| player.empty() && lock(shared).playing);
        let load = match order {
            Some(Order::Play(index)) => Some(index),
            Some(Order::Control(command)) => {
                let position = lock(shared).position_ms;
                match (command, current, device.as_ref()) {
                    (Command::PlayPause, None, _) => Some(0),
                    (Command::PlayPause, Some(_), Some((_, player))) => {
                        if player.is_paused() {
                            player.play();
                        } else {
                            player.pause();
                        }
                        lock(shared).playing = !player.is_paused();
                        None
                    }
                    (Command::Next, Some(i), _) => Some(i + 1),
                    (Command::Previous, Some(i), _) if position < RESTART_MS => {
                        Some(i.saturating_sub(1))
                    }
                    (Command::Previous, Some(i), _) => Some(i),
                    (Command::Seek(ms), Some(_), Some((_, player))) => {
                        if let Err(error) = player.try_seek(Duration::from_millis(ms)) {
                            eprintln!("could not seek: {error}");
                        }
                        None
                    }
                    _ => None,
                }
            }
            None if finished => current.map(|i| i + 1),
            None => None,
        };
        if let Some(index) = load {
            let track = lock(shared).library.tracks.get(index).cloned();
            match track {
                Some(track) => {
                    if device.is_none() {
                        device = open_device();
                    }
                    if let Some((_, player)) = &device {
                        play(shared, player, index, &track);
                    }
                }
                // The end of the list: stop and let go of the device.
                None => {
                    device = None;
                    let mut state = lock(shared);
                    state.library.current = None;
                    state.playing = false;
                }
            }
            announce();
        }
        if let Some((_, player)) = &device {
            lock(shared).position_ms = player.get_pos().as_millis() as u64;
        }
    }
}

fn open_device() -> Option<(rodio::MixerDeviceSink, rodio::Player)> {
    match rodio::DeviceSinkBuilder::open_default_sink() {
        Ok(mut sink) => {
            sink.log_on_drop(false);
            let player = rodio::Player::connect_new(sink.mixer());
            // shortcut: test-only volume knob; replace with a volume setting if users ask for one.
            if let Some(volume) = std::env::var("LUMEN_LOCAL_VOLUME")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
            {
                player.set_volume(volume.clamp(0.0, 1.0));
            }
            Some((sink, player))
        }
        Err(error) => {
            eprintln!("no sound device: {error}");
            None
        }
    }
}

fn play(shared: &Mutex<Shared>, player: &rodio::Player, index: usize, track: &Track) {
    player.clear();
    let decoder = fs::File::open(&track.path)
        .map_err(|e| e.to_string())
        .and_then(|file| rodio::Decoder::try_from(file).map_err(|e| e.to_string()));
    let (art, lyrics) = (read_art(&track.path), read_lyrics(&track.path));
    let mut state = lock(shared);
    state.library.current = Some(index);
    state.position_ms = 0;
    state.art = art;
    state.lyrics = lyrics;
    match decoder {
        Ok(decoder) => {
            player.append(decoder);
            player.play();
            state.playing = true;
        }
        Err(error) => {
            // Stays on the song, paused, so the user sees which file failed.
            eprintln!("could not play {}: {error}", track.path.display());
            state.playing = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One second of silence as a 16-bit mono WAV file.
    fn wav(path: &Path) {
        let samples = 8_000_u32;
        let mut bytes = Vec::new();
        bytes.extend(b"RIFF");
        bytes.extend((36 + samples * 2).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(8_000_u32.to_le_bytes());
        bytes.extend(16_000_u32.to_le_bytes());
        bytes.extend(2_u16.to_le_bytes());
        bytes.extend(16_u16.to_le_bytes());
        bytes.extend(b"data");
        bytes.extend((samples * 2).to_le_bytes());
        bytes.resize(bytes.len() + samples as usize * 2, 0);
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn scans_folders_and_reads_files() {
        let dir = tempfile::tempdir().unwrap();
        let inner = dir.path().join("album");
        fs::create_dir(&inner).unwrap();
        wav(&inner.join("b song.wav"));
        wav(&dir.path().join("a song.WAV"));
        fs::write(inner.join("notes.txt"), "x").unwrap();
        fs::write(inner.join("b song.lrc"), "[00:00.50]hello").unwrap();
        fs::write(inner.join("cover.jpg"), [1, 2, 3]).unwrap();
        let folder = dir.path().to_string_lossy().into_owned();
        let tracks = scan(&[folder.clone(), folder]);
        let titles: Vec<_> = tracks.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, ["a song", "b song"]);
        assert_eq!(tracks[0].duration_ms, 1_000);
        let song = &tracks[1].path;
        assert_eq!(read_lyrics(song).as_deref(), Some("[00:00.50]hello"));
        assert_eq!(read_art(song).as_deref(), Some(&[1_u8, 2, 3][..]));
        assert!(read_art(&tracks[0].path).is_none());
    }
}
