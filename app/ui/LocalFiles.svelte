<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { open } from '@tauri-apps/plugin-dialog';
  import { onMount } from 'svelte';
  import type { Key } from './i18n';

  let { tr }: { tr: (key: Key) => string } = $props();

  interface Track {
    path: string;
    title: string;
    artist: string;
    album: string;
    durationMs: number;
  }
  interface Library {
    folders: string[];
    tracks: Track[];
    current: number | null;
    scanning: boolean;
  }
  /** Long lists are cut so the page stays quick. */
  const SHOWN = 300;

  let library = $state<Library>();

  onMount(() => {
    void invoke<Library>('get_library').then((value) => (library ??= value));
    const stopLibrary = listen<Library>('library', (e) => (library = e.payload));
    // The app keeps only real folders, so dropped files are ignored.
    const stopDrop = getCurrentWebview().onDragDropEvent((e) => {
      if (e.payload.type === 'drop') void invoke('add_folders', { paths: e.payload.paths });
    });
    return () => {
      void stopLibrary.then((off) => off());
      void stopDrop.then((off) => off());
    };
  });

  async function pick() {
    const chosen = await open({ directory: true, multiple: true });
    if (chosen) void invoke('add_folders', { paths: Array.isArray(chosen) ? chosen : [chosen] });
  }
</script>

<section>
  <h2>{tr('local.heading')}</h2>
  <div class="row">
    <button onclick={pick}>{tr('local.add')}</button>
    <small>{tr('local.drop')}</small>
  </div>
  {#if library}
    <ul class="folders">
      {#each library.folders as folder (folder)}
        <li>
          <span title={folder}>{folder}</span>
          <button onclick={() => void invoke('remove_folder', { path: folder })}>{tr('local.remove')}</button>
        </li>
      {/each}
    </ul>
    {#if library.scanning}
      <p>{tr('local.scanning')}</p>
    {:else if !library.tracks.length}
      <p>{tr('local.empty')}</p>
    {:else}
      <p>{library.tracks.length} {tr('local.count')}</p>
      <ol class="tracks">
        {#each library.tracks.slice(0, SHOWN) as track, i (track.path)}
          <li>
            <button class:now={library.current === i} onclick={() => void invoke('play_track', { index: i })}>
              {track.title}{track.artist ? ` — ${track.artist}` : ''}
            </button>
          </li>
        {/each}
      </ol>
      {#if library.tracks.length > SHOWN}<small>
          +{library.tracks.length - SHOWN}
          {tr('local.more')}
        </small>{/if}
    {/if}
  {/if}
</section>

<style>
  .row,
  .folders li {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
  .folders {
    list-style: none;
    padding: 0;
  }
  .folders span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tracks {
    max-height: 14rem;
    overflow: auto;
    padding-left: 2rem;
  }
  .tracks button {
    all: unset;
    cursor: pointer;
  }
  .tracks button:hover,
  .tracks button:focus-visible {
    text-decoration: underline;
  }
  .now {
    font-weight: 700;
  }
</style>
