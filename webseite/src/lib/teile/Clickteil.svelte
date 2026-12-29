<script lang="ts">
  // Ein Teil des neueren Zwift Click, selbst gezeichnet nach Fotos: Raute mit Steuerkreuz oder vier farbigen Tasten, darunter die Schaltzunge. 200 × 250.
  import { page } from '$app/state';
  import type { Taste } from '../click.ts';
  import { TEXTE } from '../texte.ts';
  let { teil, bedienbar, ruft, drueck }: { teil: 'links' | 'rechts'; bedienbar?: Taste[]; ruft?: Taste; drueck: (t: Taste) => void } = $props();
  const uid = $props.id();
  const name = $derived(TEXTE[page.data.s as 'de'].click.name);
  const PFEILE: [Taste, number, number, number][] = [['hoch', 100, 61, 0], ['rechts', 135, 96, 90], ['runter', 100, 131, 180], ['links', 65, 96, 270]];
  const KNOEPFE: [Taste, number, number, string][] = [['y', 100, 59, '#2F86AE'], ['z', 63, 96, '#D2541F'], ['a', 137, 96, '#3E8E47'], ['b', 100, 133, '#B23A7E']];
  const zunge = $derived<Taste>(teil === 'links' ? 'minus' : 'plus'), geht = (t: Taste) => !bedienbar || bedienbar.includes(t);
  let an = $state<Taste | null>(null), uhr: ReturnType<typeof setTimeout>;
  function druecke(t: Taste) { an = t; clearTimeout(uhr); uhr = setTimeout(() => (an = null), 200); drueck(t); }
  const taste = (t: Taste) => geht(t)
    ? { role: 'button', tabindex: 0, 'aria-label': name[t], onclick: () => druecke(t), onkeydown: (e: KeyboardEvent) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); druecke(t); } } }
    : { 'aria-hidden': true as const };
</script>

<defs>
  <linearGradient id="{uid}-koerper" x1="0" y1="0" x2="0.35" y2="1"><stop offset="0" stop-color="#3A3D40" /><stop offset=".5" stop-color="#25272A" /><stop offset="1" stop-color="#17181A" /></linearGradient>
  <linearGradient id="{uid}-zunge" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1D1F21" /><stop offset=".72" stop-color="#2B2D30" /><stop offset="1" stop-color="#3B3E42" /></linearGradient>
  <pattern id="{uid}-noppen" width="5" height="5" patternUnits="userSpaceOnUse"><circle cx="2.5" cy="2.5" r="1" fill="#0C0D0E" /></pattern>
</defs>
<g aria-hidden="true">
  {#each [45, 135, 225, 315] as grad}<g transform="rotate({grad} 100 96)"><rect x="82" y="-2" width="36" height="30" rx="7" fill="#1B1C1E" /><path d="M86 8H114" stroke="#3C3F43" stroke-width="2.5" stroke-linecap="round" /></g>{/each}
</g>
<g class={['taste', { an: an === zunge }]} {...taste(zunge)}>
  <path class="rand" d="M54 158 C64 184 63 208 67 224 C71 239 82 243 100 243 C118 243 129 239 133 224 C137 208 136 184 146 158Z" fill="url(#{uid}-zunge)" />
  <path d="M70 180H130L125 236H75Z" fill="url(#{uid}-noppen)" />
  {#if ruft === zunge}<circle class="welle" cx="100" cy="213" r="24" />{/if}
  <path class="zeichen" d={teil === 'links' ? 'M90 213H110' : 'M90 213H110M100 203V223'} />
</g>
<g aria-hidden="true">
  <rect x="20" y="16" width="160" height="160" rx="54" transform="rotate(45 100 96)" fill="url(#{uid}-koerper)" stroke="#4A4E52" stroke-width="1" />
  <rect x="52" y="48" width="96" height="96" rx="19" transform="rotate(45 100 96)" fill="#101112" />
  <rect x="91" y="18" width="18" height="5" rx="2.5" fill="#63E6E2" />
</g>
{#if teil === 'links'}
  <rect x="57" y="53" width="86" height="86" rx="15" transform="rotate(45 100 96)" fill="#26282B" aria-hidden="true" />
  {#each PFEILE as [k, x, y, grad] (k)}
    <g class={['taste', { an: an === k, stumm: !geht(k) }]} {...taste(k)}>
      <circle class="ziel" cx={x} cy={y} r="21" />
      <path class="zeichen" transform="translate({x} {y}) rotate({grad})" d="M-7 3.5L0 -3.5L7 3.5" />
    </g>
  {/each}
{:else}
  {#each KNOEPFE as [k, x, y, farbe] (k)}
    <g class={['taste', { an: an === k, stumm: !geht(k) }]} {...taste(k)}>
      {#if ruft === k}<circle class="welle" cx={x} cy={y} r="17" />{/if}
      <circle cx={x} cy={y} r="19" fill="#0B0C0D" /><circle class="kappe" cx={x} cy={y} r="16" fill={farbe} /><path d="M{x - 10.5} {y - 8}A13.2 13.2 0 0 1 {x + 10.5} {y - 8}" fill="none" stroke="#fff" stroke-opacity=".35" stroke-width="1.6" stroke-linecap="round" />
      <text {x} {y} dy=".36em">{k.toUpperCase()}</text>
    </g>
  {/each}
{/if}

<style>
  .ziel { fill: transparent; }
  .zeichen { fill: none; stroke: #F4F6F6; stroke-width: 4; stroke-linecap: round; stroke-linejoin: round; }
  text { fill: #fff; font: 800 17px var(--schrift); font-stretch: 112%; text-anchor: middle; pointer-events: none; user-select: none; -webkit-user-select: none; }
  .taste[role] { cursor: pointer; -webkit-tap-highlight-color: transparent; touch-action: manipulation; }
  .taste:focus { outline: none; }
  .taste:focus-visible :is(.ziel, .kappe, .rand) { stroke: #63E6E2; stroke-width: 3.5; }
  .an { transform: translateY(1.5px); }
  .an :is(.kappe, .rand) { filter: brightness(1.35); }
  .an .ziel { fill: #ffffff2e; }
  .welle { pointer-events: none; fill: none; stroke: #fff; stroke-width: 3; opacity: .6; transform: scale(1.2); transform-box: fill-box; transform-origin: center; }
  @media (hover: hover) { .taste[role]:hover :is(.kappe, .rand) { filter: brightness(1.18); } .taste[role]:hover .ziel { fill: #ffffff1c; } }
  @media (prefers-reduced-motion: no-preference) {
    .welle { animation: welle 1.8s ease-out infinite; }
    @keyframes welle { from { opacity: .8; transform: scale(1); } to { opacity: 0; transform: scale(1.5); } }
  }
</style>
