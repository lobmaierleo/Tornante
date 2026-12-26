<script lang="ts">
  // Workout als Balken: Breite = Dauer, Höhe = Leistung oder Steigung, Farbe = Zone.
  // Mit `position` wird Gefahrenes voll und Kommendes blass gezeigt, mit `spur` die gefahrene Leistung als Linie darüber.
  import { hoehen } from '../format';
  import type { Block } from '../typen';
  import { z } from '../zustand.svelte';
  import { farbe } from '../zonen';
  let { bloecke, hoehe, mini = false, position = null, spur = null, ftp = 0, label }: {
    bloecke: Block[]; hoehe?: string; mini?: boolean; position?: number | null; spur?: [number, number][] | null; ftp?: number; label?: string;
  } = $props();

  const grenzen = $derived(z.a!.profil.zonen);
  const gesamt = $derived(Math.max(1, bloecke.reduce((s, b) => s + b.dauer, 0)));
  // 125 % der FTP füllen die Höhe; nur wer darüber plant, staucht das Bild.
  const spitze = $derived(Math.max(1.25, ...bloecke.flatMap((b) => (b.leistung || b.steigung ? hoehen(b) : []))));
  const balken = $derived.by(() => {
    let ab = 0;
    return bloecke.map((b) => {
      const [v, n] = hoehen(b), max = Math.max(v, n, 0.02), start = ab;
      ab += b.dauer;
      const form = v === n ? undefined : `polygon(0 ${(1 - v / max) * 100}%,100% ${(1 - n / max) * 100}%,100% 100%,0 100%)`;
      return { start, dauer: b.dauer, hoehe: (max / spitze) * 100, farbe: farbe(b, grenzen), form };
    });
  });
  const spalt = $derived(mini || bloecke.length > 30 ? 1 : 3);
  const anteil = (b: { start: number; dauer: number }) => (position == null ? 100 : Math.max(0, Math.min(100, ((position - b.start) / b.dauer) * 100)));
  const y = (watt: number) => 100 - Math.min(112, (watt / ftp / spitze) * 100);
  /** Die Linie reißt ab, wo Werte fehlen oder ein Abschnitt übersprungen wurde. */
  const weg = $derived.by(() => {
    if (!spur?.length || !ftp) return null;
    const luecke = Math.ceil(gesamt / 400) * 3;
    let d = '', vor = -Infinity;
    for (const [s, w] of spur) { d += `${s - vor > luecke ? 'M' : 'L'}${s} ${y(w).toFixed(1)}`; vor = s; }
    const letzte = spur.at(-1)!, jetzt = position != null && position - vor <= luecke && position >= vor;
    if (jetzt) d += `L${position} ${y(letzte[1]).toFixed(1)}`;
    return { d, punkt: jetzt ? y(letzte[1]) : null };
  });
</script>

<div class={['profil', { mini }]} role={label ? 'img' : undefined} aria-label={label} aria-hidden={label ? undefined : 'true'} style:height={hoehe}>
  {#each balken as b}
    {const a = $derived(anteil(b))}
    <span style:flex-grow={b.dauer} style:height="{b.hoehe}%">
      <i class={{ blass: a < 100 }} style:width="max(1px,calc(100% - {spalt}px))" style:clip-path={b.form}>
        <u style:background={b.farbe} style:mask-image={a < 100 ? `linear-gradient(90deg,#000 ${a}%,#00000052 ${a}%)` : undefined}></u>
      </i>
    </span>
  {/each}
  {#if weg}
    <svg viewBox="0 0 {gesamt} 100" preserveAspectRatio="none"><path class="rand" d={weg.d} /><path d={weg.d} /></svg>
  {/if}
  {#if position != null}
    {#if weg?.punkt != null}<em class="punkt" style:left="{Math.min(100, (position / gesamt) * 100)}%" style:top="{weg.punkt}%"></em>
    {:else}<em class="strich" style:left="{Math.min(100, (position / gesamt) * 100)}%"></em>{/if}
  {/if}
</div>

<style>
  .profil { position: relative; display: flex; align-items: flex-end; min-width: 0; }
  .mini { height: 40px; }
  span { display: block; flex: 0 1 0; min-width: 0; min-height: 3px; }
  i, u { display: block; height: 100%; }
  .blass { background: var(--blass); }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
  path { fill: none; stroke: var(--tinte); stroke-width: 2.5; stroke-linejoin: round; stroke-linecap: round; vector-effect: non-scaling-stroke; }
  .rand { stroke: var(--gegen); stroke-width: 6; }
  em { position: absolute; }
  .punkt { width: 17px; height: 17px; margin: -8.5px 0 0 -8.5px; border-radius: 50%; background: var(--tinte); border: 3px solid var(--gegen); }
  .strich { top: -10px; bottom: 0; width: 3px; margin-left: -1px; background: var(--tinte); }
</style>
