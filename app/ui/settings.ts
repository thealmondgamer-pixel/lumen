import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Language } from './i18n';

export type Rgb = [number, number, number];
export type DisplayMode = 'on' | 'calm' | 'off';

export interface LightConfig {
  enabled: boolean;
  thickness: number;
  glow: number;
  brightness: number;
  saturation: number;
  motion: number;
  flow: number;
  corner: number;
  colorMode: 'album' | 'fixed' | 'gradient';
  fixed: Rgb;
  gradient: Rgb[];
}

export interface Config {
  version: number;
  language: Language | null;
  light: LightConfig;
  displays: Record<string, DisplayMode>;
  mainDisplay: string | null;
  source: Source;
  desk: Desk;
  lyricsOnline: boolean;
  browserToken: string;
  localFolders: string[];
  shortcuts: Shortcuts;
  launchAtLogin: boolean;
  power: Power;
  seenVersion: string;
}

export type Source = 'auto' | 'spotify' | 'appleMusic' | 'browser' | 'local';

export interface Power {
  optimized: boolean;
  calmOnBattery: boolean;
  stepAside: boolean;
  debug: boolean;
}

export interface Shortcuts {
  playPause: string;
  next: string;
  previous: string;
  clearDesk: string;
}

export interface Desk {
  player: boolean;
  skin: string;
  clear: boolean;
  playerPlace: { display: string; x: number; y: number } | null;
  lyrics: boolean;
  lyricStyle: string;
  wallpaper: boolean;
  videoFolder: string | null;
  coversOnline: boolean;
  youtubeKey: string;
}

export interface SettingsState {
  config: Config;
  resolvedLanguage: Language;
  appVersion: string;
}

export interface Display {
  name: string;
  width: number;
  height: number;
  primary: boolean;
}

/** Calls `show` with the settings now and after every change. Returns a function that stops this. */
export async function followSettings(show: (state: SettingsState) => void): Promise<() => void> {
  const stop = await listen<SettingsState>('settings', (event) => show(event.payload));
  show(await invoke<SettingsState>('get_settings'));
  return stop;
}

export const toHex = (color: Rgb): string => '#' + color.map((v) => v.toString(16).padStart(2, '0')).join('');

export const fromHex = (hex: string): Rgb => {
  const value = parseInt(hex.slice(1), 16);
  return [(value >> 16) & 255, (value >> 8) & 255, value & 255];
};
