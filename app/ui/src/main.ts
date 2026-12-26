import '@fontsource-variable/archivo/wdth.css';
import './stil.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { starte } from './zustand.svelte';

mount(App, { target: document.getElementById('app')! });
void starte();
