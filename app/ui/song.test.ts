import { expect, test } from 'vitest';
import { clock, positionAt, type Song } from './song';

const song: Song = {
  title: '',
  artist: '',
  album: '',
  durationMs: 10_000,
  positionMs: 2_000,
  isPlaying: true,
  sourceId: '',
};

test('position moves while playing and stops at the end', () => {
  expect(positionAt(song, 100, 1_100)).toBe(3_000);
  expect(positionAt(song, 100, 99_999)).toBe(10_000);
  expect(positionAt({ ...song, isPlaying: false }, 100, 9_000)).toBe(2_000);
});

test('clock shows minutes and seconds', () => {
  expect(clock(0)).toBe('0:00');
  expect(clock(206_627)).toBe('3:26');
});
