# Privacy

Lumen runs on your computer. It has no account, no ads and no usage tracking.

## Sound

- Lumen listens to the sound your music app plays, only to find the beat and the loudness.
- It works on 10 milliseconds of sound at a time and keeps nothing.
- Sound is never recorded, saved or sent anywhere.

## What goes online

Lumen goes online for two things only. You can turn off both in settings.

| What | Sent to | What is sent | Setting |
|---|---|---|---|
| Lyrics | lrclib.net | Artist, song title, album, song length | "Find lyrics on lrclib.net" |
| Album covers for the wallpaper | musicbrainz.org, then coverartarchive.org | Artist name | "Find the artist's album covers" |

Lyrics are saved on your computer, so each song is looked up once. A web player's cover is downloaded from the address the website gives.

## On your computer

- Settings: `config.json` in the app's config folder.
- Lyric timing changes: `lyric-offsets.json` in the app's data folder.
- Saved lyrics: the `lyrics` folder in the app's cache folder.

Uninstalling Lumen and deleting these folders removes everything.

## Browser extension

- The extension reads the song name, cover address and position from music sites you open.
- It sends them only to Lumen on the same computer, at 127.0.0.1.
- It connects only with the pairing code shown in Lumen's settings.
