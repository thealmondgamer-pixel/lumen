import { expect, test } from 'vitest';
import en from '../../locales/en.json';
import es from '../../locales/es.json';
import { t } from './i18n';

test('every locale has the same keys and no empty text', () => {
  expect(Object.keys(es).sort()).toEqual(Object.keys(en).sort());
  for (const text of [...Object.values(en), ...Object.values(es)]) expect(text).not.toBe('');
});

test('t picks the language', () => {
  expect(t('en', 'tray.quit')).toBe('Quit Lumen');
  expect(t('es', 'tray.quit')).toBe('Salir de Lumen');
});
