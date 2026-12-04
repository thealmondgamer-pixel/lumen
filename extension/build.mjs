// Makes dist/chrome and dist/firefox. Firefox runs the background script as a page, not a worker.
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';

const base = JSON.parse(readFileSync('manifest.json', 'utf8'));
for (const browser of ['chrome', 'firefox']) {
  const out = `dist/${browser}`;
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  cpSync('dist/js', `${out}/js`, { recursive: true });
  cpSync('icons', `${out}/icons`, { recursive: true });
  cpSync('src/popup.html', `${out}/popup.html`);
  const manifest = structuredClone(base);
  if (browser === 'firefox') {
    manifest.background = { scripts: ['js/background.js'] };
    manifest.browser_specific_settings = { gecko: { id: 'lumen@lumen.local', strict_min_version: '128.0' } };
  }
  writeFileSync(`${out}/manifest.json`, JSON.stringify(manifest, null, 2));
}
console.log('built dist/chrome and dist/firefox');
