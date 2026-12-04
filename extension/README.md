# Lumen browser extension

Sends the song playing in YouTube Music, SoundCloud, Amazon Music or Apple Music on the web to the Lumen app on the same computer. Lumen's play, pause, skip and seek buttons then control that tab.

Build: `npm ci && npm run build`. This makes `dist/chrome` (Chrome and Edge) and `dist/firefox`.

Install while testing:

- Chrome or Edge: open `chrome://extensions`, turn on Developer mode, choose Load unpacked, and pick `dist/chrome`.
- Firefox 128 or newer: open `about:debugging`, choose This Firefox, then Load Temporary Add-on, and pick `dist/firefox/manifest.json`.

Pairing: copy the pairing code from Lumen settings (Desktop section) into the extension's popup.

Privacy: the extension reads only the music sites listed in `manifest.json`. It sends the title, artist, album, cover address, length, position and play state, and only to `127.0.0.1` (this computer).
