// Keeps one connection to the Lumen app on this computer and follows the playing tab.

const ADDRESS = 'ws://127.0.0.1:47831';

interface TabState {
  isPlaying: boolean;
  [key: string]: unknown;
}

let socket: WebSocket | undefined;
let followed: number | undefined;
const last = new Map<number, { state: TabState; at: number }>();

/** The tab that played most recently. */
function pickTab(): number | undefined {
  let best: [number, number] | undefined;
  for (const [tab, { state, at }] of last) {
    const score = at + (state.isPlaying ? 1e12 : 0);
    if (!best || score > best[1]) best = [tab, score];
  }
  return best?.[0];
}

async function connect() {
  if (socket && socket.readyState <= WebSocket.OPEN) return;
  const { token } = await chrome.storage.local.get('token');
  if (typeof token !== 'string' || !token) return;
  socket = new WebSocket(ADDRESS);
  socket.onopen = () => socket?.send(JSON.stringify({ type: 'hello', token }));
  socket.onmessage = (event) => {
    const message = JSON.parse(String(event.data)) as { type: string; command: unknown };
    if (message.type === 'command' && followed !== undefined) {
      chrome.tabs.sendMessage(followed, { kind: 'command', command: message.command }).catch(() => undefined);
    }
  };
  socket.onclose = () => {
    socket = undefined;
  };
}

chrome.runtime.onMessage.addListener((message: { kind: string; state?: TabState; token?: string }, sender) => {
  if (message.kind === 'state' && message.state && sender.tab?.id !== undefined) {
    last.set(sender.tab.id, { state: message.state, at: Date.now() });
    followed = pickTab();
    if (sender.tab.id === followed) {
      if (socket?.readyState === WebSocket.OPEN) socket.send(JSON.stringify(message.state));
      else void connect();
    }
  } else if (message.kind === 'paired') {
    socket?.close();
    void connect();
  }
});

chrome.tabs.onRemoved.addListener((tab) => {
  last.delete(tab);
  followed = pickTab();
});

void connect();
