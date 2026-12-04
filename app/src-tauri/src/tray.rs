use crate::{config::Language, i18n::t};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, Wry,
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

const ID: &str = "main";

fn menu(app: &AppHandle, language: Language) -> tauri::Result<Menu<Wry>> {
    let item = |id, key| MenuItem::with_id(app, id, t(language, key), true, None::<&str>);
    let clear = crate::config(app).desk.clear;
    Menu::with_items(
        app,
        &[
            &CheckMenuItem::with_id(
                app,
                "clear",
                t(language, "tray.clearDesk"),
                true,
                clear,
                None::<&str>,
            )?,
            &PredefinedMenuItem::separator(app)?,
            &item("settings", "tray.settings")?,
            &item("quit", "tray.quit")?,
        ],
    )
}

pub fn toggle_clear_desk(app: &AppHandle) {
    let mut config = crate::config(app);
    config.desk.clear = !config.desk.clear;
    if let Err(error) = crate::save_config(app, config) {
        eprintln!("could not change clear desk: {error}");
    }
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
            "clear" => toggle_clear_desk(app),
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

/// Rebuilds the tray menu after a settings change.
pub fn refresh(app: &AppHandle, language_changed: bool) -> tauri::Result<()> {
    let language = crate::language(app);
    if let Some(tray) = app.tray_by_id(ID) {
        tray.set_menu(Some(menu(app, language)?))?;
    }
    if let (true, Some(window)) = (language_changed, app.get_webview_window("settings")) {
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

/// Set by the sound thread on each beat, cleared once the tray shows it.
static BEAT: AtomicBool = AtomicBool::new(false);
const ICON: u32 = 32;
/// How long the ring stays bright after a beat.
const FLASH: Duration = Duration::from_millis(150);

pub fn beat() {
    BEAT.store(true, Ordering::Relaxed);
}

/// A round cover with a ring. The ring is bright right after a beat.
fn cover_icon(cover: &image::RgbaImage, accent: [u8; 3], bright: bool) -> Image<'static> {
    let mut pixels = cover.clone();
    let center = (ICON as f32 - 1.0) / 2.0;
    let ring = if bright { [255, 255, 255] } else { accent };
    for (x, y, pixel) in pixels.enumerate_pixels_mut() {
        let distance = ((x as f32 - center).powi(2) + (y as f32 - center).powi(2)).sqrt();
        if distance > center + 0.5 {
            pixel.0[3] = 0;
        } else if distance > center - 2.5 {
            pixel.0 = [ring[0], ring[1], ring[2], 255];
        }
    }
    Image::new_owned(pixels.into_raw(), ICON, ICON)
}

fn load_cover(bytes: &[u8]) -> Option<image::RgbaImage> {
    let image = image::load_from_memory(bytes).ok()?;
    Some(
        image
            .resize_to_fill(ICON, ICON, image::imageops::FilterType::Triangle)
            .to_rgba8(),
    )
}

/// Shows the album cover in the tray while music plays, and pulses its ring on beats.
pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let mut art: Option<Arc<[u8]>> = None;
        let mut cover: Option<image::RgbaImage> = None;
        let mut lit_at: Option<Instant> = None;
        let mut shown = (false, false);
        loop {
            let song = app.state::<crate::player::Player>().song();
            let new_art = song.as_ref().and_then(|s| s.art.clone());
            if new_art != art {
                cover = new_art.as_deref().and_then(load_cover);
                art = new_art;
                shown = (!shown.0, shown.1); // forces a redraw
            }
            if BEAT.swap(false, Ordering::Relaxed) {
                lit_at = Some(Instant::now());
            }
            let bright = lit_at.is_some_and(|at| at.elapsed() < FLASH);
            let wanted = (cover.is_some(), bright);
            if wanted != shown
                && let Some(tray) = app.tray_by_id(ID)
            {
                let accent = crate::player::accent(&app);
                let icon = match &cover {
                    Some(cover) => cover_icon(cover, accent, bright),
                    None => app
                        .default_window_icon()
                        .expect("tauri.conf.json bundles an icon")
                        .clone(),
                };
                if let Err(error) = tray.set_icon(Some(icon)) {
                    eprintln!("could not change the tray icon: {error}");
                }
                shown = wanted;
            }
            thread::sleep(Duration::from_millis(40));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_icon_is_round_with_a_ring() {
        let cover = image::RgbaImage::from_pixel(ICON, ICON, image::Rgba([10, 20, 30, 255]));
        let icon = cover_icon(&cover, [200, 100, 0], false);
        let at = |x: u32, y: u32| &icon.rgba()[((y * ICON + x) * 4) as usize..][..4];
        assert_eq!(at(0, 0)[3], 0, "corners are see-through");
        assert_eq!(at(16, 16), [10, 20, 30, 255], "middle is the cover");
        assert_eq!(at(16, 0), [200, 100, 0, 255], "edge is the ring");
        let lit = cover_icon(&cover, [200, 100, 0], true);
        assert_eq!(&lit.rgba()[(16 * 4) as usize..][..4], [255, 255, 255, 255]);
    }
}
