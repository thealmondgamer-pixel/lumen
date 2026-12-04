import { mount } from 'svelte';
import Wallpaper from './Wallpaper.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('#app is missing');
export default mount(Wallpaper, { target });
