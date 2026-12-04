import { mount } from 'svelte';
import Settings from './Settings.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('#app is missing');
export default mount(Settings, { target });
