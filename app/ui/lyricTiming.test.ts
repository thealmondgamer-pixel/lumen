import { describe, expect, it, test } from 'vitest';
import { currentLine, lineProgress, posterRows, wordsSung } from './lyricTiming';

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

describe('posterRows', () => {
  it('puts short words in pairs and long words alone', () => {
    const rows = posterRows('you just a leaser, baby');
    expect(rows.map((r) => r.map((w) => w.text).join(' '))).toEqual(['you just', 'a leaser,', 'baby']);
    expect(rows[1]?.[1]?.at).toBe(3);
    expect(posterRows('  ')).toEqual([]);
  });
});

describe('wordsSung', () => {
  it('shows the first word at once and all of them by 80%', () => {
    expect(wordsSung(5, 0)).toBe(1);
    expect(wordsSung(5, 0.4)).toBe(3);
    expect(wordsSung(5, 0.8)).toBe(5);
    expect(wordsSung(5, 1)).toBe(5);
  });
});
