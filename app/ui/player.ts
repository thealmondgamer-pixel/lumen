import { mount } from 'svelte';
import Player from './Player.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('#app is missing');
export default mount(Player, { target });
