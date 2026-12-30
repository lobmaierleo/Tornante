import '@fontsource-variable/archivo/wdth.css';
import './stil.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { zurueck } from './teile/zurueck';
import { schliesse, LG, SAMSUNG } from './plattform/tv';
import { starte, TV } from './zustand.svelte';

// Fernseher melden 960 Punkte Breite; so passt alles wie auf einem kleinen Rechner.
if (TV) document.querySelector('meta[name=viewport]')!.setAttribute('content', 'width=1280');
// Ruft `MainActivity.kt` bei der Zurück-Geste.
(window as { tornanteZurueck?: () => boolean }).tornanteZurueck = zurueck;

// Die Zurück-Taste von LG (461) und Samsung (10009). Ganz vorn schließt sie die App.
if (LG || SAMSUNG) addEventListener('keydown', (e) => { if (e.keyCode === 461 || e.keyCode === 10009) { e.preventDefault(); if (!zurueck()) schliesse(); } }, true);

mount(App, { target: document.getElementById('app')! });
void starte();
