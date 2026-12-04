<script lang="ts">
  import { convertFileSrc, invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import { FollowSong } from './follow.svelte';

  interface Scene {
    artist: string;
    videos: string[];
    covers: string[];
  }

  let follow = $state<FollowSong>();
  let scene = $state<Scene>({ artist: '', videos: [], covers: [] });
  let videoIndex = $state(0);
  let broken = $state<string[]>([]);
  let video = $state<HTMLVideoElement>();

  const videoSrc = $derived(
    scene.videos.length ? convertFileSrc(scene.videos[videoIndex % scene.videos.length] ?? '') : '',
  );
  // Covers that failed to load are dropped. The row is drawn twice so it can scroll without a gap.
  const covers = $derived(scene.covers.filter((c) => !broken.includes(c)));
  const playing = $derived(follow?.song?.isPlaying ?? false);

  // The video plays only while the music plays.
  $effect(() => {
    if (!video) return;
    if (playing) void video.play().catch(() => {});
    else video.pause();
  });

  onMount(() => {
    follow = new FollowSong();
    void invoke<Scene>('get_scene').then((value) => (scene = value));
    const stop = listen<Scene>('scene', (e) => {
      scene = e.payload;
      videoIndex = 0;
    });
    return () => {
      follow?.stop();
      void stop.then((off) => off());
    };
  });
</script>

<div class="scene" class:paused={!playing}>
  {#if follow?.cover}
    <div class="glow" style:background-image={`url("${follow.cover}")`}></div>
  {/if}
  {#if videoSrc}
    <!-- Muted: Lumen never plays a second copy of the sound. -->
    <video bind:this={video} src={videoSrc} muted playsinline onended={() => videoIndex++}></video>
  {:else if covers.length || follow?.cover}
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
