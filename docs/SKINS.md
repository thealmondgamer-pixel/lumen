# Making a player skin

A skin is one JSON file. It picks a layout, a size and four colors.

```json
{
  "id": "my-skin",
  "name": { "en": "My skin", "es": "Mi aspecto" },
  "layout": "card",
  "width": 300,
  "height": 420,
  "vars": { "--panel": "rgba(18, 20, 26, 0.55)", "--text": "#f4efe6", "--accent": "#f2b45a", "--radius": "24px" }
}
```

- `id`: letters, digits and `-` only.
- `name`: one name per language. English is required.
- `layout`: `bar`, `card`, `dial` or `tile`.
- `width` and `height`: 60 to 800, in points (not physical pixels).
- `vars`: only `--panel`, `--text`, `--accent` and `--radius`. Values may use letters, digits, spaces and `# % . , ( ) -`. Web addresses are not allowed.

To try a skin, put the file in the `skins` folder next to Lumen's settings file:

- Windows: `%APPDATA%\io.github.lumen.ambientlight\skins`
- macOS: `~/Library/Application Support/io.github.lumen.ambientlight/skins`

Then pick it under Settings, Desktop, Player look. A skin with the same `id` as a built-in skin replaces it. To share a skin with everyone, add it to the `skins` folder of this project and to `BUILT_IN` in `app/src-tauri/src/skins.rs`.
