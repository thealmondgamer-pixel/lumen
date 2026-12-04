//! MusicBrainz finds an artist's albums. The Cover Art Archive holds their covers.
//! MusicBrainz asks for at most one request a second and a real User-Agent.

use crate::{Error, Polite, agent};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const BASE: &str = "https://musicbrainz.org/ws/2";
static POLITE: Polite = Polite::new(Duration::from_millis(1_100));
const MAX: usize = 16;

#[derive(Deserialize)]
struct Search {
    #[serde(rename = "release-groups", default)]
    groups: Vec<Group>,
}

#[derive(Deserialize)]
struct Group {
    id: String,
    #[serde(default)]
    title: String,
    #[serde(rename = "artist-credit", default)]
    credit: Vec<Credit>,
}

#[derive(Deserialize)]
struct Credit {
    #[serde(default)]
    name: String,
}

/// Lucene treats these as syntax, so they are escaped in the query.
fn escape(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            let special = r#"+-&|!(){}[]^"~*?:\/"#.contains(c);
            special.then_some('\\').into_iter().chain([c])
        })
        .collect()
}

/// One of the artist's albums: its name and the web address of its cover.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Album {
    pub title: String,
    /// Some albums have no cover, so this may fail to load.
    pub cover: String,
}

/// The artist's albums, with covers.
pub fn albums(artist: &str) -> Result<Vec<Album>, Error> {
    let artist = artist.trim();
    if artist.is_empty() {
        return Ok(Vec::new());
    }
    POLITE.wait();
    let mut response = agent()
        .get(format!("{BASE}/release-group"))
        .query(
            "query",
            format!("artist:\"{}\" AND primarytype:album", escape(artist)),
        )
        .query("fmt", "json")
        .query("limit", "25")
        .call()?;
    if response.status() != 200 {
        return Err(Error::Http(format!(
            "MusicBrainz said {}",
            response.status()
        )));
    }
    let search: Search = response.body_mut().read_json()?;
    Ok(covers(search, artist))
}

fn covers(search: Search, artist: &str) -> Vec<Album> {
    search
        .groups
        .into_iter()
        // The search is loose, so keep only albums credited to this artist.
        .filter(|g| g.credit.iter().any(|c| c.name.eq_ignore_ascii_case(artist)))
        .take(MAX)
        .map(|g| Album {
            cover: format!(
                "https://coverartarchive.org/release-group/{}/front-250",
                g.id
            ),
            title: g.title,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_artists_own_albums() {
        let search: Search = serde_json::from_str(
            r#"{"release-groups":[
                {"id":"a1","title":"Discovery","artist-credit":[{"name":"Daft Punk"}]},
                {"id":"b2","artist-credit":[{"name":"Someone Else"}]}]}"#,
        )
        .unwrap();
        assert_eq!(
            covers(search, "daft punk"),
            [Album {
                title: "Discovery".into(),
                cover: "https://coverartarchive.org/release-group/a1/front-250".into()
            }]
        );
        assert_eq!(escape("AC/DC"), r"AC\/DC");
    }

    #[test]
    #[ignore = "uses the network"]
    fn finds_real_covers() {
        assert!(!albums("Daft Punk").unwrap().is_empty());
    }
}
