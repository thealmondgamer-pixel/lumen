<script lang="ts">
  import type { Key } from './i18n';
  import { shortcutFrom, shortcutLabel } from './keys';
  import type { Config, Shortcuts } from './settings';

  let { config, tr, save }: { config: Config; tr: (key: Key) => string; save: (next: Config) => void } =
    $props();

  const actions: [keyof Shortcuts, Key][] = [
    ['playPause', 'keys.playPause'],
    ['next', 'keys.next'],
    ['previous', 'keys.previous'],
    ['clearDesk', 'keys.clearDesk'],
  ];

  function record(action: keyof Shortcuts, e: KeyboardEvent) {
    if (e.code === 'Tab') return;
    e.preventDefault();
    const value = e.code === 'Backspace' || e.code === 'Delete' ? '' : shortcutFrom(e);
    if (value !== null) save({ ...config, shortcuts: { ...config.shortcuts, [action]: value } });
  }
</script>

<section>
  <h2>{tr('keys.heading')}</h2>
  <small>{tr('keys.help')}</small>
  {#each actions as [action, label] (action)}
    <label>
      <span>{tr(label)}</span>
      <input
        readonly
        value={config.shortcuts[action] ? shortcutLabel(config.shortcuts[action]) : tr('keys.off')}
        onkeydown={(e) => record(action, e)}
      />
    </label>
  {/each}
  <label>
    <span>{tr('keys.login')}</span>
    <input
      type="checkbox"
      checked={config.launchAtLogin}
      onchange={(e) => save({ ...config, launchAtLogin: e.currentTarget.checked })}
    />
  </label>
</section>
