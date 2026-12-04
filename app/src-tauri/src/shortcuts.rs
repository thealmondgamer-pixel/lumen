//! Keys that control Lumen from any app, and starting with the computer.

use crate::config::Config;
use media_sources::Command;
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Clone, Copy)]
enum Action {
    Control(Command),
    ClearDesk,
}

/// Registers the keys again. A key that is invalid or taken by another app is skipped.
pub fn apply(app: &AppHandle, config: &Config) {
    let keys = app.global_shortcut();
    if let Err(error) = keys.unregister_all() {
        eprintln!("could not clear shortcuts: {error}");
    }
    let s = &config.shortcuts;
    for (text, action) in [
        (&s.play_pause, Action::Control(Command::PlayPause)),
        (&s.next, Action::Control(Command::Next)),
        (&s.previous, Action::Control(Command::Previous)),
        (&s.clear_desk, Action::ClearDesk),
    ] {
        if text.trim().is_empty() {
            continue;
        }
        let Ok(shortcut) = text.parse::<Shortcut>() else {
            eprintln!("not a valid shortcut: {text}");
            continue;
        };
        let result = keys.on_shortcut(shortcut, move |app, _, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            match action {
                Action::Control(command) => {
                    if let Err(error) = crate::player::control(app.clone(), command) {
                        eprintln!("{error}");
                    }
                }
                Action::ClearDesk => crate::tray::toggle_clear_desk(app),
            }
        });
        if let Err(error) = result {
            eprintln!("could not use the shortcut {text}: {error}");
        }
    }
}

/// Turns starting at login on or off, only when the setting changed.
pub fn apply_login(app: &AppHandle, old: &Config, new: &Config) {
    if old.launch_at_login == new.launch_at_login {
        return;
    }
    let launcher = app.autolaunch();
    let result = if new.launch_at_login {
        launcher.enable()
    } else {
        launcher.disable()
    };
    if let Err(error) = result {
        eprintln!("could not change start at login: {error}");
    }
}

/// Keeps the plugins out of `main`.
pub fn plugins(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
}
