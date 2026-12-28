<script lang="ts">
  import type { Musik } from '../typen';
  import { tu, z } from '../zustand.svelte';
  import Symbol, { type Name } from './Symbol.svelte';
  /** Kleiner Spotify-Player auf dem Fahrbildschirm. Solange der Click die Musik steuert, ist er umgekehrt eingefärbt. */
  let { m }: { m: Musik } = $props();

  const click = $derived(!!z.a?.click), t = $derived(m.titel);
  const bedienbar = $derived(m.lage === 'laeuft' || m.lage === 'pause' || m.lage === 'leer');
  const TEXT: Record<string, [string, string]> = {
    fehlt: ['Spotify fehlt', 'Auf diesem Mac nicht installiert'], aus: ['Spotify ist zu', 'Zum Musikhören öffnen'],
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

{#snippet knopf(wunsch: string, titel: string, symbol: Name, taste: string, klasse = '')}
  <button class={klasse} aria-label={titel} onclick={(e) => wuensche(e, wunsch)}>{#if m.tasten}<kbd aria-hidden="true">{taste}</kbd>{/if}{#if !m.tasten || (symbol !== 'plus' && symbol !== 'minus')}<Symbol name={symbol} voll={symbol === 'start' || symbol === 'weiter'} dick={symbol === 'pause'} />{/if}</button>
{/snippet}

<section class={['musik', { an: m.tasten }]} aria-label="Musik">
  <div class="oben">
    <div class="huelle">{#if bild}<img src={bild} alt="" onerror={() => (kaputt = bild)} />{:else}<Symbol name="note" />{/if}</div>
    <div class="text">
      <b title={zeilen[0]}>{zeilen[0]}</b>
      <span title={zeilen[1]}>{zeilen[1]}</span>
    </div>
    {#if click && bedienbar && !m.tasten}<kbd class="ruf" title="Y am Click steuert die Musik">Y</kbd>{/if}
  </div>
  {#if t}<div class="lauf" aria-hidden="true"><i style:width="{t.dauer_s ? (m.position_s / t.dauer_s) * 100 : 0}%"></i></div>{/if}
  {#if bedienbar}
    <div class="tasten">
      {@render knopf('voriger', 'Voriger Titel', 'weiter', 'B', 'spiegel')}
      {#if m.lage === 'laeuft'}{@render knopf('umschalten', 'Musik anhalten', 'pause', 'A')}{:else}{@render knopf('umschalten', 'Musik abspielen', 'start', 'A')}{/if}
      {@render knopf('naechster', 'Nächster Titel', 'weiter', 'Z')}
      <span class="laut">
        {@render knopf('leiser', 'Leiser', 'minus', '−')}
        <span class="pegel" role="img" aria-label="Lautstärke {m.lautstaerke} %"><i style:height="{m.lautstaerke}%"></i></span>
        {@render knopf('lauter', 'Lauter', 'plus', '+')}
      </span>
    </div>
  {:else if m.lage === 'aus'}
    <div class="tasten"><button class="oeffnen" onclick={(e) => wuensche(e, 'oeffnen')}>Spotify öffnen</button></div>
  {/if}
  <span class="nurvorlesen" role="status">{m.tasten ? 'Click steuert die Musik' : ''}</span>
</section>

<style>
  .musik { --vorn: var(--tinte); --neben: var(--tinte2); --rille: var(--linie); width: 316px; padding: 14px 14px 8px; border-radius: 14px; background: var(--karte); color: var(--vorn); text-align: left; }
  .an { --vorn: var(--gegen); --neben: var(--gegen); --rille: color-mix(in srgb, var(--gegen) 30%, transparent); background: var(--tinte); }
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
  button { min-height: 48px; width: 48px; padding: 0; gap: 2px; color: var(--vorn); }
  button:focus-visible { outline-color: var(--vorn); outline-offset: -3px; }
  .an .tasten > button { width: 58px; }
  .oeffnen { width: 100%; font-size: 17px; background: var(--platte); }
  .spiegel :global(svg) { transform: scaleX(-1); }
  .pegel { width: 6px; height: 26px; border-radius: 3px; background: var(--rille); display: flex; align-items: flex-end; overflow: hidden; }
  .pegel i { width: 100%; background: var(--vorn); }
  kbd { font: 650 14px var(--schrift); display: grid; place-items: center; width: 22px; height: 22px; border-radius: 50%; }
  button kbd { flex: none; background: var(--gegen); color: var(--tinte); }
  .ruf { flex: none; align-self: flex-start; border: 1.5px solid var(--neben); color: var(--neben); width: 26px; height: 26px; }
  @media (hover: hover) { button:hover { background: var(--rille); } }
  @media (prefers-reduced-motion: no-preference) { .musik { transition: background-color .15s; } .pegel i { transition: height .15s; } }
  /* In kleinen Fenstern ist keine Ecke frei: eine Zeile unter der Überschrift. */
  @media (max-width: 1080px), (max-height: 760px) {
    .musik { width: min(560px, 100%); margin-inline: auto; padding: 4px 8px; display: flex; align-items: center; gap: 8px; position: relative; overflow: hidden; }
    .oben { flex: 1; min-width: 0; gap: 10px; }
    .huelle { width: 40px; height: 40px; }
    b, .text span { font-size: 16px; line-height: 1.25; }
    .lauf { position: absolute; inset: auto 0 0; margin: 0; }
    .tasten { margin: 0; }
    .oeffnen { width: auto; padding: 0 14px; }
    .ruf { align-self: center; }
  }
  @media (max-width: 480px) { .laut { display: none; } }
</style>
