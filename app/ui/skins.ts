import type { Language } from './i18n';

export interface Skin {
  id: string;
  name: Record<string, string>;
  layout: 'bar' | 'card' | 'dial' | 'tile' | 'stage';
  width: number;
  height: number;
  vars: Record<string, string>;
}

export const skinName = (skin: Skin, language: Language): string =>
  skin.name[language] ?? skin.name.en ?? skin.id;

/** CSS for the skin's variables. Rust has already checked the values. */
export const skinStyle = (skin: Skin): string =>
  Object.entries(skin.vars)
    .map(([key, value]) => `${key}: ${value}`)
    .join('; ');
