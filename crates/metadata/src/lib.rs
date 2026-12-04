//! Song facts from open web services: lyrics from LRCLIB, album covers from MusicBrainz,
//! music videos from YouTube (with the user's own key). Requests are polite and few.

pub mod lrc;
pub mod lrclib;
pub mod musicbrainz;
pub mod youtube;

use std::{
    sync::{Mutex, PoisonError},
    thread,
    time::{Duration, Instant},
};

pub const USER_AGENT: &str = concat!(
    "Lumen/",
    env!("CARGO_PKG_VERSION"),
    " (open-source music light)"
);

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("web request failed: {0}")]
    Http(String),
}

impl From<ureq::Error> for Error {
    fn from(error: ureq::Error) -> Self {
        Self::Http(error.to_string())
    }
}

/// Keeps requests to one service at least `gap` apart.
pub struct Polite {
    gap: Duration,
    last: Mutex<Option<Instant>>,
}

impl Polite {
    pub const fn new(gap: Duration) -> Self {
        Self {
            gap,
            last: Mutex::new(None),
        }
    }

    pub fn wait(&self) {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = *last {
            let passed = at.elapsed();
            if passed < self.gap {
                thread::sleep(self.gap - passed);
            }
        }
        *last = Some(Instant::now());
    }
}

pub(crate) fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .user_agent(USER_AGENT)
        .http_status_as_error(false)
        .build()
        .into()
}
