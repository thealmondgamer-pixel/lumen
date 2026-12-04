//! Finds out which song is playing.

pub mod browser;
pub mod fake;
#[cfg(any(target_os = "macos", test))]
pub mod macos;
#[cfg(windows)]
pub mod smtc;

use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// 0 when unknown.
    pub duration_ms: u64,
    pub position_ms: u64,
    pub is_playing: bool,
    pub source_id: String,
    /// Image file bytes. Not sent with the metadata, because covers are large.
    #[serde(skip)]
    pub art: Option<Arc<[u8]>>,
    /// LRC or plain lyrics that came with the song file.
    #[serde(skip)]
    pub lyrics: Option<Arc<str>>,
}

impl NowPlaying {
    pub fn same_track(&self, other: &Self) -> bool {
        self.title == other.title
            && self.artist == other.artist
            && self.album == other.album
            && self.source_id == other.source_id
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not read the player: {0}")]
    Player(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("the fake timeline is not valid: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", content = "ms", rename_all = "camelCase")]
pub enum Command {
    PlayPause,
    Next,
    Previous,
    /// Jump to this many milliseconds into the song.
    Seek(u64),
}

pub trait MediaSource: Send {
    /// `None` means no music app is open.
    fn now_playing(&mut self) -> Result<Option<NowPlaying>, Error>;

    /// Sends a button press to the app that `now_playing` last reported.
    fn control(&mut self, command: Command) -> Result<(), Error>;

    /// Follow only apps whose id contains one of these words. Empty means any app.
    fn prefer(&mut self, apps: &[&'static str]);
}

/// True when `app_id` matches one of the words, or there are none.
pub fn allowed(app_id: &str, apps: &[&str]) -> bool {
    let id = app_id.to_lowercase();
    apps.is_empty() || apps.iter().any(|app| id.contains(app))
}

/// The source for this computer.
pub fn system() -> Result<Box<dyn MediaSource>, Error> {
    #[cfg(windows)]
    return Ok(Box::new(smtc::Smtc::new()?));
    #[cfg(target_os = "macos")]
    return Ok(Box::new(macos::Scripting::default()));
    #[cfg(not(any(windows, target_os = "macos")))]
    Err(Error::Player("this system is not supported".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_apps() {
        assert!(allowed("SpotifyAB.SpotifyMusic!Spotify", &["spotify"]));
        assert!(!allowed("chrome", &["spotify", "applemusic"]));
        assert!(allowed("chrome", &[]));
    }

    #[test]
    fn reads_commands_from_the_ui() {
        let read = |json| serde_json::from_str::<Command>(json).unwrap();
        assert_eq!(read(r#"{"type":"playPause"}"#), Command::PlayPause);
        assert_eq!(read(r#"{"type":"seek","ms":5000}"#), Command::Seek(5000));
    }
}
