//! Replays a song list from a JSON file, so the UI works without a music app.

use crate::{Command, Error, MediaSource, NowPlaying};
use serde::Deserialize;
use std::{fs, path::Path, time::Instant};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Track {
    #[serde(flatten)]
    song: NowPlaying,
    /// A pause after the song.
    #[serde(default)]
    pause_ms: u64,
}

/// One value of the energy timeline, 0 to 1.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Energy {
    pub at_ms: u64,
    pub energy: f32,
    #[serde(default)]
    pub beat: bool,
}

#[derive(Deserialize)]
struct Timeline {
    tracks: Vec<Track>,
    #[serde(default)]
    energy: Vec<Energy>,
}

pub struct Fake {
    timeline: Timeline,
    total_ms: u64,
    /// Time already played before `resumed`.
    played_ms: u64,
    /// `None` while paused.
    resumed: Option<Instant>,
}

impl Fake {
    pub fn open(path: &Path) -> Result<Self, Error> {
        Self::parse(&fs::read_to_string(path)?)
    }

    pub fn parse(json: &str) -> Result<Self, Error> {
        let timeline: Timeline = serde_json::from_str(json)?;
        let total_ms = timeline
            .tracks
            .iter()
            .map(|t| t.song.duration_ms + t.pause_ms)
            .sum();
        if total_ms == 0 {
            return Err(Error::Player("the fake timeline is empty".into()));
        }
        Ok(Self {
            timeline,
            total_ms,
            played_ms: 0,
            resumed: Some(Instant::now()),
        })
    }

    /// The recorded energy values. They repeat together with the songs.
    pub fn energy(&self) -> &[Energy] {
        &self.timeline.energy
    }

    fn elapsed(&self) -> u64 {
        self.played_ms + self.resumed.map_or(0, |at| at.elapsed().as_millis() as u64)
    }

    /// Start time and length of the track playing at this time.
    fn track_at(&self, elapsed_ms: u64) -> (u64, u64) {
        let lap = elapsed_ms - elapsed_ms % self.total_ms;
        let mut start = lap;
        for track in &self.timeline.tracks {
            let length = track.song.duration_ms + track.pause_ms;
            if elapsed_ms < start + length {
                return (start, length);
            }
            start += length;
        }
        (lap, self.total_ms)
    }

    fn jump(&mut self, to_ms: u64) {
        self.played_ms = to_ms;
        if self.resumed.is_some() {
            self.resumed = Some(Instant::now());
        }
    }

    pub fn at(&self, elapsed_ms: u64) -> NowPlaying {
        let mut time = elapsed_ms % self.total_ms;
        for track in &self.timeline.tracks {
            let length = track.song.duration_ms;
            if time < length + track.pause_ms {
                return NowPlaying {
                    position_ms: time.min(length),
                    is_playing: time < length,
                    source_id: "fake".into(),
                    ..track.song.clone()
                };
            }
            time -= length + track.pause_ms;
        }
        unreachable!("time is below the total length")
    }
}

impl MediaSource for Fake {
    fn now_playing(&mut self) -> Result<Option<NowPlaying>, Error> {
        let mut song = self.at(self.elapsed());
        song.is_playing &= self.resumed.is_some();
        Ok(Some(song))
    }

    fn control(&mut self, command: Command) -> Result<(), Error> {
        let now = self.elapsed();
        let (start, length) = self.track_at(now);
        match command {
            Command::PlayPause => match self.resumed.take() {
                Some(at) => self.played_ms += at.elapsed().as_millis() as u64,
                None => self.resumed = Some(Instant::now()),
            },
            Command::Next => self.jump(start + length),
            // Like most players: back to the start, or to the song before if near the start.
            Command::Previous if now - start > 3_000 => self.jump(start),
            Command::Previous => self.jump(self.track_at(start.saturating_sub(1)).0),
            Command::Seek(ms) => self.jump(start + ms.min(length.saturating_sub(1))),
        }
        Ok(())
    }

    fn prefer(&mut self, _: &[&'static str]) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replays_songs_pauses_and_repeats() {
        let fake = Fake::parse(include_str!("../fixtures/demo.json")).unwrap();
        assert_eq!(fake.at(1_000).title, "Paper Lanterns");
        assert_eq!(fake.at(1_000).position_ms, 1_000);
        assert!(fake.at(19_999).is_playing);
        assert!(!fake.at(20_500).is_playing);
        assert_eq!(fake.at(23_000).title, "Canción del Río");
        assert_eq!(fake.at(fake.total_ms), fake.at(0));
        assert!(fake.energy().iter().any(|e| e.beat));
    }

    #[test]
    fn buttons_work() {
        let mut fake = Fake::parse(include_str!("../fixtures/demo.json")).unwrap();
        fake.resumed = None;
        fake.played_ms = 5_000;
        assert!(!fake.now_playing().unwrap().unwrap().is_playing);
        fake.control(Command::Seek(12_000)).unwrap();
        assert_eq!(fake.elapsed(), 12_000);
        fake.control(Command::Next).unwrap();
        assert_eq!(fake.at(fake.elapsed()).title, "Canción del Río");
        assert_eq!(fake.at(fake.elapsed()).position_ms, 0);
        fake.control(Command::Previous).unwrap();
        assert_eq!(fake.at(fake.elapsed()).title, "Paper Lanterns");
        fake.control(Command::PlayPause).unwrap();
        assert!(fake.now_playing().unwrap().unwrap().is_playing);
    }

    #[test]
    fn empty_timeline_is_refused() {
        assert!(Fake::parse(r#"{"tracks":[]}"#).is_err());
    }
}
