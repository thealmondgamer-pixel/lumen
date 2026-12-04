/** Songs heard lately, newest first, for the stage's list and cover flow. */
export interface Played {
  title: string;
  artist: string;
  /** A small JPEG data address, so it survives a restart. Empty when there is no cover. */
  cover: string;
}

export const MAX_PLAYED = 12;
const KEY = 'lumen.played';

/** Puts the song first. A song already in the list moves up and keeps its cover if the new one has none. */
export function remember(list: Played[], song: Played): Played[] {
  const same = (p: Played) => p.title === song.title && p.artist === song.artist;
  const cover = song.cover || list.find(same)?.cover || '';
  return [{ ...song, cover }, ...list.filter((p) => !same(p))].slice(0, MAX_PLAYED);
}

/** Where card `i` sits in the cover flow: 0 in the middle, then left, right, left, right. */
export const flowOffset = (i: number): number => (i === 0 ? 0 : i % 2 ? -(i + 1) / 2 : i / 2);

export function loadPlayed(): Played[] {
  try {
    const list: unknown = JSON.parse(localStorage.getItem(KEY) ?? '[]');
    return Array.isArray(list) ? (list as Played[]).slice(0, MAX_PLAYED) : [];
  } catch {
    return [];
  }
}

export function savePlayed(list: Played[]) {
  try {
    localStorage.setItem(KEY, JSON.stringify(list));
  } catch {
    // Storage full: the list just stays in memory.
  }
}

/** Shrinks a cover to a square JPEG data address. */
export async function shrink(src: string, size = 240): Promise<string> {
  if (!src) return '';
  const image = new Image();
  image.src = src;
  await image.decode();
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = size;
  canvas.getContext('2d')?.drawImage(image, 0, 0, size, size);
  return canvas.toDataURL('image/jpeg', 0.8);
}
