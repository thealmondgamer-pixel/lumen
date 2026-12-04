export interface Song {
  title: string;
  artist: string;
  album: string;
  durationMs: number;
  positionMs: number;
  isPlaying: boolean;
  sourceId: string;
}

/** The position now, worked out from when the song info arrived. */
export function positionAt(song: Song, receivedAt: number, now: number): number {
  const position = song.positionMs + (song.isPlaying ? Math.max(0, now - receivedAt) : 0);
  return song.durationMs > 0 ? Math.min(position, song.durationMs) : position;
}

export function clock(ms: number): string {
  const seconds = Math.floor(ms / 1000);
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
}
