//! Listens to the music app while a song plays and sends beats to the light windows.
//! Sound stays in memory. It is never saved and never leaves the computer.

use crate::player::Player;
use audio_tap::{Capture, Target};
use dsp::{Analyzer, Frame};
use std::{
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, EventTarget, Manager};

/// 60 frames a second.
const FRAME: Duration = Duration::from_micros(16_667);
/// If one app stays silent this long while it plays, listen to all speakers instead.
/// Some audio mixers make one-app capture silent.
const SILENT_FALLBACK: Duration = Duration::from_secs(3);
const IDLE: Duration = Duration::from_millis(250);

/// Where to listen first for this media session.
fn first_target(source_id: &str) -> Target {
    if source_id == crate::local::SOURCE_ID {
        return Target::Process(std::process::id());
    }
    audio_tap::process_file(source_id)
        .and_then(|file| audio_tap::find_process(&file))
        .map_or(Target::System, Target::Process)
}

fn send(app: &AppHandle, frame: &Frame) {
    let result = app.emit_filter("beat", frame, |target| {
        matches!(target, EventTarget::WebviewWindow { label } if label.starts_with("light-"))
    });
    if let Err(error) = result {
        eprintln!("could not send the beat: {error}");
    }
}

struct Listening {
    source_id: String,
    target: Target,
    capture: Capture,
    analyzer: Analyzer,
    heard_at: Instant,
}

fn open(source_id: &str, target: Target) -> Option<Listening> {
    match Capture::open(target) {
        Ok(capture) => Some(Listening {
            source_id: source_id.into(),
            target,
            analyzer: Analyzer::new(capture.sample_rate()),
            capture,
            heard_at: Instant::now(),
        }),
        Err(error) => {
            eprintln!("{error}");
            None
        }
    }
}

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let mut listening: Option<Listening> = None;
        let mut samples = Vec::new();
        let mut sent_at = Instant::now();
        let mut failed: Option<(String, Instant)> = None;
        loop {
            let song = app.state::<Player>().song().filter(|s| s.is_playing);
            let wanted = song.filter(|_| crate::config(&app).light.enabled);
            let Some(song) = wanted else {
                if listening.take().is_some() {
                    send(&app, &Frame::default());
                }
                thread::sleep(IDLE);
                continue;
            };
            if listening
                .as_ref()
                .is_none_or(|l| l.source_id != song.source_id)
            {
                // Do not retry a failed capture many times a second.
                let recent = failed.as_ref().is_some_and(|(id, at)| {
                    *id == song.source_id && at.elapsed() < Duration::from_secs(10)
                });
                listening = if recent {
                    None
                } else {
                    let target = first_target(&song.source_id);
                    open(&song.source_id, target).or_else(|| open(&song.source_id, Target::System))
                };
                if listening.is_none() {
                    if !recent {
                        failed = Some((song.source_id.clone(), Instant::now()));
                    }
                    thread::sleep(IDLE);
                    continue;
                }
            }
            let Some(now) = listening.as_mut() else {
                continue;
            };
            samples.clear();
            if let Err(error) = now.capture.read(&mut samples) {
                eprintln!("{error}");
                listening = None;
                continue;
            }
            if samples.iter().any(|s| s.abs() > 1e-6) {
                now.heard_at = Instant::now();
            }
            if now.target != Target::System && now.heard_at.elapsed() > SILENT_FALLBACK {
                listening = open(&song.source_id, Target::System);
                continue;
            }
            let frame = now.analyzer.push(&samples);
            if frame.beat > 0.99 {
                crate::tray::beat();
            }
            if sent_at.elapsed() >= FRAME {
                sent_at = Instant::now();
                send(&app, &frame);
            }
        }
    });
}
