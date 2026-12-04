//! Settings file: versioned JSON in the OS app-data folder.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub version: u64,
    /// `None` follows the computer's language.
    #[serde(default)]
    pub language: Option<Language>,
    #[serde(default)]
    pub light: Light,
    /// By display name. A display that is not listed is `On`.
    #[serde(default)]
    pub displays: BTreeMap<String, DisplayMode>,
    /// `None` follows the computer's main display.
    #[serde(default)]
    pub main_display: Option<String>,
    #[serde(default)]
    pub source: Source,
    #[serde(default)]
    pub desk: Desk,
    /// Look up lyrics on lrclib.net. Sends the artist, title, album and length.
    #[serde(default = "yes")]
    pub lyrics_online: bool,
    /// The browser extension must send this to connect. Made on first start.
    #[serde(default)]
    pub browser_token: String,
    /// Folders of music files for the local player.
    #[serde(default)]
    pub local_folders: Vec<String>,
    /// Keys that work in any app. An empty key is off.
    #[serde(default)]
    pub shortcuts: Shortcuts,
    /// Off until the user turns it on.
    #[serde(default)]
    pub launch_at_login: bool,
    #[serde(default)]
    pub power: Power,
    /// The app version whose welcome or "What's new" the user closed. Empty on first run.
    #[serde(default)]
    pub seen_version: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Power {
    /// Draws the light at 30 frames a second with calm motion.
    pub optimized: bool,
    /// Uses the optimized drawing while on battery.
    pub calm_on_battery: bool,
    /// Hides the light and the desk while a full-screen app or game is in front.
    pub step_aside: bool,
    /// Shows frame rate, CPU, memory, source and beat on the light.
    pub debug: bool,
}

impl Default for Power {
    fn default() -> Self {
        Self {
            optimized: false,
            calm_on_battery: true,
            step_aside: true,
            debug: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Shortcuts {
    pub play_pause: String,
    pub next: String,
    pub previous: String,
    pub clear_desk: String,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            play_pause: "Ctrl+Alt+P".into(),
            next: "Ctrl+Alt+Right".into(),
            previous: "Ctrl+Alt+Left".into(),
            clear_desk: "Ctrl+Alt+D".into(),
        }
    }
}

fn yes() -> bool {
    true
}

/// Which music Lumen follows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    /// Whatever plays.
    #[default]
    Auto,
    Spotify,
    AppleMusic,
    Browser,
    Local,
}

impl Source {
    /// Words found in the media app ids of this source.
    pub fn apps(self) -> &'static [&'static str] {
        match self {
            Self::Auto => &[],
            Self::Spotify => &["spotify"],
            Self::AppleMusic => &["applemusic", "music"],
            Self::Browser => &[
                "chrome",
                "msedge",
                "firefox",
                "308046b0af4a39cb",
                "brave",
                "opera",
                "browser",
            ],
            Self::Local => &["lumen-local"],
        }
    }
}

/// Where a window was, so it opens there again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub display: String,
    /// Physical pixels from the display's top-left corner.
    pub x: i32,
    pub y: i32,
}

/// The things on the desktop: player, lyrics and stickers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Desk {
    pub player: bool,
    pub skin: String,
    /// Hides everything on the desk but keeps the light.
    pub clear: bool,
    pub player_place: Option<Place>,
    pub lyrics: bool,
    pub lyric_style: String,
    /// The moving wallpaper behind the desktop icons. Off until the user turns it on.
    pub wallpaper: bool,
    /// Where to look for music videos. `None` means Videos/Lumen.
    pub video_folder: Option<String>,
    /// Find the artist's other album covers on MusicBrainz. Sends the artist name.
    pub covers_online: bool,
    /// The user's own YouTube Data API key. Empty means no YouTube videos.
    /// When set, the artist and song title go to YouTube to find the music video.
    pub youtube_key: String,
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            player: true,
            skin: "stage".into(),
            clear: false,
            player_place: None,
            lyrics: true,
            lyric_style: "fade-up".into(),
            wallpaper: false,
            video_folder: None,
            covers_online: true,
            youtube_key: String::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DisplayMode {
    #[default]
    On,
    Calm,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    Album,
    Fixed,
    Gradient,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Light {
    pub enabled: bool,
    /// Pixels at 100% display scale. The same goes for glow and corner.
    pub thickness: f32,
    pub glow: f32,
    pub brightness: f32,
    pub saturation: f32,
    pub motion: f32,
    pub flow: f32,
    pub corner: f32,
    pub color_mode: ColorMode,
    pub fixed: [u8; 3],
    pub gradient: Vec<[u8; 3]>,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            enabled: true,
            thickness: 12.0,
            glow: 60.0,
            brightness: 0.9,
            saturation: 1.2,
            motion: 1.0,
            flow: 1.0,
            corner: 12.0,
            color_mode: ColorMode::Album,
            fixed: [242, 180, 90],
            gradient: vec![[242, 180, 90], [226, 102, 79], [47, 163, 154]],
        }
    }
}

impl Light {
    fn cleaned(mut self) -> Self {
        let base = Self::default();
        for (value, low, high, normal) in [
            (&mut self.thickness, 0.0, 60.0, base.thickness),
            (&mut self.glow, 0.0, 300.0, base.glow),
            (&mut self.brightness, 0.0, 1.5, base.brightness),
            (&mut self.saturation, 0.0, 2.0, base.saturation),
            (&mut self.motion, 0.0, 2.0, base.motion),
            (&mut self.flow, 0.0, 4.0, base.flow),
            (&mut self.corner, 0.0, 120.0, base.corner),
        ] {
            *value = if value.is_finite() {
                value.clamp(low, high)
            } else {
                normal
            };
        }
        self.gradient.truncate(5);
        if self.gradient.is_empty() {
            self.gradient = base.gradient;
        }
        self
    }
}

impl Config {
    /// Keeps every value inside its allowed range.
    pub fn cleaned(self) -> Self {
        let mut desk = self.desk;
        // Skin and style names become file names, so keep them plain.
        let plain = |id: &str| {
            !id.is_empty()
                && id.len() <= 64
                && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        };
        // A real key is about 40 plain characters.
        desk.youtube_key = desk.youtube_key.trim().chars().take(100).collect();
        if !plain(&desk.skin) {
            desk.skin = Desk::default().skin;
        }
        if !plain(&desk.lyric_style) {
            desk.lyric_style = Desk::default().lyric_style;
        }
        let mut local_folders = self.local_folders;
        let mut seen = std::collections::BTreeSet::new();
        local_folders.retain(|f| !f.trim().is_empty() && seen.insert(f.clone()));
        local_folders.truncate(50);
        Self {
            version: VERSION,
            local_folders,
            light: self.light.cleaned(),
            desk,
            ..self
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: VERSION,
            language: None,
            light: Light::default(),
            displays: BTreeMap::new(),
            main_display: None,
            source: Source::Auto,
            desk: Desk::default(),
            lyrics_online: true,
            browser_token: String::new(),
            local_folders: Vec::new(),
            shortcuts: Shortcuts::default(),
            launch_at_login: false,
            power: Power::default(),
            seen_version: String::new(),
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
    Ok(serde_json::from_value::<Config>(value)?.cleaned())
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
    fn values_out_of_range_are_fixed() {
        let (_folder, path) =
            file(r#"{"version":1,"light":{"glow":99999,"brightness":-5,"gradient":[]}}"#);
        let light = Store::open(path).unwrap().config.light;
        assert_eq!((light.glow, light.brightness), (300.0, 0.0));
        assert_eq!(light.gradient, Light::default().gradient);
        assert_eq!(light.thickness, Light::default().thickness);
    }

    #[test]
    fn odd_skin_names_are_replaced() {
        let (_folder, path) = file(r#"{"version":1,"desk":{"skin":"../../evil"}}"#);
        assert_eq!(Store::open(path).unwrap().config.desk.skin, "stage");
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
