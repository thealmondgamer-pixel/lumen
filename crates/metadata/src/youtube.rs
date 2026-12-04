//! Finds a song's music video with the official YouTube Data API.
//! It needs the user's own API key. Each search costs 100 of the key's 10,000 free daily units.

use crate::{Error, Polite, agent};
use serde::Deserialize;
use std::time::Duration;

const SEARCH: &str = "https://www.googleapis.com/youtube/v3/search";
static POLITE: Polite = Polite::new(Duration::from_millis(500));

#[derive(Deserialize)]
struct Search {
    #[serde(default)]
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    id: Id,
}

#[derive(Deserialize)]
struct Id {
    #[serde(rename = "videoId", default)]
    video: String,
}

/// YouTube video ids are short and plain. Anything else is refused, so it is safe in a web address.
fn plain_id(id: &str) -> bool {
    (6..=20).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn first_video(search: Search) -> Option<String> {
    search
        .items
        .into_iter()
        .map(|item| item.id.video)
        .find(|id| plain_id(id))
}

/// The id of the song's music video, if YouTube has one that may be embedded.
pub fn music_video(key: &str, artist: &str, title: &str) -> Result<Option<String>, Error> {
    let (key, artist, title) = (key.trim(), artist.trim(), title.trim());
    if key.is_empty() || title.is_empty() {
        return Ok(None);
    }
    POLITE.wait();
    let mut response = agent()
        .get(SEARCH)
        .query("part", "id")
        .query("type", "video")
        .query("videoEmbeddable", "true")
        .query("maxResults", "1")
        .query("q", format!("{artist} {title} official music video"))
        .query("key", key)
        .call()?;
    if response.status() != 200 {
        return Err(Error::Http(format!("YouTube said {}", response.status())));
    }
    Ok(first_video(response.body_mut().read_json()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_first_safe_video_id() {
        let search: Search = serde_json::from_str(
            r#"{"items":[{"id":{"kind":"youtube#video","videoId":"bad id\"><"}},
                         {"id":{"kind":"youtube#video","videoId":"dQw4w9WgXcQ"}}]}"#,
        )
        .unwrap();
        assert_eq!(first_video(search).as_deref(), Some("dQw4w9WgXcQ"));
        assert_eq!(first_video(Search { items: vec![] }), None);
    }
}
