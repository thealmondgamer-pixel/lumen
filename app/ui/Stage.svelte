<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import type { FollowSong } from './follow.svelte';
  import { flowOffset, loadPlayed, remember, savePlayed, shrink, type Played } from './history';
  import type { Key } from './i18n';
  import { EMPTY_SCENE, type Scene } from './scene';
  import type { Config, SettingsState, Source } from './settings';

  let {
    follow,
    settings,
    tr,
    language,
  }: { follow: FollowSong; settings: SettingsState; tr: (key: Key) => string; language: string } = $props();

  const SOURCES: Source[] = ['auto', 'spotify', 'appleMusic', 'browser', 'local'];
  /** The source button's color, like each app's own. */
  const SOURCE_COLORS: Record<Source, string> = {
    auto: 'var(--accent)',
    spotify: '#1db954',
    appleMusic: '#fa2d48',
    browser: '#e3342f',
    local: 'var(--accent)',
  };
  const ICONS = {
    play: 'M8 5v14l11-7z',
    pause: 'M6 5h4v14H6zM14 5h4v14h-4z',
    next: 'M3 18l8.5-6L3 6zm9-12v12l8.5-6z',
    previous: 'M12 18V6l-8.5 6zm.5-6l8.5 6V6z',
    search:
      'M15.5 14h-.8l-.3-.3A6.5 6.5 0 1 0 14 15.5l.3.3v.8l5 5 1.5-1.5zm-6 0a4.5 4.5 0 1 1 0-9 4.5 4.5 0 0 1 0 9z',
    moon: 'M12 3a9 9 0 1 0 9 9 7 7 0 0 1-9-9z',
    note: 'M12 3v10.6A4 4 0 1 0 14 17V7h4V3z',
    lyrics: 'M4 4h16v12H8l-4 4zm3 4v2h10V8zm0 4v2h7v-2z',
    hide: 'M5 16h3v3h2v-5H5zm3-8H5v2h5V5H8zm6 11h2v-3h3v-2h-5zm2-11V5h-2v5h5V8z',
  };
  /** Cards in the cover flow: the song in the middle, then up to this many on the sides. */
  const SIDE_CARDS = 6;

  let played = $state<Played[]>(loadPlayed());
  let scene = $state<Scene>(EMPTY_SCENE);
  let broken = $state<string[]>([]);
  let now = $state(new Date());
  let menu = $state<'' | 'source' | 'search'>('');
  let query = $state('');
  let error = $state('');

  const song = $derived(follow.song);
  const config = $derived(settings.config);
  const progress = $derived(song?.durationMs ? follow.position / song.durationMs : 0);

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

  interface Card {
    title: string;
    subtitle: string;
    cover: string;
    /** What to search for to play it. Empty for the song that is playing. */
    query: string;
  }

  // The middle card is the song. The sides are the artist's other albums,
  // or the recent songs when the albums are not known.
  const cards = $derived.by((): Card[] => {
    const artist = song?.artist ?? '';
    const middle: Card = {
      title: song?.title ?? tr('player.nothing'),
      subtitle: artist,
      cover: follow.cover,
      query: '',
    };
    const sameAlbum = (title: string) => title.toLowerCase() === (song?.album ?? '').toLowerCase();
    const albums = scene.albums
      .filter((a) => !broken.includes(a.cover) && !sameAlbum(a.title))
      .map((a) => ({ title: a.title, subtitle: artist, cover: a.cover, query: `${artist} ${a.title}` }));
    const recent = played
      .slice(1)
      .map((p) => ({ title: p.title, subtitle: p.artist, cover: p.cover, query: `${p.title} ${p.artist}` }));
    return [middle, ...(albums.length ? albums : recent).slice(0, SIDE_CARDS)];
  });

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
  const play = (text: string) => run(() => invoke('search', { query: text.trim() }));
  const save = (change: (config: Config) => Config) =>
    run(() => invoke('set_config', { config: change(config) }));

  function seek(event: MouseEvent & { currentTarget: HTMLElement }) {
    if (!song?.durationMs) return;
    const box = event.currentTarget.getBoundingClientRect();
    const ms = Math.round(((event.clientX - box.left) / box.width) * song.durationMs);
    void run(() => invoke('control', { command: { type: 'seek', ms } }));
  }

  function search(event: SubmitEvent) {
    event.preventDefault();
    if (!query.trim()) return;
    void play(query);
    menu = '';
    query = '';
  }

  // Each new song, and its cover once it loads, goes to the top of the recent list.
  $effect(() => {
    const title = song?.title;
    const artist = song?.artist ?? '';
    const cover = follow.cover;
    if (!title) return;
    void shrink(cover)
      .catch(() => '')
      .then((small) => {
        played = remember(played, { title, artist, cover: small });
        savePlayed(played);
      });
  });

  onMount(() => {
    void invoke<Scene>('get_scene').then((value) => (scene = value));
    const stop = listen<Scene>('scene', (e) => (scene = e.payload));
    const ticker = setInterval(() => (now = new Date()), 5000);
    return () => {
      clearInterval(ticker);
      void stop.then((off) => off());
    };
  });
</script>

{#snippet icon(path: string)}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>
{/snippet}

<div class="stage" data-tauri-drag-region>
  <div class="clock" data-tauri-drag-region>
    <p class="day">{day}</p>
    <p class="time">{time}</p>
  </div>

  <nav class="recent" aria-label={tr('player.recent')}>
    <div class="heading">
      <span class="stack" aria-hidden="true">
        {#each played.slice(0, 2) as p (p.title + p.artist)}
          {#if p.cover}<img src={p.cover} alt="" />{:else}<span class="thumb"></span>{/if}
        {/each}
      </span>
      <span class="words"><b>{tr('player.recent')}</b><small>{tr('player.recentHelp')}</small></span>
    </div>
    {#each played as p, i (p.title + p.artist)}
      <button
        class="row"
        class:now={i === 0}
        onclick={() => (i === 0 ? press('playPause') : play(`${p.title} ${p.artist}`))}
        title={i === 0 ? '' : tr('player.playAgain')}
      >
        {#if p.cover}<img src={p.cover} alt="" />{:else}<span class="thumb"></span>{/if}
        <span class="words"><b>{p.title}</b><small>{p.artist}</small></span>
        {#if i === 0}{@render icon(song?.isPlaying ? ICONS.pause : ICONS.play)}{/if}
      </button>
    {/each}
  </nav>

  <div class="flow" data-tauri-drag-region>
    {#each cards as card, i (card.query || 'now')}
      {@const at = flowOffset(i)}
      <button
        class="card"
        class:middle={at === 0}
        style:--at={at}
        style:--far={Math.min(Math.abs(at), 4)}
        style:--side={Math.sign(at)}
        style:z-index={20 - Math.abs(at)}
        onclick={() => (card.query ? play(card.query) : press('playPause'))}
        title={card.query ? tr('player.playAgain') : ''}
      >
        {#if card.cover}
          <img
            src={card.cover}
            alt={at === 0 ? tr('song.cover') : ''}
            onerror={() => (broken = [...broken, card.cover])}
          />
        {:else}
          <span class="thumb">{@render icon(ICONS.note)}</span>
        {/if}
        <span class="words"><b>{card.title}</b><small>{card.subtitle}</small></span>
      </button>
    {/each}
  </div>

  <div class="under">
    <div class="dots" aria-hidden="true">
      {#each cards as card, i (card.query || 'now')}<span class:lit={i === 0}></span>{/each}
    </div>
    <div class="tools">
      <button
        onclick={() => (menu = menu === 'search' ? '' : 'search')}
        title={tr('player.search')}
        aria-label={tr('player.search')}
        aria-expanded={menu === 'search'}
      >
        {@render icon(ICONS.search)}
      </button>
      <button
        onclick={() => save((c) => ({ ...c, desk: { ...c.desk, player: false } }))}
        title={tr('desk.player')}
        aria-label={tr('desk.player')}
      >
        {@render icon(ICONS.hide)}
      </button>
    </div>
  </div>

  <div class="bar">
    <button
      class="source"
      style:background={SOURCE_COLORS[config.source]}
      onclick={() => (menu = menu === 'source' ? '' : 'source')}
      title={tr('player.source')}
      aria-label={tr('player.source')}
      aria-expanded={menu === 'source'}
    >
      {@render icon(ICONS.note)}
    </button>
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

    {#if follow.cover}<img class="art" src={follow.cover} alt="" />{:else}<span class="art thumb"></span>{/if}
    <div class="text">
      <p class="title">{song?.title ?? tr('player.nothing')}</p>
      <p class="artist">{song?.artist ?? ''}{song?.album ? ` — ${song.album}` : ''}</p>
      <div
        class="progress"
        role="slider"
        tabindex="0"
        aria-label={tr('player.seek')}
        aria-valuemin={0}
        aria-valuemax={Math.round((song?.durationMs ?? 0) / 1000)}
        aria-valuenow={Math.round(follow.position / 1000)}
        onclick={seek}
        onkeydown={(e) => {
          if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
            const ms = Math.max(0, follow.position + (e.key === 'ArrowLeft' ? -5000 : 5000));
            void run(() => invoke('control', { command: { type: 'seek', ms } }));
          }
        }}
      >
        <div style:width={`${progress * 100}%`}></div>
      </div>
    </div>

    <button
      class:on={config.desk.lyrics}
      onclick={() => save((c) => ({ ...c, desk: { ...c.desk, lyrics: !c.desk.lyrics } }))}
      title={tr('lyrics.show')}
      aria-label={tr('lyrics.show')}
      aria-pressed={config.desk.lyrics}
    >
      {@render icon(ICONS.lyrics)}
    </button>
    <button
      onclick={() => save((c) => ({ ...c, desk: { ...c.desk, clear: true } }))}
      title={tr('player.clearDesk')}
      aria-label={tr('player.clearDesk')}
    >
      {@render icon(ICONS.moon)}
    </button>
  </div>

  {#if menu === 'source'}
    <div class="menu left" role="menu">
      {#each SOURCES as source (source)}
        <button
          role="menuitemradio"
          aria-checked={config.source === source}
          onclick={() => {
            void save((c) => ({ ...c, source }));
            menu = '';
          }}
        >
          <span class="dot" style:background={SOURCE_COLORS[source]}></span>{tr(`source.${source}`)}
        </button>
      {/each}
    </div>
  {:else if menu === 'search'}
    <form class="menu right" onsubmit={search}>
      <label>
        <span>{tr('player.searchIn')} {tr(`source.${config.source}`)}</span>
        <!-- svelte-ignore a11y_autofocus -->
        <input bind:value={query} maxlength="200" autofocus />
      </label>
    </form>
  {/if}
  {#if error}<p class="error" role="alert" title={error}>!</p>{/if}
</div>

<style>
  /* The window is 1100 × 800. The left column holds the list, the right one everything else. */
  .stage {
    position: absolute;
    inset: 0;
    font-family: 'Segoe UI Variable Text', 'SF Pro Text', system-ui, sans-serif;
    color: var(--text);
    --right: 300px;
  }
  p {
    margin: 0;
  }
  b,
  small,
  p {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  button {
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    padding: 6px;
    border-radius: 50%;
    cursor: pointer;
    display: grid;
    place-items: center;
  }
  button:focus-visible,
  .progress:focus-visible {
    outline: 2px solid var(--accent);
  }
  svg {
    width: 18px;
    height: 18px;
    fill: currentColor;
  }
  .thumb {
    display: grid;
    place-items: center;
    background: linear-gradient(135deg, var(--accent), #1c1d22);
  }
  .words {
    display: flex;
    flex-direction: column;
    min-width: 0;
    text-align: left;
  }
  .words small {
    opacity: 0.65;
  }

  /* Clock: tall, thin, narrow bronze numbers over the cover flow. */
  .clock {
    position: absolute;
    top: 8px;
    left: var(--right);
    right: 20px;
    text-align: center;
    pointer-events: none;
  }
  .day {
    font-size: 13px;
    font-weight: 600;
    opacity: 0.9;
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.6);
  }
  /* Bahnschrift comes with Windows; the others are Mac fonts. Stretched up to look extra tall. */
  .time {
    display: inline-block;
    font-family: Bahnschrift, 'DIN Condensed', 'Avenir Next Condensed', sans-serif;
    font-stretch: condensed;
    font-variation-settings: 'wdth' 75;
    font-weight: 300;
    font-size: 140px;
    line-height: 1;
    letter-spacing: -0.03em;
    transform: scaleY(1.5);
    transform-origin: top center;
    background: linear-gradient(180deg, #f3c08a 0%, var(--accent) 50%, #8f522a 100%);
    background-clip: text;
    color: transparent;
    filter: drop-shadow(0 4px 16px rgba(0, 0, 0, 0.6));
  }

  /* Continue playing: songs float without a box, turned a little, and fade out at the bottom. */
  .recent {
    position: absolute;
    left: 16px;
    top: 200px;
    width: 270px;
    height: 470px;
    overflow: auto;
    scrollbar-width: none;
    transform: perspective(900px) rotateY(14deg);
    transform-origin: left center;
    mask-image: linear-gradient(to bottom, #000 65%, transparent);
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 4px 18px 40px 4px;
  }
  .recent .heading {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 6px 10px;
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.6);
  }
  .recent .heading b {
    font-size: 15px;
  }
  .recent .heading small {
    font-size: 11px;
  }
  .stack {
    position: relative;
    width: 34px;
    height: 34px;
    flex: none;
  }
  .stack > * {
    position: absolute;
    width: 26px;
    height: 26px;
    border-radius: 5px;
    object-fit: cover;
    box-shadow: 0 2px 6px rgba(0, 0, 0, 0.5);
  }
  .stack > :first-child {
    right: 0;
    bottom: 0;
    z-index: 1;
  }
  .row {
    display: flex;
    justify-content: flex-start;
    align-items: center;
    gap: 10px;
    padding: 5px 8px;
    border-radius: 10px;
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.7);
    transition: transform 0.2s;
  }
  .row:hover {
    background: rgba(255, 255, 255, 0.08);
  }
  .row img,
  .row .thumb {
    width: 34px;
    height: 34px;
    border-radius: 6px;
    flex: none;
    object-fit: cover;
  }
  .row .words {
    flex: 1;
  }
  .row b {
    font-size: 13px;
  }
  .row small {
    font-size: 11px;
  }
  /* The song that is playing is an orange glass card that stands out of the list. */
  .row.now {
    margin: 4px -14px 4px 0;
    padding: 8px 10px;
    border-radius: 12px;
    background: linear-gradient(90deg, rgba(232, 140, 70, 0.62), rgba(232, 140, 70, 0.3));
    border: 1px solid rgba(255, 196, 140, 0.45);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
    backdrop-filter: blur(12px);
  }
  .row.now svg {
    width: 16px;
    height: 16px;
    opacity: 0.85;
  }

  /* Cover flow: glass cards fanned out from the middle, side cards turned toward the centre. */
  .flow {
    position: absolute;
    left: var(--right);
    right: 20px;
    top: 250px;
    height: 330px;
    perspective: 1100px;
  }
  .card {
    position: absolute;
    left: 50%;
    top: 40px;
    width: 160px;
    margin-left: -80px;
    padding: 7px 7px 9px;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 7px;
    border-radius: 14px;
    background: rgba(18, 20, 26, 0.72);
    backdrop-filter: blur(16px);
    border: 1px solid rgba(255, 255, 255, 0.14);
    transform: translateX(calc(var(--at) * 96px + var(--side) * 74px)) translateZ(calc(var(--far) * -50px))
      rotateY(calc(var(--side) * -34deg));
    transition: transform 0.5s ease;
    box-shadow: 0 18px 40px rgba(0, 0, 0, 0.6);
  }
  .card.middle {
    width: 200px;
    top: 12px;
    margin-left: -100px;
    border-radius: 18px;
    border-color: rgba(255, 255, 255, 0.28);
    background: rgba(18, 20, 26, 0.8);
  }
  .card img,
  .card .thumb {
    width: 100%;
    aspect-ratio: 1;
    object-fit: cover;
    border-radius: 9px;
  }
  .card .thumb svg {
    width: 34%;
    height: 34%;
    opacity: 0.6;
  }
  .card .words {
    text-align: center;
  }
  .card b {
    font-size: 11px;
  }
  .card small {
    font-size: 10px;
  }
  .card.middle b {
    font-size: 14px;
  }
  .card.middle small {
    font-size: 12px;
  }

  /* Under the cover flow: page dots on the left, small buttons on the right. */
  .under {
    position: absolute;
    left: calc(var(--right) + 10px);
    right: 30px;
    top: 600px;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .dots {
    display: flex;
    gap: 7px;
  }
  .dots span {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.35);
  }
  .dots .lit {
    background: #fff;
  }
  .tools {
    display: flex;
    gap: 2px;
  }
  .tools svg {
    width: 16px;
    height: 16px;
  }
  .tools button:hover,
  .bar button:hover {
    background: rgba(255, 255, 255, 0.12);
  }

  /* The player bar: a dark glass pill. */
  .bar {
    position: absolute;
    left: var(--right);
    right: 20px;
    top: 640px;
    height: 60px;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 14px 0 12px;
    border-radius: 999px;
    background: rgba(16, 18, 24, 0.72);
    backdrop-filter: blur(22px) saturate(1.3);
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.45);
  }
  .bar .source {
    width: 30px;
    height: 30px;
    padding: 0;
    margin-right: 4px;
    color: #fff;
  }
  .bar .source svg {
    width: 16px;
    height: 16px;
  }
  .bar .main svg {
    width: 24px;
    height: 24px;
  }
  .bar .art {
    width: 40px;
    height: 40px;
    margin-left: 10px;
    border-radius: 7px;
    object-fit: cover;
    flex: none;
  }
  .bar .text {
    flex: 1;
    min-width: 0;
    padding: 0 8px;
  }
  .bar .title {
    font-size: 13px;
    font-weight: 650;
  }
  .bar .artist {
    font-size: 11px;
    opacity: 0.7;
  }
  .progress {
    height: 3px;
    margin-top: 6px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.2);
    cursor: pointer;
  }
  .progress div {
    height: 100%;
    border-radius: 2px;
    background: #fff;
  }
  .bar .on {
    color: var(--accent);
  }

  .menu {
    position: absolute;
    z-index: 30;
    bottom: 172px;
    width: 260px;
    max-height: 280px;
    overflow: auto;
    padding: 6px;
    border-radius: 14px;
    background: rgba(16, 17, 22, 0.94);
    border: 1px solid rgba(255, 255, 255, 0.12);
    display: flex;
    flex-direction: column;
  }
  .menu.left {
    left: var(--right);
  }
  .menu.right {
    right: 20px;
  }
  .menu button {
    display: flex;
    gap: 10px;
    justify-content: flex-start;
    border-radius: 8px;
    padding: 8px 10px;
  }
  .menu button:hover {
    background: rgba(255, 255, 255, 0.1);
  }
  .menu [aria-checked='true'] {
    color: var(--accent);
    font-weight: 650;
  }
  .menu .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
  }
  .menu label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 4px;
  }
  .menu input {
    font: inherit;
    padding: 7px 9px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.25);
    background: rgba(0, 0, 0, 0.3);
    color: inherit;
  }
  .error {
    position: absolute;
    top: 6px;
    left: 10px;
    color: #ff8a7a;
    font-weight: 700;
  }
  @media (prefers-reduced-motion: reduce) {
    .card,
    .row {
      transition: none;
    }
  }
</style>
