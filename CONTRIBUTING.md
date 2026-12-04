# Contributing

Thanks for helping. Lumen is MIT-licensed.

## Rules

- **Clean-room only.** Do not copy code, names, logos or designs from other apps, and never use leaked or decompiled code.
- **Official APIs only.** No DRM workarounds, and no downloading or ripping streams.
- **No recording.** Sound is analyzed and thrown away at once.
- **No telemetry, no paywalls.**
- Write down big choices in `docs/DECISIONS.md`.

## Build

You need Node 24, Rust (stable), and on Windows the Visual Studio C++ build tools.

    cd app
    npm ci
    npm run tauri dev

## Checks (run before a pull request)

    cd app
    npm run lint
    npm run check
    npm test
    cd ..
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

The browser extension has its own: `cd extension && npm ci && npm run build && npm test`.

## Where things are

See `docs/ARCHITECTURE.md`. Skins and lyric styles are plain JSON: see `docs/SKINS.md` and `docs/LYRIC_STYLES.md`.
