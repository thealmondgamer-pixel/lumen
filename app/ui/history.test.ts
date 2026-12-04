import { describe, expect, it } from 'vitest';
import { flowOffset, MAX_PLAYED, remember, type Played } from './history';

const song = (title: string, cover = ''): Played => ({ title, artist: 'A', cover });

describe('remember', () => {
  it('puts the newest song first, once, and keeps its old cover', () => {
    let list = remember([], song('one', 'c1'));
    list = remember(list, song('two'));
    list = remember(list, song('one'));
    expect(list.map((p) => p.title)).toEqual(['one', 'two']);
    expect(list[0]?.cover).toBe('c1');
  });

  it('keeps at most a dozen songs', () => {
    let list: Played[] = [];
    for (let i = 0; i < 20; i++) list = remember(list, song(String(i)));
    expect(list).toHaveLength(MAX_PLAYED);
  });
});

it('spreads the cover flow out from the middle', () => {
  expect([0, 1, 2, 3, 4].map(flowOffset)).toEqual([0, -1, 1, -2, 2]);
});
