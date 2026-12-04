<script lang="ts">
  import type { Key } from './i18n';
  import type { Config } from './settings';

  let {
    config,
    tr,
    save,
    version,
  }: { config: Config; tr: (key: Key) => string; save: (next: Config) => void; version: string } = $props();

  const first = $derived(config.seenVersion === '');
</script>

{#if config.seenVersion !== version}
  <section class="welcome">
    <h2>{tr(first ? 'welcome.heading' : 'whatsNew.heading')}</h2>
    {#if first}
      <p>{tr('welcome.text')}</p>
      <p>{tr('welcome.privacy')}</p>
    {:else}
      <p>{tr('whatsNew.text')}</p>
    {/if}
    <button onclick={() => save({ ...config, seenVersion: version })}>{tr('welcome.ok')}</button>
  </section>
{/if}

<style>
  .welcome {
    padding: 1rem;
    border-radius: 0.75rem;
    background: color-mix(in srgb, currentColor 8%, transparent);
  }
</style>
