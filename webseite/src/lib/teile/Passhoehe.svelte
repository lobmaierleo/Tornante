<script lang="ts">
  // Oben angekommen: erst Himmel mit dem Download, darunter der Blick zurück auf die gefahrene Straße.
  import { asset } from '$app/paths';
  import { page } from '$app/state';
  import { PUBLIC_ANMELDUNG } from '$app/env/public';
  import { APP, BERICHT, DEMO, MAC, QUELLE, WINDOWS } from '../angaben.ts';
  import pass from '../pass.json' with { type: 'json' };
  import { TEXTE, pfad, type Sprache } from '../texte.ts';
  import GitHub from './GitHub.svelte';
  import Online from './Online.svelte';
  const s: Sprache = $derived(page.data.s), t = $derived(TEXTE[s].laden), k = $derived(TEXTE[s].tal), e = $derived(TEXTE[s].ende);
  const ende = pass.gipfel[pass.gipfel.length - 1];
</script>

<section id="laden">
  <h2>{t.titel}</h2>
  <p class="sprachen">{t.sprachen}</p>
  <div class="wege">
    <div>
      <h3>Mac</h3>
      <p>{t.mac}</p>
      <a class="knopf haupt" href={MAC}>{k.mac}</a>
      <h4>{t.erster}</h4>
      <ol>{#each t.macSchritte as z}<li>{z}</li>{/each}</ol>
    </div>
    <div>
      <h3>Windows</h3>
      <p>{t.windows}</p>
      <a class="knopf haupt" href={WINDOWS}>{k.windows}</a>
      <h4>{t.erster}</h4>
      <ol>{#each t.windowsSchritte as z}<li>{z}</li>{/each}</ol>
      <p class="klein">{t.windowsNeu}</p>
    </div>
    <div>
      <h3>Browser</h3>
      <p>{t.browser}</p>
      <div class="reihe"><a class="knopf" href={APP}>{t.oeffnen}</a><a class="verweis" href={DEMO}>{k.demo}</a></div>
      <p class="klein">{t.offen}</p>
    </div>
  </div>
  <div class="geraete">
    <h3>{t.geraete}</h3>
    <dl>{#each t.liste as [geraet, wie]}<div><dt>{geraet}</dt><dd>{wie}</dd></div>{/each}</dl>
    <p class="klein">{t.ehrlich} <a href={BERICHT}>{t.bericht}</a></p>
  </div>
</section>

<section class="gipfel" id="online">
  <div class="bild" aria-hidden="true">
    <picture><source media="(prefers-color-scheme: dark)" srcset={asset('passhoehe-dunkel.svg')} /><img src={asset('passhoehe-hell.svg')} alt="" loading="lazy" /></picture>
    <svg viewBox="0 0 4000 1000"><path d={'M' + pass.gipfel.map((p) => p.join(' ')).join('L')} /><circle cx={ende[0]} cy={ende[1]} r="8" /></svg>
  </div>
  <div class="online">
    <h2>{PUBLIC_ANMELDUNG ? e.mit : e.ohne}</h2>
    {#if PUBLIC_ANMELDUNG}<div class="eintragen"><Online ort="ende" /></div>{:else}<p>{e.ohneText}</p><a class="knopf haupt quelle" href={QUELLE}><GitHub />{TEXTE[s].kopf.github}</a>{/if}
  </div>
  <footer>
    <nav aria-label={e.fuss}><a href={QUELLE}>GitHub</a><a href={pfad(s, '/impressum')}>{e.impressum}</a><a href={pfad(s, '/datenschutz')}>{e.datenschutz}</a></nav>
    <p>{k.herkunft}. {e.marken}</p>
  </footer>
</section>

<style>
  /* Ragt in den leeren Himmel über dem Pass, damit kein ganzer Bildschirm leer bleibt. */
  #laden { position: relative; margin-top: -50vh; background: linear-gradient(transparent, var(--himmel) 50vh); padding: clamp(40px, 9vh, 96px) var(--rand) 0; }
  .sprachen { margin-top: 18px; max-width: 34em; color: var(--tinte2); }
  .wege { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 290px), 1fr)); gap: 44px clamp(32px, 4.4vw, 76px); margin-top: clamp(28px, 5vh, 52px); }
  .wege p { margin: 8px 0 22px; color: var(--tinte2); }
  .wege .klein { margin: 34px 0 0; }
  .reihe { gap: 12px 26px; }
  h4 { margin-top: 32px; font-size: 1em; font-weight: 650; }
  ol { margin-top: 8px; padding-left: 1.2em; color: var(--tinte2); }
  li { margin-top: 6px; padding-left: 4px; }
  .eintragen { margin-top: 24px; }
  .quelle { gap: 12px; margin-top: 24px; }
  .geraete { margin-top: clamp(48px, 8vh, 88px); }
  dl { margin: 18px 0 20px; }
  dl div { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.4fr); gap: 2px clamp(20px, 4vw, 64px); padding: 12px 0; border-top: 2px solid var(--linie); }
  dt { font-weight: 600; } dd { margin: 0; color: var(--tinte2); }
  .geraete .klein { max-width: 52em; }
  .gipfel { position: relative; overflow: hidden; min-height: 1180px; padding: 0 var(--rand) 28px; display: flex; flex-direction: column; justify-content: flex-end; background: linear-gradient(var(--himmel) 50%, var(--vorn) 50%); }
  /* Unter 1440 px rückt das Bild nach rechts hinaus, damit die Straße neben dem Text bleibt. */
  .bild { position: absolute; right: min(0px, 100vw - 1440px); bottom: 0; height: max(1180px, 45vw); aspect-ratio: 4; }
  .bild :is(img, svg) { position: absolute; inset: 0; width: 100%; height: 100%; }
  path { fill: none; stroke: var(--tinte); stroke-width: 3.6; stroke-linejoin: round; stroke-linecap: round; }
  circle { fill: var(--tinte); stroke: var(--himmel); stroke-width: 3; }
  .online, footer { position: relative; }
  .online { max-width: 700px; }
  .online > p { margin-top: 16px; max-width: 30em; }
  footer { margin-top: 56px; font-size: 16px; }
  nav { display: flex; flex-wrap: wrap; gap: 4px 28px; font-weight: 600; font-size: 18px; }
  nav a { padding: 8px 0; text-underline-offset: 5px; }
  footer p { margin-top: 8px; max-width: 58em; }
  @media (max-width: 760px) {
    dl div { grid-template-columns: minmax(0, 1fr); }
  }
  @media (max-width: 1239px) {
    /* Schmal liegt die Landschaft über dem Text statt dahinter. */
    .gipfel { min-height: 0; padding-top: 640px; background: linear-gradient(var(--himmel) 300px, var(--vorn) 300px); }
    .bild { top: 0; bottom: auto; right: -86px; height: 640px; }
  }
</style>
