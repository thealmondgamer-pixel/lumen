/** Turns a key press into a shortcut like "Ctrl+Alt+KeyD". `null` while only modifiers are down. */
export function shortcutFrom(
  e: Pick<KeyboardEvent, 'code' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey'>,
): string | null {
  if (/^(Control|Alt|Shift|Meta|OS)(Left|Right)?$/.test(e.code)) return null;
  const parts = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.metaKey && 'Super'].filter(
    Boolean,
  );
  return [...parts, e.code].join('+');
}

/** "Ctrl+Alt+KeyD" shown as "Ctrl+Alt+D". */
export function shortcutLabel(shortcut: string): string {
  return shortcut
    .replace(/\bKey([A-Z])\b/g, '$1')
    .replace(/\bDigit(\d)\b/g, '$1')
    .replace(/\bArrow/g, '');
}
