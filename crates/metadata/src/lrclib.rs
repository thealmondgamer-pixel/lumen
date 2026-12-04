//! LRCLIB (lrclib.net): free, open, community-made synced lyrics.

use crate::{Error, Polite, agent, lrc};
use serde::Deserialize;
use std::time::Duration;

const BASE: &str = "https://lrclib.net/api";
static POLITE: Polite = Polite::new(Duration::from_secs(1));

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    #[serde(default)]
    synced_lyrics: Option<String>,
    #[serde(default)]
    plain_lyrics: Option<String>,
    #[serde(default)]
    instrumental: bool,
}

fn to_lyrics(record: Record) -> Option<lrc::Lyrics> {
    if record.instrumental {
        return Some(lrc::Lyrics::default());
    }
    let synced = record
        .synced_lyrics
        .filter(|t| !t.trim().is_empty())
        .map(|t| lrc::parse(&t));
    synced
        .filter(|l| !l.lines.is_empty())
        .or_else(|| record.plain_lyrics.map(|t| lrc::plain(&t)))
}

/// `Ok(None)` when LRCLIB has no lyrics for the song.
pub fn find(
    artist: &str,
    title: &str,
    album: &str,
    duration_ms: u64,
) -> Result<Option<lrc::Lyrics>, Error> {
    let agent = agent();
    POLITE.wait();
    let mut request = agent
        .get(format!("{BASE}/get"))
        .query("artist_name", artist)
        .query("track_name", title);
    if !album.is_empty() {
        request = request.query("album_name", album);
    }
    if duration_ms > 0 {
        request = request.query("duration", (duration_ms / 1000).to_string());
    }
    let mut response = request.call()?;
    if response.status() == 200 {
        let record: Record = response.body_mut().read_json()?;
        if let Some(lyrics) = to_lyrics(record) {
            return Ok(Some(lyrics));
        }
    } else if response.status() != 404 {
        return Err(Error::Http(format!(
            "LRCLIB answered {}",
            response.status()
        )));
    }
    // The exact lookup needs matching album and length. A search is looser.
    POLITE.wait();
    let mut response = agent
        .get(format!("{BASE}/search"))
        .query("artist_name", artist)
        .query("track_name", title)
        .call()?;
    if response.status() != 200 {
        return Err(Error::Http(format!(
            "LRCLIB answered {}",
            response.status()
        )));
    }
    let records: Vec<Record> = response.body_mut().read_json()?;
    let best = records
        .iter()
        .position(|r| {
            r.synced_lyrics
                .as_ref()
                .is_some_and(|t| !t.trim().is_empty())
        })
        .unwrap_or(0);
    Ok(records.into_iter().nth(best).and_then(to_lyrics))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_synced_lyrics() {
        let record: Record = serde_json::from_str(
            r#"{"syncedLyrics":"[00:01.00]a","plainLyrics":"a","instrumental":false}"#,
        )
        .unwrap();
        assert!(to_lyrics(record).unwrap().synced);
        let plain: Record =
            serde_json::from_str(r#"{"syncedLyrics":null,"plainLyrics":"a\nb"}"#).unwrap();
        assert_eq!(to_lyrics(plain).unwrap().lines.len(), 2);
        let none: Record = serde_json::from_str("{}").unwrap();
        assert!(to_lyrics(none).is_none());
        let instrumental: Record = serde_json::from_str(r#"{"instrumental":true}"#).unwrap();
        assert!(to_lyrics(instrumental).unwrap().lines.is_empty());
    }

    /// Talks to lrclib.net. Run with `cargo test -p metadata -- --ignored`.
    #[test]
    #[ignore]
    fn finds_a_real_song() {
        let lyrics = find("Bad Bunny", "EoO", "", 205_000).unwrap().unwrap();
        assert!(lyrics.synced && lyrics.lines.len() > 10);
    }
}
