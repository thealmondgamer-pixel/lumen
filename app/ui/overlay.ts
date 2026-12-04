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
let onBattery = false;
/** Frame times of the last second, for the debug overlay. */
const frames: number[] = [];
const debug = document.getElementById('debug');

/** The optimized mode: 30 frames a second and calm motion. */
function saving(): boolean {
  return !!config && (config.power.optimized || (config.power.calmOnBattery && onBattery));
}

function frame(now: number) {
  request = 0;
  if (!config) return;
  // At 30 frames a second, skip every other screen refresh.
  if (saving() && last && now - last < 30) {
    wake();
    return;
  }
  frames.push(now);
  while (frames.length && (frames[0] ?? now) < now - 1000) frames.shift();
  // After a stall, do not jump.
  const seconds = last ? Math.min((now - last) / 1000, 0.1) : 0;
  last = now;
  const calm = mode === 'calm' || calmer.matches || saving();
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

interface Power {
  onBattery: boolean;
  fullscreen: boolean;
}
interface Stats {
  cpuPercent: number;
  memoryMb: number;
  source: string;
}

async function showDebug() {
  if (!debug) return;
  if (!config?.power.debug) {
    debug.textContent = '';
    return;
  }
  const stats = await invoke<Stats>('get_stats');
  debug.textContent = [
    `fps    ${frames.length}${saving() ? ' (saving power)' : ''}`,
    `cpu    ${stats.cpuPercent.toFixed(1)}%`,
    `memory ${stats.memoryMb.toFixed(0)} MB`,
    `source ${stats.source || '-'}`,
    `beat   ${sound.beat.toFixed(2)}  bpm ${sound.bpm ? sound.bpm.toFixed(0) : '-'}`,
    `energy ${sound.energy.toFixed(2)}`,
  ].join('\n');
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
  onBattery = (await invoke<Power>('get_power')).onBattery;
  await listen<Power>('power', (event) => {
    onBattery = event.payload.onBattery;
    wake();
  });
  setInterval(() => void showDebug(), 1000);
  await show(await invoke<Song | null>('get_song'));
}

void main();
