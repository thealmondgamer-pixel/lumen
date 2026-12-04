<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import type { Key } from './i18n';
  import { fromHex, toHex, type Config, type Display, type DisplayMode, type LightConfig } from './settings';

  let { config, tr, save }: { config: Config; tr: (key: Key) => string; save: (next: Config) => void } =
    $props();

  const sliders = [
    ['thickness', 60, 1],
    ['glow', 300, 1],
    ['brightness', 1.5, 0.05],
    ['saturation', 2, 0.05],
    ['motion', 2, 0.05],
    ['flow', 4, 0.1],
    ['corner', 120, 1],
  ] as const;

  let displays = $state<Display[]>([]);
  onMount(() => {
    const load = async () => (displays = await invoke<Display[]>('get_displays'));
    void load();
    // Displays can be plugged in while the window is open.
    const timer = setInterval(load, 2000);
    return () => clearInterval(timer);
  });

  const light = $derived(config.light);
  const change = (part: Partial<LightConfig>) => save({ ...config, light: { ...config.light, ...part } });
  const setColor = (index: number, hex: string) =>
    change({ gradient: light.gradient.map((c, i) => (i === index ? fromHex(hex) : c)) });
  const setMode = (name: string, mode: string) =>
    save({ ...config, displays: { ...config.displays, [name]: mode as DisplayMode } });
</script>

<section>
  <h2>{tr('light.heading')}</h2>
  <label>
    <span>{tr('light.enabled')}</span>
    <input
      type="checkbox"
      checked={light.enabled}
      onchange={(e) => change({ enabled: e.currentTarget.checked })}
    />
  </label>
  {#each sliders as [name, max, step] (name)}
    <label>
      <span>{tr(`light.${name}`)}</span>
      <input
        type="range"
        min="0"
        {max}
        {step}
        value={light[name]}
        onchange={(e) => change({ [name]: e.currentTarget.valueAsNumber })}
      />
    </label>
  {/each}
  <label>
    <span>{tr('light.colors')}</span>
    <select
      value={light.colorMode}
      onchange={(e) => change({ colorMode: e.currentTarget.value as LightConfig['colorMode'] })}
    >
      <option value="album">{tr('light.album')}</option>
      <option value="fixed">{tr('light.fixed')}</option>
      <option value="gradient">{tr('light.gradient')}</option>
    </select>
  </label>
  {#if light.colorMode === 'fixed'}
    <label>
      <span>{tr('light.color')}</span>
      <input
        type="color"
        value={toHex(light.fixed)}
        onchange={(e) => change({ fixed: fromHex(e.currentTarget.value) })}
      />
    </label>
  {:else if light.colorMode === 'gradient'}
    <div class="colors">
      {#each light.gradient as color, i (i)}
        <input
          type="color"
          aria-label={`${tr('light.color')} ${i + 1}`}
          value={toHex(color)}
          onchange={(e) => setColor(i, e.currentTarget.value)}
        />
      {/each}
      <button
        disabled={light.gradient.length >= 5}
        onclick={() => change({ gradient: [...light.gradient, [255, 255, 255]] })}
      >
        {tr('light.addColor')}
      </button>
      <button
        disabled={light.gradient.length <= 1}
        onclick={() => change({ gradient: light.gradient.slice(0, -1) })}
      >
        {tr('light.removeColor')}
      </button>
    </div>
  {/if}
</section>

<section>
  <h2>{tr('displays.heading')}</h2>
  {#each displays as display, i (display.name)}
    <label>
      <span>{i + 1}: {display.width} × {display.height}</span>
      <select
        value={config.displays[display.name] ?? 'on'}
        onchange={(e) => setMode(display.name, e.currentTarget.value)}
      >
        <option value="on">{tr('displays.on')}</option>
        <option value="calm">{tr('displays.calm')}</option>
        <option value="off">{tr('displays.off')}</option>
      </select>
    </label>
  {/each}
  <label>
    <span>{tr('displays.main')}</span>
    <select
      value={config.mainDisplay ?? ''}
      onchange={(e) => save({ ...config, mainDisplay: e.currentTarget.value || null })}
    >
      <option value="">{tr('displays.mainAuto')}</option>
      {#each displays as display, i (display.name)}
        <option value={display.name}>{i + 1}: {display.width} × {display.height}</option>
      {/each}
    </select>
  </label>
</section>

<style>
  .colors {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin: 0.25rem 0;
  }
</style>
