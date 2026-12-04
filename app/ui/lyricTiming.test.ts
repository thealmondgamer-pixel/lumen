import { expect, test } from 'vitest';
import { currentLine, lineProgress } from './lyricTiming';

const lines = [
  { atMs: 1000, text: 'a' },
  { atMs: 3000, text: 'b' },
  { atMs: 5000, text: 'c' },
];

test('finds the current line', () => {
  expect(currentLine(lines, 0)).toBe(-1);
  expect(currentLine(lines, 1000)).toBe(0);
  expect(currentLine(lines, 4999)).toBe(1);
  expect(currentLine(lines, 99999)).toBe(2);
  expect(currentLine([], 5)).toBe(-1);
});

test('progress through a line', () => {
  expect(lineProgress(lines, 0, 2000)).toBe(0.5);
  expect(lineProgress(lines, 2, 7000)).toBe(0.5);
  expect(lineProgress(lines, 1, 0)).toBe(0);
  expect(lineProgress(lines, 9, 0)).toBe(0);
});
