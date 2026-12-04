<script lang="ts">
  import type { Key } from './i18n';
  import type { Config, Power } from './settings';

  let { config, tr, save }: { config: Config; tr: (key: Key) => string; save: (next: Config) => void } =
    $props();

  const options: [keyof Power, Key][] = [
    ['optimized', 'power.optimized'],
    ['calmOnBattery', 'power.calmOnBattery'],
    ['stepAside', 'power.stepAside'],
    ['debug', 'power.debug'],
  ];
</script>

<section>
  <h2>{tr('power.heading')}</h2>
  {#each options as [option, label] (option)}
    <label>
      <span>{tr(label)}</span>
      <input
        type="checkbox"
        checked={config.power[option]}
        onchange={(e) => save({ ...config, power: { ...config.power, [option]: e.currentTarget.checked } })}
      />
    </label>
  {/each}
</section>
