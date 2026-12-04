//! Captures what a music app plays, for beat detection only.
//! Sound stays in memory, is never written to disk and never leaves the computer.

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::{Capture, find_process};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// One app and the processes it started.
    Process(u32),
    /// Everything the default speakers play.
    System,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not capture sound: {0}")]
    Audio(String),
}

#[cfg(not(windows))]
pub struct Capture;

#[cfg(not(windows))]
impl Capture {
    // shortcut: no macOS capture yet, add a Core Audio process tap and test it on a real Mac.
    pub fn open(_: Target) -> Result<Self, Error> {
        Err(Error::Audio(
            "sound capture is only built for Windows so far".into(),
        ))
    }

    pub fn sample_rate(&self) -> u32 {
        48_000
    }

    pub fn read(&mut self, _: &mut Vec<f32>) -> Result<(), Error> {
        Ok(())
    }
}

#[cfg(not(windows))]
pub fn find_process(_: &str) -> Option<u32> {
    None
}

/// The process file that plays a media session's sound, from the session's app id.
pub fn process_file(app_id: &str) -> Option<String> {
    let id = app_id.to_lowercase();
    let known = [
        ("spotify", "Spotify.exe"),
        ("applemusic", "AppleMusic.exe"),
        ("chrome", "chrome.exe"),
        ("msedge", "msedge.exe"),
        // Firefox reports this id instead of a name.
        ("308046b0af4a39cb", "firefox.exe"),
        ("firefox", "firefox.exe"),
        ("brave", "brave.exe"),
        ("opera", "opera.exe"),
    ];
    if let Some((_, file)) = known.iter().find(|(part, _)| id.contains(part)) {
        return Some((*file).into());
    }
    let last = app_id.rsplit(['\\', '/']).next()?;
    last.to_lowercase().ends_with(".exe").then(|| last.into())
}

/// From `(pid, parent pid, file)` rows, the first process with this file whose parent has another file.
pub fn root(processes: &[(u32, u32, String)], file: &str) -> Option<u32> {
    let name_of = |pid: u32| processes.iter().find(|p| p.0 == pid).map(|p| p.2.as_str());
    processes
        .iter()
        .filter(|(_, _, name)| name.eq_ignore_ascii_case(file))
        .find(|(_, parent, _)| !name_of(*parent).is_some_and(|n| n.eq_ignore_ascii_case(file)))
        .map(|(pid, _, _)| *pid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_app_ids_to_files() {
        let file = |id| process_file(id);
        assert_eq!(
            file("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify").as_deref(),
            Some("Spotify.exe")
        );
        assert_eq!(file("Spotify.exe").as_deref(), Some("Spotify.exe"));
        assert_eq!(file("308046B0AF4A39CB").as_deref(), Some("firefox.exe"));
        assert_eq!(file("C:\\Apps\\Player.EXE").as_deref(), Some("Player.EXE"));
        assert_eq!(
            file("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic"),
            None
        );
    }

    #[test]
    fn picks_the_top_process() {
        let rows = vec![
            (10, 1, "explorer.exe".to_string()),
            (20, 10, "Spotify.exe".to_string()),
            (21, 20, "Spotify.exe".to_string()),
            (22, 20, "Spotify.exe".to_string()),
        ];
        assert_eq!(root(&rows, "spotify.exe"), Some(20));
        assert_eq!(root(&rows, "chrome.exe"), None);
    }
}
