# Making a lyric style

A lyric style is one JSON file. It picks one of six effects and four values.

```json
{
  "id": "my-style",
  "name": { "en": "My style", "es": "Mi estilo" },
  "effect": "karaoke",
  "duration": 400,
  "vars": { "--text": "#ffffff", "--dim": "rgba(255,255,255,0.4)", "--accent": "#7fd1c7", "--size": "36px" }
}
```

- `effect`: `fade-up`, `karaoke`, `word-pop`, `blur-in`, `typewriter` or `wave`.
- `duration`: length of the effect in milliseconds, 0 to 3000. Reduce motion in the system settings turns it to 0.
- `vars`: only `--text` (current line), `--dim` (other lines), `--accent` and `--size`. The value rules are the same as for skins (see SKINS.md).

Put the file in the `lyric-styles` folder next to Lumen's settings file, then pick it under Settings, Lyrics.
