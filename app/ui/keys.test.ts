import { describe, expect, it } from 'vitest';
import { shortcutFrom, shortcutLabel } from './keys';

const press = (code: string, mods: Partial<KeyboardEvent> = {}) => ({
  code,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  metaKey: false,
  ...mods,
});

describe('shortcuts', () => {
  it('builds shortcuts from key presses', () => {
    expect(shortcutFrom(press('KeyD', { ctrlKey: true, altKey: true }))).toBe('Ctrl+Alt+KeyD');
    expect(shortcutFrom(press('ControlLeft', { ctrlKey: true }))).toBeNull();
  });
  it('shows them simply', () => {
    expect(shortcutLabel('Ctrl+Alt+KeyD')).toBe('Ctrl+Alt+D');
    expect(shortcutLabel('Ctrl+ArrowRight')).toBe('Ctrl+Right');
  });
});
