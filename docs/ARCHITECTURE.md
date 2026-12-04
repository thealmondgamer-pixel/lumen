# Architecture

Lumen is a Tauri app. Rust holds all the state and does the work. Svelte pages only show it and send button presses.

## Folders

- `app/src-tauri`: the Rust app.
- `app/ui`: the Svelte pages. Each page has its own HTML file in `app/`: settings, overlay (the light), player, lyrics and wallpaper.
- `crates/`: Rust parts that do not need Tauri, so they can be tested alone.
  - `media-sources`: what is playing. Windows media info, AppleScript on macOS, the browser bridge, and a fake source for tests.
  - `audio-tap`: listens to one app's sound on Windows (process loopback).
  - `dsp`: turns sound into loudness, beats and tempo.
  - `palette`: picks colors from an album cover.
  - `metadata`: lyrics from LRCLIB, album covers from MusicBrainz.
- `extension/`: the browser extension for web players.
- `skins/`, `lyric-styles/`: built-in JSON looks. Users can add their own.
- `locales/`: English and Spanish text, used by both Rust and the pages.

## The Rust app (`app/src-tauri/src`)

Each part runs its own small loop on its own thread.

| File | Job |
|---|---|
| `main.rs` | Starts everything. Saves settings and tells every part about the change. |
| `config.rs` | The settings file: defaults, checks, safe saving. |
| `player.rs` | Asks the chosen source what is playing once a second. Holds the one shared copy of the song. |
| `local.rs` | The built-in player for music files. |
| `audio.rs` | Listens to the music app and sends beats to the light. |
| `overlay.rs` | Opens one light window per display while music plays. |
| `desk.rs` | The player and lyrics windows. |
| `lyrics.rs` | Finds and caches lyrics. |
| `wallpaper.rs` | The moving wallpaper behind the desktop icons. |
| `tray.rs` | The tray icon, its menu, and the album cover icon. |
| `shortcuts.rs` | Global shortcuts and start at login. |
| `power.rs` | Battery, full-screen apps, and the debug numbers. |
| `skins.rs` | Loads and checks skins and lyric styles. |

## How data moves

1. `player.rs` reads the song and sends a `song` event when something real changes.
2. Pages follow it with `FollowSong` (`app/ui/follow.svelte.ts`), and work out the position themselves between events.
3. `audio.rs` sends `beat` frames, about 60 a second, only to the light windows.
4. Settings changes go through `set_config`. Rust checks and saves them, then sends a `settings` event to every page.
