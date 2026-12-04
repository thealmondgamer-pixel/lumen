const input = document.getElementById('token') as HTMLInputElement;
const statusLine = document.getElementById('status') as HTMLParagraphElement;

void chrome.storage.local.get('token').then(({ token }) => {
  if (typeof token === 'string') input.value = token;
  statusLine.textContent = token ? "Paired." : "Not paired yet.";
});

document.getElementById('save')?.addEventListener('click', () => {
  const token = input.value.trim();
  if (!/^[0-9a-f]{32}$/.test(token)) {
    statusLine.textContent = 'The code is 32 letters and digits from Lumen settings.';
    return;
  }
  void chrome.storage.local.set({ token }).then(() => {
    statusLine.textContent = 'Paired.';
    void chrome.runtime.sendMessage({ kind: 'paired' });
  });
});
