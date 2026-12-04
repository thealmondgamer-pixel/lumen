<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { LogicalSize } from '@tauri-apps/api/dpi';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount } from 'svelte';
  import { FollowSong } from './follow.svelte';
  import { flowOffset, loadPlayed, remember, savePlayed, shrink, type Played } from './history';
  import { t, type Key } from './i18n';
  import { followSettings, type SettingsState } from './settings';
  import { skinName, skinStyle, type Skin } from './skins';
  import { clock } from './song';

  const SOURCES = ['auto', 'spotify', 'appleMusic', 'browser', 'local'] as const;
  const ICONS = {
    play: 'M8 5v14l11-7z',
    pause: 'M6 5h4v14H6zM14 5h4v14h-4z',
    next: 'M6 6l8.5 6L6 18zM16 6h2v12h-2z',
    previous: 'M6 6h2v12H6zM9.5 12L18 6v12z',
    search:
      'M15.5 14h-.8l-.3-.3A6.5 6.5 0 1 0 14 15.5l.3.3v.8l5 5 1.5-1.5zm-6 0a4.5 4.5 0 1 1 0-9 4.5 4.5 0 0 1 0 9z',
    moon: 'M12 3a9 9 0 1 0 9 9 7 7 0 0 1-9-9z',
    source: 'M12 3v10.6A4 4 0 1 0 14 17V7h4V3z',
  };

  let settings = $state<SettingsState>();
  let skins = $state<Skin[]>([]);
  let follow = $state<FollowSong>();
  let menu = $state<'' | 'source' | 'search'>('');
  let query = $state('');
  let error = $state('');
  let played = $state<Played[]>(loadPlayed());
  let now = $state(new Date());

  const language = $derived(settings?.resolvedLanguage ?? 'en');
  const tr = (key: Key) => t(language, key);
  const skin = $derived(skins.find((s) => s.id === settings?.config.desk.skin) ?? skins[0]);
  const song = $derived(follow?.song);
  const progress = $derived(song?.durationMs ? (follow?.position ?? 0) / song.durationMs : 0);

  $effect(() => {
    if (skin) void getCurrentWindow().setSize(new LogicalSize(skin.width, skin.height));
  });

  // Each new song, and its cover once it loads, goes to the top of the recent list.
  $effect(() => {
    const title = song?.title;
    const artist = song?.artist ?? '';
    const cover = follow?.cover ?? '';
    if (!title) return;
    void shrink(cover)
      .catch(() => '')
      .then((small) => {
        played = remember(played, { title, artist, cover: small });
        savePlayed(played);
      });
  });

  // Just the hours and minutes, like "2:30", with no AM or PM.
  const time = $derived(
    new Intl.DateTimeFormat(language, { hour: 'numeric', minute: '2-digit' })
      .formatToParts(now)
      .filter((part) => part.type !== 'dayPeriod')
      .map((part) => part.value)
      .join('')
      .trim(),
  );
  const day = $derived(
    now.toLocaleDateString(language, { weekday: 'short', month: 'short', day: 'numeric' }),
  );

  /** Plays an old song again by searching for it in the current source. */
  const playAgain = (p: Played) => run(() => invoke('search', { query: `${p.title} ${p.artist}`.trim() }));

  async function run(action: () => Promise<unknown>) {
    try {
      await action();
      error = '';
    } catch (e) {
      error = String(e);
    }
  }

  const press = (type: 'playPause' | 'next' | 'previous') =>
    run(() => invoke('control', { command: { type } }));

  function seek(event: MouseEvent & { currentTarget: HTMLElement }) {
    if (!song?.durationMs) return;
    const box = event.currentTarget.getBoundingClientRect();
    const ms = Math.round(((event.clientX - box.left) / box.width) * song.durationMs);
    void run(() => invoke('control', { command: { type: 'seek', ms } }));
  }

  function save(change: (state: SettingsState) => SettingsState['config']) {
    if (settings) {
      const config = change(settings);
      void run(() => invoke('set_config', { config }));
    }
  }

  function search(event: SubmitEvent) {
    event.preventDefault();
    if (!query.trim()) return;
    void run(() => invoke('search', { query }));
    menu = '';
    query = '';
  }

  onMount(() => {
    follow = new FollowSong();
    const stop = followSettings((next) => (settings = next));
    void invoke<Skin[]>('get_skins').then((list) => (skins = list));
    const ticker = setInterval(() => (now = new Date()), 5000);
    return () => {
      clearInterval(ticker);
      follow?.stop();
      void stop.then((off) => off());
    };
  });
</script>

{#snippet icon(path: string)}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>
{/snippet}

{#snippet art(kind: string)}
  {#if follow?.cover}
    <img class="art {kind}" src={follow.cover} alt={tr('song.cover')} />
  {:else}
    <!-- A stand-in cover, so every skin keeps its shape without one. -->
    <div class="art placeholder {kind}" data-tauri-drag-region>{@render icon(ICONS.source)}</div>
  {/if}
{/snippet}

{#snippet controls()}
  <div class="controls">
    <button
      onclick={() => press('previous')}
      title={tr('player.previous')}
      aria-label={tr('player.previous')}
    >
      {@render icon(ICONS.previous)}
    </button>
    <button
      class="main"
      onclick={() => press('playPause')}
      title={tr(song?.isPlaying ? 'player.pause' : 'player.play')}
      aria-label={tr(song?.isPlaying ? 'player.pause' : 'player.play')}
    >
      {@render icon(song?.isPlaying ? ICONS.pause : ICONS.play)}
    </button>
    <button onclick={() => press('next')} title={tr('player.next')} aria-label={tr('player.next')}>
      {@render icon(ICONS.next)}
    </button>
  </div>
{/snippet}

{#snippet tools()}
  <div class="tools">
    <button
      onclick={() => (menu = menu === 'source' ? '' : 'source')}
      title={tr('player.source')}
      aria-label={tr('player.source')}
      aria-expanded={menu === 'source'}
    >
      {@render icon(ICONS.source)}
    </button>
    <button
      onclick={() => (menu = menu === 'search' ? '' : 'search')}
      title={tr('player.search')}
      aria-label={tr('player.search')}
      aria-expanded={menu === 'search'}
    >
      {@render icon(ICONS.search)}
    </button>
    <button
      onclick={() => save((s) => ({ ...s.config, desk: { ...s.config.desk, clear: true } }))}
      title={tr('player.clearDesk')}
      aria-label={tr('player.clearDesk')}
    >
      {@render icon(ICONS.moon)}
    </button>
  </div>
{/snippet}

{#snippet progressBar()}
  <div
    class="progress"
    role="slider"
    tabindex="0"
    aria-label={tr('player.seek')}
    aria-valuemin={0}
    aria-valuemax={Math.round((song?.durationMs ?? 0) / 1000)}
    aria-valuenow={Math.round((follow?.position ?? 0) / 1000)}
    aria-valuetext={clock(follow?.position ?? 0)}
    onclick={seek}
    onkeydown={(e) => {
      if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
        const ms = Math.max(0, (follow?.position ?? 0) + (e.key === 'ArrowLeft' ? -5000 : 5000));
        void run(() => invoke('control', { command: { type: 'seek', ms } }));
      }
    }}
  >
    <div style:width={`${progress * 100}%`}></div>
  </div>
{/snippet}

{#if skin && settings}
  <div class="player {skin.layout}" style={skinStyle(skin)} data-tauri-drag-region>
    {#if follow?.cover}<img class="glass" src={follow.cover} alt="" />{/if}
    <div class="tint" data-tauri-drag-region></div>

    {#if skin.layout === 'stage'}
      <div class="clock" data-tauri-drag-region>
        <p class="day">{day}</p>
        <p class="time">{time}</p>
      </div>

      <nav class="recent" aria-label={tr('player.recent')}>
        <p class="heading">{tr('player.recent')}</p>
        {#each played as p, i (p.title + p.artist)}
          <button
            class:now={i === 0}
            onclick={() => (i === 0 ? press('playPause') : playAgain(p))}
            title={i === 0 ? '' : tr('player.playAgain')}
          >
            {#if p.cover}<img src={p.cover} alt="" />{:else}<span class="thumb"></span>{/if}
            <span class="words"><b>{p.title}</b><small>{p.artist}</small></span>
          </button>
        {/each}
      </nav>

      <div class="flow" data-tauri-drag-region>
        {#each played.slice(0, 7) as p, i (p.title + p.artist)}
          {@const at = flowOffset(i)}
          <button
            class="cover"
            class:middle={at === 0}
            style:--at={at}
            style:--far={Math.min(Math.abs(at), 3)}
            style:--side={Math.sign(at)}
            style:z-index={10 - Math.abs(at)}
            onclick={() => (at === 0 ? press('playPause') : playAgain(p))}
            title={`${p.title} — ${p.artist}`}
          >
            {#if i === 0 && follow?.cover}
              <img src={follow.cover} alt={tr('song.cover')} />
            {:else if p.cover}
              <img src={p.cover} alt="" />
            {:else}
              <span class="thumb"></span>
            {/if}
            <span class="label"><b>{p.title}</b><small>{p.artist}</small></span>
          </button>
        {:else}
          <div class="cover middle">{@render art('')}</div>
        {/each}
      </div>
      <div class="dots" aria-hidden="true">
        {#each played.slice(0, 7) as p, i (p.title + p.artist)}<span class:lit={i === 0}></span>{/each}
      </div>

      <div class="dock">
        {@render controls()}
        {@render art('small')}
        <div class="text">
          <p class="title">{song?.title ?? tr('player.nothing')}</p>
          <p class="artist">{song?.artist ?? ''}{song?.album ? ` — ${song.album}` : ''}</p>
          {@render progressBar()}
        </div>
        {@render tools()}
      </div>
    {:else if skin.layout === 'tile'}
      {@render art('fill')}
      <div class="overlay">
        <p class="title">{song?.title ?? tr('player.nothing')}</p>
        {@render controls()}
      </div>
    {:else if skin.layout === 'dial'}
      <div class="ring" style:--progress={progress} data-tauri-drag-region>
        {@render art('round')}
      </div>
      <div class="overlay">
        <p class="title">{song?.title ?? tr('player.nothing')}</p>
        <p class="artist">{song?.artist ?? ''}</p>
        {@render controls()}
      </div>
    {:else}
      {@render art('')}
      <div class="text" data-tauri-drag-region>
        <p class="title">{song?.title ?? tr('player.nothing')}</p>
        <p class="artist">{song?.artist ?? ''}</p>
        {#if skin.layout === 'card'}
          {@render progressBar()}
          <p class="time">
            {clock(follow?.position ?? 0)}{song?.durationMs ? ` / ${clock(song.durationMs)}` : ''}
          </p>
        {/if}
      </div>
      {@render controls()}
    {/if}
    <!-- The stage keeps its tools in its bar. -->
    {#if skin.layout !== 'stage'}{@render tools()}{/if}

    {#if menu === 'source'}
      <div class="menu" role="menu">
        {#each SOURCES as source (source)}
          <button
            role="menuitemradio"
            aria-checked={settings.config.source === source}
            onclick={() => {
              save((s) => ({ ...s.config, source }));
              menu = '';
            }}
          >
            {tr(`source.${source}`)}
          </button>
        {/each}
      </div>
    {:else if menu === 'search'}
      <form class="menu" onsubmit={search}>
        <label>
          <span>{tr('player.searchIn')} {tr(`source.${settings.config.source}`)}</span>
          <!-- svelte-ignore a11y_autofocus -->
          <input bind:value={query} maxlength="200" autofocus />
        </label>
      </form>
    {/if}
    {#if error}<p class="error" role="alert" title={error}>!</p>{/if}
    <span class="skin-name">{skinName(skin, language)}</span>
  </div>
{/if}

<style>
  :global(body) {
    font:
      13px/1.35 system-ui,
      sans-serif;
    user-select: none;
  }
  .player {
    position: relative;
    box-sizing: border-box;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
    border-radius: var(--radius);
    color: var(--text);
    background: var(--panel);
    display: flex;
  }
  /* The cover, blurred, makes the glass. */
  .glass {
    position: absolute;
    inset: -40px;
    width: calc(100% + 80px);
    height: calc(100% + 80px);
    object-fit: cover;
    filter: blur(32px) saturate(1.4);
    opacity: 0.55;
    pointer-events: none;
  }
  .tint {
    position: absolute;
    inset: 0;
    background: var(--panel);
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: var(--radius);
  }
  .player > :not(.glass, .tint) {
    position: relative;
  }
  p {
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .title {
    font-weight: 650;
    font-size: 1.05em;
  }
  .artist,
  .time {
    opacity: 0.75;
  }
  button {
    border: 0;
    background: transparent;
    color: inherit;
    padding: 6px;
    border-radius: 50%;
    cursor: pointer;
    display: grid;
    place-items: center;
  }
  button:hover,
  button:focus-visible {
    background: rgba(255, 255, 255, 0.14);
  }
  button:focus-visible,
  .progress:focus-visible {
    outline: 2px solid var(--accent);
  }
  svg {
    width: 20px;
    height: 20px;
    fill: currentColor;
  }
  .controls {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
  }
  .controls .main svg {
    width: 30px;
    height: 30px;
    color: var(--accent);
  }
  .tools {
    position: absolute !important;
    display: flex;
    gap: 2px;
  }
  .tools svg {
    width: 16px;
    height: 16px;
  }
  .progress {
    height: 6px;
    margin: 12px 0 6px;
    border-radius: 3px;
    background: rgba(255, 255, 255, 0.18);
    cursor: pointer;
  }
  .progress div {
    height: 100%;
    border-radius: 3px;
    background: var(--accent);
  }
  .art {
    object-fit: cover;
    pointer-events: none;
  }
  .art.placeholder {
    display: grid;
    place-items: center;
    pointer-events: auto;
    background: linear-gradient(135deg, var(--accent), rgba(255, 255, 255, 0.08)) #1c1d22;
  }
  .art.placeholder svg {
    width: 34%;
    height: 34%;
    opacity: 0.6;
  }

  /* Big card: cover on top, text and buttons below. */
  .card {
    flex-direction: column;
    padding: 22px;
    gap: 14px;
  }
  .card .art {
    width: 100%;
    aspect-ratio: 1;
    border-radius: 14px;
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.35);
  }
  .card .text {
    min-width: 0;
  }
  .card .tools {
    top: 8px;
    right: 10px;
  }
  .card .tools {
    opacity: 0;
    transition: opacity 0.2s;
  }
  .player:hover .tools,
  .player:focus-within .tools {
    opacity: 1;
  }

  /* Slim bar: one row. */
  .bar {
    align-items: center;
    padding: 8px 14px 8px 8px;
    gap: 10px;
  }
  .bar .art {
    width: 58px;
    height: 58px;
    border-radius: 50%;
  }
  .bar .text {
    flex: 1;
    min-width: 0;
  }
  .bar .tools {
    position: static !important;
  }

  /* Round dial: cover in a progress ring. */
  .dial {
    align-items: center;
    justify-content: center;
  }
  .ring {
    position: absolute !important;
    inset: 10px;
    border-radius: 50%;
    background: conic-gradient(var(--accent) calc(var(--progress) * 1turn), rgba(255, 255, 255, 0.15) 0);
    display: grid;
    place-items: center;
  }
  .art.round {
    width: calc(100% - 12px);
    height: calc(100% - 12px);
    border-radius: 50%;
    filter: brightness(0.55);
  }
  .dial .overlay {
    position: absolute !important;
    inset: 0;
    margin: auto;
    width: 64%;
    height: 64%;
  }
  .dial .overlay,
  .tile .overlay {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    max-width: 70%;
    gap: 2px;
  }
  .dial .tools {
    bottom: 34px;
    left: 0;
    right: 0;
    justify-content: center;
  }

  /* Cover tile: the cover fills the tile, buttons show on hover. */
  .tile .art.fill {
    position: absolute !important;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .tile .overlay {
    position: absolute !important;
    inset: 0;
    max-width: none;
    padding: 12px;
    background: rgba(0, 0, 0, 0.5);
    opacity: 0;
    transition: opacity 0.2s;
  }
  .tile:hover .overlay,
  .tile:focus-within .overlay {
    opacity: 1;
  }
  .tile .tools {
    top: 6px;
    right: 6px;
    opacity: 0;
  }

  /* Menus open above everything else on the player. */
  .menu {
    position: absolute !important;
    z-index: 10;
    left: 10px;
    right: 10px;
    bottom: 10px;
    max-height: calc(100% - 20px);
    overflow: auto;
    padding: 6px;
    border-radius: 12px;
    background: rgba(16, 17, 22, 0.94);
    display: flex;
    flex-direction: column;
  }
  .menu button {
    border-radius: 8px;
    justify-items: start;
    padding: 7px 10px;
  }
  .menu [aria-checked='true'] {
    color: var(--accent);
    font-weight: 650;
  }
  .menu label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 4px;
  }
  .menu input {
    font: inherit;
    padding: 6px 8px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.25);
    background: rgba(0, 0, 0, 0.3);
    color: inherit;
  }
  .error {
    position: absolute !important;
    top: 6px;
    left: 10px;
    color: #ff8a7a;
    font-weight: 700;
  }
  .skin-name {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  /* Stage: a see-through scene. Only the bar and the list are glass. */
  .stage {
    background: transparent;
    display: block;
  }
  .stage > .glass,
  .stage > .tint {
    display: none;
  }
  /* Beats the shared `position: relative` rule above: every stage part has its own place. */
  .player.stage > * {
    position: absolute;
  }
  .stage .clock {
    position: absolute;
    top: 8px;
    left: 0;
    right: 0;
    text-align: center;
    pointer-events: none;
    text-shadow: 0 4px 24px rgba(0, 0, 0, 0.5);
  }
  .stage {
    font-family: 'Segoe UI Variable Text', 'SF Pro Text', system-ui, sans-serif;
  }
  .stage .day {
    font-size: 14px;
    font-weight: 600;
    color: var(--accent);
    opacity: 1;
  }
  /* Tall, thin, narrow numbers. Bahnschrift comes with Windows; the others are Mac fonts. */
  .stage .time {
    font-family: Bahnschrift, 'DIN Condensed', 'Avenir Next Condensed', sans-serif;
    font-stretch: condensed;
    font-variation-settings: 'wdth' 75;
    font-weight: 300;
    font-size: 132px;
    line-height: 0.95;
    letter-spacing: -0.02em;
    background: linear-gradient(180deg, #f6c58d 0%, var(--accent) 55%, #9a5b2c 100%);
    background-clip: text;
    color: transparent;
    filter: drop-shadow(0 4px 18px rgba(0, 0, 0, 0.55));
    opacity: 1;
  }
  .recent {
    position: absolute;
    left: 16px;
    top: 150px;
    width: 230px;
    max-height: 330px;
    overflow: auto;
    padding: 0 8px 8px;
    border-radius: 16px;
    background: var(--panel);
    backdrop-filter: blur(18px);
    border: 1px solid rgba(255, 255, 255, 0.12);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .recent {
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.3) transparent;
  }
  /* The heading stays at the top while the list scrolls. */
  .recent .heading {
    position: sticky;
    top: 0;
    z-index: 1;
    margin: 0 -8px;
    padding: 10px 14px 6px;
    font-weight: 700;
    background: rgba(14, 16, 22, 0.85);
  }
  .recent button {
    display: flex;
    justify-content: flex-start;
    align-items: center;
    gap: 8px;
    border-radius: 10px;
    padding: 4px 6px;
    text-align: left;
  }
  .recent button.now {
    background: color-mix(in srgb, var(--accent) 30%, transparent);
  }
  .recent img,
  .recent .thumb {
    width: 32px;
    height: 32px;
    border-radius: 6px;
    flex: none;
    object-fit: cover;
  }
  .thumb {
    display: block;
    background: linear-gradient(135deg, var(--accent), #1c1d22);
  }
  .words,
  .label {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .words b,
  .words small,
  .label b,
  .label small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .words small,
  .label small {
    opacity: 0.7;
  }
  .flow {
    position: absolute;
    left: 260px;
    right: 20px;
    top: 160px;
    height: 300px;
    perspective: 1000px;
  }
  /* Glass cards fanned out from the middle: side cards turn steeply toward the centre and overlap. */
  .flow .cover {
    position: absolute;
    left: 50%;
    top: 34px;
    width: 160px;
    margin-left: -80px;
    padding: 7px 7px 9px;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 7px;
    border-radius: 14px;
    background: var(--panel);
    backdrop-filter: blur(16px);
    border: 1px solid rgba(255, 255, 255, 0.16);
    transform: translateX(calc(var(--at) * 92px + var(--side) * 46px)) translateZ(calc(var(--far) * -70px))
      rotateY(calc(var(--side) * -48deg));
    transition: transform 0.5s ease;
    box-shadow: 0 18px 40px rgba(0, 0, 0, 0.55);
  }
  .flow .cover.middle {
    width: 196px;
    top: 10px;
    margin-left: -98px;
    border-radius: 18px;
    border-color: rgba(255, 255, 255, 0.3);
  }
  .flow .cover img,
  .flow .cover .thumb,
  .flow .cover .art {
    width: 100%;
    aspect-ratio: 1;
    height: auto;
    object-fit: cover;
    border-radius: 9px;
  }
  .flow .label {
    text-align: center;
    font-size: 11px;
  }
  .flow .middle .label {
    font-size: 13px;
  }
  .dots {
    position: absolute;
    top: 480px;
    left: 260px;
    right: 20px;
    display: flex;
    justify-content: center;
    gap: 6px;
  }
  .dots span {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.35);
  }
  .dots .lit {
    background: var(--accent);
  }
  .dock {
    position: absolute;
    left: 50%;
    bottom: 16px;
    transform: translateX(-50%);
    width: 760px;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 14px;
    border-radius: 999px;
    background: var(--panel);
    backdrop-filter: blur(22px) saturate(1.3);
    border: 1px solid rgba(255, 255, 255, 0.14);
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.4);
  }
  .dock .art.small {
    width: 42px;
    height: 42px;
    border-radius: 8px;
    flex: none;
  }
  .dock .text {
    flex: 1;
    min-width: 0;
  }
  .dock .progress {
    height: 4px;
    margin: 6px 0 0;
  }
  .dock .tools {
    position: static !important;
  }
  .stage .menu {
    left: auto;
    right: 30px;
    bottom: 84px;
    width: 280px;
    max-height: 300px;
  }
  @media (prefers-reduced-motion: reduce) {
    * {
      transition: none !important;
    }
  }
</style>
