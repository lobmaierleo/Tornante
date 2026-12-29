<script lang="ts">
  // Freie Fahrt: die bisher gefahrene Leistung in Zonenfarben, gezeichnet wie der Plan eines Workouts.
  import { z } from '../zustand.svelte';
  import { zone } from '../zonen';
  let { watt, stellen, ftp, hoehe, label }: { watt: number[]; stellen: number; ftp: number; hoehe: string; label: string } = $props();

  const spitze = $derived(Math.max(ftp * 1.25, ...watt));
  const y = (w: number) => +(100 - (w / spitze) * 100).toFixed(1);
  // Eine Fläche je Zone statt eines Elements je Balken.
  const flaechen = $derived.by(() => {
    const d = Array<string>(7).fill('');
    let farbe = 0;
    watt.forEach((w, i) => {
      // Wer genau an einer Zonengrenze fährt, bekäme sonst einen Strichcode: gemittelt und erst 2 % jenseits der Grenze umgefärbt.
      const um = watt.slice(Math.max(0, i - 3), i + 4), m = um.reduce((s, x) => s + x, 0) / um.length / ftp;
      if (![0.98, 1.02].some((k) => zone(m * k, z.a!.profil.zonen) === farbe)) farbe = zone(m, z.a!.profil.zonen);
      d[farbe - 1] += `M${i} 100V${y(w)}h1V100z`;
    });
    return d;
  });
  const linie = $derived(watt.map((w, i) => `${i ? 'L' : 'M'}${i + 0.5} ${y(w)}`).join(''));
</script>

<div class="verlauf" role="img" aria-label={label} style:height={hoehe}>
  <svg viewBox="0 0 {stellen} 100" preserveAspectRatio="none">
    {#each flaechen as d, i}{#if d}<path {d} fill="var(--z{i + 1})" shape-rendering="crispEdges" />{/if}{/each}
    <path class="linie rand" d={linie} /><path class="linie" d={linie} />
  </svg>
  {#if watt.length}<em style:left="{((watt.length - 0.5) / stellen) * 100}%" style:top="{y(watt.at(-1)!)}%"></em>{/if}
</div>

<style>
  .verlauf { position: relative; border-bottom: 3px solid var(--linie); }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
  .linie { fill: none; stroke: var(--tinte); stroke-width: 2.5; stroke-linejoin: round; stroke-linecap: round; vector-effect: non-scaling-stroke; }
  .rand { stroke: var(--gegen); stroke-width: 6; }
  em { position: absolute; width: 17px; height: 17px; margin: -8.5px 0 0 -8.5px; border-radius: 50%; background: var(--tinte); border: 3px solid var(--gegen); }
</style>
