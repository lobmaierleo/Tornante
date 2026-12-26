<script lang="ts">
  import { fest, minuten, spanne, titelgroesse } from '../format';
  import { entsperre } from '../toene';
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
    <h1 style:font-size={titelgroesse(w.name, '100vw - 96px', 40, 104)}>{fest(w.name)}</h1>
    <p class="unter">{minuten(w.dauer_s)} min, {w.steigung && !w.intervall_w ? `Steigung ${spanne(w.steigung)}` : w.intervall_w ? `${w.intervall_w} W in den Intervallen` : `Ø ${w.mittel_w} W`}</p>
  {:else}
    <h1>Noch kein Workout</h1>
    <p class="unter">Bau dir dein erstes oder importiere eine ZWO-Datei. Frei fahren geht immer.</p>
  {/if}
  <div class="zeile">
    {#if w}<button class="haupt" aria-keyshortcuts="Enter" onclick={() => los('losfahren', { workout: w.id })}><Symbol name="start" voll />Losfahren</button>
    {:else}<button class="haupt" onclick={() => { z.editor = { id: null, kopie: false }; z.seite = 'editor'; }}><Symbol name="plus" />Workout bauen</button>{/if}
    <button class="platte" onclick={() => los('frei_fahren')}>Frei fahren</button>
    <button class="leise" onclick={() => (z.seite = 'workouts')}>{w ? 'Anderes Workout' : 'Zu den Workouts'}</button>
  </div>
  {#if !a.profil.eingerichtet}
    <p class="tipp">Die Ziele rechnen mit einer FTP von {a.profil.ftp} W. <button class="link" onclick={() => (z.seite = 'profil')}>Eigene FTP eintragen</button></p>
  {/if}
</main>

{#if w}<div class="bild"><Profil bloecke={w.bloecke} hoehe="100%" label="Workout-Profil, {w.bloecke.length} Abschnitte in {minuten(w.dauer_s)} Minuten" /></div>{/if}

<footer>
  {#if !a.bluetooth && !a.demo}
    <div class="zeile leiste"><span class="zeile"><Symbol name="warnung" class="warnung" />{plattform.art === 'mac' ? 'Bluetooth ist aus oder nicht erlaubt.' : 'Dieser Browser kann kein Bluetooth. Nutze Chrome, Edge oder die Mac-App.'}</span><button onclick={() => (z.geraeteOffen = true)}>Mehr dazu</button></div>
  {:else}
    <div class="zeile leiste">
      {#if a.demo}<span class="leise">Demo</span>{/if}
      <span class="zeile">
        {#if trainer?.zustand === 'verbunden'}<Symbol name="haken" class="haken" />Trainer verbunden
        {:else}<Symbol name="leer" class="leise" />{trainer ? (trainer.auswahl_noetig ? 'Trainer neu auswählen' : trainer.gewollt ? 'Trainer wird gesucht …' : 'Trainer getrennt') : 'Kein Trainer'}{/if}
      </span>
      {#each andere as g (g.id)}
        <span class="zeile">
          {#if g.zustand === 'verbunden'}<Symbol name="haken" class="haken" />{g.dienste.includes(0x180d) ? `Puls ${g.puls ? `${Math.round(g.puls)} bpm` : '–'}` : g.name}
          {:else}<Symbol name="leer" class="leise" />{g.name} {g.auswahl_noetig ? 'neu auswählen' : g.gewollt ? 'wird gesucht …' : 'getrennt'}{/if}
        </span>
      {/each}
      {#if click.length}<span class="zeile"><Symbol name={a.click ? 'haken' : 'leer'} class={a.click ? 'haken' : 'leise'} />Zwift Click{a.click ? '' : click.some((g) => g.auswahl_noetig) ? ' neu auswählen' : ' schläft, Taste drücken'}</span>{/if}
      <button aria-keyshortcuts="G" onclick={() => (z.geraeteOffen = true)}>{a.geraete.length ? 'Geräte' : 'Trainer verbinden'}</button>
    </div>
  {/if}
</footer>

<style>
  main { width: 100%; padding-top: 20px; }
  /* Ohne Balkenbild bleibt der Text oben im Himmel statt im Wald. */
  .leer { margin-bottom: auto; padding-top: 48px; }
  h1 { overflow-wrap: anywhere; text-wrap: balance; }
  .unter { font-size: 25px; margin: 18px 0 32px; }
  main .platte, main .leise { min-height: 68px; font-size: 21px; }
  main .leise { color: var(--tinte); }
  .bild { flex: 0 1 240px; min-height: 130px; }
  .tipp { margin-top: 18px; font-size: 18px; color: var(--tinte2); }
  .link { min-height: 44px; padding: 0 8px; font-size: 18px; text-decoration: underline; text-underline-offset: 5px; }
  .leiste { gap: 4px 30px; font-size: 18px; }
  .leiste .zeile { gap: 8px; }
  .leiste button { min-height: 44px; padding: 0; margin-left: auto; }
  @media (max-width: 1080px) { .bild { flex: none; height: 200px; } }
</style>
