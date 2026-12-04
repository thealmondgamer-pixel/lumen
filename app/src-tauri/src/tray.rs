use crate::{config::Language, i18n::t};
use tauri::{
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, Wry,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

const ID: &str = "main";

fn menu(app: &AppHandle, language: Language) -> tauri::Result<Menu<Wry>> {
    let item = |id, key| MenuItem::with_id(app, id, t(language, key), true, None::<&str>);
    Menu::with_items(
        app,
        &[
            &item("settings", "tray.settings")?,
            &item("quit", "tray.quit")?,
        ],
    )
}

pub fn create(app: &AppHandle, language: Language) -> tauri::Result<()> {
    let icon = app
        .default_window_icon()
        .expect("tauri.conf.json bundles an icon")
        .clone();
    TrayIconBuilder::with_id(ID)
        .icon(icon)
        .tooltip("Lumen")
        .menu(&menu(app, language)?)
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(|app, event| match event.id().as_ref() {
            "settings" => open_settings(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            let left_click = matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            );
            if cfg!(windows) && left_click {
                open_settings(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

pub fn set_language(app: &AppHandle, language: Language) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(ID) {
        tray.set_menu(Some(menu(app, language)?))?;
    }
    if let Some(window) = app.get_webview_window("settings") {
        window.set_title(t(language, "settings.title"))?;
    }
    Ok(())
}

/// The window is made on demand and destroyed on close, so it uses no memory while hidden.
pub fn open_settings(app: &AppHandle) {
    let app = app.clone();
    // Building a webview inside an event handler deadlocks on Windows, so use another thread.
    std::thread::spawn(move || {
        let result = match app.get_webview_window("settings") {
            Some(window) => window
                .unminimize()
                .and_then(|()| window.show())
                .and_then(|()| window.set_focus()),
            None => {
                WebviewWindowBuilder::new(&app, "settings", WebviewUrl::App("settings.html".into()))
                    .title(t(crate::language(&app), "settings.title"))
                    .inner_size(520.0, 420.0)
                    .min_inner_size(360.0, 300.0)
                    .build()
                    .map(|_| ())
            }
        };
        if let Err(error) = result {
            eprintln!("could not open settings: {error}");
        }
    });
}
