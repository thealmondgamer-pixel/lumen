import { mount } from 'svelte';
import Lyrics from './Lyrics.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('#app is missing');
export default mount(Lyrics, { target });
