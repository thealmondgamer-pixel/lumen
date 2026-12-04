<script lang="ts">
  import { onMount } from 'svelte';
  import { FollowSong } from './follow.svelte';
  import type { Key } from './i18n';
  import { clock } from './song';

  let { tr }: { tr: (key: Key) => string } = $props();

  let follow = $state<FollowSong>();
  onMount(() => {
    follow = new FollowSong();
    return () => follow?.stop();
  });
  const song = $derived(follow?.song);
</script>

<section>
  <h2>{tr('song.heading')}</h2>
  {#if song && follow}
    <div class="row">
      {#if follow.cover}<img src={follow.cover} alt={tr('song.cover')} />{/if}
      <div>
        <p class="title">{song.title}</p>
        <p>{song.artist}</p>
        <p>{song.album}</p>
        <p>
          {tr(song.isPlaying ? 'song.playing' : 'song.paused')}
          {clock(follow.position)}{song.durationMs ? ` / ${clock(song.durationMs)}` : ''}
        </p>
      </div>
    </div>
  {:else}
    <p>{tr('song.none')}</p>
  {/if}
</section>

<style>
  .row {
    display: flex;
    gap: 1rem;
  }
  .row > div {
    min-width: 0;
  }
  img {
    width: 96px;
    height: 96px;
    object-fit: cover;
    border-radius: 6px;
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .title {
    font-weight: 600;
  }
</style>
