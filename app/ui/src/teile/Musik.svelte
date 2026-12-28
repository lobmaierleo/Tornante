<script lang="ts">
  import type { Funktion, Musik } from '../typen';
  import { tu } from '../zustand.svelte';
  import Symbol, { type Name } from './Symbol.svelte';
  import Taste from './Taste.svelte';
  /** Kleiner Spotify-Player auf dem Fahrbildschirm. */
  let { m }: { m: Musik } = $props();

  const t = $derived(m.titel);
  const bedienbar = $derived(m.lage === 'laeuft' || m.lage === 'pause' || m.lage === 'leer');
  const TEXT: Record<string, [string, string]> = {
    fehlt: ['Spotify fehlt', 'Hier nicht installiert'], aus: ['Spotify ist zu', 'Zum Musikhören öffnen'],
    verweigert: ['Zugriff nicht erlaubt', 'Hilfe unter „Geräte“'], leer: ['Nichts ausgewählt', 'Starte in Spotify eine Playlist'],
  };
  const zeilen = $derived(t ? [t.name, t.interpret] : m.lage ? TEXT[m.lage] ?? ['Spotify', ''] : ['Spotify', 'Warte auf Antwort …']);
  // Ohne Netz oder Bild bleibt der Platzhalter stehen.
  let kaputt = $state<string | null>(null);
  const bild = $derived(t?.bild && t.bild !== kaputt ? t.bild : null);

  function wuensche(e: MouseEvent, wunsch: string) {
    // Nach einem Mausklick soll die Leertaste wieder das Training pausieren.
    if (e.detail) (e.currentTarget as HTMLElement).blur();
    void tu('musik', { wunsch });
  }
</script>

{#snippet knopf(wunsch: string, titel: string, symbol: Name, taste?: Funktion, klasse = '')}
  <button class={klasse} aria-label={titel} onclick={(e) => wuensche(e, wunsch)}><Symbol name={symbol} voll={symbol === 'start' || symbol === 'weiter'} dick={symbol === 'pause'} />{#if taste}<Taste f={taste} />{/if}</button>
{/snippet}

<section class="musik" aria-label="Musik">
  <div class="oben">
    <div class="huelle">{#if bild}<img src={bild} alt="" onerror={() => (kaputt = bild)} />{:else}<Symbol name="note" />{/if}</div>
    <div class="text">
      <b title={zeilen[0]}>{zeilen[0]}</b>
      <span title={zeilen[1]}>{zeilen[1]}</span>
    </div>
  </div>
  {#if t}<div class="lauf" aria-hidden="true"><i style:width="{t.dauer_s ? (m.position_s / t.dauer_s) * 100 : 0}%"></i></div>{/if}
  {#if bedienbar}
    <div class="tasten">
      {@render knopf('voriger', 'Voriger Titel', 'weiter', undefined, 'spiegel')}
      {#if m.lage === 'laeuft'}{@render knopf('umschalten', 'Musik anhalten', 'pause', 'musik')}{:else}{@render knopf('umschalten', 'Musik abspielen', 'start', 'musik')}{/if}
      {@render knopf('naechster', 'Nächster Titel', 'weiter', 'titel')}
      <span class="laut">
        {@render knopf('leiser', 'Leiser', 'minus')}
        <span class="pegel" role="img" aria-label="Lautstärke {m.lautstaerke} %"><i style:height="{m.lautstaerke}%"></i></span>
        {@render knopf('lauter', 'Lauter', 'plus')}
      </span>
    </div>
  {:else if m.lage === 'aus'}
    <div class="tasten"><button class="oeffnen" onclick={(e) => wuensche(e, 'oeffnen')}>Spotify öffnen</button></div>
  {/if}
</section>

<style>
  .musik { --vorn: var(--tinte); --neben: var(--tinte2); --rille: var(--linie); width: 316px; padding: 14px 14px 8px; border-radius: 14px; background: var(--karte); color: var(--vorn); text-align: left; }
  .oben { display: flex; align-items: center; gap: 12px; }
  .huelle { flex: none; width: 56px; height: 56px; border-radius: 6px; overflow: hidden; display: grid; place-items: center; background: var(--rille); }
  .huelle img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .text { flex: 1; min-width: 0; }
  .text > * { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  b { font-size: 19px; font-weight: 650; letter-spacing: -.01em; line-height: 1.3; }
  .text span { font-size: 17px; color: var(--neben); line-height: 1.3; }
  .lauf { height: 3px; border-radius: 2px; background: var(--rille); margin-top: 12px; overflow: hidden; }
  .lauf i { display: block; height: 100%; background: var(--vorn); }
  .tasten, .laut { display: flex; align-items: center; }
  .tasten { margin-top: 4px; }
  .laut { margin-left: auto; }
  button { position: relative; min-height: 48px; width: 48px; padding: 0; gap: 2px; color: var(--vorn); }
  button:focus-visible { outline-color: var(--vorn); outline-offset: -3px; }
  .oeffnen { width: 100%; font-size: 17px; background: var(--platte); }
  .spiegel :global(svg) { transform: scaleX(-1); }
  .pegel { width: 6px; height: 26px; border-radius: 3px; background: var(--rille); display: flex; align-items: flex-end; overflow: hidden; }
  .pegel i { width: 100%; background: var(--vorn); }
  @media (hover: hover) { button:hover { background: var(--rille); } }
  @media (prefers-reduced-motion: no-preference) { .pegel i { transition: height .15s; } }
  /* In kleinen Fenstern ist keine Ecke frei: eine Zeile unter der Überschrift. */
  @media (max-width: 1080px), (max-height: 760px) {
    .musik { width: min(560px, 100%); margin-inline: auto; padding: 4px 8px; display: flex; align-items: center; gap: 8px; position: relative; overflow: hidden; }
    .oben { flex: 1; min-width: 0; gap: 10px; }
    .huelle { width: 40px; height: 40px; }
    b, .text span { font-size: 16px; line-height: 1.25; }
    .lauf { position: absolute; inset: auto 0 0; margin: 0; }
    .tasten { margin: 0; }
    /* Die Zeile schneidet ab, was übersteht: Das Tastenzeichen rückt klein nach innen. */
    .musik :global(.taste) { top: 0; right: 0; }
    .musik :global(.taste kbd) { min-width: 20px; height: 20px; padding: 0 3px; font-size: 12px; border-width: 1.5px; }
    .oeffnen { width: auto; padding: 0 14px; }
  }
  @media (max-width: 480px) { .laut { display: none; } }
</style>
