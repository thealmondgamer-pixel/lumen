//! Player skins and lyric styles: JSON files that pick a layout or effect, plus some colors.
//! Built-in ones come with the app. More can go in the `skins` and `lyric-styles` folders
//! next to the settings file.

use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs};
use tauri::{AppHandle, Manager};

const BUILT_IN: [&str; 5] = [
    include_str!("../../../skins/stage.json"),
    include_str!("../../../skins/card.json"),
    include_str!("../../../skins/bar.json"),
    include_str!("../../../skins/dial.json"),
    include_str!("../../../skins/tile.json"),
];
const VARIABLES: [&str; 4] = ["--panel", "--text", "--accent", "--radius"];
const STYLES: [&str; 7] = [
    include_str!("../../../lyric-styles/poster.json"),
    include_str!("../../../lyric-styles/fade-up.json"),
    include_str!("../../../lyric-styles/karaoke.json"),
    include_str!("../../../lyric-styles/word-pop.json"),
    include_str!("../../../lyric-styles/blur-in.json"),
    include_str!("../../../lyric-styles/typewriter.json"),
    include_str!("../../../lyric-styles/wave.json"),
];
const STYLE_VARIABLES: [&str; 4] = ["--text", "--dim", "--accent", "--size"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Effect {
    FadeUp,
    Karaoke,
    WordPop,
    BlurIn,
    Typewriter,
    Wave,
    /// Big chunky words, one or two to a row, that pop in one at a time.
    Poster,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LyricStyle {
    pub id: String,
    pub name: BTreeMap<String, String>,
    pub effect: Effect,
    /// Length of the effect in milliseconds, 0 to 3000.
    #[serde(default)]
    pub duration: u32,
    #[serde(default)]
    pub vars: BTreeMap<String, String>,
}

fn plain_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn check_style(style: LyricStyle) -> Option<LyricStyle> {
    let vars_ok = style
        .vars
        .iter()
        .all(|(key, value)| STYLE_VARIABLES.contains(&key.as_str()) && safe_value(value));
    (plain_id(&style.id) && style.duration <= 3_000 && vars_ok && style.name.contains_key("en"))
        .then_some(style)
}

pub fn parse_style(json: &str) -> Option<LyricStyle> {
    serde_json::from_str(json).ok().and_then(check_style)
}

/// Reads the user's JSON files from a folder next to the settings file.
fn user_files(app: &AppHandle, folder: &str) -> Vec<(std::path::PathBuf, String)> {
    let Ok(dir) = app.path().app_config_dir().map(|dir| dir.join(folder)) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter(|e| e.metadata().is_ok_and(|m| m.len() < 64 * 1024))
        .filter_map(|e| Some((e.path(), fs::read_to_string(e.path()).ok()?)))
        .collect()
}

#[tauri::command]
pub fn get_lyric_styles(app: AppHandle) -> Vec<LyricStyle> {
    let mut styles: Vec<LyricStyle> = STYLES.iter().filter_map(|json| parse_style(json)).collect();
    for (path, json) in user_files(&app, "lyric-styles") {
        match parse_style(&json) {
            Some(style) => {
                styles.retain(|s| s.id != style.id);
                styles.push(style);
            }
            None => eprintln!("skipped lyric style {}: not valid", path.display()),
        }
    }
    styles
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    Bar,
    Card,
    Dial,
    Tile,
    /// A big see-through scene: clock, recent songs, cover flow and a player bar.
    Stage,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Skin {
    pub id: String,
    /// By language code. English is used when a language is missing.
    pub name: BTreeMap<String, String>,
    pub layout: Layout,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub vars: BTreeMap<String, String>,
}

/// Only plain colors and sizes, so a skin file cannot load anything or break the page.
fn safe_value(value: &str) -> bool {
    value.len() <= 64
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " #%.,()-".contains(c))
        && !value.to_ascii_lowercase().contains("url")
}

fn check(skin: Skin) -> Option<Skin> {
    let id_ok = plain_id(&skin.id);
    let size_ok = (60..=1600).contains(&skin.width) && (60..=1000).contains(&skin.height);
    let vars_ok = skin
        .vars
        .iter()
        .all(|(key, value)| VARIABLES.contains(&key.as_str()) && safe_value(value));
    (id_ok && size_ok && vars_ok && skin.name.contains_key("en")).then_some(skin)
}

pub fn parse(json: &str) -> Option<Skin> {
    serde_json::from_str(json).ok().and_then(check)
}

#[tauri::command]
pub fn get_skins(app: AppHandle) -> Vec<Skin> {
    let mut skins: Vec<Skin> = BUILT_IN.iter().filter_map(|json| parse(json)).collect();
    for (path, json) in user_files(&app, "skins") {
        match parse(&json) {
            // A user skin with a built-in id replaces the built-in one.
            Some(skin) => {
                skins.retain(|s| s.id != skin.id);
                skins.push(skin);
            }
            None => eprintln!("skipped skin {}: not valid", path.display()),
        }
    }
    skins
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_skins_are_valid_and_cover_every_layout() {
        let skins: Vec<_> = BUILT_IN.iter().filter_map(|json| parse(json)).collect();
        assert_eq!(skins.len(), BUILT_IN.len());
        for layout in [
            Layout::Bar,
            Layout::Card,
            Layout::Dial,
            Layout::Tile,
            Layout::Stage,
        ] {
            assert!(skins.iter().any(|s| s.layout == layout));
        }
    }

    #[test]
    fn built_in_lyric_styles_cover_every_effect() {
        let styles: Vec<_> = STYLES.iter().filter_map(|json| parse_style(json)).collect();
        assert_eq!(styles.len(), STYLES.len());
        for effect in [
            Effect::FadeUp,
            Effect::Karaoke,
            Effect::WordPop,
            Effect::BlurIn,
            Effect::Typewriter,
            Effect::Wave,
            Effect::Poster,
        ] {
            assert!(styles.iter().any(|s| s.effect == effect));
        }
        assert!(parse_style(r#"{"id":"x","name":{"en":"x"},"effect":"spin"}"#).is_none());
    }

    #[test]
    fn unsafe_skins_are_refused() {
        let skin = |vars: &str, id: &str| {
            format!(
                r#"{{"id":"{id}","name":{{"en":"x"}},"layout":"card","width":200,"height":200,"vars":{vars}}}"#
            )
        };
        assert!(parse(&skin(r##"{"--text":"#fff"}"##, "ok")).is_some());
        assert!(parse(&skin(r#"{"--text":"url(http://x)"}"#, "a")).is_none());
        assert!(parse(&skin(r#"{"--text":"red; background: blue"}"#, "a")).is_none());
        assert!(parse(&skin(r#"{"color":"red"}"#, "a")).is_none());
        assert!(parse(&skin("{}", "../x")).is_none());
    }
}
