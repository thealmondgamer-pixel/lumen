# Architecture

- `app/src-tauri`: Rust. Owns all state. `config.rs` saves settings, `tray.rs` makes the tray and settings window, `i18n.rs` supplies native text.
- `app/ui`: Svelte. Shows state and calls Rust commands (`get_settings`, `set_language`).
- `locales`: text files shared by Rust and the UI.
