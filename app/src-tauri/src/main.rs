#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod i18n;
mod player;
mod tray;

use config::{Config, Language, Store};
use serde::Serialize;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::{AppHandle, Manager, RunEvent};

struct AppState(Mutex<Store>);

impl AppState {
    fn store(&self) -> MutexGuard<'_, Store> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsState {
    config: Config,
    resolved_language: Language,
    app_version: String,
}

pub(crate) fn language(app: &AppHandle) -> Language {
    i18n::resolve(app.state::<AppState>().store().config.language)
}

#[tauri::command]
fn get_settings(app: AppHandle) -> SettingsState {
    // Own statement: inside the struct literal the lock would live on and deadlock.
    let config = app.state::<AppState>().store().config.clone();
    SettingsState {
        resolved_language: i18n::resolve(config.language),
        config,
        app_version: app.package_info().version.to_string(),
    }
}

#[tauri::command]
fn set_language(app: AppHandle, language: Option<Language>) -> Result<SettingsState, String> {
    {
        let state = app.state::<AppState>();
        let mut store = state.store();
        let config = Config {
            language,
            ..store.config.clone()
        };
        store.save(config).map_err(|error| error.to_string())?;
    }
    tray::set_language(&app, crate::language(&app)).map_err(|error| error.to_string())?;
    Ok(get_settings(app))
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            tray::open_settings(app)
        }))
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_language,
            player::get_song,
            player::get_art
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let path = app.path().app_config_dir()?.join("config.json");
            app.manage(AppState(Mutex::new(Store::open(path)?)));
            app.manage(player::Player::default());
            player::start(app.handle().clone());
            tray::create(app.handle(), language(app.handle()))?;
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
