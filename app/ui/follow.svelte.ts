import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { positionAt, type Song } from './song';

/** The current song and cover, kept up to date. Call `stop` when done. */
export class FollowSong {
  song = $state<Song | null>(null);
  cover = $state('');
  now = $state(0);
  private receivedAt = 0;
  private update = 0;
  private stopped = false;
  private unlisten: Promise<() => void>;
  private timer: ReturnType<typeof setInterval>;

  constructor() {
    this.unlisten = listen<Song | null>('song', (event) => void this.show(event.payload));
    void this.unlisten.then(async () => {
      const before = this.update;
      const first = await invoke<Song | null>('get_song');
      if (!this.stopped && this.update === before) await this.show(first);
    });
    this.timer = setInterval(() => {
      if (this.song?.isPlaying) this.now = performance.now();
    }, 250);
  }

  /** Where the song is now, in milliseconds. */
  get position(): number {
    return this.song ? positionAt(this.song, this.receivedAt, this.now) : 0;
  }

  private async show(next: Song | null) {
    const mine = ++this.update;
    this.song = next;
    this.receivedAt = this.now = performance.now();
    const bytes = next ? await invoke<ArrayBuffer>('get_art') : new ArrayBuffer(0);
    // A newer song may have arrived while the cover was loading.
    if (mine !== this.update || this.stopped) return;
    URL.revokeObjectURL(this.cover);
    this.cover = bytes.byteLength ? URL.createObjectURL(new Blob([bytes])) : '';
  }

  stop() {
    this.stopped = true;
    clearInterval(this.timer);
    URL.revokeObjectURL(this.cover);
    void this.unlisten.then((off) => off());
  }
}
