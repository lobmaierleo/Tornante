<script lang="ts">
  import { ANFANG, GAENGE, druck, type Taste } from '../click.ts';
  import Clickteil from './Clickteil.svelte';
  let s = $state(ANFANG), gedrueckt = $state(false);
  function drueck(t: Taste) { s = druck(s, t); gedrueckt = true; }
</script>

<div class="ausschnitt"><svg class="lenker" viewBox="64 14 732 278">
  <path class="rohr" d="M120 276 C70 262 74 190 118 160 C150 138 176 128 220 128 H640 C684 128 710 138 742 160 C786 190 790 262 740 276" /><rect class="vorbau" x="396" y="104" width="68" height="48" rx="14" />
  <g transform="translate(212 24)"><Clickteil teil="links" bedienbar={['minus']} {drueck} /></g>
  <g transform="translate(488 24)"><Clickteil teil="rechts" bedienbar={['plus']} ruft={gedrueckt ? undefined : 'plus'} {drueck} /></g>
</svg></div>
<div class="flaeche gang">
  <strong aria-live="polite">Gang {s.gang}</strong>
  <div class="stufen" aria-hidden="true">{#each { length: GAENGE } as _, i}<i class={{ aktiv: i + 1 === s.gang }} style:height="{22 + i * 3.9}%"></i>{/each}</div>
  <span class="leise">von {GAENGE}</span>
  <p class="klein">Gänge gibt es beim freien Fahren und an Anstiegen. Bei Intervallen nach Watt ändern + und − das Workout um 5 %. Der linke Teil des neueren Click sperrt sich ohne Zwift nach einer Weile. Die App merkt das, dann schaltet B rechts leichter.</p>
</div>

<style>
  .lenker { display: block; width: min(100%, 940px); max-height: 41vh; min-height: 200px; margin: 0 auto 16px; }
  .rohr { fill: none; stroke: #34433F; stroke-width: 22; stroke-linecap: round; }
  .vorbau { fill: #1A1C1E; }
  @media (prefers-color-scheme: dark) { .rohr { stroke: #C6D0CD; } .vorbau { fill: #F2F2F0; } }
  .gang { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 14px 26px; padding: 20px clamp(18px, 2vw, 28px); }
  strong { font-size: clamp(38px, 3.6vw, 52px); font-weight: 650; font-stretch: 112%; letter-spacing: -.03em; line-height: 1; min-width: 4.1em; }
  .stufen { flex: 1; display: flex; align-items: flex-end; gap: clamp(3px, .45vw, 6px); height: 66px; }
  .stufen i { flex: 1; border-radius: 3px; background: var(--tinte2); opacity: .28; }
  .stufen .aktiv { background: var(--tinte); opacity: 1; }
  p { flex-basis: 100%; }
  @media (max-width: 760px) { .stufen { order: 3; flex-basis: 100%; height: 54px; } p { order: 4; } .ausschnitt { overflow: hidden; margin-inline: calc(var(--rand) * -1); } .lenker { width: 150%; margin-inline: -25%; max-height: none; } }
</style>
