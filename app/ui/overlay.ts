import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { Light } from './light';
import { advance, colorsFor, STEADY, type Beat, type LightState } from './motion';
import { followSettings, type Config, type DisplayMode, type Rgb } from './settings';
import type { Song } from './song';

const canvas = document.querySelector('canvas');
if (!canvas) throw new Error('the page has no canvas');
const light = new Light(canvas);
const calmer = matchMedia('(prefers-reduced-motion: reduce)');

let config: Config | undefined;
let palette: Rgb[] = [];
let mode: DisplayMode = 'on';
let playing = false;
let state: LightState = { fade: 0, flow: 0, pulse: 0 };
let sound: Beat = STEADY;
let heardAt = 0;
let request = 0;
let last = 0;

function frame(now: number) {
  request = 0;
  if (!config) return;
  // After a stall, do not jump.
  const seconds = last ? Math.min((now - last) / 1000, 0.1) : 0;
  last = now;
  const calm = mode === 'calm' || calmer.matches;
  // Without beats for a while (no capture), drift steadily.
  if (now - heardAt > 1000) sound = STEADY;
  state = advance(state, seconds, config.light, playing, calm, sound);
  light.draw({ ...config.light, ...state, colors: colorsFor(config.light, palette) });
  if (state.fade > 0 || playing) wake();
  else last = 0;
}

function wake() {
  if (!request) request = requestAnimationFrame(frame);
}

async function show(song: Song | null) {
  playing = song?.isPlaying ?? false;
  wake();
  palette = await invoke<Rgb[]>('get_palette');
}

async function main() {
  await followSettings((next) => {
    config = next.config;
    void invoke<DisplayMode>('get_display_mode').then((value) => {
      mode = value;
      wake();
    });
  });
  await listen<Beat>('beat', (event) => {
    sound = event.payload;
    heardAt = performance.now();
  });
  await listen<Song | null>('song', (event) => void show(event.payload));
  await show(await invoke<Song | null>('get_song'));
}

void main();
