# Decisions

1. **Clean-room.** All code is new. No code from the commercial app or from OpenGlow is used.
2. **Tauri 2 and Svelte 5.** One code base for Windows and macOS.
3. **TypeScript 6, not 7.** svelte-check 4.7.9 accepts only TypeScript 5 or 6.
4. **Settings window is destroyed on close.** An idle tray app should not keep a webview in memory.
5. **Settings file is versioned.** It is written to a temporary file and renamed. A broken or newer file becomes a backup.
6. **Locale JSON is shared.** Rust embeds it and the UI imports it, so text has one home. Tests compare the keys.
7. **Folders are added when first needed.** `crates/`, `extension/`, `skins/` and `lyric-styles/` do not exist yet.
8. **App identifier is a placeholder.** Change `io.github.lumen.ambientlight` before the first release, because it decides where settings live.
9. **Windows media info is polled once a second.** A test with the Microsoft Store Spotify showed title, artist, album, cover and position. Idle CPU over 20 seconds was 0.000 s.
10. **The `windows` crate stays at 0.62.2.** Tauri uses this version, so there is only one copy.
11. **macOS uses AppleScript through `osascript`.** It checks that the app is already running. This is not tested on a real Mac.
12. **Set `LUMEN_FAKE_SOURCE` to a JSON file** to replay songs without a music app.
