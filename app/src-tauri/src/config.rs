//! Settings file: versioned JSON in the OS app-data folder.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub const VERSION: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Es,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub version: u64,
    /// `None` follows the computer's language.
    #[serde(default)]
    pub language: Option<Language>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: VERSION,
            language: None,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not read or write the settings file: {0}")]
    Io(#[from] io::Error),
    #[error("settings file is not valid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("settings file comes from a newer Lumen (version {0})")]
    TooNew(u64),
}

fn parse(text: &str) -> Result<Config, Error> {
    let mut value: Value = serde_json::from_str(text)?;
    // A file without a version counts as version 0. Each new version adds one step here.
    let version = value.get("version").and_then(Value::as_u64).unwrap_or(0);
    if version > VERSION {
        return Err(Error::TooNew(version));
    }
    if version < 1
        && let Some(object) = value.as_object_mut()
    {
        object.insert("version".into(), json!(1));
    }
    Ok(serde_json::from_value(value)?)
}

pub struct Store {
    path: PathBuf,
    pub config: Config,
}

impl Store {
    /// An unusable file is moved to a backup, so the user's old settings are never overwritten.
    pub fn open(path: PathBuf) -> Result<Self, Error> {
        let config = match fs::read_to_string(&path) {
            Ok(text) => parse(&text).or_else(|error| {
                let backup = free_backup_path(&path);
                fs::rename(&path, &backup)?;
                eprintln!("{error}. Moved it to {}", backup.display());
                Ok::<_, Error>(Config::default())
            })?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Config::default(),
            Err(error) => return Err(error.into()),
        };
        Ok(Self { path, config })
    }

    pub fn save(&mut self, config: Config) -> Result<(), Error> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        // Write then rename, so a crash cannot leave half a file.
        let temporary = self.path.with_extension("json.tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(&config)?)?;
        fs::rename(&temporary, &self.path)?;
        self.config = config;
        Ok(())
    }
}

fn free_backup_path(path: &Path) -> PathBuf {
    (1..)
        .map(|n| path.with_extension(format!("json.bak{n}")))
        .find(|candidate| !candidate.exists())
        .expect("some backup number is free")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(text: &str) -> (tempfile::TempDir, PathBuf) {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("config.json");
        fs::write(&path, text).unwrap();
        (folder, path)
    }

    #[test]
    fn missing_file_gives_defaults_and_save_round_trips() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("new").join("config.json");
        let mut store = Store::open(path.clone()).unwrap();
        assert_eq!(store.config, Config::default());
        let changed = Config {
            language: Some(Language::Es),
            ..Config::default()
        };
        store.save(changed.clone()).unwrap();
        store.save(changed.clone()).unwrap();
        assert_eq!(Store::open(path).unwrap().config, changed);
    }

    #[test]
    fn old_file_is_migrated_and_keeps_its_values() {
        let (_folder, path) = file(r#"{"language":"es"}"#);
        let config = Store::open(path).unwrap().config;
        assert_eq!(config.version, VERSION);
        assert_eq!(config.language, Some(Language::Es));
    }

    #[test]
    fn broken_or_newer_files_are_backed_up() {
        for text in ["{oops", "[]", r#"{"version":999}"#] {
            let (_folder, path) = file(text);
            fs::write(path.with_extension("json.bak1"), "older backup").unwrap();
            assert_eq!(Store::open(path.clone()).unwrap().config, Config::default());
            assert_eq!(
                fs::read_to_string(path.with_extension("json.bak2")).unwrap(),
                text
            );
        }
    }
}
