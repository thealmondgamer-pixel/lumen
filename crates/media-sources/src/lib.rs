//! Finds out which song is playing.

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

pub trait MediaSource: Send {
    /// `None` means no music app is open.
    fn now_playing(&mut self) -> Result<Option<NowPlaying>, Error>;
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
