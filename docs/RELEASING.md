# Releasing

## Build the installers

    cd app
    npm ci
    npm run tauri build

Windows makes an NSIS `.exe` installer and macOS makes a `.dmg`, both in `target/release/bundle/`. GitHub Actions builds both on every push (`.github/workflows/ci.yml`).

## Before the first public release

These need the project owner's own keys and accounts, so they are not set up yet:

1. **App id.** Change `identifier` in `app/src-tauri/tauri.conf.json` from the placeholder `io.github.lumen.ambientlight` to your own reverse domain. Changing it later moves the settings folder.
2. **Code signing.**
   - Windows: an Authenticode certificate, set in `bundle.windows`.
   - macOS: an Apple Developer ID and notarization, set in `bundle.macOS`.
   - Without signing, Windows SmartScreen and macOS Gatekeeper warn users.
3. **Auto-update** with Tauri's updater plugin:
   - Run `npm run tauri signer generate -- -w ~/.tauri/lumen.key`. Keep the private key secret and back it up. Losing it means users cannot update.
   - Add `tauri-plugin-updater` (Rust) and `@tauri-apps/plugin-updater` (npm).
   - In `tauri.conf.json`, set `bundle.createUpdaterArtifacts: true` and `plugins.updater` with the public key and an endpoint, such as `https://github.com/<owner>/lumen/releases/latest/download/latest.json`.
   - In CI, give the private key to `tauri build` as `TAURI_SIGNING_PRIVATE_KEY`, then upload the `.sig` files and `latest.json` to the GitHub release.
   - Add the `updater:default` permission and a "Check for updates" button in settings.
4. **Browser extension.** Publish it in the Chrome Web Store and on Firefox Add-ons (each needs a developer account), or load it unpacked from `extension/dist`.

## Each release

1. Move the "Unreleased" list in `CHANGELOG.md` under the new version number.
2. Update `whatsNew.text` in `locales/*.json`. The settings window shows it once after an update.
3. Raise `version` in `app/src-tauri/Cargo.toml`, `app/src-tauri/tauri.conf.json` and `app/package.json`.
4. Tag `vX.Y.Z` and push. Let CI build, then make the GitHub release.
5. Go through `docs/QA.md`.
