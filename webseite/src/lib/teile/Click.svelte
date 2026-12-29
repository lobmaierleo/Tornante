<script lang="ts">
  import { page } from '$app/state';
  import { ANFANG, GAENGE, druck, type Taste } from '../click.ts';
  import { TEXTE } from '../texte.ts';
  import Clickteil from './Clickteil.svelte';
  const t = $derived(TEXTE[page.data.s as 'de'].click);
  const ZEICHEN: Record<Taste, string> = { plus: '+', minus: '−', hoch: '↑', runter: '↓', links: '←', rechts: '→', y: 'Y', z: 'Z', a: 'A', b: 'B' };
  let s = $state(ANFANG);
  const drueck = (k: Taste) => { s = druck(s, k); };
</script>

<div class="ausschnitt"><svg class="lenker" viewBox="70 0 640 284">
  <defs>
    <linearGradient id="rohr" gradientUnits="userSpaceOnUse" x1="0" y1="98" x2="0" y2="128"><stop offset="0" stop-color="#6A7276" /><stop offset=".35" stop-color="#3A4043" /><stop offset="1" stop-color="#1C1F21" /></linearGradient>
    <linearGradient id="vorbau" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#1C1F21" /><stop offset=".4" stop-color="#4A5154" /><stop offset="1" stop-color="#1C1F21" /></linearGradient>
  </defs>
  <!-- Der Lenker, wie ihn der Fahrer sieht: Vorbau zu ihm hin, die Bögen von ihm weg -->
  <path class="band" d="M106 -16C80 40 88 113 158 113M674 -16C700 40 692 113 622 113" />
  <path d="M150 100H630V126H150Z" fill="url(#rohr)" />
  <path d="M360 126L353 292H427L420 126Z" fill="url(#vorbau)" /><rect x="350" y="86" width="80" height="54" rx="9" fill="#23272A" /><g fill="#8C9599"><circle cx="361" cy="97" r="3.4" /><circle cx="419" cy="97" r="3.4" /><circle cx="361" cy="129" r="3.4" /><circle cx="419" cy="129" r="3.4" /></g>
  <g transform="translate(158 14)"><Clickteil teil="links" {drueck} /></g>
  <g transform="translate(422 14)"><Clickteil teil="rechts" ruft={s.zuletzt ? undefined : 'plus'} {drueck} /></g>
</svg></div>
<div class="flaeche gang">
  <strong>{t.gang} {s.gang}</strong>
  <div class="stufen" aria-hidden="true">{#each { length: GAENGE } as _, i}<i class={{ aktiv: i + 1 === s.gang }} style:height="{22 + i * 3.9}%"></i>{/each}</div>
  <p class="tut" aria-live="polite">{#if s.zuletzt}<kbd>{ZEICHEN[s.zuletzt]}</kbd>{t.tut[s.zuletzt]}{:else}{t.anfang}{/if}</p>
</div>

<style>
  .lenker { display: block; width: min(100%, 940px); max-height: 46vh; min-height: 240px; margin: 0 auto 18px; filter: drop-shadow(0 14px 16px #0b16124d); }
  .band { fill: none; stroke: #24282A; stroke-width: 32; }
  @media (prefers-color-scheme: dark) { .band { stroke: #454D50; } }
  .gang { display: grid; grid-template-columns: auto minmax(0, 1fr) minmax(0, 17em); align-items: center; gap: 14px clamp(20px, 3vw, 44px); padding: 18px clamp(18px, 2vw, 28px); width: 100%; max-width: 1060px; margin-inline: auto; }
  strong { font-size: clamp(38px, 3.6vw, 52px); font-weight: 650; font-stretch: 112%; letter-spacing: -.03em; line-height: 1; min-width: 4.1em; }
  .stufen { display: flex; align-items: flex-end; gap: clamp(2px, .35vw, 5px); height: 52px; }
  .stufen i { flex: 1; border-radius: 3px; background: var(--tinte2); opacity: .28; }
  .stufen .aktiv { background: var(--tinte); opacity: 1; }
  .tut { display: flex; align-items: center; gap: 12px; min-height: 40px; font-size: clamp(18px, 1.5vw, 22px); font-weight: 600; line-height: 1.2; }
  kbd { flex: none; display: inline-grid; place-items: center; width: 38px; height: 38px; border-radius: 50%; font: 700 20px var(--schrift); background: var(--tinte); color: var(--gegen); }
  @media (max-width: 760px) { .gang { grid-template-columns: minmax(0, 1fr); } .tut { order: -1; } .ausschnitt { overflow: hidden; margin-inline: calc(var(--rand) * -1); } .lenker { width: 124%; margin-inline: -12%; max-height: none; min-height: 0; } }
</style>
