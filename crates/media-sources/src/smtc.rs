//! Windows: reads the same media info that the Windows volume popup shows.

use crate::{Command, Error, MediaSource, NowPlaying, allowed};
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use windows::{
    Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    },
    Storage::Streams::DataReader,
};

const TICKS_PER_MS: i64 = 10_000;
/// Windows counts from 1601, Unix from 1970.
const UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;
const MAX_ART_BYTES: u64 = 16 * 1024 * 1024;
/// Apps can publish the new title before the new cover, so read the cover a few times.
const ART_READS: u8 = 5;

impl From<windows::core::Error> for Error {
    fn from(error: windows::core::Error) -> Self {
        Self::Player(error.message())
    }
}

pub struct Smtc {
    manager: Manager,
    apps: Vec<&'static str>,
    last: Option<NowPlaying>,
    art_reads: u8,
}

impl Smtc {
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            manager: Manager::RequestAsync()?.join()?,
            apps: Vec::new(),
            last: None,
            art_reads: 0,
        })
    }

    fn best_session(&self) -> Result<Option<Session>, Error> {
        let mut best: Option<(u8, Session)> = None;
        for session in self.manager.GetSessions()? {
            // A session can vanish while it is read. Skip it.
            let Ok(id) = session.SourceAppUserModelId() else {
                continue;
            };
            if !allowed(&id.to_string(), &self.apps) {
                continue;
            }
            let score = score(&id.to_string(), is_playing(&session));
            if best.as_ref().is_none_or(|(old, _)| score > *old) {
                best = Some((score, session));
            }
        }
        Ok(best.map(|(_, session)| session))
    }

    fn read(&mut self, session: &Session) -> Result<NowPlaying, Error> {
        let properties = session.TryGetMediaPropertiesAsync()?.join()?;
        let timeline = session.GetTimelineProperties()?;
        let playing = is_playing(session);
        let duration = ticks_to_ms(timeline.EndTime()?.Duration - timeline.StartTime()?.Duration);
        let mut song = NowPlaying {
            title: properties.Title()?.to_string(),
            artist: properties.Artist()?.to_string(),
            album: properties.AlbumTitle()?.to_string(),
            duration_ms: duration,
            position_ms: position(
                timeline.Position()?.Duration - timeline.StartTime()?.Duration,
                timeline.LastUpdatedTime()?.UniversalTime,
                now_ticks(),
                playing,
                duration,
            ),
            is_playing: playing,
            source_id: session.SourceAppUserModelId()?.to_string(),
            art: None,
            lyrics: None,
        };
        let known = self.last.as_ref().filter(|last| last.same_track(&song));
        if known.is_none() {
            self.art_reads = 0;
        }
        let old_art = known.and_then(|last| last.art.clone());
        song.art = if self.art_reads < ART_READS {
            self.art_reads += 1;
            match (read_art(&properties), old_art) {
                (Some(new), Some(old)) if *new == *old => Some(old),
                (new, old) => new.or(old),
            }
        } else {
            old_art
        };
        Ok(song)
    }
}

impl MediaSource for Smtc {
    fn now_playing(&mut self) -> Result<Option<NowPlaying>, Error> {
        let song = match self.best_session()? {
            Some(session) => Some(self.read(&session)?),
            None => None,
        };
        self.last = song.clone();
        Ok(song)
    }

    fn control(&mut self, command: Command) -> Result<(), Error> {
        let Some(session) = self.best_session()? else {
            return Ok(());
        };
        let done = match command {
            Command::PlayPause => session.TryTogglePlayPauseAsync()?.join()?,
            Command::Next => session.TrySkipNextAsync()?.join()?,
            Command::Previous => session.TrySkipPreviousAsync()?.join()?,
            Command::Seek(ms) => {
                let start = session.GetTimelineProperties()?.StartTime()?.Duration;
                session
                    .TryChangePlaybackPositionAsync(start + ms as i64 * TICKS_PER_MS)?
                    .join()?
            }
        };
        if done {
            Ok(())
        } else {
            Err(Error::Player("the app did not accept the button".into()))
        }
    }

    fn prefer(&mut self, apps: &[&'static str]) {
        self.apps = apps.to_vec();
    }
}

/// Playing beats paused. After that, known music apps beat other apps.
fn score(app_id: &str, playing: bool) -> u8 {
    let id = app_id.to_lowercase();
    let music = ["spotify", "applemusic"].iter().any(|app| id.contains(app));
    u8::from(playing) * 2 + u8::from(music)
}

fn is_playing(session: &Session) -> bool {
    session
        .GetPlaybackInfo()
        .and_then(|info| info.PlaybackStatus())
        .is_ok_and(|status| status == Status::Playing)
}

fn read_art(properties: &Properties) -> Option<Arc<[u8]>> {
    let stream = properties
        .Thumbnail()
        .ok()?
        .OpenReadAsync()
        .ok()?
        .join()
        .ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > MAX_ART_BYTES {
        return None;
    }
    let reader = DataReader::CreateDataReader(&stream).ok()?;
    let loaded = reader.LoadAsync(size as u32).ok()?.join().ok()?;
    let mut bytes = vec![0; loaded as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    (!bytes.is_empty()).then(|| bytes.into())
}

fn ticks_to_ms(ticks: i64) -> u64 {
    (ticks / TICKS_PER_MS).max(0) as u64
}

fn now_ticks() -> i64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    UNIX_EPOCH_TICKS + (since.as_nanos() / 100) as i64
}

/// Apps report the position only now and then, so add the time since the report.
fn position(reported: i64, updated: i64, now: i64, playing: bool, duration_ms: u64) -> u64 {
    // Apps that never report a time leave it at zero.
    let passed = if playing && updated > UNIX_EPOCH_TICKS {
        (now - updated).max(0)
    } else {
        0
    };
    let position = ticks_to_ms(reported + passed);
    if duration_ms > 0 {
        position.min(duration_ms)
    } else {
        position
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_moves_only_while_playing() {
        let t = UNIX_EPOCH_TICKS + 1_000;
        let later = t + 2_000 * TICKS_PER_MS;
        let at = 10_000 * TICKS_PER_MS;
        assert_eq!(position(at, t, later, true, 60_000), 12_000);
        assert_eq!(position(at, t, later, false, 60_000), 10_000);
        assert_eq!(position(at, t, later, true, 11_000), 11_000);
        assert_eq!(position(at, 0, later, true, 0), 10_000);
        assert_eq!(position(at, later, t, true, 0), 10_000);
    }

    #[test]
    fn playing_music_app_wins() {
        assert!(score("chrome", true) > score("Spotify.exe", false));
        assert!(score("SpotifyAB.SpotifyMusic_x!Spotify", true) > score("chrome", true));
        assert!(score("AppleInc.AppleMusicWin_x!App", false) > score("chrome", false));
    }
}
