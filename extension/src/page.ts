// Runs inside the music site's page. Reads the song and runs button presses.
// It talks only to relay.ts, through window messages marked with LUMEN_TAG.

const LUMEN_TAG = 'lumen-extension';

interface Site {
  name: string;
  hosts: RegExp;
  play: string[];
  next: string[];
  previous: string[];
  /** For sites whose audio element is not in the page. */
  elapsed?: string;
  length?: string;
}

// shortcut: button selectors were written from the sites' public pages and are untested; fix them when a site changes.
const SITES: Site[] = [
  {
    name: 'youtube-music',
    hosts: /^music\.youtube\.com$/,
    play: ['#play-pause-button'],
    next: ['.next-button'],
    previous: ['.previous-button'],
  },
  {
    name: 'soundcloud',
    hosts: /(^|\.)soundcloud\.com$/,
    play: ['.playControl'],
    next: ['.skipControl__next'],
    previous: ['.skipControl__previous'],
    elapsed: '.playbackTimeline__timePassed span[aria-hidden]',
    length: '.playbackTimeline__duration span[aria-hidden]',
  },
  {
    name: 'amazon-music',
    hosts: /^music\.amazon\./,
    play: ['music-button[icon-name="play"]', 'music-button[icon-name="pause"]'],
    next: ['music-button[icon-name="next"]'],
    previous: ['music-button[icon-name="previous"]'],
  },
  {
    name: 'apple-music',
    hosts: /^music\.apple\.com$/,
    play: ['.playback-play__play', '.playback-play__pause', 'button[aria-label="Play"]', 'button[aria-label="Pause"]'],
    next: ['.playback-controls__next', 'button[aria-label="Next"]'],
    previous: ['.playback-controls__previous', 'button[aria-label="Previous"]'],
  },
];

const site = SITES.find((s) => s.hosts.test(location.hostname));

/** "1:02:03" or "3:25" as milliseconds. */
function clockMs(text: string | null | undefined): number {
  const parts = (text ?? '').trim().split(':').map(Number);
  if (!parts.length || parts.some((p) => !Number.isFinite(p))) return 0;
  return parts.reduce((total, part) => total * 60 + part, 0) * 1000;
}

function click(selectors: string[]): boolean {
  for (const selector of selectors) {
    const element = document.querySelector<HTMLElement>(selector);
    if (element) {
      element.click();
      return true;
    }
  }
  return false;
}

/** The media element that is playing, or the longest one. */
function media(): HTMLMediaElement | undefined {
  const all = [...document.querySelectorAll<HTMLMediaElement>('audio, video')];
  return all.find((m) => !m.paused) ?? all.sort((a, b) => (b.duration || 0) - (a.duration || 0))[0];
}

function state() {
  const meta = navigator.mediaSession?.metadata;
  const element = media();
  const artwork = meta?.artwork ?? [];
  const playing = element ? !element.paused : navigator.mediaSession?.playbackState === 'playing';
  const duration = element && Number.isFinite(element.duration) ? element.duration * 1000 : 0;
  return {
    type: 'state',
    site: site?.name ?? location.hostname,
    title: meta?.title ?? '',
    artist: meta?.artist ?? '',
    album: meta?.album ?? '',
    artUrl: artwork[artwork.length - 1]?.src ?? '',
    durationMs: Math.round(duration || clockMs(site?.length && document.querySelector(site.length)?.textContent)),
    positionMs: Math.round(
      element ? element.currentTime * 1000 : clockMs(site?.elapsed && document.querySelector(site.elapsed)?.textContent),
    ),
    isPlaying: playing,
  };
}

function run(command: { type: string; ms?: number }) {
  const element = media();
  if (command.type === 'playPause') {
    if (!click(site?.play ?? []) && element) void (element.paused ? element.play() : element.pause());
  } else if (command.type === 'next') {
    click(site?.next ?? []);
  } else if (command.type === 'previous') {
    click(site?.previous ?? []);
  } else if (command.type === 'seek' && element && typeof command.ms === 'number') {
    element.currentTime = command.ms / 1000;
  }
}

window.addEventListener('message', (event) => {
  if (event.source === window && event.data?.tag === LUMEN_TAG && event.data.to === 'page') run(event.data.command);
});

setInterval(() => {
  if (navigator.mediaSession?.metadata) window.postMessage({ tag: LUMEN_TAG, to: 'relay', state: state() }, location.origin);
}, 1000);
