//! The moving wallpaper: a music video or drifting album covers, behind the desktop icons.
//! It never changes the user's wallpaper setting. Closing the window shows the old one again.

use crate::{desk, player::Player};
use metadata::musicbrainz::Album;
use serde::Serialize;
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
    time::Duration,
};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder,
};

pub const LABEL: &str = "wallpaper";
const INTERVAL: Duration = Duration::from_millis(500);
const VIDEO_KINDS: [&str; 3] = ["mp4", "webm", "mov"];

/// What the wallpaper page shows for the current artist.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    pub artist: String,
    /// Local video files. The page plays them in turn.
    pub videos: Vec<PathBuf>,
    /// A YouTube video id, used when there is no local video. Empty when there is none.
    pub youtube: String,
    /// The artist's albums, for the stage's cover flow and the wallpaper.
    pub albums: Vec<Album>,
}

#[derive(Default)]
struct State {
    scene: Mutex<Scene>,
    /// Album covers by artist, so each artist is looked up once per run.
    covers: Mutex<HashMap<String, Vec<Album>>>,
    /// YouTube video ids by "artist - title", so each song is looked up once per run.
    youtube: Mutex<HashMap<String, String>>,
}

#[tauri::command]
pub fn get_scene(app: AppHandle) -> Scene {
    app.state::<State>()
        .scene
        .lock()
        .map(|s| s.clone())
        .unwrap_or_default()
}

fn video_folder(app: &AppHandle) -> Option<PathBuf> {
    match crate::config(app).desk.video_folder {
        Some(folder) => Some(PathBuf::from(folder)),
        None => app.path().video_dir().ok().map(|d| d.join("Lumen")),
    }
}

/// Videos for the song. A file named after the song wins, like "Daft Punk - One More Time.mp4".
/// Without one, every video with the artist's name in it plays.
fn videos_for(folder: &Path, artist: &str, title: &str) -> Vec<PathBuf> {
    let artist = artist.trim().to_lowercase();
    if artist.is_empty() {
        return Vec::new();
    }
    let title = title.trim().to_lowercase();
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let kind = p
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase);
            let name = p.file_stem().map(|s| s.to_string_lossy().to_lowercase());
            kind.is_some_and(|k| VIDEO_KINDS.contains(&k.as_str()))
                && name.is_some_and(|n| n.contains(&artist))
        })
        .collect();
    found.sort();
    let named = |p: &PathBuf| {
        !title.is_empty()
            && p.file_stem()
                .is_some_and(|s| s.to_string_lossy().to_lowercase().contains(&title))
    };
    if found.iter().any(named) {
        found.retain(named);
    }
    found
}

/// The song's music video on YouTube, if the user gave a key.
fn youtube_for(app: &AppHandle, artist: &str, title: &str) -> String {
    // For testing the player without a key.
    if let Ok(id) = std::env::var("LUMEN_TEST_YOUTUBE") {
        return id;
    }
    let key = crate::config(app).desk.youtube_key;
    if key.is_empty() {
        return String::new();
    }
    let state = app.state::<State>();
    let song = format!("{} - {}", artist.trim(), title.trim()).to_lowercase();
    if let Some(known) = state
        .youtube
        .lock()
        .ok()
        .and_then(|c| c.get(&song).cloned())
    {
        return known;
    }
    match metadata::youtube::music_video(&key, artist, title) {
        Ok(found) => {
            let id = found.unwrap_or_default();
            if let Ok(mut all) = state.youtube.lock() {
                all.insert(song, id.clone());
            }
            id
        }
        // Not saved, so a bad key or a lost connection is tried again with the next song.
        Err(error) => {
            eprintln!("could not find a music video: {error}");
            String::new()
        }
    }
}

fn albums_for(app: &AppHandle, artist: &str) -> Vec<Album> {
    let state = app.state::<State>();
    let key = artist.trim().to_lowercase();
    if let Some(known) = state.covers.lock().ok().and_then(|c| c.get(&key).cloned()) {
        return known;
    }
    if !crate::config(app).desk.covers_online {
        return Vec::new();
    }
    match metadata::musicbrainz::albums(artist) {
        Ok(albums) => {
            if let Ok(mut all) = state.covers.lock() {
                all.insert(key, albums.clone());
            }
            albums
        }
        Err(error) => {
            eprintln!("could not find album covers: {error}");
            Vec::new()
        }
    }
}

/// Works out the scene for a new song and sends it to the wallpaper and the player.
/// Videos are looked up only while the wallpaper is on, so YouTube is not asked for nothing.
/// YouTube's rules forbid covering its player, so YouTube is used only while the stage is hidden.
fn update_scene(app: &AppHandle, artist: &str, title: &str, with_video: bool, youtube_ok: bool) {
    let videos = match video_folder(app) {
        Some(folder) if with_video => videos_for(&folder, artist, title),
        _ => Vec::new(),
    };
    let youtube = if with_video && youtube_ok && videos.is_empty() {
        youtube_for(app, artist, title)
    } else {
        String::new()
    };
    for video in &videos {
        if let Err(error) = app.asset_protocol_scope().allow_file(video) {
            eprintln!("could not allow a video: {error}");
        }
    }
    let scene = Scene {
        artist: artist.into(),
        videos,
        youtube,
        albums: albums_for(app, artist),
    };
    if let Ok(mut current) = app.state::<State>().scene.lock() {
        *current = scene.clone();
    }
    if let Err(error) = app.emit("scene", scene) {
        eprintln!("could not send the scene: {error}");
    }
}

fn create(app: &AppHandle) -> tauri::Result<()> {
    let Some(main) = desk::main_display(app) else {
        return Ok(());
    };
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("wallpaper.html".into()))
        .title("Lumen wallpaper")
        // All webviews must share one setup, or WebView2 refuses with "resource in use".
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .skip_taskbar(true)
        .focusable(false)
        .focused(false)
        .resizable(false)
        .visible(false)
        .build()?;
    window.set_position(PhysicalPosition::new(main.x, main.y))?;
    window.set_size(PhysicalSize::new(main.width, main.height))?;
    window.set_ignore_cursor_events(true)?;
    // On Windows, `attach` shows the window once it is behind the icons, so it never covers them.
    #[cfg(windows)]
    {
        let placed = behind_icons::attach(window.hwnd()?, main.x, main.y, main.width, main.height);
        if !placed {
            // Without a place behind the icons, the window would hide them. Better to show nothing.
            eprintln!("could not put the wallpaper behind the desktop icons");
            return window.destroy();
        }
    }
    #[cfg(not(windows))]
    {
        window.set_always_on_bottom(true)?;
        window.show()?;
    }
    // shortcut: macOS uses a bottom window, not the desktop level, so it covers the icons; use the desktop window level once tested on a Mac.
    Ok(())
}

/// Keeps the wallpaper window in line with the settings and the music.
pub fn start(app: AppHandle) {
    app.manage(State::default());
    thread::spawn(move || {
        let mut last = (String::new(), String::new(), false, false);
        loop {
            let desk_settings = crate::config(&app).desk;
            let song = app.state::<Player>().song();
            let shown =
                !desk_settings.clear && song.is_some() && !crate::power::stepping_aside(&app);
            let wanted = shown && desk_settings.wallpaper;
            let (artist, title) = song.map(|s| (s.artist, s.title)).unwrap_or_default();
            let stage = desk_settings.player && desk_settings.skin == "stage";
            // A new song, the wallpaper turning on, or the stage showing or hiding needs a new scene.
            let now = (artist, title, wanted, stage);
            if shown && now != last {
                last = now;
                update_scene(&app, &last.0, &last.1, wanted, !stage);
            }
            desk::keep(&app, LABEL, wanted, create);
            thread::sleep(INTERVAL);
        }
    });
}

#[cfg(windows)]
mod behind_icons {
    //! Puts a window between the wallpaper and the desktop icons.
    //! This is the long-standing Progman/WorkerW method used by open-source wallpaper apps.
    use windows::{
        Win32::{
            Foundation::{COLORREF, HWND, LPARAM, WPARAM},
            UI::WindowsAndMessaging::{
                EnumWindows, FindWindowExW, FindWindowW, GWL_EXSTYLE, GWL_STYLE, GetSystemMetrics,
                GetWindowLongPtrW, LWA_ALPHA, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SMTO_NORMAL,
                SWP_NOACTIVATE, SWP_SHOWWINDOW, SendMessageTimeoutW, SetLayeredWindowAttributes,
                SetParent, SetWindowLongPtrW, SetWindowPos, WS_CHILD, WS_EX_LAYERED, WS_POPUP,
            },
        },
        core::{BOOL, w},
    };

    /// Asks Explorer to make the layer between the wallpaper and the icons.
    const SPAWN_WORKER: u32 = 0x052C;

    pub fn attach(window: HWND, x: i32, y: i32, width: u32, height: u32) -> bool {
        // SAFETY: plain Win32 calls on window handles; a stale handle only makes a call fail.
        unsafe {
            let Ok(progman) = FindWindowW(w!("Progman"), None) else {
                return false;
            };
            for (wparam, lparam) in [(0xD, 0x1), (0, 0)] {
                let _ = SendMessageTimeoutW(
                    progman,
                    SPAWN_WORKER,
                    WPARAM(wparam),
                    LPARAM(lparam),
                    SMTO_NORMAL,
                    1_000,
                    None,
                );
            }
            // Child coordinates start at the top-left of the whole desktop.
            let (left, top) = (
                x - GetSystemMetrics(SM_XVIRTUALSCREEN),
                y - GetSystemMetrics(SM_YVIRTUALSCREEN),
            );
            let style = GetWindowLongPtrW(window, GWL_STYLE);
            SetWindowLongPtrW(
                window,
                GWL_STYLE,
                (style & !(WS_POPUP.0 as isize)) | WS_CHILD.0 as isize,
            );
            let (w, h) = (width as i32, height as i32);
            // Newer Windows 11: the icons are a child of Progman. Sit just below them.
            if let Ok(icons) = FindWindowExW(Some(progman), None, w!("SHELLDLL_DefView"), None) {
                // Progman draws only layered children here, so the window must be layered.
                let extra = GetWindowLongPtrW(window, GWL_EXSTYLE);
                SetWindowLongPtrW(window, GWL_EXSTYLE, extra | WS_EX_LAYERED.0 as isize);
                let _ = SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA);
                return SetParent(window, Some(progman)).is_ok()
                    && SetWindowPos(
                        window,
                        Some(icons),
                        left,
                        top,
                        w,
                        h,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    )
                    .is_ok();
            }
            // Older Windows: the icons are in a WorkerW, and the wallpaper is the WorkerW after it.
            let mut worker = HWND::default();
            let _ = EnumWindows(Some(find_worker), LPARAM(&raw mut worker as isize));
            !worker.is_invalid()
                && SetParent(window, Some(worker)).is_ok()
                && SetWindowPos(
                    window,
                    None,
                    left,
                    top,
                    w,
                    h,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                )
                .is_ok()
        }
    }

    unsafe extern "system" fn find_worker(top: HWND, found: LPARAM) -> BOOL {
        // SAFETY: `found` points at the HWND in `attach`, which outlives EnumWindows.
        unsafe {
            if FindWindowExW(Some(top), None, w!("SHELLDLL_DefView"), None).is_ok()
                && let Ok(worker) = FindWindowExW(None, Some(top), w!("WorkerW"), None)
            {
                *(found.0 as *mut HWND) = worker;
                return BOOL(0);
            }
        }
        BOOL(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_videos_by_artist() {
        let dir = tempfile::tempdir().unwrap();
        for name in [
            "Daft Punk - One More Time.mp4",
            "daft punk live.WEBM",
            "Other.mp4",
            "Daft Punk.txt",
        ] {
            fs::write(dir.path().join(name), "").unwrap();
        }
        let names = |title: &str| -> Vec<String> {
            videos_for(dir.path(), "Daft Punk", title)
                .iter()
                .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
                .collect()
        };
        // A video named after the song wins. Otherwise all of the artist's videos play.
        assert_eq!(names("One More Time"), ["Daft Punk - One More Time.mp4"]);
        assert_eq!(
            names("Around the World"),
            ["Daft Punk - One More Time.mp4", "daft punk live.WEBM"]
        );
        assert!(videos_for(dir.path(), " ", "x").is_empty());
    }
}
