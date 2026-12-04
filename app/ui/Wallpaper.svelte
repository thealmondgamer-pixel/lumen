<script lang="ts">
  import { convertFileSrc, invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, untrack } from 'svelte';
  import { FollowSong } from './follow.svelte';
  import { followSettings } from './settings';

  interface Scene {
    artist: string;
    videos: string[];
    youtube: string;
    covers: string[];
  }

  let follow = $state<FollowSong>();
  let scene = $state<Scene>({ artist: '', videos: [], youtube: '', covers: [] });
  let frame = $state<HTMLIFrameElement>();
  let videoIndex = $state(0);
  let broken = $state<string[]>([]);
  let video = $state<HTMLVideoElement>();
  // The stage player has its own cover flow, so the wallpaper then shows only the blurred cover.
  let stage = $state(false);

  const videoSrc = $derived(
    scene.videos.length ? convertFileSrc(scene.videos[videoIndex % scene.videos.length] ?? '') : '',
  );
  // Covers that failed to load are dropped. The row is drawn twice so it can scroll without a gap.
  const covers = $derived(scene.covers.filter((c) => !broken.includes(c)));
  const playing = $derived(follow?.song?.isPlaying ?? false);
  // Built once per video, starting where the song is now. Muted, with YouTube's buttons hidden.
  const youtubeSrc = $derived.by(() => {
    const id = scene.youtube;
    if (!id) return '';
    const start = Math.floor(untrack(() => follow?.position ?? 0) / 1000);
    const options = new URLSearchParams({
      autoplay: '1',
      mute: '1',
      controls: '0',
      disablekb: '1',
      iv_load_policy: '3',
      rel: '0',
      playsinline: '1',
      loop: '1',
      playlist: id,
      enablejsapi: '1',
      start: String(start),
    });
    return `https://www.youtube-nocookie.com/embed/${encodeURIComponent(id)}?${options}`;
  });

  /** Tells the YouTube player to play or pause with the music. */
  function sync() {
    const target = frame?.contentWindow;
    if (!target) return;
    // The player takes commands only after it hears that someone is listening.
    target.postMessage(JSON.stringify({ event: 'listening', id: 1 }), '*');
    const func = playing ? 'playVideo' : 'pauseVideo';
    target.postMessage(JSON.stringify({ event: 'command', func, args: [] }), '*');
  }
  $effect(sync);

  // The video plays only while the music plays.
  $effect(() => {
    if (!video) return;
    if (playing) void video.play().catch(() => {});
    else video.pause();
  });

  onMount(() => {
    follow = new FollowSong();
    const stopSettings = followSettings((s) => (stage = s.config.desk.skin === 'stage'));
    void invoke<Scene>('get_scene').then((value) => (scene = value));
    const stop = listen<Scene>('scene', (e) => {
      scene = e.payload;
      videoIndex = 0;
    });
    return () => {
      follow?.stop();
      void stop.then((off) => off());
      void stopSettings.then((off) => off());
    };
  });
</script>

<div class="scene" class:paused={!playing}>
  {#if follow?.cover}
    <div class="glow" style:background-image={`url("${follow.cover}")`}></div>
  {/if}
  {#if youtubeSrc}
    <iframe
      bind:this={frame}
      class="youtube"
      src={youtubeSrc}
      title="Music video"
      allow="autoplay; encrypted-media"
      tabindex="-1"
      onload={() => setTimeout(sync, 1000)}
    ></iframe>
  {:else if videoSrc}
    <!-- Muted: Lumen never plays a second copy of the sound. -->
    <video bind:this={video} src={videoSrc} muted playsinline onended={() => videoIndex++}></video>
  {:else if !stage && (covers.length || follow?.cover)}
    <div class="flow">
      <div class="row">
        {#each [0, 1] as copy (copy)}
          {#if follow?.cover}<img src={follow.cover} alt="" />{/if}
          {#each covers as cover (cover + copy)}
            <img src={cover} alt="" onerror={() => (broken = [...broken, cover])} />
          {/each}
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .scene {
    position: fixed;
    inset: 0;
    overflow: hidden;
    background: #000;
  }
  .glow {
    position: absolute;
    inset: -10%;
    background-size: cover;
    background-position: center;
    filter: blur(60px) saturate(1.4) brightness(0.6);
    animation: drift 40s ease-in-out infinite alternate;
  }
  video {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  /* Fills the screen like a cover photo: a 16:9 video, cut at the edges as needed. */
  .youtube {
    position: absolute;
    top: 50%;
    left: 50%;
    width: max(100vw, 177.78vh);
    height: max(100vh, 56.25vw);
    /* Zoomed in a little, so YouTube's title, logo and side bars fall off the screen. */
    transform: translate(-50%, -50%) scale(1.35);
    border: 0;
    pointer-events: none;
  }
  .flow {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    perspective: 1200px;
  }
  .row {
    display: flex;
    gap: 3vw;
    animation: slide 90s linear infinite;
    transform-style: preserve-3d;
  }
  img {
    width: 18vw;
    aspect-ratio: 1;
    object-fit: cover;
    border-radius: 0.6vw;
    box-shadow: 0 2vw 4vw rgba(0, 0, 0, 0.6);
    transform: rotateY(18deg);
  }
  .paused .row,
  .paused .glow {
    animation-play-state: paused;
  }
  @keyframes drift {
    to {
      transform: scale(1.15) translate(3%, -2%);
    }
  }
  @keyframes slide {
    to {
      transform: translateX(-50%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .row,
    .glow {
      animation: none;
    }
  }
</style>
