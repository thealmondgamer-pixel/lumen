<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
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
</section>

<style>
  .token {
    font:
      12px ui-monospace,
      monospace;
    width: 18rem;
  }
</style>
