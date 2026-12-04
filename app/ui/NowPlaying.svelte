<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import type { Key } from './i18n';
  import { clock, positionAt, type Song } from './song';

  let { tr }: { tr: (key: Key) => string } = $props();

  let song = $state<Song | null>(null);
  let receivedAt = $state(0);
  let now = $state(0);
  let cover = $state('');
  let update = 0;

  async function show(next: Song | null) {
    const mine = ++update;
    song = next;
    receivedAt = now = performance.now();
    const bytes = next ? await invoke<ArrayBuffer>('get_art') : new ArrayBuffer(0);
    // A newer song may have arrived while the cover was loading.
    if (mine !== update) return;
    URL.revokeObjectURL(cover);
    cover = bytes.byteLength ? URL.createObjectURL(new Blob([bytes])) : '';
  }

  onMount(() => {
    let stopped = false;
    const ready = listen<Song | null>('song', (event) => void show(event.payload));
    void ready.then(async () => {
      const before = update;
      const first = await invoke<Song | null>('get_song');
      if (!stopped && update === before) await show(first);
    });
    const timer = setInterval(() => {
      if (song?.isPlaying) now = performance.now();
    }, 500);
    return () => {
      stopped = true;
      clearInterval(timer);
      URL.revokeObjectURL(cover);
      void ready.then((stop) => stop());
    };
  });
</script>

<section>
  <h2>{tr('song.heading')}</h2>
  {#if song}
    <div class="row">
      {#if cover}<img src={cover} alt={tr('song.cover')} />{/if}
      <div>
        <p class="title">{song.title}</p>
        <p>{song.artist}</p>
        <p>{song.album}</p>
        <p>
          {tr(song.isPlaying ? 'song.playing' : 'song.paused')}
          {clock(positionAt(song, receivedAt, now))}{song.durationMs ? ` / ${clock(song.durationMs)}` : ''}
        </p>
      </div>
    </div>
  {:else}
    <p>{tr('song.none')}</p>
  {/if}
</section>

<style>
  section {
    margin-bottom: 1.5rem;
  }
  h2 {
    margin: 0 0 0.5rem;
    font-size: 1rem;
    font-weight: 600;
  }
  .row {
    display: flex;
    gap: 1rem;
  }
  .row > div {
    min-width: 0;
  }
  img {
    width: 96px;
    height: 96px;
    object-fit: cover;
    border-radius: 6px;
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .title {
    font-weight: 600;
  }
</style>
