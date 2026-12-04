import { expect, test } from 'vitest';
import { advance, colorsFor } from './motion';
import { fromHex, toHex, type LightConfig } from './settings';

const light: LightConfig = {
  enabled: true,
  thickness: 1,
  glow: 1,
  brightness: 1,
  saturation: 1,
  motion: 1,
  flow: 1,
  corner: 0,
  colorMode: 'album',
  fixed: [1, 2, 3],
  gradient: [[4, 5, 6]],
};
const start = { fade: 1, flow: 0, pulse: 0 };

test('a pause fades the light out in 1.5 seconds and stops the flow', () => {
  let state = start;
  for (let i = 0; i < 91; i++) state = advance(state, 1 / 60, light, false, false, 0);
  expect(state.fade).toBe(0);
  expect(advance(state, 1, light, false, false, 1).flow).toBe(state.flow);
});

test('calm ignores the beat and moves slower', () => {
  const calm = advance(start, 1, light, true, true, 1);
  expect(calm.pulse).toBe(0);
  expect(calm.flow).toBeLessThan(advance(start, 1, light, true, false, 0).flow);
});

test('a beat makes the light flow faster', () => {
  const quiet = advance(start, 1, light, true, false, 0);
  expect(advance(start, 1, light, true, false, 1).flow).toBeGreaterThan(quiet.flow);
});

test('color modes', () => {
  expect(colorsFor(light, [[9, 9, 9]])).toEqual([[9, 9, 9]]);
  expect(colorsFor(light, []).length).toBeGreaterThan(1);
  expect(colorsFor({ ...light, colorMode: 'fixed' }, [])).toEqual([[1, 2, 3]]);
  expect(colorsFor({ ...light, colorMode: 'gradient' }, [])).toEqual([[4, 5, 6]]);
});

test('hex colors round trip', () => {
  expect(toHex([242, 5, 90])).toBe('#f2055a');
  expect(fromHex('#f2055a')).toEqual([242, 5, 90]);
});
