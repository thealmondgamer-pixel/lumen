export interface Line {
  atMs: number;
  text: string;
}

/** Index of the line playing at `ms`, or -1 before the first line. */
export function currentLine(lines: Line[], ms: number): number {
  let low = 0;
  let high = lines.length;
  while (low < high) {
    const mid = (low + high) >> 1;
    if ((lines[mid]?.atMs ?? 0) <= ms) low = mid + 1;
    else high = mid;
  }
  return low - 1;
}

/** How far through line `index` the song is, 0 to 1. The last line counts as 4 seconds long. */
export function lineProgress(lines: Line[], index: number, ms: number): number {
  const line = lines[index];
  if (!line) return 0;
  const end = lines[index + 1]?.atMs ?? line.atMs + 4000;
  return Math.min(1, Math.max(0, (ms - line.atMs) / Math.max(1, end - line.atMs)));
}

/** A word of the line and where it sits in the line. */
export interface Word {
  text: string;
  at: number;
}

/** Splits a line into short rows, like a poster: at most two words and about ten letters a row. */
export function posterRows(text: string): Word[][] {
  const rows: Word[][] = [];
  text
    .split(/\s+/)
    .filter(Boolean)
    .forEach((word, at) => {
      const row = rows[rows.length - 1];
      const letters = row?.reduce((sum, w) => sum + w.text.length, 0) ?? 0;
      if (row && row.length < 2 && letters + word.length <= 10) row.push({ text: word, at });
      else rows.push([{ text: word, at }]);
    });
  return rows;
}

/** How many words of a line have been sung, when words come at an even pace in the first 80%. */
export function wordsSung(count: number, progress: number): number {
  return Math.min(count, Math.floor((progress / 0.8) * count) + 1);
}
