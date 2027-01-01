<script lang="ts" module>
  import type { Block as B } from '../typen';
  export interface Vorlage { name: string; mal: number; platz?: 'anfang' | 'ende'; bloecke: () => B[] }
  /** Vor die Gruppe `gi`, oder mit `bi` in sie hinein. */
  export interface Platz { gi: number; bi?: number }
</script>
<script lang="ts">
  // Zeichenfläche des Editors: Blöcke anfassen, ziehen, einfügen. Rechnet nur Mausweg in Werte um; ändern darf allein der Entwurf.
  import { hoehen, spanne, uhr } from '../format';
  import { farbe, zone } from '../zonen';
  import { pz, t } from '../sprache.svelte';
  import { z } from '../zustand.svelte';
  import type { Block, Entwurf, Gruppe } from '../typen';
  import Profil from './Profil.svelte';

  type Zeile = Gruppe['bloecke'][number];
  let { e, ftp, watt, wahl = $bindable(), vorlagen, merke, fuege, versetze, taste }: {
    e: Entwurf; ftp: number; watt: boolean; wahl: number | null; vorlagen: Vorlage[]; merke: () => void;
    fuege: (v: Vorlage, wohin?: Platz) => void; versetze: (gi: number, wohin: Platz) => void; taste: (t: KeyboardEvent, gi: number, bi: number) => void;
  } = $props();

  const HOEHE = 280, grenzen = $derived(z.a!.profil.zonen);
  /** Das Schild trägt beim Ziehen die Farbe der Zone, in der der Block gerade liegt. */
  const farbton = (b: Block) => (b.leistung ? `background:var(--z${zone((b.leistung[0] + b.leistung[1]) / 2, grenzen)});color:var(--auf)` : '');
  type Zug = { x: number; y: number; pxPro: number; skala: number; los: boolean } & (
    | { art: 'dauer'; b: Zeile; dauer: number; runde: number }
    | { art: 'hoehe'; b: Zeile; enden: (0 | 1)[]; von: [number, number] }
    | { art: 'block'; b: Zeile; gi: number }
    | { art: 'rutsch'; gi: number; plaetze: (Platz & { x: number })[]; ziel: (Platz & { x: number }) | null }
    | { art: 'neu'; vorlage: Vorlage; plaetze: (Platz & { x: number })[]; ziel: (Platz & { x: number }) | null; mx: number; my: number });
  let zug = $state<Zug | null>(null), aussen = $state(1000), flaeche = $state<HTMLElement>(), klickSperre = false;

  const breite = $derived(aussen - 36); // ohne den Rand für die Griffe
  const stuecke = $derived.by(() => {
    let start = 0;
    return e.gruppen.flatMap((g, gi) => Array.from({ length: g.mal }, (_, runde) => g.bloecke.map((b, bi) => {
      const s = { b, gi, bi, runde, start };
      start += b.dauer;
      return s;
    })).flat());
  });
  const gesamt = $derived(stuecke.reduce((s, x) => s + x.b.dauer, 0));
  const klammern = $derived(e.gruppen.flatMap((g, gi) => {
    if (g.mal === 1 && g.bloecke.length === 1) return [];
    const start = stuecke.find((s) => s.gi === gi)?.start ?? 0;
    return [{ g, start, dauer: g.mal * g.bloecke.reduce((s, b) => s + b.dauer, 0) }];
  }));
  // Während des Ziehens bleibt der Maßstab stehen, sonst liefe der Block der Maus davon.
  // Kurze Blöcke bleiben greifbar: Dafür darf der Plan bis zur dreifachen Breite wachsen und rollt dann.
  const passend = $derived(gesamt ? Math.max(breite / gesamt, Math.min((breite * 3) / gesamt, 12 / Math.min(...stuecke.map((s) => s.b.dauer)))) : 1);
  const pxPro = $derived(zug?.pxPro ?? passend);
  const skala = $derived(zug?.skala ?? Math.max(1.25, ...stuecke.map((s) => Math.max(...hoehen(s.b)) * 1.15)));

  const linien = $derived.by(() => {
    const oben = watt ? skala * ftp : skala * 100, schritt = [25, 50, 100, 200, 250, 500, 1000].find((s) => oben / s <= 5) ?? 2000;
    return Array.from({ length: Math.floor(oben / schritt) }, (_, i) => ({ y: ((i + 1) * schritt) / oben, text: watt ? `${(i + 1) * schritt} W` : pz((i + 1) * schritt) }));
  });
  const zeiten = $derived.by(() => {
    const min = [1, 2, 5, 10, 15, 30, 60, 120].find((m) => m * 60 * pxPro >= 76) ?? 240;
    return Array.from({ length: Math.min(200, Math.floor(gesamt / 60 / min)) }, (_, i) => (i + 1) * min);
  });

  const wert = (b: Block) => {
    if (b.steigung) return spanne(b.steigung);
    if (!b.leistung) return t('frei');
    const [v, n] = b.leistung.map((l) => Math.round(l * (watt ? ftp : 100)));
    return `${v === n ? v : t('{von} bis {bis}', { von: v, bis: n })} ${watt ? 'W' : '% FTP'}`;
  };
  const form = (b: Block) => {
    const [v, n] = hoehen(b), max = Math.max(v, n, 0.02);
    return { max, poly: v === n ? undefined : `polygon(0 ${(1 - v / max) * 100}%,100% ${(1 - n / max) * 100}%,100% 100%,0 100%)` };
  };

  // ---- Ziehen ----
  const basis = (t: PointerEvent) => ({ x: t.clientX, y: t.clientY, pxPro, skala, los: false });
  function nimm(t: PointerEvent, s: (typeof stuecke)[number], was: 'dauer' | 'block' | 0 | 1) {
    if (t.button) return;
    t.preventDefault();
    t.stopPropagation();
    wahl = s.b.k;
    flaeche?.querySelector<HTMLElement>(`[data-k="${s.b.k}"]`)?.focus({ preventScroll: true });
    if (was === 'dauer') zug = { ...basis(t), art: 'dauer', b: s.b, dauer: s.b.dauer, runde: s.runde };
    else if (was === 'block') zug = { ...basis(t), art: 'block', b: s.b, gi: s.gi };
    else hebe(t, s.b, [was]);
  }
  function hebe(t: { clientX: number; clientY: number }, b: Zeile, enden: (0 | 1)[]) {
    const von = b.leistung ?? b.steigung;
    zug = von ? { x: t.clientX, y: t.clientY, pxPro, skala, los: false, art: 'hoehe', b, enden, von: [von[0], von[1]] } : null;
  }
  /** Alle Lücken; ein einzelner Block darf auch in eine Wiederholung hinein. */
  function luecken(einzeln: boolean, ohne = -1) {
    const v: (Platz & { x: number })[] = [];
    for (const s of stuecke) {
      if (s.bi === 0 && s.runde === 0) v.push({ gi: s.gi, x: s.start });
      else if (einzeln && s.gi !== ohne) v.push({ gi: s.gi, bi: s.bi || e.gruppen[s.gi].bloecke.length, x: s.start });
    }
    v.push({ gi: e.gruppen.length, x: gesamt });
    return v;
  }
  function nimmVorlage(t: PointerEvent, vorlage: Vorlage) {
    klickSperre = false;
    if (!t.button) zug = { ...basis(t), art: 'neu', vorlage, plaetze: luecken(vorlage.mal === 1), ziel: null, mx: 0, my: 0 };
  }
  function ziele(plaetze: (Platz & { x: number })[], t: PointerEvent) {
    const x = (t.clientX - flaeche!.getBoundingClientRect().left) / pxPro;
    return plaetze.reduce((a, b) => (Math.abs(b.x - x) < Math.abs(a.x - x) ? b : a));
  }
  function bewege(t: PointerEvent) {
    if (!zug) return;
    const dx = t.clientX - zug.x, dy = t.clientY - zug.y;
    if (!zug.los) {
      if (Math.hypot(dx, dy) < (zug.art === 'dauer' || zug.art === 'hoehe' ? 2 : 6)) return;
      // Am Block selbst entscheidet die Richtung: hoch und runter ändert die Last, seitwärts den Platz.
      if (zug.art === 'block') {
        if (Math.abs(dy) > Math.abs(dx)) hebe({ clientX: zug.x, clientY: zug.y }, zug.b, [0, 1]);
        else {
          const g = e.gruppen[zug.gi];
          zug = { x: zug.x, y: zug.y, pxPro, skala, los: false, art: 'rutsch', gi: zug.gi, plaetze: luecken(g.mal === 1 && g.bloecke.length === 1, zug.gi), ziel: null };
        }
        if (!zug) return;
      }
      zug.los = true;
      if (zug.art === 'dauer' || zug.art === 'hoehe') merke();
    }
    if (zug.art === 'dauer') {
      // Die Kante in Runde n wandert mit jeder früheren Runde mit.
      const jeRunde = zug.pxPro * (zug.runde + 1), raster = t.shiftKey ? 5 : ([5, 10, 15, 30, 60].find((r) => r * jeRunde >= 3) ?? 60);
      zug.b.dauer = Math.max(5, Math.round((zug.dauer + dx / jeRunde) / raster) * raster);
    } else if (zug.art === 'hoehe') {
      const { b, von, enden } = zug, d = (-dy / HOEHE) * zug.skala, w = b.leistung ?? b.steigung!;
      for (const i of enden) {
        if (b.steigung) w[i] = Math.max(-10, Math.min(20, Math.round((von[i] + d / 0.06) * 2) / 2));
        else {
          const einheit = watt ? ftp : 100, raster = watt && !t.shiftKey ? 5 : 1, hoechstens = watt ? 2000 : 400;
          w[i] = Math.max(0, Math.min(hoechstens, Math.round(((von[i] + d) * einheit) / raster) * raster)) / einheit;
        }
      }
    } else if (zug.art === 'rutsch') zug.ziel = ziele(zug.plaetze, t);
    else if (zug.art === 'neu') {
      const r = flaeche!.parentElement!.getBoundingClientRect();
      zug.mx = t.clientX;
      zug.my = t.clientY;
      zug.ziel = t.clientY > r.top - 20 && t.clientY < r.bottom + 20 && t.clientX > r.left - 20 && t.clientX < r.right + 20 ? ziele(zug.plaetze, t) : null;
    }
  }
  function loslassen() {
    const alt = zug;
    zug = null;
    if (!alt?.los) return;
    if (alt.art === 'rutsch' && alt.ziel) versetze(alt.gi, alt.ziel);
    if (alt.art === 'neu') {
      klickSperre = true;
      if (alt.ziel) fuege(alt.vorlage, { gi: alt.ziel.gi, bi: alt.ziel.bi });
    }
  }
</script>

<svelte:window onpointermove={bewege} onpointerup={loslassen} onpointercancel={() => (zug = null)} />

<div class="palette" role="group" aria-label={t('Block einfügen')}>
  {#each vorlagen as v}
    <button class="platte" onpointerdown={(t) => nimmVorlage(t, v)} onclick={() => { if (!klickSperre) fuege(v); klickSperre = false; }}>
      <span class="bildchen"><Profil bloecke={Array.from({ length: Math.min(v.mal, 3) }, v.bloecke).flat()} mini /></span>{v.name}
    </button>
  {/each}
</div>

<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
<div class="rolle" bind:clientWidth={aussen} onpointerdown={(t) => { if (t.target === t.currentTarget || t.target === flaeche) wahl = null; }}>
  <div class={['flaeche', { zieht: zug?.los }]} bind:this={flaeche} style:width="{Math.max(breite, gesamt * pxPro)}px" style:height="{HOEHE}px" role="group" aria-label={t('Plan')}>
    {#each linien as l}<span class="linie" style:bottom="{l.y * 100}%"><b>{l.text}</b></span>{/each}
    {#each stuecke as s (`${s.b.k}.${s.runde}`)}
      {const f = $derived(form(s.b))}
      {const w = $derived(s.b.dauer * pxPro)}
      <button class={['block', { frei: !s.b.leistung && !s.b.steigung, gewaehlt: s.b.k === wahl, weg: zug?.art === 'rutsch' && zug.los && zug.gi === s.gi }]}
        data-k={s.runde ? undefined : s.b.k} tabindex={s.runde ? -1 : 0} aria-hidden={s.runde ? 'true' : undefined} aria-pressed={s.b.k === wahl}
        aria-label="{uhr(s.b.dauer)}, {wert(s.b)}" title={s.b.k === wahl ? undefined : `${uhr(s.b.dauer)}, ${wert(s.b)}`}
        style:left="{s.start * pxPro}px" style:width="{w}px" style:height="{(f.max / skala) * 100}%"
        onpointerdown={(t) => nimm(t, s, 'block')} onfocus={() => (wahl = s.b.k)} onkeydown={(t) => taste(t, s.gi, s.bi)}>
        <i style:background={farbe(s.b, grenzen)} style:clip-path={f.poly} style:right="{w > 16 ? 3 : 1}px"></i>
        <span class="kante" style:width="{Math.min(12, w / 3)}px" onpointerdown={(t) => nimm(t, s, 'dauer')}></span>
      </button>
      {#if s.b.k === wahl && !(zug?.art === 'rutsch' && zug.los)}
        {const h = $derived(hoehen(s.b))}
        {#if s.b.leistung || s.b.steigung}
          {#if h[0] === h[1]}
            <span class="griff mitte" style:left="{(s.start + s.b.dauer / 2) * pxPro}px" style:bottom="{(h[0] / skala) * 100}%" onpointerdown={(t) => { nimm(t, s, 'block'); hebe(t, s.b, [0, 1]); }}></span>
          {:else}
            {#each [0, 1] as const as i}<span class="griff" style:left="{(s.start + i * s.b.dauer) * pxPro + (i ? -8 : 6)}px" style:bottom="{(h[i] / skala) * 100}%" onpointerdown={(t) => nimm(t, s, i)}></span>{/each}
          {/if}
        {/if}
        {#if s.runde === (zug?.art === 'dauer' ? zug.runde : 0)}
          <span class="schild" style={farbton(s.b)} style:left="clamp(80px, {(s.start + s.b.dauer / 2) * pxPro}px, calc(100% - 80px))" style:bottom="calc({(f.max / skala) * 100}% + 14px)">{uhr(s.b.dauer)}, {wert(s.b)}</span>
        {/if}
      {/if}
    {/each}
    {#if (zug?.art === 'rutsch' || zug?.art === 'neu') && zug.los && zug.ziel}<span class="marke" style:left="{zug.ziel.x * pxPro}px"></span>{/if}
    {#if !stuecke.length}<p class="leer">{t('Tippe oben auf einen Block oder zieh ihn hierher.')}</p>{/if}
  </div>
  <div class="achse" style:width="{Math.max(breite, gesamt * pxPro)}px">
    {#each klammern as k}<span class="klammer" style:left="{k.start * pxPro}px" style:width="{k.dauer * pxPro - 3}px"><b>{k.g.mal} ×</b></span>{/each}
    {#each zeiten as m}<span class="zeit" style:left="{m * 60 * pxPro}px">{m} min</span>{/each}
  </div>
</div>
{#if zug?.art === 'neu' && zug.los}<span class="geist platte" style:left="{zug.mx}px" style:top="{zug.my}px">{zug.vorlage.name}</span>{/if}

<style>
  .palette { display: flex; flex-wrap: wrap; gap: 10px; margin: 20px 0 18px; }
  .palette button { min-height: 52px; padding: 0 20px 0 16px; font-size: 17px; gap: 12px; touch-action: none; -webkit-user-select: none; user-select: none; }
  .bildchen { width: 34px; }
  .bildchen :global(.mini) { height: 24px; }
  .rolle { overflow-x: auto; overflow-y: hidden; padding: 52px 18px 0; background: var(--karte); border-radius: 14px; -webkit-user-select: none; user-select: none; }
  .flaeche { position: relative; }
  .linie { position: absolute; height: 0; left: 0; right: 0; border-top: 1px solid var(--linie); pointer-events: none; }
  .linie b { position: sticky; left: 4px; font: 500 14px var(--schrift); color: var(--tinte2); display: inline-block; transform: translateY(-100%); }
  .block { position: absolute; bottom: 0; min-height: 6px; min-width: 0; padding: 0; border-radius: 0; display: block; cursor: grab; touch-action: none; transition: none; }
  .block i { position: absolute; inset: 0; }
  .block:hover i { filter: brightness(1.08); }
  .gewaehlt { z-index: 1; }
  .gewaehlt::after { content: ''; position: absolute; inset: 0 1px 0 -2px; border: 2px solid var(--tinte); border-bottom: 0; pointer-events: none; }
  .block:focus-visible { outline-offset: 1px; }
  .weg { opacity: 0.35; }
  .kante { position: absolute; right: 0; top: 0; bottom: 0; cursor: ew-resize; touch-action: none; }
  .gewaehlt .kante::after { content: ''; position: absolute; right: 5px; top: 50%; width: 4px; height: min(36px, 60%); transform: translateY(-50%); border-radius: 4px; background: #fff; box-shadow: 0 0 3px #0008; }
  .griff { position: absolute; z-index: 2; width: 20px; height: 20px; margin: 0 0 -10px -10px; border-radius: 50%; background: #fff; border: 3px solid var(--auf); cursor: ns-resize; touch-action: none; }
  .mitte { width: 36px; height: 14px; margin: 0 0 -7px -18px; border-radius: 9px; }
  .schild { position: absolute; z-index: 3; transform: translateX(-50%); white-space: nowrap; padding: 5px 12px; border-radius: 7px; background: var(--tinte); color: var(--gegen); font-size: 16px; font-weight: 500; pointer-events: none; }
  .marke { position: absolute; z-index: 3; top: -20px; bottom: 0; width: 4px; margin-left: -3px; border-radius: 4px; background: var(--tinte); pointer-events: none; }
  .leer { position: absolute; inset: 0; display: grid; place-items: center; color: var(--tinte2); font-size: 18px; pointer-events: none; }
  .achse { position: relative; height: 62px; border-top: 1px solid var(--linie); overflow: hidden; }
  .klammer { position: absolute; top: 8px; height: 10px; border: 2px solid var(--tinte2); border-top: 0; border-radius: 0 0 6px 6px; }
  .klammer b { position: absolute; left: 50%; top: -3px; transform: translateX(-50%); padding: 0 8px; background: var(--voll); font: 600 16px/22px var(--schrift); white-space: nowrap; }
  .zeit { position: absolute; top: 34px; transform: translateX(-100%); padding-right: 6px; border-right: 1px solid var(--linie); font-size: 14px; color: var(--tinte2); white-space: nowrap; }
  .zieht, .zieht .block { cursor: grabbing; }
  .geist { position: fixed; z-index: 10; transform: translate(-50%, -130%); padding: 10px 18px; font-weight: 500; pointer-events: none; }
  @media (max-width: 620px), (max-height: 500px) and (min-width: 540px) { .palette { flex-wrap: nowrap; overflow-x: auto; margin-inline: calc(-1 * var(--rand)); padding: 4px var(--rand) 14px; } .palette button { flex: none; } }
</style>
