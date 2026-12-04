import type { LightConfig, Rgb } from './settings';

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
  beat: number,
): LightState {
  const step = seconds / FADE_SECONDS;
  const fade = playing ? Math.min(1, state.fade + step) : Math.max(0, state.fade - step);
  const pulse = calm ? 0 : Math.min(1, beat * light.motion);
  const speed = calm ? 0.25 : 1 + 4 * pulse;
  // The fade slows the flow too, so a pause eases to a stop.
  const flow = (state.flow + (seconds / TURN_SECONDS) * light.flow * speed * fade) % 1;
  return { fade, flow, pulse };
}
