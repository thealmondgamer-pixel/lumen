import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  // The locale files live outside app/ because the Rust side reads them too.
  server: { port: 1420, strictPort: true, fs: { allow: ['..'] }, watch: { ignored: ['**/src-tauri/**'] } },
  build: {
    rollupOptions: {
      input: ['settings.html', 'overlay.html', 'player.html', 'lyrics.html', 'wallpaper.html'],
    },
  },
});
