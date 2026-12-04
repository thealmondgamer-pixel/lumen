<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { onMount } from 'svelte';
  import type { Key, Language } from './i18n';
  import type { Config, Desk, Source } from './settings';
  import { skinName, type Skin } from './skins';

  let {
    config,
    tr,
    save,
    language,
  }: { config: Config; tr: (key: Key) => string; save: (next: Config) => void; language: Language } =
    $props();

  const SOURCES: Source[] = ['auto', 'spotify', 'appleMusic', 'browser', 'local'];
  let skins = $state<Skin[]>([]);
  onMount(() => void invoke<Skin[]>('get_skins').then((list) => (skins = list)));

  const change = (part: Partial<Desk>) => save({ ...config, desk: { ...config.desk, ...part } });

  async function pickVideos() {
    const folder = await open({ directory: true });
    if (typeof folder === 'string') change({ videoFolder: folder });
  }
</script>

<section>
  <h2>{tr('desk.heading')}</h2>
  <label>
    <span>{tr('player.source')}</span>
    <select
      value={config.source}
      onchange={(e) => save({ ...config, source: e.currentTarget.value as Source })}
    >
      {#each SOURCES as source (source)}
        <option value={source}>{tr(`source.${source}`)}</option>
      {/each}
    </select>
  </label>
  {#if config.source === 'browser' || config.source === 'auto'}
    <label>
      <span>{tr('browser.token')}</span>
      <input class="token" readonly value={config.browserToken} onfocus={(e) => e.currentTarget.select()} />
    </label>
  {/if}
  <label>
    <span>{tr('desk.player')}</span>
    <input
      type="checkbox"
      checked={config.desk.player}
      onchange={(e) => change({ player: e.currentTarget.checked })}
    />
  </label>
  <label>
    <span>{tr('desk.skin')}</span>
    <select value={config.desk.skin} onchange={(e) => change({ skin: e.currentTarget.value })}>
      {#each skins as skin (skin.id)}
        <option value={skin.id}>{skinName(skin, language)}</option>
      {/each}
    </select>
  </label>
  <label>
    <span>{tr('desk.clear')}</span>
    <input
      type="checkbox"
      checked={config.desk.clear}
      onchange={(e) => change({ clear: e.currentTarget.checked })}
    />
  </label>
  <label>
    <span>{tr('desk.wallpaper')}</span>
    <input
      type="checkbox"
      checked={config.desk.wallpaper}
      onchange={(e) => change({ wallpaper: e.currentTarget.checked })}
    />
  </label>
  {#if config.desk.wallpaper}
    <div class="videos">
      <span>{tr('desk.videoFolder')}: {config.desk.videoFolder ?? tr('desk.videoFolderDefault')}</span>
      <button onclick={pickVideos}>{tr('desk.videoFolderPick')}</button>
    </div>
    <small>{tr('desk.videoHelp')}</small>
    <label>
      <span>{tr('desk.youtubeKey')}</span>
      <input
        class="token"
        type="password"
        autocomplete="off"
        spellcheck="false"
        maxlength="100"
        value={config.desk.youtubeKey}
        onchange={(e) => change({ youtubeKey: e.currentTarget.value.trim() })}
      />
    </label>
    <small>{tr('desk.youtubeHelp')}</small>
  {/if}
  <!-- The stage's cover flow uses the albums too, so this shows even with the wallpaper off. -->
  <label>
    <span>{tr('desk.coversOnline')}</span>
    <input
      type="checkbox"
      checked={config.desk.coversOnline}
      onchange={(e) => change({ coversOnline: e.currentTarget.checked })}
    />
  </label>
</section>

<style>
  .videos {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
  .videos span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .token {
    font:
      12px ui-monospace,
      monospace;
    width: 18rem;
  }
</style>
