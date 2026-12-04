# Lumen tutorial

This guide takes you from download to a fully set-up desktop: the edge light, the Stage player, lyrics, music videos and the browser extension. It takes about five minutes.

## 1. Install

1. Open the [Releases page](https://github.com/thealmondgamer-pixel/lumen/releases/latest) and download `Lumen_x.y.z_x64-setup.exe`.
2. Run it. Windows may show "Windows protected your PC", because the installer is not code-signed yet. Click **More info**, then **Run anyway**.
3. Lumen starts by itself. Settings open with a welcome card. Click **Got it**.

Lumen lives in the tray, next to the clock. If you don't see it, click the **^** arrow. Click the icon to open settings. Right-click it to quit.

macOS builds are not published yet. Mac users can build from source (see the end of this guide).

## 2. Light up your screen

Press play in **Spotify** or **Apple Music**. Within a beat, the edges of your screen glow in the album's colors and pulse with the music.

In settings, under **Edge light**, you can change:

- Thickness, glow, brightness and how much it moves.
- Colors: from the album, one fixed color, or your own gradient.
- Which screens light up. Keep your work screen calm and let the other one glow.

Pause the song and the light eases to a stop, then stops drawing.

## 3. The Stage player

With a song playing, the Stage appears in the middle of your main screen:

- **Clock** at the top.
- **Continue playing** on the left: songs you played lately. Click one to play it again.
- **Cover flow** in the middle: the song playing now, with the artist's albums around it. Click an album to play it.
- **Player bar** at the bottom:
  - The colored button on the left picks where Lumen listens (Spotify, Apple Music, browser, your own files).
  - Previous, play/pause and next.
  - Click the progress line to jump in the song.
  - The speech bubble turns lyrics on or off.
  - The moon clears the desk and keeps only the light. Press **Ctrl+Alt+D** to bring everything back.
- The **search** button under the cover flow searches your music app and plays what you pick. The button next to it hides the Stage.

Drag the Stage by an empty spot to move it. To use a smaller player, open settings, go to **Desktop**, then **Player look**, and pick Big card, Slim bar, Round dial or Cover tile.

## 4. Lyrics

Synced lyrics appear next to the Stage, word by word, with the word being sung in gold. Lumen finds them on [lrclib.net](https://lrclib.net), a free lyrics site, and keeps them on your computer.

In settings, go to **Lyrics**:

- **Lyrics look**: Poster (the default), Fade up, Karaoke, Word pop, Blur in, Typewriter or Wave.
- **Lyrics timing**: if the words run early or late, nudge them here.

## 5. Your own music files

In settings, go to **My music files** and click **Add folder…**, or drag a folder onto the settings window. Click any song to play it. Lumen plays mp3, flac, m4a, ogg and wav files, with their covers and `.lrc` lyrics files.

## 6. Moving wallpaper and music videos

Turn on **Moving wallpaper** in the **Desktop** settings. Lumen puts a window behind your desktop icons. It never changes your real wallpaper, and your own wallpaper comes back when Lumen closes.

What plays there, for each song:

1. **Your own video**, if there is one. Put video files (mp4, webm, mov) in `Videos\Lumen`, named after the song, like `Daft Punk - One More Time.mp4`. You can pick another folder in settings.
2. **The song's YouTube music video**, if you added a YouTube key (see below), and only while the Stage is hidden. YouTube does not allow apps to cover its videos.
3. Otherwise, the blurred album cover.

Videos are always muted. The sound stays in your music app.

### Get a free YouTube key

1. Go to [console.cloud.google.com](https://console.cloud.google.com) and sign in with a Google account.
2. Click the project picker at the top, then **New project**. Name it `Lumen` and create it.
3. In the search bar, type **YouTube Data API v3**, open it, and click **Enable**.
4. In the left menu, open **APIs & Services**, then **Credentials**. Click **Create credentials**, then **API key**, and copy the key.
5. Recommended: click the key and, under **API restrictions**, choose **Restrict key**. Tick only **YouTube Data API v3** and save.
6. In Lumen settings, under **Desktop**, paste it into **YouTube API key for music videos**.

You don't need billing. The free key covers about 100 new songs a day. Keep your key private: don't paste it in chats or screenshots.

## 7. Web players (YouTube Music, SoundCloud, Amazon Music)

For music in a browser, add the Lumen extension:

1. Download `lumen-extension-chrome.zip` (Chrome or Edge) or `lumen-extension-firefox.zip` from the [Releases page](https://github.com/thealmondgamer-pixel/lumen/releases/latest), and unzip it.
2. **Chrome or Edge**: open `chrome://extensions`, turn on **Developer mode**, click **Load unpacked**, and pick the unzipped folder.
   **Firefox 128 or newer**: open `about:debugging`, click **This Firefox**, then **Load Temporary Add-on**, and pick `manifest.json` in the unzipped folder.
3. In Lumen settings, under **Desktop**, copy the pairing code. Paste it into the extension's popup.
4. Play something in your browser. In Lumen, pick **Browser** (or **Auto**) as the source.

The extension only talks to Lumen on your own computer.

## 8. Shortcuts

| Shortcut | Does |
|---|---|
| Ctrl+Alt+P | Play or pause |
| Ctrl+Alt+Right | Next song |
| Ctrl+Alt+Left | Previous song |
| Ctrl+Alt+D | Clear the desk, or bring it back |

Change them in settings, under **Shortcuts and startup**.

## 9. Power and games

- On battery, Lumen runs at 30 frames a second with calmer motion. Under **Performance**, you can also turn on **Save power** any time.
- Lumen hides when a game or video is full screen. You can turn this off under **Performance**.
- Want to see what Lumen is doing? Turn on **Show the debug panel on the light** to see frames per second, CPU and memory.

## 10. Start with Windows, update, uninstall

- **Start with Windows**: turn on **Start Lumen when I sign in**, under **Shortcuts and startup**.
- **Update**: download the new installer from Releases and run it. Your settings are kept.
- **Uninstall**: Windows Settings, then Apps, then Lumen, then Uninstall. Your settings are in `%APPDATA%\io.github.lumen.ambientlight`. Delete that folder too for a clean removal.

## Build from source

You need Node 24, Rust and, on Windows, the Visual Studio C++ build tools.

```
cd app
npm ci
npm run tauri dev      # run it
npm run tauri build    # make an installer in target/release/bundle
```

The extension: `cd extension`, then `npm ci` and `npm run build`. The result is in `extension/dist`.

More: [CONTRIBUTING.md](../CONTRIBUTING.md), [ARCHITECTURE.md](ARCHITECTURE.md), [PRIVACY.md](../PRIVACY.md).

## Something wrong?

- **No light**: make sure the song is playing, not paused, and that the source in the player bar matches your app.
- **No lyrics**: lrclib.net may not have the song. Plain lyrics without timing show as a block.
- **No YouTube video**: the Stage must be hidden, the wallpaper must be on, and some labels block their videos outside YouTube.
- **Stage keeps disappearing**: something full screen is in front. Turn off "Hide while a full-screen app or game is open" under Performance to keep it.

Open an issue on GitHub if you're stuck.
