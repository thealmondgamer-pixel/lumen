//! macOS: asks Spotify and Music with AppleScript. It never opens a closed app.

use crate::{Command, Error, MediaSource, NowPlaying, allowed};
use std::{process, sync::Arc};

/// Separates fields. Song titles cannot contain it.
const SEPARATOR: char = '\u{1f}';

// Spotify reports its length in milliseconds, Music in seconds.
const SPOTIFY: &str = r#"
if application "Spotify" is running then
  tell application "Spotify"
    if player state is stopped then return ""
    set s to character id 31
    set t to current track
    return (player state is playing) & s & (name of t) & s & (artist of t) & s & (album of t) & s & ((duration of t) as integer) & s & (((player position) * 1000) as integer) & s & (artwork url of t) as text
  end tell
end if
return """#;
const MUSIC: &str = r#"
if application "Music" is running then
  tell application "Music"
    if player state is stopped then return ""
    set s to character id 31
    set t to current track
    return (player state is playing) & s & (name of t) & s & (artist of t) & s & (album of t) & s & (((duration of t) * 1000) as integer) & s & (((player position) * 1000) as integer) & s as text
  end tell
end if
return """#;
const MUSIC_ART: &str =
    r#"tell application "Music" to return raw data of artwork 1 of current track"#;

fn run(script: &str) -> Result<String, Error> {
    let output = process::Command::new("osascript")
        .args(["-e", script])
        .output()?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim_end().into())
    } else {
        Err(Error::Player(
            String::from_utf8_lossy(&output.stderr).trim().into(),
        ))
    }
}

/// Returns the song and the address of its cover.
fn parse(text: &str, source_id: &str) -> Option<(NowPlaying, String)> {
    let mut fields = text.split(SEPARATOR);
    let mut next = || fields.next();
    let is_playing = next()? == "true";
    let song = NowPlaying {
        is_playing,
        title: next()?.into(),
        artist: next()?.into(),
        album: next()?.into(),
        duration_ms: next()?.parse().unwrap_or(0),
        position_ms: next()?.parse().unwrap_or(0),
        source_id: source_id.into(),
        art: None,
        lyrics: None,
    };
    Some((song, next()?.into()))
}

/// AppleScript prints binary data as `«data tdtaFFD8...»`.
fn parse_data(text: &str) -> Option<Arc<[u8]>> {
    let hex = text
        .trim()
        .strip_prefix("«data ")?
        .strip_suffix('»')?
        .get(4..)?;
    let bytes: Option<Vec<u8>> = hex
        .as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
        .collect();
    bytes.filter(|b| !b.is_empty()).map(Into::into)
}

fn download(url: &str) -> Option<Arc<[u8]>> {
    if !url.starts_with("https://") {
        return None;
    }
    let output = process::Command::new("curl")
        .args([
            "-sSf",
            "--proto",
            "=https",
            "--max-time",
            "10",
            "--max-filesize",
            "16777216",
            "--",
            url,
        ])
        .output()
        .ok()?;
    (output.status.success() && !output.stdout.is_empty()).then(|| output.stdout.into())
}

#[derive(Default)]
pub struct Scripting {
    last: Option<NowPlaying>,
    apps: Vec<&'static str>,
}

/// The AppleScript for a button. `app` is "Spotify" or "Music".
fn command_script(app: &str, command: Command) -> String {
    let action = match command {
        Command::PlayPause => "playpause".to_string(),
        Command::Next => "next track".into(),
        Command::Previous => "previous track".into(),
        Command::Seek(ms) => format!("set player position to {}", ms as f64 / 1000.0),
    };
    format!("if application \"{app}\" is running then tell application \"{app}\" to {action}")
}

impl MediaSource for Scripting {
    fn now_playing(&mut self) -> Result<Option<NowPlaying>, Error> {
        let mut songs = Vec::new();
        let mut failure = None;
        for (id, script) in [("spotify", SPOTIFY), ("music", MUSIC)] {
            if !allowed(id, &self.apps) {
                continue;
            }
            match run(script) {
                Ok(text) => songs.extend(parse(&text, id)),
                Err(error) => failure = Some(error),
            }
        }
        songs.sort_by_key(|(song, _)| !song.is_playing);
        let Some((mut song, art_url)) = songs.into_iter().next() else {
            self.last = None;
            return failure.map_or(Ok(None), Err);
        };
        song.art = match &self.last {
            Some(last) if last.same_track(&song) => last.art.clone(),
            _ if song.source_id == "spotify" => download(&art_url),
            _ => run(MUSIC_ART).ok().and_then(|text| parse_data(&text)),
        };
        self.last = Some(song.clone());
        Ok(Some(song))
    }

    fn control(&mut self, command: Command) -> Result<(), Error> {
        let app = match self.last.as_ref().map(|s| s.source_id.as_str()) {
            Some("music") => "Music",
            Some(_) => "Spotify",
            None => return Ok(()),
        };
        run(&command_script(app, command)).map(|_| ())
    }

    fn prefer(&mut self, apps: &[&'static str]) {
        self.apps = apps.to_vec();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_script_output() {
        let text = [
            "true",
            "Día",
            "A, B",
            "Album",
            "200000",
            "1500",
            "https://x/y",
        ]
        .join("\u{1f}");
        let (song, url) = parse(&text, "spotify").unwrap();
        assert_eq!((song.title.as_str(), song.artist.as_str()), ("Día", "A, B"));
        assert_eq!((song.duration_ms, song.position_ms), (200_000, 1_500));
        assert!(song.is_playing);
        assert_eq!(url, "https://x/y");
        assert!(parse("", "spotify").is_none());
    }

    #[test]
    fn writes_button_scripts() {
        assert_eq!(
            command_script("Music", Command::Seek(1500)),
            r#"if application "Music" is running then tell application "Music" to set player position to 1.5"#
        );
        assert!(command_script("Spotify", Command::PlayPause).ends_with("to playpause"));
    }

    #[test]
    fn reads_cover_data() {
        assert_eq!(&*parse_data("«data tdtaFFD8»").unwrap(), &[0xff, 0xd8]);
        assert!(parse_data("«data tdtaXX»").is_none());
        assert!(parse_data("missing value").is_none());
    }
}
