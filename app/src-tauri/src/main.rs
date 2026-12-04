#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod config;
mod desk;
mod i18n;
mod local;
mod lyrics;
mod overlay;
mod player;
mod power;
mod shortcuts;
mod skins;
mod tray;
mod wallpaper;

use config::{Config, Language, Store};
use serde::Serialize;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::{AppHandle, Emitter, Manager, RunEvent};

struct AppState(Mutex<Store>);

impl AppState {
    fn store(&self) -> MutexGuard<'_, Store> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsState {
    config: Config,
    resolved_language: Language,
    app_version: String,
}

pub(crate) fn config(app: &AppHandle) -> Config {
    app.state::<AppState>().store().config.clone()
}

pub(crate) fn language(app: &AppHandle) -> Language {
    i18n::resolve(config(app).language)
}

#[tauri::command]
fn get_settings(app: AppHandle) -> SettingsState {
    let config = config(&app);
    SettingsState {
        resolved_language: i18n::resolve(config.language),
        config,
        app_version: app.package_info().version.to_string(),
    }
}

/// Saves the settings and tells every window and the tray.
pub(crate) fn save_config(app: &AppHandle, config: Config) -> Result<(), String> {
    let before = self::config(app);
    let config = config.cleaned();
    app.state::<AppState>()
        .store()
        .save(config.clone())
        .map_err(|e| e.to_string())?;
    if before.shortcuts != config.shortcuts {
        shortcuts::apply(app, &config);
    }
    shortcuts::apply_login(app, &before, &config);
    let language_changed = i18n::resolve(before.language) != i18n::resolve(config.language);
    tray::refresh(app, language_changed).map_err(|e| e.to_string())?;
    app.emit("settings", get_settings(app.clone()))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_config(app: AppHandle, config: Config) -> Result<(), String> {
    save_config(&app, config)
}

fn main() {
    let app = shortcuts::plugins(tauri::Builder::default())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            tray::open_settings(app)
        }))
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_config,
            overlay::get_displays,
            overlay::get_display_mode,
            player::get_song,
            player::get_art,
            player::get_palette,
            player::control,
            player::search,
            skins::get_skins,
            skins::get_lyric_styles,
            lyrics::get_lyrics,
            lyrics::change_lyrics_offset,
            local::get_library,
            local::play_track,
            local::add_folders,
            local::remove_folder,
            wallpaper::get_scene,
            power::get_power,
            power::get_stats
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let path = app.path().app_config_dir()?.join("config.json");
            app.manage(AppState(Mutex::new(Store::open(path)?)));
            let (player, commands) = player::Player::new();
            app.manage(player);
            let mut settings = config(app.handle());
            if settings.browser_token.is_empty() {
                settings.browser_token = media_sources::browser::new_token();
                app.state::<AppState>().store().save(settings.clone())?;
            }
            let bridge = media_sources::browser::Bridge::start(settings.browser_token)
                .inspect_err(|e| eprintln!("browser extension bridge is off: {e}"))
                .ok();
            power::start(app.handle().clone());
            local::start(app.handle().clone());
            player::start(app.handle().clone(), commands, bridge);
            lyrics::start(app.handle().clone());
            desk::start(app.handle().clone());
            wallpaper::start(app.handle().clone());
            overlay::start(app.handle().clone());
            audio::start(app.handle().clone());
            tray::create(app.handle(), language(app.handle()))?;
            tray::start(app.handle().clone());
            shortcuts::apply(app.handle(), &config(app.handle()));
            // First run: open settings so the welcome shows.
            if config(app.handle()).seen_version.is_empty() {
                tray::open_settings(app.handle());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Lumen could not start");
    app.run(|_, event| {
        // Closing settings must not quit the tray app. Quit passes an exit code.
        if let RunEvent::ExitRequested {
            code: None, api, ..
        } = event
        {
            api.prevent_exit();
        }
    });
}
