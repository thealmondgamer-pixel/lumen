<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import { FollowSong } from './follow.svelte';
  import { currentLine, lineProgress, posterRows, wordsSung, type Line } from './lyricTiming';
  import { followSettings, type SettingsState } from './settings';

  interface SongLyrics {
    key: string;
    lyrics: { lines: Line[]; synced: boolean } | null;
    offsetMs: number;
  }
  interface Style {
    id: string;
    effect: 'fade-up' | 'karaoke' | 'word-pop' | 'blur-in' | 'typewriter' | 'wave' | 'poster';
    duration: number;
    vars: Record<string, string>;
  }

  let follow = $state<FollowSong>();
  let data = $state<SongLyrics>();
  let settings = $state<SettingsState>();
  let styles = $state<Style[]>([]);
  let ms = $state(0);
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;

  const style = $derived(styles.find((s) => s.id === settings?.config.desk.lyricStyle) ?? styles[0]);
  const lines = $derived(data?.lyrics?.lines ?? []);
  const synced = $derived(data?.lyrics?.synced ?? false);
  const index = $derived(synced ? currentLine(lines, ms) : -1);
  const progress = $derived(lineProgress(lines, index, ms));
  // Only the lines near the current one are drawn.
  const visible = $derived(
    synced
      ? [-1, 0, 1, 2].flatMap((d) => {
          const line = lines[index + d];
          return line ? [{ at: index + d, line }] : [];
        })
      : lines.slice(0, 4).map((line, at) => ({ at, line })),
  );
  // Poster: the line playing, cut into short rows, and how many of its words are sung.
  const rows = $derived(posterRows(lines[index]?.text ?? ''));
  const sung = $derived(wordsSung(rows.flat().length, progress));
  /** Each word leans a little, so the block looks hand-set. */
  const TILTS = [-6, 3, -2, 5, -4, 2, -3];
  const vars = $derived(
    style
      ? Object.entries(style.vars)
          .map(([k, v]) => `${k}: ${v}`)
          .join('; ') + `; --duration: ${calm ? 0 : style.duration}ms`
      : '',
  );

  onMount(() => {
    follow = new FollowSong();
    const stopSettings = followSettings((next) => (settings = next));
    const stopLyrics = listen<SongLyrics>('lyrics', (event) => (data = event.payload));
    void invoke<SongLyrics>('get_lyrics').then((value) => (data ??= value));
    void invoke<Style[]>('get_lyric_styles').then((list) => (styles = list));
    // Redraw at screen rate only while the song plays and the window can be seen.
    let frame = 0;
    const tick = () => {
      frame = 0;
      if (follow && data) ms = follow.position + data.offsetMs;
      if (follow?.song?.isPlaying && document.visibilityState === 'visible')
        frame = requestAnimationFrame(tick);
    };
    const wake = setInterval(() => {
      if (!frame) tick();
    }, 500);
    return () => {
      cancelAnimationFrame(frame);
      clearInterval(wake);
      follow?.stop();
      void stopSettings.then((off) => off());
      void stopLyrics.then((off) => off());
    };
  });
</script>

{#if style?.effect === 'poster' && synced}
  <div class="lyrics poster" style={vars} aria-live="polite">
    {#key index}
      <div class="block">
        {#each rows as row, r (r)}
          <p class="row">
            {#each row as word (word.at)}
              <span
                class="pw"
                class:said={word.at < sung}
                class:now={word.at === sung - 1}
                class:next={word.at === sung}
                style:--tilt={`${TILTS[word.at % TILTS.length]}deg`}
                style:--lift={`${((word.at % 3) - 1) * 0.04}em`}
              >
                {word.text}
              </span>
            {/each}
          </p>
        {/each}
      </div>
    {/key}
  </div>
{:else if style}
  <div class="lyrics {style.effect}" style={vars} aria-live="polite">
    {#each visible as { at, line } (at)}
      {@const now = at === index}
      <p class:now class:past={at < index}>
        {#if now && style.effect === 'karaoke'}
          <span class="wipe" style:--progress={progress}>{line.text}</span>
        {:else if now && style.effect === 'typewriter'}
          {line.text.slice(0, Math.ceil(line.text.length * Math.min(1, progress * 2.5)))}
        {:else if now && style.effect === 'word-pop'}
          {@const words = line.text.split(' ')}
          {#each words as word, i (i)}
            <span class="word" class:shown={progress * 1.6 >= i / words.length}>{word}&nbsp;</span>
          {/each}
        {:else if now && style.effect === 'wave'}
          {#each [...line.text] as char, i (i)}
            <span class="char" style:animation-delay={`${i * 30}ms`}>{char}</span>
          {/each}
        {:else}
          {line.text}
        {/if}
      </p>
    {/each}
  </div>
{/if}

<style>
  :global(body) {
    font-family: system-ui, sans-serif;
  }
  .lyrics {
    height: 100vh;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    text-align: center;
    gap: 0.35em;
    font-size: var(--size);
    font-weight: 700;
    color: var(--dim);
    text-shadow: 0 2px 12px rgba(0, 0, 0, 0.55);
    overflow: hidden;
  }
  p {
    margin: 0;
    max-width: 95vw;
    line-height: 1.2;
    font-size: 0.62em;
    transition:
      font-size var(--duration),
      color var(--duration),
      opacity var(--duration);
  }
  .past {
    opacity: 0.5;
  }
  .now {
    color: var(--text);
    font-size: 1em;
  }
  .fade-up .now {
    animation: up var(--duration) ease-out;
  }
  .blur-in .now {
    animation: blur var(--duration) ease-out;
  }
  .wipe {
    color: transparent;
    background: linear-gradient(
        90deg,
        var(--accent) calc(var(--progress) * 100%),
        var(--text) calc(var(--progress) * 100%)
      )
      text;
    -webkit-background-clip: text;
    background-clip: text;
  }
  .word {
    display: inline-block;
    opacity: 0.25;
    transform: scale(0.85);
    transition:
      opacity var(--duration),
      transform var(--duration),
      color var(--duration);
  }
  .word.shown {
    opacity: 1;
    transform: scale(1);
    color: var(--accent);
  }
  .char {
    display: inline-block;
    white-space: pre;
    animation: wave var(--duration) ease-out both;
  }
  /* Fraunces comes with Lumen (SIL Open Font License, see fonts/Fraunces-OFL.txt). */
  @font-face {
    font-family: Fraunces;
    src: url('./fonts/Fraunces.ttf') format('truetype');
    font-weight: 100 900;
    font-display: block;
  }
  /* Poster: chunky soft serif words, with the soft, wonky shapes of Fraunces turned up. */
  .poster {
    font-family: Fraunces, 'Cooper Black', 'Cooper Std', Georgia, serif;
    font-weight: 900;
    font-variation-settings:
      'SOFT' 100,
      'WONK' 1,
      'opsz' 144;
    text-shadow: 0 3px 16px rgba(0, 0, 0, 0.5);
  }
  .block {
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .row {
    display: flex;
    justify-content: center;
    gap: 0.22em;
    font-size: 1em;
    line-height: 1.02;
    color: var(--text);
  }
  .pw {
    display: inline-block;
    opacity: 0;
    transform: translateY(var(--lift)) rotate(var(--tilt)) scale(0.6);
    transition:
      opacity var(--duration) ease-out,
      transform var(--duration) cubic-bezier(0.3, 1.6, 0.5, 1),
      color var(--duration);
  }
  .pw.next {
    opacity: 0.3;
    transform: translateY(var(--lift)) rotate(var(--tilt)) scale(0.92);
  }
  .pw.said {
    opacity: 1;
    transform: translateY(var(--lift)) rotate(var(--tilt)) scale(1);
  }
  .pw.now {
    color: var(--accent);
  }
  @keyframes up {
    from {
      opacity: 0;
      transform: translateY(0.6em);
    }
  }
  @keyframes blur {
    from {
      opacity: 0;
      filter: blur(10px);
    }
  }
  @keyframes wave {
    40% {
      transform: translateY(-0.25em);
      color: var(--accent);
    }
  }
</style>
