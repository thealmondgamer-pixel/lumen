<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import type { Key, Language } from './i18n';
  import type { Config } from './settings';

  let {
    config,
    tr,
    save,
    language,
  }: { config: Config; tr: (key: Key) => string; save: (next: Config) => void; language: Language } =
    $props();

  interface Style {
    id: string;
    name: Record<string, string>;
  }
  let styles = $state<Style[]>([]);
  let offset = $state(0);
  let hasSong = $state(false);

  onMount(() => {
    void invoke<Style[]>('get_lyric_styles').then((list) => (styles = list));
    const show = (value: { key: string; offsetMs: number }) => {
      offset = value.offsetMs;
      hasSong = value.key !== '';
    };
    void invoke<{ key: string; offsetMs: number }>('get_lyrics').then(show);
    const stop = listen<{ key: string; offsetMs: number }>('lyrics', (e) => show(e.payload));
    return () => void stop.then((off) => off());
  });

  const move = (deltaMs: number) => void invoke('change_lyrics_offset', { deltaMs });
</script>

<section>
  <h2>{tr('lyrics.heading')}</h2>
  <label>
    <span>{tr('lyrics.show')}</span>
    <input
      type="checkbox"
      checked={config.desk.lyrics}
      onchange={(e) => save({ ...config, desk: { ...config.desk, lyrics: e.currentTarget.checked } })}
    />
  </label>
  <label>
    <span>{tr('lyrics.style')}</span>
    <select
      value={config.desk.lyricStyle}
      onchange={(e) => save({ ...config, desk: { ...config.desk, lyricStyle: e.currentTarget.value } })}
    >
      {#each styles as style (style.id)}
        <option value={style.id}>{style.name[language] ?? style.name.en}</option>
      {/each}
    </select>
  </label>
  <label>
    <span>{tr('lyrics.online')}</span>
    <input
      type="checkbox"
      checked={config.lyricsOnline}
      onchange={(e) => save({ ...config, lyricsOnline: e.currentTarget.checked })}
    />
  </label>
  {#if hasSong}
    <div class="timing">
      <span>{tr('lyrics.timing')}: {offset > 0 ? '+' : ''}{(offset / 1000).toFixed(2)} s</span>
      <button onclick={() => move(-250)}>{tr('lyrics.later')}</button>
      <button onclick={() => move(250)}>{tr('lyrics.sooner')}</button>
    </div>
  {/if}
</section>

<style>
  .timing {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
  .timing span {
    flex: 1;
  }
</style>
