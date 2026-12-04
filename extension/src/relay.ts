// Passes messages between page.ts (in the site's page) and the background script.

const RELAY_TAG = 'lumen-extension';

window.addEventListener('message', (event) => {
  if (event.source !== window || event.data?.tag !== RELAY_TAG || event.data.to !== 'relay') return;
  chrome.runtime.sendMessage({ kind: 'state', state: event.data.state }).catch(() => undefined);
});

chrome.runtime.onMessage.addListener((message: { kind: string; command: unknown }) => {
  if (message.kind === 'command') window.postMessage({ tag: RELAY_TAG, to: 'page', command: message.command }, location.origin);
});
