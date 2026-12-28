<script lang="ts">
  // Leistung und Puls über die Fahrzeit, dahinter die geplanten Abschnitte
  import { uhr } from '../format';
  import type { Auswertung } from '../typen';
  import { t } from '../sprache.svelte';
  import { z } from '../zustand.svelte';
  let { d }: { d: Auswertung } = $props();
  // Schmale Fenster zeichnen in echter Größe statt verkleinert, sonst wird die Schrift unlesbar.
  let platz = $state(1344);
  const schmal = $derived(platz < 700);
  const B = $derived(schmal ? Math.max(300, platz) : 1344), H = $derived(schmal ? 260 : 370);
  const L = 56, O = 20;
  const R = $derived(B - (schmal ? 74 : 94)), U = $derived(H - 35);
  const dauer = $derived(Math.max(1, d.werte.dauer_s));
  const spitze = $derived(Math.max(150, ...d.kurve.punkte.flatMap((p) => [p[1] ?? 0, p[2] ?? 0]), ...d.kurve.ziele.flatMap((g) => [g[2], g[3]])));
  const stufe = $derived([50, 100, 200, 250, 500, 1000].find((s) => spitze / s <= 4) ?? 1000);
  const oben = $derived(Math.max(spitze * 1.04, stufe * Math.floor(spitze / stufe)));
  const x = (s: number) => L + (s / dauer) * (R - L);
  const y = (v: number) => U - (v / oben) * (U - O);
  const waage = $derived(Array.from({ length: Math.floor(oben / stufe) + 1 }, (_, i) => i * stufe));
  const zeitstufe = $derived([5, 10, 30, 60, 120, 300, 600, 900, 1200, 1800, 3600, 7200].find((s) => dauer / s <= (schmal ? 3 : 7)) ?? 14400);
  const zeiten = $derived(Array.from({ length: Math.floor(dauer / zeitstufe) + 1 }, (_, i) => i * zeitstufe));
  const beschrifte = (s: number) => (zeitstufe < 60 ? uhr(s) : String(s / 60));
  /** Fehlende Werte unterbrechen die Linie. */
  function linie(i: 1 | 2): string {
    let weg = '', offen = false;
    for (const p of d.kurve.punkte) {
      const v = p[i];
      if (v != null) weg += `${offen ? 'L' : 'M'}${x(p[0]).toFixed(1)} ${y(v).toFixed(1)}`;
      offen = v != null;
    }
    return weg;
  }
  /** Fläche unter der Leistung, je Lücke eine eigene */
  const flaeche = $derived.by(() => {
    let weg = '', ab: number | null = null, zuletzt = 0;
    for (const [s, w] of d.kurve.punkte) {
      if (w == null) { if (ab != null) weg += `L${x(zuletzt).toFixed(1)} ${U}Z`; ab = null; continue; }
      if (ab == null) { weg += `M${x(s).toFixed(1)} ${U}`; ab = s; }
      weg += `L${x(s).toFixed(1)} ${y(w).toFixed(1)}`;
      zuletzt = s;
    }
    return ab == null ? weg : `${weg}L${x(zuletzt).toFixed(1)} ${U}Z`;
  });
  // Waagrechte Farbschichten: Jede Zone beginnt genau bei ihrer Wattgrenze.
  const id = $props.id();
  const schichten = $derived.by(() => {
    const g = [0, ...z.a!.profil.zonen.map((p) => ((p + 0.5) / 100) * d.einheit.ftp), Infinity];
    return g.slice(0, 7).map((von, i) => ({ von: Math.min(1, von / oben), bis: Math.min(1, g[i + 1] / oben), nr: i + 1 })).filter((s) => s.von < 1);
  });
  const letzter = (i: 1 | 2) => d.kurve.punkte.findLast((p) => p[i] != null)?.[i] ?? null;
  const marken = $derived.by(() => {
    const p = letzter(1), h = letzter(2);
    let yp = p == null ? null : y(p) + 5, yh = h == null ? null : y(h) + 5;
    if (yp != null && yh != null && Math.abs(yp - yh) < 20) { const m = (yp + yh) / 2; [yp, yh] = yp > yh ? [m + 10, m - 10] : [m - 10, m + 10]; }
    return { yp, yh };
  });
</script>
<div bind:clientWidth={platz}>
<svg viewBox="0 0 {B} {H}" role="img" aria-label={t('Leistung und Puls über {min} Minuten', { min: Math.round(dauer / 60) })}>
  <defs><linearGradient id="{id}-z" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1={U} y2={O}>{#each schichten as s}<stop offset={s.von} style="stop-color:var(--z{s.nr})" /><stop offset={s.bis} style="stop-color:var(--z{s.nr})" />{/each}</linearGradient></defs>
  <path d={flaeche} fill="url(#{id}-z)" />
  {#each waage as v, i}<line x1={L} x2={R} y1={y(v)} y2={y(v)} style="stroke:var(--linie)" /><text x={L - 10} y={y(v) + 5} text-anchor="end">{v}{i === waage.length - 1 ? ' W' : ''}</text>{/each}
  {#each zeiten as s, i}<text x={x(s)} y={H - 10} text-anchor="middle">{beschrifte(s)}{i === zeiten.length - 1 && zeitstufe >= 60 ? ' min' : ''}</text>{/each}
  {#each d.kurve.ziele as [ab, bis, v, n]}
    {const a = $derived(x(ab) + 1.5)}{const b = $derived(Math.max(a + 1, x(bis) - 1.5))}
    {#if Math.abs(v - n) < 2}<rect x={a} y={y(v)} width={b - a} height={U - y(v)} class="plan" />{:else}<path d="M{a} {U}V{y(v)}L{b} {y(n)}V{U}Z" class="plan" />{/if}
  {/each}
  <path d={linie(2)} fill="none" style="stroke:var(--gegen)" stroke-width="7" stroke-linejoin="round" />
  <path d={linie(2)} fill="none" style="stroke:var(--tinte)" stroke-width="2.5" stroke-linejoin="round" />
  {#if marken.yp != null}<text x={R + 10} y={marken.yp}>{t('Leistung')}</text>{/if}
  {#if marken.yh != null}<text x={R + 10} y={marken.yh} style="fill:var(--tinte)">{t('Puls')}</text>{/if}
</svg>
</div>
<style>
  svg { width: 100%; height: auto; max-height: 44vh; }
  text { font: 500 15px var(--schrift); fill: var(--tinte2); }
  .plan { fill: none; stroke: var(--tinte); stroke-width: 1.5; stroke-dasharray: 3 4; opacity: 0.6; }
</style>
