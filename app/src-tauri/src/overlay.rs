//! One click-through light window per display. They exist only while needed.

use crate::{
    config::{Config, DisplayMode},
    player::Player,
};
use serde::Serialize;
use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager, Monitor, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const INTERVAL: Duration = Duration::from_millis(500);
/// Longer than the fade, and long enough to survive the gap between two songs.
const KEEP: Duration = Duration::from_secs(8);

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Display {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
    pub primary: bool,
}

fn name(monitor: &Monitor) -> String {
    monitor.name().cloned().unwrap_or_else(|| {
        let at = monitor.position();
        format!("{},{}", at.x, at.y)
    })
}

pub fn displays(app: &AppHandle) -> Vec<Display> {
    let primary = app.primary_monitor().ok().flatten().map(|m| name(&m));
    let monitors = app.available_monitors().unwrap_or_default();
    monitors
        .iter()
        .map(|m| Display {
            primary: primary.as_deref() == Some(&name(m)),
            name: name(m),
            x: m.position().x,
            y: m.position().y,
            width: m.size().width,
            height: m.size().height,
            scale: m.scale_factor(),
        })
        .collect()
}

#[tauri::command]
pub fn get_displays(app: AppHandle) -> Vec<Display> {
    displays(&app)
}

/// Which display each light window covers.
#[derive(Default)]
pub struct Labels(Mutex<HashMap<String, String>>);

impl Labels {
    fn set(&self, label: &str, display: Option<&str>) {
        let mut labels = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match display {
            Some(name) => labels.insert(label.into(), name.into()),
            None => labels.remove(label),
        };
    }
}

/// The mode of the display this light window covers.
#[tauri::command]
pub fn get_display_mode(app: AppHandle, window: WebviewWindow) -> DisplayMode {
    let config = crate::config(&app);
    let labels = app.state::<Labels>();
    let labels = labels.0.lock().unwrap_or_else(PoisonError::into_inner);
    labels
        .get(window.label())
        .map(|name| mode(&config, name))
        .unwrap_or_default()
}

fn mode(config: &Config, display: &str) -> DisplayMode {
    config.displays.get(display).copied().unwrap_or_default()
}

fn wanted(config: &Config, displays: Vec<Display>) -> Vec<Display> {
    if !config.light.enabled {
        return Vec::new();
    }
    displays
        .into_iter()
        .filter(|d| mode(config, &d.name) != DisplayMode::Off)
        .collect()
}

fn create(app: &AppHandle, label: &str, display: &Display) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App("overlay.html".into()))
        .title("Lumen light")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .focusable(false)
        .focused(false)
        .resizable(false)
        .visible(false)
        .build()?;
    let place = || {
        // Move first. The size depends on the scale of the display the window is on.
        window.set_position(tauri::PhysicalPosition::new(display.x, display.y))?;
        window.set_size(tauri::PhysicalSize::new(display.width, display.height))?;
        window.set_ignore_cursor_events(true)?;
        window.show()
    };
    place().inspect_err(|_| {
        let _ = window.destroy();
    })
}

pub fn start(app: AppHandle) {
    app.manage(Labels::default());
    thread::spawn(move || {
        let mut open: Vec<(String, Display)> = Vec::new();
        let mut last_playing: Option<Instant> = None;
        let mut count = 0_u64;
        loop {
            let labels = app.state::<Labels>();
            let song = app.state::<Player>().song();
            if song.is_some_and(|song| song.is_playing) {
                last_playing = Some(Instant::now());
            }
            let want = if last_playing.is_some_and(|at| at.elapsed() < KEEP)
                && !crate::power::stepping_aside(&app)
            {
                wanted(&crate::config(&app), displays(&app))
            } else {
                Vec::new()
            };
            // A changed size, place or scale counts as a new display.
            open.retain(|(label, display)| {
                let window = app.get_webview_window(label);
                let keep = window.is_some() && want.contains(display);
                if !keep {
                    if let Some(window) = window {
                        let _ = window.destroy();
                    }
                    labels.set(label, None);
                }
                keep
            });
            for display in want {
                if open.iter().any(|(_, d)| *d == display) {
                    continue;
                }
                count += 1;
                let label = format!("light-{count}");
                labels.set(&label, Some(&display.name));
                match create(&app, &label, &display) {
                    Ok(()) => open.push((label, display)),
                    Err(error) => {
                        eprintln!("could not light {}: {error}", display.name);
                        labels.set(&label, None);
                    }
                }
            }
            thread::sleep(INTERVAL);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display(name: &str) -> Display {
        Display {
            name: name.into(),
            x: 0,
            y: 0,
            width: 3840,
            height: 2160,
            scale: 1.5,
            primary: false,
        }
    }

    #[test]
    fn lights_only_chosen_displays() {
        let mut config = Config::default();
        config.displays.insert("b".into(), DisplayMode::Off);
        config.displays.insert("c".into(), DisplayMode::Calm);
        let all = || vec![display("a"), display("b"), display("c")];
        let names: Vec<_> = wanted(&config, all()).into_iter().map(|d| d.name).collect();
        assert_eq!(names, ["a", "c"]);
        config.light.enabled = false;
        assert!(wanted(&config, all()).is_empty());
    }
}
