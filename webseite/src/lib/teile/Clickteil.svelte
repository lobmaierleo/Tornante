<script lang="ts">
  // Ein Teil des Zwift Click, gezeichnet wie in der Anleitung der App (app/ui/src/teile/Clickteil.svelte).
  import type { Taste } from '../click.ts';
  let { teil, bedienbar, ruft, drueck }: { teil: 'links' | 'rechts'; bedienbar: Taste[]; ruft?: Taste; drueck: (t: Taste) => void } = $props();
  const TASTEN: Record<typeof teil, [Taste, string, string, number, number, number][]> = {
    links: [['minus', '−', 'Minus', 80, 54, 34], ['hoch', '↑', '', 80, 122, 19], ['links', '←', '', 46, 154, 19], ['rechts', '→', '', 114, 154, 19], ['runter', '↓', '', 80, 186, 19]],
    rechts: [['plus', '+', 'Plus', 80, 54, 34], ['y', 'Y', 'Y', 80, 122, 19], ['z', 'Z', 'Z', 46, 154, 19], ['a', 'A', 'A', 114, 154, 19], ['b', 'B', 'B', 80, 186, 19]],
  };
  let an = $state<Taste | null>(null), uhr: ReturnType<typeof setTimeout>;
  function druecke(t: Taste) { an = t; clearTimeout(uhr); uhr = setTimeout(() => (an = null), 220); drueck(t); }
</script>

<rect class="huelle" x="4" y="4" width="152" height="212" rx="44" />
{#each TASTEN[teil] as [k, zeichen, name, x, y, r] (k)}
  {#if bedienbar.includes(k)}
    {#if ruft === k}<circle class="welle" cx={x} cy={y} {r} />{/if}
    <g class={['taste', { an: an === k }]} role="button" tabindex="0" aria-label={name} onclick={() => druecke(k)} onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); druecke(k); } }}>
      <circle class="ziel" cx={x} cy={y} r={r + 4} />
      <circle class="kappe" cx={x} cy={y} {r} /><text {x} {y} dy=".35em" font-size={r * 1.15}>{zeichen}</text>
    </g>
  {:else}
    <g class="stumm" aria-hidden="true"><circle class="kappe" cx={x} cy={y} {r} /><text {x} {y} dy=".35em" font-size={r * 1.15}>{zeichen}</text></g>
  {/if}
{/each}

<style>
  .huelle { fill: var(--platte); stroke: var(--linie); stroke-width: 2; }
  .kappe { fill: var(--voll); stroke: var(--tinte2); stroke-width: 2.5; }
  .ziel { fill: transparent; }
  text { fill: var(--tinte); font-family: var(--schrift); font-weight: 650; text-anchor: middle; pointer-events: none; user-select: none; -webkit-user-select: none; }
  .taste { cursor: pointer; -webkit-tap-highlight-color: transparent; touch-action: manipulation; }
  .taste:focus-visible { outline: none; }
  .taste:focus-visible .kappe { stroke: var(--tinte); stroke-width: 7; }
  .an .kappe { fill: var(--tinte); stroke: var(--tinte); }
  .an text { fill: var(--gegen); }
  .stumm { opacity: .35; }
  .welle { pointer-events: none; fill: none; stroke: var(--tinte); stroke-width: 3; opacity: .5; transform: scale(1.22); transform-box: fill-box; transform-origin: center; }
  @media (hover: hover) { .taste:hover .kappe { stroke: var(--tinte); stroke-width: 4; } }
  @media (prefers-reduced-motion: no-preference) {
    .kappe { transition: fill .12s; }
    .welle { animation: welle 1.8s ease-out infinite; }
    @keyframes welle { from { opacity: .7; transform: scale(1); } to { opacity: 0; transform: scale(1.5); } }
  }
</style>
