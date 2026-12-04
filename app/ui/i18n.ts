import en from '../../locales/en.json';
import es from '../../locales/es.json';

export type Key = keyof typeof en;
export type Language = 'en' | 'es';

// Record<Key, string> makes the build fail if a locale misses a key.
const locales: Record<Language, Record<Key, string>> = { en, es };

export const t = (language: Language, key: Key): string => locales[language][key];
