<script lang="ts">
  import { t } from '../sprache.svelte';
  import type { Knopf } from '../typen';
  import { ZEICHEN } from './click';
  /** Ein Teil des Zwift Click als SVG-Gruppe von 160 × 220. `ruft` hebt Tasten hervor, die gerade dran sind. */
  let { teil, an, ruft = [], tippe }: { teil: 'links' | 'rechts' | 'beide'; an: Set<Knopf>; ruft?: Knopf[]; tippe?: (k: Knopf) => void } = $props();
  const TASTEN: Record<typeof teil, [Knopf, number, number, number][]> = {
    links: [['minus', 80, 54, 34], ['hoch', 80, 122, 19], ['links', 46, 154, 19], ['rechts', 114, 154, 19], ['runter', 80, 186, 19]],
    rechts: [['plus', 80, 54, 34], ['y', 80, 122, 19], ['z', 46, 154, 19], ['a', 114, 154, 19], ['b', 80, 186, 19]],
    beide: [['plus', 80, 62, 38], ['minus', 80, 158, 38]],
  };
</script>

<rect class="huelle" x="4" y="4" width="152" height="212" rx="44" />
{#each TASTEN[teil] as [k, x, y, r] (k)}
  <!-- Nur in der Demo antippbar, dort ersetzt das Bild den echten Click. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <g class={['taste', { an: an.has(k), ruft: ruft.includes(k), tippbar: tippe }]} role={tippe ? 'button' : undefined} tabindex={tippe ? 0 : undefined} aria-label={tippe ? t('Demo-Taste {taste}', { taste: ZEICHEN[k] }) : undefined}
    onclick={() => tippe?.(k)} onkeydown={(e) => { if (tippe && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); tippe(k); } }}>
    {#if ruft.includes(k)}<circle class="welle" cx={x} cy={y} {r} />{/if}
    <circle class="kappe" cx={x} cy={y} {r} />
    <text {x} {y} dy=".35em" font-size={r * 1.15}>{ZEICHEN[k]}</text>
  </g>
{/each}

<style>
  .huelle { fill: var(--platte); stroke: var(--linie); stroke-width: 2; }
  .kappe { fill: var(--voll); stroke: var(--tinte2); stroke-width: 2; transition: fill .12s; }
  text { fill: var(--tinte); font-family: var(--schrift); font-weight: 650; text-anchor: middle; pointer-events: none; }
  .an .kappe { fill: var(--tinte); stroke: var(--tinte); }
  .an text { fill: var(--gegen); }
  .ruft .kappe { stroke: var(--tinte); stroke-width: 4; }
  .tippbar { cursor: pointer; }
  .tippbar:focus-visible { outline: none; }
  .tippbar:focus-visible .kappe { stroke: var(--tinte); stroke-width: 6; }
  .welle { fill: none; stroke: var(--tinte); stroke-width: 3; opacity: 0; transform-box: fill-box; transform-origin: center; }
  @media (prefers-reduced-motion: no-preference) {
    .welle { animation: welle 1.8s ease-out infinite; }
    @keyframes welle { from { opacity: .7; transform: scale(1); } to { opacity: 0; transform: scale(1.6); } }
  }
</style>
