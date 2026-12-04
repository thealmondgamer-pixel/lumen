//! Player skins: JSON files that pick a layout, a size and some colors.
//! Built-in skins come with the app. More can go in the `skins` folder next to the settings file.

use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs};
use tauri::{AppHandle, Manager};

const BUILT_IN: [&str; 4] = [
    include_str!("../../../skins/card.json"),
    include_str!("../../../skins/bar.json"),
    include_str!("../../../skins/dial.json"),
    include_str!("../../../skins/tile.json"),
];
const VARIABLES: [&str; 4] = ["--panel", "--text", "--accent", "--radius"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    Bar,
    Card,
    Dial,
    Tile,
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
    let id_ok = !skin.id.is_empty()
        && skin.id.len() <= 64
        && skin
            .id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-');
    let size_ok = (60..=800).contains(&skin.width) && (60..=800).contains(&skin.height);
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
    let folder = app.path().app_config_dir().map(|dir| dir.join("skins"));
    if let Ok(entries) = folder.and_then(|dir| Ok(fs::read_dir(dir)?)) {
        for entry in entries.flatten() {
            let path = entry.path();
            let is_json = path.extension().is_some_and(|e| e == "json");
            let small = entry.metadata().is_ok_and(|m| m.len() < 64 * 1024);
            if let (true, true, Ok(json)) = (is_json, small, fs::read_to_string(&path)) {
                match parse(&json) {
                    // A user skin with a built-in id replaces the built-in one.
                    Some(skin) => {
                        skins.retain(|s| s.id != skin.id);
                        skins.push(skin);
                    }
                    None => eprintln!("skipped skin {}: not valid", path.display()),
                }
            }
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
        for layout in [Layout::Bar, Layout::Card, Layout::Dial, Layout::Tile] {
            assert!(skins.iter().any(|s| s.layout == layout));
        }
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
