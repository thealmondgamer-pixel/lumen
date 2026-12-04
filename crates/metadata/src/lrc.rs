//! Reads LRC lyrics: lines that start with `[mm:ss.xx]` times.

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub at_ms: u64,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lyrics {
    pub lines: Vec<Line>,
    /// False when the lines have no times. Then `at_ms` is 0 for every line.
    pub synced: bool,
}

/// `mm:ss`, `mm:ss.x`, `mm:ss.xx` or `mm:ss.xxx` as milliseconds.
fn time(text: &str) -> Option<u64> {
    let (minutes, rest) = text.split_once(':')?;
    let (seconds, fraction) = rest.split_once(['.', ':']).unwrap_or((rest, ""));
    let minutes: u64 = minutes.trim().parse().ok()?;
    let seconds: u64 = seconds.parse().ok()?;
    if seconds >= 60 || fraction.len() > 3 || !fraction.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let fraction_ms = format!("{fraction:0<3}").parse::<u64>().ok()?;
    Some(minutes * 60_000 + seconds * 1_000 + fraction_ms)
}

/// Removes word times like `<00:12.34>` from enhanced LRC.
fn strip_word_times(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        match rest[start..].find('>') {
            Some(end) if time(&rest[start + 1..start + end]).is_some() => {
                out.push_str(&rest[..start]);
                rest = &rest[start + end + 1..];
            }
            _ => {
                out.push_str(&rest[..=start]);
                rest = &rest[start + 1..];
            }
        }
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn parse(text: &str) -> Lyrics {
    let mut lines = Vec::new();
    let mut offset: i64 = 0;
    for raw in text.lines() {
        let mut rest = raw.trim();
        let mut times = Vec::new();
        while let Some(tag) = rest.strip_prefix('[') {
            let Some(end) = tag.find(']') else { break };
            let inside = &tag[..end];
            if let Some(value) = inside.strip_prefix("offset:") {
                offset = value.trim().parse().unwrap_or(0);
            } else if let Some(at) = time(inside) {
                times.push(at);
            }
            rest = &tag[end + 1..];
        }
        let words = strip_word_times(rest);
        for at in times {
            lines.push(Line {
                // A positive offset makes lyrics come sooner.
                at_ms: (at as i64 - offset).max(0) as u64,
                text: words.clone(),
            });
        }
    }
    if lines.is_empty() {
        return plain(text);
    }
    lines.sort_by_key(|l| l.at_ms);
    Lyrics {
        lines,
        synced: true,
    }
}

/// Lyrics without times.
pub fn plain(text: &str) -> Lyrics {
    Lyrics {
        lines: text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('['))
            .map(|l| Line {
                at_ms: 0,
                text: l.into(),
            })
            .collect(),
        synced: false,
    }
}

/// The index of the line playing at `ms`, if any.
pub fn current(lines: &[Line], ms: u64) -> Option<usize> {
    lines.partition_point(|l| l.at_ms <= ms).checked_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_times_tags_and_repeats() {
        let lyrics = parse(
            "[ar:Someone]\n[ti:Song]\n[00:01.50]first\n[00:10.00][01:02.3]chorus\n\n[00:05]  middle  \n[bad]x",
        );
        assert!(lyrics.synced);
        let got: Vec<_> = lyrics
            .lines
            .iter()
            .map(|l| (l.at_ms, l.text.as_str()))
            .collect();
        assert_eq!(
            got,
            [
                (1_500, "first"),
                (5_000, "middle"),
                (10_000, "chorus"),
                (62_300, "chorus")
            ]
        );
    }

    #[test]
    fn applies_offset_and_strips_word_times() {
        let lyrics = parse("[offset:+500]\n[00:02.000]<00:02.00>hello <00:02.50>world <3\n");
        assert_eq!(lyrics.lines[0].at_ms, 1_500);
        assert_eq!(lyrics.lines[0].text, "hello world <3");
    }

    #[test]
    fn untimed_text_becomes_plain_lyrics() {
        let lyrics = parse("one\n\ntwo\n");
        assert!(!lyrics.synced);
        assert_eq!(lyrics.lines.len(), 2);
    }

    #[test]
    fn finds_the_current_line() {
        let lines = parse("[00:01]a\n[00:03]b\n[00:05]c").lines;
        assert_eq!(current(&lines, 500), None);
        assert_eq!(current(&lines, 1_000), Some(0));
        assert_eq!(current(&lines, 4_999), Some(1));
        assert_eq!(current(&lines, 99_000), Some(2));
    }

    #[test]
    fn rejects_bad_times() {
        assert_eq!(time("01:75"), None);
        assert_eq!(time("aa:01"), None);
        assert_eq!(time("00:01.1234"), None);
        assert_eq!(time("02:03.4"), Some(123_400));
    }
}
