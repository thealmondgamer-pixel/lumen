//! The player window on the desktop. It exists only while a music app has a song.

use crate::{
    config::Place,
    overlay::{Display, displays},
    player::Player,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::Duration,
};
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub const LABEL: &str = "player";
const INTERVAL: Duration = Duration::from_millis(500);
/// Space between the player and the display edge, in physical pixels.
const MARGIN: i32 = 48;
/// The window size when the chosen skin cannot be found. The page then sets the real size.
const START_SIZE: (f64, f64) = (360.0, 440.0);

/// The display a place belongs to, if that display is still there and the place is on it.
fn restore(place: &Place, displays: &[Display]) -> Option<PhysicalPosition<i32>> {
    let display = displays.iter().find(|d| d.name == place.display)?;
    let inside = place.x >= 0
        && place.y >= 0
        && place.x < display.width as i32 - MARGIN
        && place.y < display.height as i32 - MARGIN;
    inside.then(|| PhysicalPosition::new(display.x + place.x, display.y + place.y))
}

/// Bottom-right of the main display.
fn default_place(main: &Display, width: u32, height: u32) -> PhysicalPosition<i32> {
    PhysicalPosition::new(
        main.x + main.width as i32 - width as i32 - MARGIN,
        main.y + main.height as i32 - height as i32 - MARGIN * 2,
    )
}

/// The display that holds a point, for saving a place.
fn place_of(at: PhysicalPosition<i32>, displays: &[Display]) -> Option<Place> {
    displays
        .iter()
        .find(|d| {
            at.x >= d.x
                && at.y >= d.y
                && at.x < d.x + d.width as i32
                && at.y < d.y + d.height as i32
        })
        .map(|d| Place {
            display: d.name.clone(),
            x: at.x - d.x,
            y: at.y - d.y,
        })
}

pub fn main_display(app: &AppHandle) -> Option<Display> {
    let chosen = crate::config(app).main_display;
    let all = displays(app);
    let by_name = chosen.and_then(|name| all.iter().find(|d| d.name == name).cloned());
    by_name
        .or_else(|| all.iter().find(|d| d.primary).cloned())
        .or_else(|| all.first().cloned())
}

fn create(app: &AppHandle) -> tauri::Result<()> {
    // Start at the skin's own size, so the window is placed on screen correctly.
    let chosen = crate::config(app).desk.skin;
    let (width, height) = crate::skins::get_skins(app.clone())
        .into_iter()
        .find(|s| s.id == chosen)
        .map_or(START_SIZE, |s| (f64::from(s.width), f64::from(s.height)));
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("player.html".into()))
        .title("Lumen player")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_bottom(true)
        .resizable(false)
        .inner_size(width, height)
        .visible(false)
        .build()?;
    let size = window.outer_size()?;
    let all = displays(app);
    let saved = crate::config(app).desk.player_place;
    let at = saved.and_then(|place| restore(&place, &all)).or_else(|| {
        main_display(app).map(|main| {
            // The stage is a whole scene, so it goes in the middle of the screen.
            if chosen == "stage" {
                PhysicalPosition::new(
                    main.x + (main.width as i32 - size.width as i32) / 2,
                    main.y + (main.height as i32 - size.height as i32) / 2,
                )
            } else {
                default_place(&main, size.width, size.height)
            }
        })
    });
    if let Some(at) = at {
        window.set_position(at)?;
    }
    let moves = Arc::new(AtomicU64::new(0));
    let app_for_events = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Moved(at) = event {
            // Save once the window stops moving, not on every step of a drag.
            let mine = moves.fetch_add(1, Ordering::SeqCst) + 1;
            let (app, at, moves) = (app_for_events.clone(), *at, moves.clone());
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(400));
                if moves.load(Ordering::SeqCst) == mine {
                    save_place(&app, at);
                }
            });
        }
    });
    window.show()
}

fn save_place(app: &AppHandle, at: PhysicalPosition<i32>) {
    let Some(place) = place_of(at, &displays(app)) else {
        return;
    };
    let mut config = crate::config(app);
    if config.desk.player_place.as_ref() == Some(&place) {
        return;
    }
    config.desk.player_place = Some(place);
    if let Err(error) = crate::save_config(app, config) {
        eprintln!("could not save the player place: {error}");
    }
}

pub const LYRICS: &str = "lyrics";
/// The lyrics band, in points.
const LYRICS_SIZE: (f64, f64) = (900.0, 260.0);
/// With the stage, lyrics are a tall block in the free space right of it.
const STAGE_LYRICS_SIZE: (f64, f64) = (420.0, 460.0);

/// Lyrics sit in the lower middle of the main display, or right of the stage. Clicks pass through them.
fn create_lyrics(app: &AppHandle) -> tauri::Result<()> {
    let stage = crate::config(app).desk.skin == "stage";
    let (width, height) = if stage {
        STAGE_LYRICS_SIZE
    } else {
        LYRICS_SIZE
    };
    let window = WebviewWindowBuilder::new(app, LYRICS, WebviewUrl::App("lyrics.html".into()))
        .title("Lumen lyrics")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_bottom(true)
        .focusable(false)
        .focused(false)
        .resizable(false)
        .inner_size(width, height)
        .visible(false)
        .build()?;
    if let Some(main) = main_display(app) {
        let size = window.outer_size()?;
        let (x, y) = if stage {
            (main.width as i32 * 85 / 100, main.height as i32 * 48 / 100)
        } else {
            (main.width as i32 / 2, main.height as i32 * 62 / 100)
        };
        window.set_position(PhysicalPosition::new(
            main.x + x - size.width as i32 / 2,
            main.y + y - size.height as i32 / 2,
        ))?;
    }
    window.set_ignore_cursor_events(true)?;
    window.show()
}

pub(crate) fn keep(
    app: &AppHandle,
    label: &str,
    wanted: bool,
    create: fn(&AppHandle) -> tauri::Result<()>,
) {
    match (wanted, app.get_webview_window(label)) {
        (true, None) => {
            if let Err(error) = create(app) {
                eprintln!("could not open {label}: {error}");
            }
        }
        (false, Some(window)) => {
            let _ = window.destroy();
        }
        _ => {}
    }
}

/// Keeps the player and lyrics windows in line with the settings and the music.
pub fn start(app: AppHandle) {
    thread::spawn(move || {
        loop {
            let desk = crate::config(&app).desk;
            let has_song = app.state::<Player>().song().is_some();
            let shown = !desk.clear && has_song && !crate::power::stepping_aside(&app);
            keep(&app, LABEL, shown && desk.player, create);
            let lyrics = shown && desk.lyrics && crate::lyrics::has_lyrics(&app);
            keep(&app, LYRICS, lyrics, create_lyrics);
            thread::sleep(INTERVAL);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display(name: &str, x: i32, width: u32) -> Display {
        Display {
            name: name.into(),
            x,
            y: 0,
            width,
            height: 1080,
            scale: 1.0,
            primary: x == 0,
        }
    }

    #[test]
    fn places_survive_display_changes() {
        let all = [display("a", 0, 1920), display("b", 1920, 3840)];
        let place = place_of(PhysicalPosition::new(2500, 300), &all).unwrap();
        assert_eq!((place.display.as_str(), place.x, place.y), ("b", 580, 300));
        assert_eq!(
            restore(&place, &all),
            Some(PhysicalPosition::new(2500, 300))
        );
        // Display b is gone, or is now smaller.
        assert_eq!(restore(&place, &all[..1]), None);
        assert_eq!(restore(&place, &[display("b", 1920, 400)]), None);
    }

    #[test]
    fn default_place_is_inside_the_main_display() {
        let at = default_place(&display("b", 1920, 3840), 300, 400);
        assert!(at.x > 1920 && at.x + 300 < 1920 + 3840);
        assert!(at.y > 0 && at.y + 400 < 1080);
    }
}
