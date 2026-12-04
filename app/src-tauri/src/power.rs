//! Battery, full-screen apps, and the numbers for the debug overlay.

use serde::Serialize;
use std::{
    sync::{Mutex, PoisonError},
    thread,
    time::Duration,
};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use tauri::{AppHandle, Emitter, Manager};

const INTERVAL: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerState {
    pub on_battery: bool,
    /// A full-screen app, game or presentation is in front.
    pub fullscreen: bool,
}

#[derive(Default)]
struct Shared {
    state: Mutex<PowerState>,
    system: Mutex<Option<System>>,
}

#[tauri::command]
pub fn get_power(app: AppHandle) -> PowerState {
    *app.state::<Shared>()
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// True while the light and the desk should hide for a full-screen app.
pub fn stepping_aside(app: &AppHandle) -> bool {
    crate::config(app).power.step_aside && get_power(app.clone()).fullscreen
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    /// Lumen and its web views, as a share of one CPU core.
    pub cpu_percent: f32,
    pub memory_mb: f32,
    pub source: String,
}

/// Lumen's own use, counting the web view processes it started.
#[tauri::command]
pub fn get_stats(app: AppHandle) -> Stats {
    let shared = app.state::<Shared>();
    let mut system = shared.system.lock().unwrap_or_else(PoisonError::into_inner);
    if system.is_none() {
        *system = System::new()
            .inspect_err(|e| eprintln!("no process info: {e}"))
            .ok();
    }
    let source = app
        .state::<crate::player::Player>()
        .song()
        .map(|s| s.source_id)
        .unwrap_or_default();
    let Some(system) = system.as_mut() else {
        return Stats {
            cpu_percent: 0.0,
            memory_mb: 0.0,
            source,
        };
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cpu().with_memory(),
    );
    let me = Pid::from_u32(std::process::id());
    let ours = |pid: Pid| {
        // The process itself, its children, and their children.
        let mut at = Some(pid);
        (0..3).any(|_| {
            let found = at == Some(me);
            at = at.and_then(|p| system.process(p)).and_then(|p| p.parent());
            found
        })
    };
    let (cpu, memory) = system
        .processes()
        .iter()
        .filter(|(pid, _)| ours(**pid))
        .fold((0.0, 0), |(c, m), (_, p)| {
            (c + p.cpu_usage(), m + p.memory())
        });
    Stats {
        cpu_percent: cpu,
        memory_mb: memory as f32 / 1_048_576.0,
        source,
    }
}

#[cfg(windows)]
fn measure() -> PowerState {
    use windows::Win32::{
        System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
        UI::Shell::{
            QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
        },
    };
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: both calls only write to the values passed in.
    let on_battery =
        unsafe { GetSystemPowerStatus(&mut status) }.is_ok() && status.ACLineStatus == 0;
    // Windows' "busy" answer flips on and off with no full-screen app open, so it is not used.
    let exclusive = unsafe { SHQueryUserNotificationState() }
        .is_ok_and(|state| [QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE].contains(&state));
    PowerState {
        on_battery,
        fullscreen: exclusive || front_fills_screen(),
    }
}

/// True when the window in front covers its whole display, like a game or a full-screen video.
/// Lumen's own windows, the desktop, the taskbar and maximized windows do not count.
#[cfg(windows)]
fn front_fills_screen() -> bool {
    use windows::Win32::{
        Foundation::RECT,
        Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
        },
        UI::WindowsAndMessaging::{
            GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsZoomed,
        },
    };
    // SAFETY: plain Win32 calls on the front window; a stale handle only makes a call fail.
    unsafe {
        let window = GetForegroundWindow();
        if window.is_invalid() || IsZoomed(window).as_bool() {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(window, Some(&raw mut pid));
        if pid == std::process::id() {
            return false;
        }
        let mut class = [0u16; 64];
        let length = usize::try_from(GetClassNameW(window, &mut class)).unwrap_or(0);
        let class = String::from_utf16_lossy(&class[..length]);
        if [
            "Progman",
            "WorkerW",
            "Shell_TrayWnd",
            "Shell_SecondaryTrayWnd",
        ]
        .contains(&class.as_str())
        {
            return false;
        }
        let mut rect = RECT::default();
        let mut info = MONITORINFO {
            cbSize: u32::try_from(size_of::<MONITORINFO>()).unwrap_or(0),
            ..Default::default()
        };
        let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
        if GetWindowRect(window, &raw mut rect).is_err()
            || !GetMonitorInfoW(monitor, &raw mut info).as_bool()
        {
            return false;
        }
        let screen = info.rcMonitor;
        rect.left <= screen.left
            && rect.top <= screen.top
            && rect.right >= screen.right
            && rect.bottom >= screen.bottom
    }
}

#[cfg(target_os = "macos")]
fn measure() -> PowerState {
    // shortcut: macOS does not detect full-screen apps yet; add it when tested on a Mac.
    let on_battery = std::process::Command::new("pmset")
        .args(["-g", "batt"])
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("Battery Power"));
    PowerState {
        on_battery,
        fullscreen: false,
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn measure() -> PowerState {
    PowerState::default()
}

pub fn start(app: AppHandle) {
    app.manage(Shared::default());
    thread::spawn(move || {
        loop {
            let now = measure();
            let shared = app.state::<Shared>();
            let changed = {
                let mut state = shared.state.lock().unwrap_or_else(PoisonError::into_inner);
                std::mem::replace(&mut *state, now) != now
            };
            if changed && let Err(error) = app.emit("power", now) {
                eprintln!("could not send the power state: {error}");
            }
            thread::sleep(INTERVAL);
        }
    });
}
