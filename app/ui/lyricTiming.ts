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
