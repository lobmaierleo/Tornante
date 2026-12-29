<script lang="ts">
  // Der Player der App, nachgespielt: erfundene Titel, kein Ton, keine Verbindung.
  import { page } from '$app/state';
  import { ANFANG, TITEL, druck, type Taste } from '../click.ts';
  import { TEXTE } from '../texte.ts';
  import Clickteil from './Clickteil.svelte';
  const t = $derived(TEXTE[page.data.s as 'de'].musik);
  let s = $state(ANFANG);
  const titel = $derived(TITEL[s.titel]);
  const drueck = (k: Taste) => { s = druck(s, k); };
</script>

{#snippet zeichen(d: string, taste?: string)}<span class="knopfbild"><svg viewBox="0 0 24 24"><path {d} /></svg>{#if taste}<kbd>{taste}</kbd>{/if}</span>{/snippet}

<div class="buehne">
  <svg class="click" viewBox="0 0 200 250"><Clickteil teil="rechts" bedienbar={['y', 'z']} ruft={s.zuletzt ? undefined : 'z'} {drueck} /></svg>
  <div class="spieler flaeche">
    <div class="oben">
      <svg class="huelle" viewBox="0 0 56 56" aria-hidden="true"><rect width="56" height="56" fill="#34433F" />
        {#if s.titel === 0}<path d="M10 48 C46 42 46 34 28 30 S14 20 40 10" fill="none" stroke="#F3F7F7" stroke-width="5" stroke-linecap="round" />{:else if s.titel === 1}<path d="M0 48 L20 18 L30 30 L40 12 L56 38 V56 H0Z" fill="#C6D0CD" />{:else}<path d="M0 14 C20 14 20 42 56 42 V56 H0Z" fill="#8FAF97" />{/if}
      </svg>
      <div class="text" aria-live="polite"><b>{titel.name}</b><span>{titel.interpret}</span></div>
    </div>
    <div class="lauf" aria-hidden="true"><i style:width="{titel.lauf}%"></i></div>
    <div class="leiste" aria-hidden="true">
      {@render zeichen('M20 5v14L9 12zM6 5h2v14H6z')}
      {@render zeichen(s.laeuft ? 'M7 5h3.5v14H7zM13.5 5H17v14h-3.5z' : 'M7 4.5v15l12-7.5z', 'Y')}
      {@render zeichen('M4 5v14l11-7zM16 5h2v14h-2z', 'Z')}
    </div>
    <span class="nurvorlesen" role="status">{s.zuletzt ? (s.laeuft ? t.laeuft : t.steht) : ''}</span>
  </div>
</div>

<style>
  /* Text, Click und Player stehen als eine Gruppe beisammen. */
  .buehne { display: grid; grid-template-columns: auto minmax(0, 620px); justify-content: start; align-items: center; gap: 24px clamp(24px, 4vw, 64px); margin-block: auto; }
  .click { width: clamp(190px, 23vw, 320px); max-height: 46vh; overflow: visible; filter: drop-shadow(0 14px 16px #0b16124d); }
  .spieler { padding: clamp(18px, 2.4vw, 34px); }
  .oben { display: flex; align-items: center; gap: clamp(16px, 1.8vw, 26px); }
  .huelle { flex: none; width: clamp(72px, 8.4vw, 124px); border-radius: 10px; }
  .text { flex: 1; min-width: 0; }
  .text > * { display: block; }
  .text b { font-size: clamp(23px, 2.5vw, 36px); font-weight: 650; letter-spacing: -.025em; line-height: 1.12; }
  .text span { margin-top: 4px; color: var(--tinte2); }
  .lauf { height: 5px; margin: clamp(18px, 2vw, 28px) 0 14px; border-radius: 3px; background: var(--linie); overflow: hidden; }
  .lauf i { display: block; height: 100%; background: var(--tinte); }
  .leiste, .knopfbild { display: flex; align-items: center; }
  .leiste { gap: clamp(16px, 2.4vw, 34px); min-height: 40px; } .knopfbild { gap: 8px; }
  .knopfbild svg { width: 32px; height: 32px; fill: var(--tinte); }
  kbd { display: inline-grid; place-items: center; width: 30px; height: 30px; border-radius: 50%; font: 700 16px var(--schrift); background: var(--tinte); color: var(--gegen); }
  @media (max-width: 760px) { .buehne { grid-template-columns: minmax(0, 1fr); justify-items: center; margin-block: 0; } .spieler { width: 100%; } }
</style>
