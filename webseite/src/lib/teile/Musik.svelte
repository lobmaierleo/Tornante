<script lang="ts">
  // Der Player der App, nachgespielt: erfundene Titel, kein Ton, keine Verbindung.
  import { ANFANG, TITEL, druck, type Taste } from '../click.ts';
  import Clickteil from './Clickteil.svelte';
  let s = $state(ANFANG), begonnen = $state(false);
  const t = $derived(TITEL[s.titel]);
  function drueck(k: Taste) { s = druck(s, k); begonnen ||= k === 'y'; }
</script>

{#snippet zeichen(d: string, taste?: string)}<span class="knopfbild"><svg viewBox="0 0 24 24"><path {d} /></svg>{#if taste}<kbd>{taste}</kbd>{/if}</span>{/snippet}

<div class="buehne">
  <svg class="click" viewBox="0 0 160 220"><Clickteil teil="rechts" bedienbar={['plus', 'y', 'z']} ruft={begonnen ? undefined : 'y'} {drueck} /></svg>
  <div class="rechts">
    <div class="spieler">
      <div class="oben">
        <svg class="huelle" viewBox="0 0 56 56" aria-hidden="true"><rect width="56" height="56" fill="#34433F" />
          {#if s.titel === 0}<path d="M10 48 C46 42 46 34 28 30 S14 20 40 10" fill="none" stroke="#F3F7F7" stroke-width="5" stroke-linecap="round" />{:else if s.titel === 1}<path d="M0 48 L20 18 L30 30 L40 12 L56 38 V56 H0Z" fill="#C6D0CD" />{:else}<path d="M0 14 C20 14 20 42 56 42 V56 H0Z" fill="#8FAF97" />{/if}
        </svg>
        <div class="text" aria-live="polite"><b>{t.name}</b><span>{t.interpret}</span></div>
      </div>
      <div class="lauf" aria-hidden="true"><i style:width="{t.lauf}%"></i></div>
      <div class="leiste" aria-hidden="true">
        {@render zeichen('M20 5v14L9 12zM6 5h2v14H6z')}
        {@render zeichen(s.laeuft ? 'M7 5h3.5v14H7zM13.5 5H17v14h-3.5z' : 'M7 4.5v15l12-7.5z', 'Y')}
        {@render zeichen('M4 5v14l11-7zM16 5h2v14h-2z', 'Z')}
      </div>
      <span class="nurvorlesen" role="status">{begonnen ? (s.laeuft ? 'Wiedergabe läuft' : 'Musik angehalten') : ''}</span>
    </div>
    <p class="stand flaeche"><strong>Gang {s.gang}</strong> <span class="leise">{begonnen ? 'Z nächster Titel, + schaltet weiter' : 'Drück Y'}</span></p>
  </div>
  <p class="klein flaeche">Der Player der Mac- und Windows-App steuert, was auf deinem Rechner gerade läuft: Spotify, Apple Music oder ein Video im Browser. Y und Z hat nur der zweiteilige Click, und ist dessen linker Teil gesperrt, bleibt für die Musik nur Y. Hier ist es nur nachgespielt.</p>
</div>

<style>
  .buehne { display: grid; grid-template-columns: auto minmax(0, 560px); align-items: center; justify-content: center; gap: 20px clamp(20px, 6vw, 96px); }
  .click { width: clamp(150px, 21vw, 290px); max-height: 50vh; }
  .spieler { padding: clamp(16px, 2vw, 26px); border-radius: 14px; background: var(--platte); }
  .oben { display: flex; align-items: center; gap: 18px; }
  .huelle { flex: none; width: clamp(56px, 6.4vw, 92px); border-radius: 8px; }
  .text { flex: 1; min-width: 0; }
  .text > * { display: block; }
  .text b { font-size: clamp(21px, 2.1vw, 30px); font-weight: 650; letter-spacing: -.02em; line-height: 1.15; }
  .text span { color: var(--tinte2); }
  kbd { flex: none; display: inline-grid; place-items: center; width: 28px; height: 28px; border-radius: 50%; font: 650 16px var(--schrift); background: none; border: 2px solid var(--tinte2); color: var(--tinte2); }
  .lauf { height: 5px; border-radius: 3px; background: var(--linie); overflow: hidden; }
  .lauf { margin: 20px 0 14px; }
  .lauf i { display: block; height: 100%; background: var(--tinte); }
  .leiste, .knopfbild { display: flex; align-items: center; }
  .leiste { gap: clamp(16px, 2.4vw, 32px); min-height: 40px; } .knopfbild { gap: 8px; }
  .knopfbild svg { width: 28px; height: 28px; fill: var(--tinte); }
  .stand { margin-top: 12px; min-height: 5.2em; padding: 14px clamp(16px, 2vw, 26px); }
  .stand strong { display: block; font-size: clamp(27px, 2.4vw, 34px); font-weight: 650; font-stretch: 112%; letter-spacing: -.03em; line-height: 1.2; }
  .buehne > .klein { grid-column: 1 / -1; justify-self: center; max-width: 58em; padding: 12px 18px; }
  @media (max-width: 760px) { .buehne { grid-template-columns: minmax(0, 1fr); justify-items: center; } .click { width: 172px; } .rechts { width: 100%; } }
</style>
