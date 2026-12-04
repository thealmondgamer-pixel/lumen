import type { LightConfig, Rgb } from './settings';

/** Sent by Rust about 60 times a second while music plays. */
export interface Beat {
  energy: number;
  beat: number;
  bands: number[];
  bpm: number;
}

/** Used when no sound can be heard, for example on macOS for now. */
export const STEADY: Beat = { energy: 0.5, beat: 0, bands: [0, 0, 0, 0], bpm: 0 };

export interface LightState {
  fade: number;
  flow: number;
  pulse: number;
}

const FADE_SECONDS = 1.5;
/** Seconds for the colors to go around the screen once, at normal speed. */
const TURN_SECONDS = 40;
const DEFAULT_COLORS: Rgb[] = [
  [242, 180, 90],
  [226, 102, 79],
  [47, 163, 154],
];

export function colorsFor(light: LightConfig, palette: Rgb[]): Rgb[] {
  if (light.colorMode === 'fixed') return [light.fixed];
  if (light.colorMode === 'gradient') return light.gradient;
  return palette.length ? palette : DEFAULT_COLORS;
}

/** Moves the light on by `seconds`. */
export function advance(
  state: LightState,
  seconds: number,
  light: LightConfig,
  playing: boolean,
  calm: boolean,
  sound: Beat,
): LightState {
  const step = seconds / FADE_SECONDS;
  const fade = playing ? Math.min(1, state.fade + step) : Math.max(0, state.fade - step);
  const pulse = calm ? 0 : Math.min(1, sound.beat * light.motion);
  // Quiet parts drift slowly. Loud parts and beats push the light on.
  const speed = calm ? 0.25 : 0.4 + 1.2 * sound.energy * light.motion + 4 * pulse;
  // The fade slows the flow too, so a pause eases to a stop.
  const flow = (state.flow + (seconds / TURN_SECONDS) * light.flow * speed * fade) % 1;
  return { fade, flow, pulse };
}
