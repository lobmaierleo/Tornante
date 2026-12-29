<script lang="ts">
  // Oben angekommen: erst Himmel mit dem Download, darunter der Blick zurück auf die gefahrene Straße.
  import { asset, resolve } from '$app/paths';
  import { PUBLIC_ANMELDUNG } from '$app/env/public';
  import { APP, BERICHT, DEMO, GERAETE, MAC, QUELLE, WINDOWS } from '../angaben.ts';
  import pass from '../pass.json' with { type: 'json' };
  import Online from './Online.svelte';
  const ende = pass.gipfel[pass.gipfel.length - 1];
</script>

<section id="laden">
  <h2>Laden und losfahren.</h2>
  <p class="sprachen">Auf Deutsch, Englisch, Französisch, Italienisch und Spanisch. Tornante richtet sich nach deinem System.</p>
  <div class="wege">
    <div>
      <h3>Mac</h3>
      <p>Ab macOS 13, unter 10 MB.</p>
      <a class="knopf haupt" href={MAC}>Für den Mac laden</a>
      <h4>Beim ersten Start</h4>
      <ol>
        <li>Entpacken und in den Ordner „Programme“ legen.</li>
        <li>Öffnen. macOS blockiert den ersten Start, weil die App nicht von Apple beglaubigt ist.</li>
        <li>Unter Systemeinstellungen, Datenschutz & Sicherheit auf „Dennoch öffnen“ klicken.</li>
      </ol>
    </div>
    <div>
      <h3>Windows</h3>
      <p>Für 64-Bit-Windows, unter 10 MB.</p>
      <a class="knopf haupt" href={WINDOWS}>Für Windows laden</a>
      <h4>Beim ersten Start</h4>
      <ol>
        <li>Den Installer öffnen. Windows warnt davor, weil er nicht signiert ist.</li>
        <li>„Weitere Informationen“ und dann „Trotzdem ausführen“ wählen.</li>
      </ol>
      <p class="klein">Die Windows-App ist neu und bisher nur mit simulierten Geräten geprüft.</p>
    </div>
    <div>
      <h3>Browser</h3>
      <p>In Chrome oder Edge am Rechner, ohne Installation. Safari und Firefox können nur die Demo.</p>
      <div class="reihe"><a class="knopf" href={APP}>App öffnen</a><a class="verweis" href={DEMO}>Demo ausprobieren</a></div>
      <p class="klein">Open Source unter AGPL-3.0. Deine Fahrten bleiben auf deinem Gerät und lassen sich als FIT-Datei exportieren.</p>
    </div>
  </div>
  <div class="geraete">
    <h3>Geräte</h3>
    <dl>{#each GERAETE as [geraet, wie]}<div><dt>{geraet}</dt><dd>{wie}</dd></div>{/each}</dl>
    <p class="klein">Tornante ist jung. Ganze Fahrten mit simulierten Geräten werden automatisch geprüft, samt Ausfällen und Abstürzen. An echten Geräten gefahren ist bisher nur die Mac-App: mit einem Trainer von Van Rysel, Garmin Rally, HRM 600 und dem zweiteiligen Zwift Click. Noch nicht bestätigt sind das Gefühl der virtuellen Gänge, der ältere Click, Tacx, ältere Wahoo-Trainer, OpenBikeControl und CORE. Hast du eines davon? <a href={BERICHT}>Dein Bericht</a> hilft sehr.</p>
  </div>
</section>

<section class="gipfel" id="online">
  <div class="bild" aria-hidden="true">
    <picture><source media="(prefers-color-scheme: dark)" srcset={asset('passhoehe-dunkel.svg')} /><img src={asset('passhoehe-hell.svg')} alt="" loading="lazy" /></picture>
    <svg viewBox="0 0 4000 1000"><path d={'M' + pass.gipfel.map((p) => p.join(' ')).join('L')} /><circle cx={ende[0]} cy={ende[1]} r="8" /></svg>
  </div>
  <div class="online">
    <h2>Bald auch online.</h2>
    <p>Wir arbeiten an einer Online-Version, die mehr kann.{#if PUBLIC_ANMELDUNG}{' '}Trag dich ein, dann melden wir uns zum Start.{/if}</p>
    {#if PUBLIC_ANMELDUNG}<Online />{/if}
  </div>
  <footer>
    <nav aria-label="Fuß"><a href={QUELLE}>GitHub</a><a href={resolve('/impressum')}>Impressum</a><a href={resolve('/datenschutz')}>Datenschutz</a></nav>
    <p>Tornante ist ein unabhängiges Projekt und steht in keiner Verbindung zu den genannten Marken. Die Namen gehören ihren Inhabern und beschreiben nur die Kompatibilität.</p>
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
