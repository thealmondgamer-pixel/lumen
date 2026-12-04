# QA checklist

Run this on Windows and macOS before each release. ✔ means it was checked on the Windows test PC (Windows 11, 2 displays, RX 580) during development.

## Start and settings
- [ ] ✔ First start opens settings with the welcome. "Got it" hides it for good.
- [ ] Tray: left click opens settings (Windows), the menu has Clear desk, Settings and Quit.
- [ ] ✔ Closing settings keeps Lumen in the tray. Quit closes it.
- [ ] ✔ Starting Lumen twice opens settings instead of a second copy.
- [ ] Language switch changes every window and the tray menu.

## Music sources
- [ ] ✔ Spotify desktop app: title, artist, cover and position.
- [ ] Apple Music on macOS.
- [ ] Browser extension with YouTube Music, SoundCloud, Apple Music web and Amazon Music: song shows, buttons work.
- [ ] ✔ Local files: add a folder, click a song, it moves to the next song by itself, a `.lrc` file next to it shows lyrics.

## Light
- [ ] ✔ Light on every display, clicks pass through it.
- [ ] ✔ Beat pulses. No more than 3 flashes a second.
- [ ] ✔ Fades out and closes about 8 s after music stops.
- [ ] Calm and Off per display. Reduced motion in the system makes it calm.
- [ ] Full-screen game or video: the light, desk and wallpaper hide, then come back.
- [ ] On battery (laptop): debug panel says "saving power" and shows about 30 fps.

## Desk
- [ ] ✔ Player skins card, bar, dial and tile. Play, Next, Previous, Search work.
- [ ] Dragging the player saves its place. It comes back on the same display.
- [ ] ✔ Lyrics in all 6 styles. Sooner and Later timing buttons.
- [ ] ✔ Moving wallpaper sits behind the desktop icons. The normal wallpaper comes back when Lumen quits.
- [ ] Wallpaper with a video in Videos/Lumen named after the artist.
- [ ] Tray icon shows the cover and flashes on the beat.
- [ ] Shortcuts work in other apps and can be changed. A taken shortcut does not crash Lumen.
- [ ] Start at login turns on and off. Check Task Manager > Startup apps (Windows) or Login Items (macOS).

## Install
- [ ] The installer installs, the app starts, and the uninstaller removes it.
- [ ] Integrated graphics (Intel or Apple) stays smooth.
