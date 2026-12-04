<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { t, type Key, type Language } from './i18n';
  import DeskSettings from './DeskSettings.svelte';
  import LightSettings from './LightSettings.svelte';
  import LyricsSettings from './LyricsSettings.svelte';
  import LocalFiles from './LocalFiles.svelte';
  import ShortcutSettings from './ShortcutSettings.svelte';
  import PowerSettings from './PowerSettings.svelte';
  import NowPlaying from './NowPlaying.svelte';
  import Welcome from './Welcome.svelte';
  import { followSettings, type Config, type SettingsState } from './settings';

  let settings = $state<SettingsState>();
  let error = $state('');
  const language = $derived(settings?.resolvedLanguage ?? 'en');
  const tr = (key: Key) => t(language, key);

  $effect(() => {
    document.documentElement.lang = language;
  });

  async function save(config: Config) {
    const before = settings;
    // Show it at once, so a second quick change builds on this one.
    if (settings) settings = { ...settings, config };
    try {
      await invoke('set_config', { config });
      error = '';
    } catch (e) {
      settings = before;
      error = String(e);
    }
  }

  onMount(() => {
    const stop = followSettings((next) => (settings = next));
    stop.catch((e: unknown) => (error = String(e)));
    return () => void stop.then((off) => off());
  });
</script>

<main>
  <h1>Lumen</h1>
  {#if error}<p role="alert">{tr('settings.error')} {error}</p>{/if}
  {#if settings}
    {@const config = settings.config}
    <Welcome {config} {tr} {save} version={settings.appVersion} />
    <NowPlaying {tr} />
    <DeskSettings {config} {tr} {save} {language} />
    <LyricsSettings {config} {tr} {save} {language} />
    <LocalFiles {tr} />
    <ShortcutSettings {config} {tr} {save} />
    <PowerSettings {config} {tr} {save} />
    <LightSettings {config} {tr} {save} />
    <section>
      <label>
        <span>{tr('settings.language')}</span>
        <select
          value={config.language ?? 'auto'}
          onchange={(e) => {
            const value = e.currentTarget.value;
            void save({ ...config, language: value === 'auto' ? null : (value as Language) });
          }}
        >
          <option value="auto">{tr('settings.languageAuto')}</option>
          <option value="en">English</option>
          <option value="es">Español</option>
        </select>
      </label>
    </section>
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
    accent-color: light-dark(#8a5200, #f2b45a);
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
  main :global(section) {
    margin-bottom: 1.5rem;
  }
  main :global(h2) {
    margin: 0 0 0.5rem;
    font-size: 1rem;
    font-weight: 600;
  }
  main :global(label) {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
    min-height: 2.2rem;
  }
  main :global(select),
  main :global(button) {
    font: inherit;
    padding: 0.3rem 0.5rem;
  }
  .note {
    opacity: 0.8;
  }
</style>
