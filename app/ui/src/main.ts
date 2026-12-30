import '@fontsource-variable/archivo/wdth.css';
import './stil.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { zurueck } from './teile/zurueck';
import { starte, TV } from './zustand.svelte';

// Fernseher melden 960 Punkte Breite; so passt alles wie auf einem kleinen Rechner.
if (TV) document.querySelector('meta[name=viewport]')!.setAttribute('content', 'width=1280');
// Ruft `MainActivity.kt` bei der Zurück-Geste.
(window as { tornanteZurueck?: () => boolean }).tornanteZurueck = zurueck;

mount(App, { target: document.getElementById('app')! });
void starte();
