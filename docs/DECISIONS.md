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
13. **Edge light uses a WebGL2 window per display, not native code.** Test on an RX 580 with 2 displays at 1920 × 1080: about 1% CPU across all cores and 5% GPU. No integrated GPU was tested. The glow is drawn at 40% size and stretched, because it is blurry anyway.
14. **Light windows are destroyed 8 seconds after music stops.** The light fades in 1.5 seconds, then stops drawing. With no windows, idle memory falls from about 224 MB to 6 MB.
15. **Colors come from k-means in CIELAB on a 64 × 64 copy of the cover.** Colorful small areas count more than large gray ones. Dark colors are made lighter, because black cannot glow.
16. **The settings window saves the whole settings object.** Rust checks every value and sends the result to all windows as a `settings` event.
17. **Windows sound capture uses process loopback for the music app and its child processes.** If that app stays silent for 3 seconds while it plays, Lumen listens to the default speakers instead. Some per-app mixers make one-app capture silent.
18. **Capture was tested with a test program, not with Spotify.** Spotify was muted during the test. `examples/selftest.rs` plays a 120 BPM kick at 1/500 volume to a virtual cable and captures it. It found 14 beats, 0.5 s apart, at 120 BPM.
19. **macOS sound capture is not built.** A Core Audio process tap needs a real Mac to test. Until then, the light drifts at a steady speed on macOS.
20. **Beats are at least 0.34 s apart.** The light can never flash more than 3 times a second. A beat must raise the low end by 20% of its loudness, which ignores the small wobble of a steady note.
21. **The player window exists only while a music app has a song.** It sits under other windows. A song that has ended or paused still counts, so Play stays one click away.
22. **Glass is the blurred album cover, not a system blur.** Window blur on Windows is always a rectangle, which does not suit the round dial skin.
23. **Search opens the source's own search.** Spotify opens `spotify:search:...`, and the other sources open their web search page. Playing a search result straight away needs each service's account API, which needs a developer key and user sign-in. That is left for later.
24. **The queue panel waits for local files (Phase 8).** Windows media info and AppleScript do not share a queue. Spotify's queue needs its account API.
25. **Skins are JSON with a fixed layout list.** Rust checks every value, so a skin file cannot load a web page or add other CSS.
26. **Lyrics order: the song file's own lyrics, then LRCLIB, then LRCLIB's plain text.** Lookups send the artist, title, album and length to lrclib.net. Settings can turn this off. Results are cached as JSON files, including "nothing found". A JSON file per song is simpler than SQLite and enough for now.
27. **Lyrics are click-through and draw only 4 lines.** Drawing runs at screen rate only while the song plays and the window is visible.
28. **The timing offset is saved per song** in `lyric-offsets.json` in the app data folder.
29. **The browser extension talks to Lumen over a WebSocket on 127.0.0.1:47831.** Lumen accepts only extension pages (checked by the `Origin` header) that send the 32-character pairing code first. A web page cannot set that header, so websites cannot connect.
30. **The extension reads `navigator.mediaSession` and the page's audio or video element, from a script in the page itself.** Next and previous click the site's own buttons. Those selectors are untested on the live sites and may need fixes.
31. **With source set to Any app, the browser wins only when its tab plays and the system player does not.**
32. **Local files play through rodio (with symphonia) and tags come from lofty.** Both are pure Rust, so there is nothing extra to install. Formats: mp3, flac, m4a/aac, ogg and wav.
33. **The sound device opens at the first play and closes at the end of the list.** An idle Lumen holds no audio device.
34. **The queue is the folder list in path order.** The song list in settings plays from any song, then goes on in order. A separate queue editor can come later.
35. **Lyrics for a file: a `.lrc` file with the same name first, then lyrics in the tags, then LRCLIB.** Cover: the picture in the file, then `cover.jpg`, `cover.png`, `folder.jpg` or `front.jpg` in the same folder.
36. **The light hears local files from Lumen's own process,** through the same process loopback as other apps.
37. **The moving wallpaper is a window behind the desktop icons, never a change to the wallpaper setting.** On Windows it uses the Progman/WorkerW method. On newer Windows 11 the window is a layered child of Progman, just below the icons. Closing the window brings the user's wallpaper back by itself, even after a crash. Spike result on Windows 11 build 26300: works. The window must not be "always on bottom", or Windows puts it under the wallpaper layer. If the window cannot get behind the icons, it closes rather than hide them.
38. **Every webview window is transparent.** WebView2 refuses a second setup in one app with "resource in use".
39. **Videos come only from the user's own files,** in Videos/Lumen or a chosen folder, matched by artist name. They play muted, through Tauri's asset protocol, with each file allowed one by one. The YouTube player and the video picker dots are left for later.
40. **Cover flow uses MusicBrainz and the Cover Art Archive.** One search per artist per run sends the artist name. Settings can turn it off. A failed search is not retried until the artist changes.
41. **The wallpaper is off until the user turns it on.**
42. **The tray shows the round album cover with a ring that flashes white on each beat.** Beats are at least 0.34 s apart, so the icon changes at most 6 times a second.
43. **Global shortcuts use Tauri's global-shortcut plugin.** Defaults: Ctrl+Alt+P, Ctrl+Alt+Right, Ctrl+Alt+Left, Ctrl+Alt+D. A key that another app already uses is skipped and logged, not fatal. (Ctrl+Alt+Space was taken on the test PC.)
44. **Start at login uses Tauri's autostart plugin and is off by default.** Lumen changes it only when the user flips the setting.
45. **Stickers are left for later.** They need their own design (files, placement, sizing). The rest of Phase 10 did not depend on them.
46. **Full-screen apps are found with `SHQueryUserNotificationState`.** It reports games, full-screen apps and presentation mode, with no polling of other apps' windows. While one is in front, the light, desk and wallpaper close. macOS does not detect this yet.
47. **Saving power means 30 frames a second and calm motion.** It is on all the time in optimized mode, and on battery by default.
48. **The debug panel sits on the light and counts Lumen's web view processes too.** It shows frames per second, CPU, memory, the source and the beat. CPU and memory come from the sysinfo crate.
49. **Memory measured on the test PC (2 displays at 1920×1080):** 239 MB in 6 processes with the light on, 63 MB in 2 processes when idle. Most of it is WebView2, which Lumen cannot shrink much. Windows close when the music stops, so idle use stays low.
50. **The welcome and "What's new" are a card at the top of settings.** Lumen remembers the last version the user closed it for (`seenVersion`). Settings opens by itself only on the first start.
51. **Auto-update is written up, not switched on.** Tauri's updater needs a signing key pair, and only the project owner should make and keep it. `docs/RELEASING.md` has the steps.
52. **Third-party notices are made from `cargo metadata`.** There is no GPL code. The MPL-2.0 crates (symphonia and others) are used unchanged.
53. **The "Stage" skin is a whole desktop scene and the new default.** It has a big clock, recently played songs, a cover flow and a glass player bar. The window is see-through, so the moving wallpaper shows behind it. The layout idea came from a picture the user shared. The look, code and art are Lumen's own. Recent songs come only from what Lumen saw play. They are kept in the page's local storage with small covers, and never leave the PC. Clicking an old song searches for it in the current source, because most apps give no play history or queue.
54. **The player window now starts at its skin's size.** The stage goes in the middle of the main display. Other skins still go in the corner. While the stage is on, the wallpaper shows only the blurred cover, so covers don't show twice.
55. **Full-screen detection no longer trusts Windows' "busy" state.** On the test PC it flipped between busy and normal twice a second with no full-screen app open, so the stage and wallpaper flashed. Lumen now steps aside only for exclusive full-screen games, presentation mode, or a front window that covers its whole display. Lumen's own windows, the desktop, the taskbar and maximized windows don't count.
56. **Music videos come from YouTube's official API, with the user's own key.** YouTube has no keyless way to search. The old embed search was removed in 2020, and reading YouTube's web pages breaks its rules. So Lumen asks for an optional YouTube Data API key. The project never ships one. With a key, Lumen searches once per song (100 of the free 10,000 daily units) and plays the result muted in YouTube's privacy-enhanced embed (youtube-nocookie.com). The video starts at the song's position and pauses and plays with the music. Local video files still win, and a file named after the song beats other videos by the same artist. Spotify Canvas and Apple Music's moving covers have no public API, so they are not used.
57. **The stage now follows the reference layout closely, at the user's request.** It has a tall, thin clock over the cover flow and a floating "Continue playing" list that turns a little and fades out. The playing song is an orange card. The cover flow shows the artist's albums from MusicBrainz, and falls back to recent songs when the artist isn't there. Under it are page dots and small buttons, then a glass bar with a colored source button. The stage now has its own file, `Stage.svelte`. Buttons Lumen can't really do (like, repeat, volume) are left out, not faked. The reference app's name, logo and artwork are not used.
58. **Album names and covers are worked out for every song, not only when the wallpaper is on.** The stage needs them too. YouTube is still asked only while the wallpaper is on.
