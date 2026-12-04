//! Text for native parts (tray and window title). The UI reads the same JSON files.

use crate::config::Language;
use std::{collections::HashMap, sync::LazyLock};

type Texts = HashMap<String, String>;

fn load(json: &str) -> Texts {
    serde_json::from_str(json).expect("bundled locale files are checked by tests")
}

static EN: LazyLock<Texts> = LazyLock::new(|| load(include_str!("../../../locales/en.json")));
static ES: LazyLock<Texts> = LazyLock::new(|| load(include_str!("../../../locales/es.json")));

pub fn t(language: Language, key: &str) -> &str {
    let texts = match language {
        Language::En => &*EN,
        Language::Es => &*ES,
    };
    texts.get(key).map_or(key, String::as_str)
}

fn from_tag(tag: &str) -> Language {
    match tag.split(['-', '_']).next() {
        Some(part) if part.eq_ignore_ascii_case("es") => Language::Es,
        _ => Language::En,
    }
}

pub fn resolve(chosen: Option<Language>) -> Language {
    chosen.unwrap_or_else(|| from_tag(&sys_locale::get_locale().unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_language_from_os_tag() {
        for (tag, expected) in [
            ("es-MX", Language::Es),
            ("ES_es", Language::Es),
            ("en-US", Language::En),
            ("est", Language::En),
            ("", Language::En),
        ] {
            assert_eq!(from_tag(tag), expected, "{tag}");
        }
    }

    #[test]
    fn native_keys_exist_in_both_languages() {
        for key in ["tray.settings", "tray.quit", "settings.title"] {
            assert_ne!(t(Language::En, key), key);
            assert_ne!(t(Language::Es, key), key);
        }
    }

    #[test]
    fn chosen_language_wins() {
        assert_eq!(resolve(Some(Language::Es)), Language::Es);
    }
}
