<script lang="ts">
  import { fest, minuten, spanne, titelgroesse } from '../format';
  import { entsperre } from '../toene';
  import { t } from '../sprache.svelte';
  import { plattform, tu, z } from '../zustand.svelte';
  import Profil from '../teile/Profil.svelte';
  import Symbol from '../teile/Symbol.svelte';

  const a = $derived(z.a!), w = $derived(a.vorschlag);
  const trainer = $derived(a.geraete.find((g) => g.trainer));
  const andere = $derived(a.geraete.filter((g) => !g.trainer && !g.click));
  // Die zwei Teile des Zwift Click zählen hier als ein Gerät.
  const click = $derived(a.geraete.filter((g) => g.click && g.gewollt));
  function los(art: string, daten = {}) { entsperre(); void tu(art, daten); }
</script>

<main class={{ leer: !w }}>
  {#if w}
    <h1 style:--gross={titelgroesse(w.name, '100vw - 96px', 40, 104)}>{fest(w.name)}</h1>
    <p class="unter">{minuten(w.dauer_s)} min, {w.steigung && !w.intervall_w ? t('Steigung {wert}', { wert: spanne(w.steigung) }) : w.intervall_w ? t('{watt} W in den Intervallen', { watt: w.intervall_w }) : t('Ø {watt} W', { watt: w.mittel_w })}</p>
  {:else}
    <h1>{t('Noch kein Workout')}</h1>
    <p class="unter">{plattform.dateien ? t('Bau dir dein erstes oder importiere eine ZWO-Datei. Frei fahren geht immer.') : t('Bau dir hier dein erstes. Frei fahren geht immer.')}</p>
  {/if}
  <div class="zeile">
    {#if w}<button class="haupt" aria-keyshortcuts="Enter" onclick={() => los('losfahren', { workout: w.id })}><Symbol name="start" voll />{t('Losfahren')}</button>
    {:else}<button class="haupt" onclick={() => { z.editor = { id: null, kopie: false }; z.seite = 'editor'; }}><Symbol name="plus" />{t('Workout bauen')}</button>{/if}
    <button class="platte" onclick={() => los('frei_fahren')}>{t('Frei fahren')}</button>
    <button class="leise" onclick={() => (z.seite = 'workouts')}>{w ? t('Anderes Workout') : t('Zu den Workouts')}</button>
  </div>
  {#if !a.profil.eingerichtet}
    <p class="tipp">{t('Die Ziele rechnen mit einer FTP von {ftp} W.', { ftp: a.profil.ftp })} <button class="link" onclick={() => (z.seite = 'profil')}>{t('Eigene FTP eintragen')}</button></p>
  {/if}
</main>

{#if w}<div class="bild"><Profil bloecke={w.bloecke} hoehe="100%" label={t('Workout-Profil, {zahl} Abschnitte in {min} Minuten', { zahl: w.bloecke.length, min: minuten(w.dauer_s) })} /></div>{/if}

<footer>
  {#if !a.bluetooth && !a.demo}
    <div class="zeile leiste"><span class="zeile"><Symbol name="warnung" class="warnung" />{plattform.art === 'app' ? t('Bluetooth ist aus oder nicht erlaubt.') : t('Dieser Browser kann kein Bluetooth. Nutze Chrome, Edge oder die App.')}</span><button onclick={() => (z.geraeteOffen = true)}>{t('Mehr dazu')}</button></div>
  {:else}
    <div class="zeile leiste">
      {#if a.demo}<span class="leise">{t('Demo')}</span>{/if}
      <span class="zeile">
        {#if trainer?.zustand === 'verbunden'}<Symbol name="haken" class="haken" />{t('Trainer verbunden')}
        {:else}<Symbol name="leer" class="leise" />{trainer ? (trainer.auswahl_noetig ? t('Trainer neu auswählen') : trainer.gewollt ? t('Trainer wird gesucht …') : t('Trainer getrennt')) : t('Kein Trainer')}{/if}
      </span>
      {#each andere as g (g.id)}
        <span class="zeile">
          {#if g.zustand === 'verbunden'}<Symbol name="haken" class="haken" />{g.dienste.includes(0x180d) ? t('Puls {wert}', { wert: g.puls ? `${Math.round(g.puls)} bpm` : '–' }) : g.name}
          {:else}<Symbol name="leer" class="leise" />{t(g.auswahl_noetig ? '{name} neu auswählen' : g.gewollt ? '{name} wird gesucht …' : '{name} getrennt', { name: g.name })}{/if}
        </span>
      {/each}
      {#if click.length}<span class="zeile"><Symbol name={a.click ? 'haken' : 'leer'} class={a.click ? 'haken' : 'leise'} />{a.click ? 'Zwift Click' : t(click.some((g) => g.auswahl_noetig) ? '{name} neu auswählen' : '{name} schläft, Taste drücken', { name: 'Zwift Click' })}</span>{/if}
      <button aria-keyshortcuts="G" onclick={() => (z.geraeteOffen = true)}>{a.geraete.length ? t('Geräte') : t('Trainer verbinden')}</button>
    </div>
  {/if}
</footer>

<style>
  main { width: 100%; padding-top: 20px; }
  /* Ohne Balkenbild bleibt der Text oben im Himmel statt im Wald. */
  .leer { margin-bottom: auto; padding-top: 48px; }
  h1 { font-size: var(--gross, 62px); overflow-wrap: anywhere; text-wrap: balance; }
  .unter { font-size: 25px; margin: 18px 0 32px; }
  main .platte, main .leise { min-height: 68px; font-size: 21px; }
  main .leise { color: var(--tinte); }
  .bild { flex: 0 1 240px; min-height: 130px; }
  .tipp { margin-top: 18px; font-size: 18px; color: var(--tinte2); }
  .link { min-height: 44px; padding: 0 8px; font-size: 18px; text-decoration: underline; text-underline-offset: 5px; }
  .leiste { flex-wrap: wrap; gap: 4px 30px; font-size: 18px; }
  .leiste .zeile { gap: 8px; }
  .leiste button { min-height: 44px; padding: 0; margin-left: auto; }
  @media (max-width: 999px) { .bild { flex: none; height: 200px; } }
  /* Handy quer: Alles steht ohne Scrollen da, das Balkenbild nimmt den Rest. */
  @media (max-height: 500px) and (min-width: 640px) {
    main { padding-top: 0; }
    h1 { font-size: min(var(--gross), 48px); }
    .unter { font-size: 19px; margin: 6px 0 12px; }
    main .platte, main .leise { min-height: 54px; font-size: 18px; }
    .bild { flex: 1 1 48px; min-height: 48px; height: auto; max-height: 130px; }
    .tipp { margin-top: 2px; font-size: 16px; }
    .tipp .link { font-size: 16px; }
    .leiste { gap: 2px 18px; font-size: 16px; }
    .leiste button { font-size: 17px; }
  }
</style>
