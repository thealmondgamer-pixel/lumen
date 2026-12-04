import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

test('both builds have a valid manifest and every script', () => {
  for (const browser of ['chrome', 'firefox']) {
    const manifest = JSON.parse(readFileSync(`dist/${browser}/manifest.json`, 'utf8'));
    assert.equal(manifest.manifest_version, 3);
    const scripts = manifest.content_scripts.flatMap((c) => c.js);
    const background = manifest.background.service_worker ?? manifest.background.scripts[0];
    for (const file of [...scripts, background]) readFileSync(`dist/${browser}/${file}`);
    assert.ok(manifest.content_scripts.some((c) => c.world === 'MAIN'));
  }
});

test('the page script reads clock text', () => {
  const source = readFileSync('dist/js/page.js', 'utf8');
  const clockMs = new Function(`${source.match(/function clockMs[\s\S]*?\n}/)[0]}; return clockMs;`)();
  assert.equal(clockMs('3:25'), 205000);
  assert.equal(clockMs('1:02:03'), 3723000);
  assert.equal(clockMs('x'), 0);
});
