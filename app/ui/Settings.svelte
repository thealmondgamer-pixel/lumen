<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import NowPlaying from './NowPlaying.svelte';
  import { t, type Key, type Language } from './i18n';

  interface Config {
    version: number;
    language: Language | null;
  }
  interface SettingsState {
    config: Config;
    resolvedLanguage: Language;
    appVersion: string;
  }

  let settings = $state<SettingsState>();
  let error = $state('');
  const language = $derived(settings?.resolvedLanguage ?? 'en');
  const tr = (key: Key) => t(language, key);

  $effect(() => {
    document.documentElement.lang = language;
  });

  async function run(command: string, args?: Record<string, unknown>) {
    try {
      settings = await invoke<SettingsState>(command, args);
      error = '';
    } catch (e) {
      error = String(e);
    }
  }

  onMount(() => run('get_settings'));
</script>

<main>
  <h1>Lumen</h1>
  {#if error}<p role="alert">{tr('settings.error')} {error}</p>{/if}
  <NowPlaying {tr} />
  {#if settings}
    <label>
      <span>{tr('settings.language')}</span>
      <select
        value={settings.config.language ?? 'auto'}
        onchange={(e) =>
          run('set_language', {
            language: e.currentTarget.value === 'auto' ? null : e.currentTarget.value,
          })}
      >
        <option value="auto">{tr('settings.languageAuto')}</option>
        <option value="en">English</option>
        <option value="es">Español</option>
      </select>
    </label>
    <p class="note">{tr('settings.privacy')}</p>
    <p class="note">{tr('settings.version')} {settings.appVersion}</p>
  {/if}
</main>

<style>
  :global(:root) {
    color-scheme: light dark;
    font:
      14px/1.5 system-ui,
      sans-serif;
    background: light-dark(#f7f4ee, #16181d);
    color: light-dark(#22242a, #ece8df);
  }
  main {
    max-width: 32rem;
    margin: 0 auto;
    padding: 1.5rem;
  }
  h1 {
    margin: 0 0 1.25rem;
    font-size: 1.5rem;
    font-weight: 600;
    color: light-dark(#8a5200, #f2b45a);
  }
  label {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
  }
  select {
    font: inherit;
    padding: 0.3rem 0.5rem;
  }
  .note {
    opacity: 0.8;
  }
</style>
