<script lang="ts">
  import { DEMO, MIT_SPOTIFY } from '#lib/angaben.ts';
  import Absicherung from '#lib/teile/Absicherung.svelte';
  import Click from '#lib/teile/Click.svelte';
  import Editor from '#lib/teile/Editor.svelte';
  import Musik from '#lib/teile/Musik.svelte';
  import Pass from '#lib/teile/Pass.svelte';
  import Passhoehe from '#lib/teile/Passhoehe.svelte';
  import Tal from '#lib/teile/Tal.svelte';
  let { data } = $props();
  const beschreibung = 'Die einfache Trainings-App für deinen Smarttrainer. Workouts ziehen, mit dem Zwift Click schalten, am Mac und im Browser, ohne Konto.';
</script>

<svelte:head>
  <title>Tornante: Aufsteigen. Losfahren.</title>
  <meta name="description" content={beschreibung} />
  <meta property="og:title" content="Tornante: Aufsteigen. Losfahren." />
  <meta property="og:description" content={beschreibung} />
  <meta property="og:type" content="website" />
  <meta property="og:locale" content="de_DE" />
  {#if data.adresse}
    <link rel="canonical" href="{data.adresse}/" />
    <meta property="og:url" content="{data.adresse}/" />
    <meta property="og:image" content="{data.adresse}/vorschau.jpg" />
    <meta property="og:image:alt" content="Tornante: ein Bergpass und eine laufende Fahrt bei 250 Watt" />
    <meta name="twitter:card" content="summary_large_image" />
  {/if}
</svelte:head>

<main>
  <div class="strecke">
    <Pass />
    <div class="weg">
      <Tal />
      <section class="kehre" id="editor" data-kehre="1">
        <div class="kopf"><h2>Zieh dir dein Workout.</h2><p class="nebel">Höher heißt mehr Watt, breiter heißt länger.</p></div>
        <Editor />
        <p class="danach"><a class="verweis" href={DEMO}>Im vollen Editor weitermachen</a></p>
      </section>
      <section class="kehre" id="click" data-kehre="2">
        <div class="kopf"><h2>Schalten, ohne Zwift.</h2><p class="nebel">Click verbinden, 21 Gänge fahren. Drück ruhig.</p></div>
        <Click />
      </section>
      <section class="kehre" id="musik" data-kehre="3">
        <div class="kopf"><h2>Deine Musik, am Lenker.</h2><p class="nebel">Y drücken, und der Click steuert Spotify.</p></div>
        <Musik hinweis={`${MIT_SPOTIFY ? '' : 'Kommt mit der nächsten Version. '}Mit der Mac-App und dem zweiteiligen Click, der ältere hat nur + und −. Hier ist es nur nachgespielt.`} />
      </section>
      <section class="kehre" id="absicherung" data-kehre="4">
        <div class="kopf"><h2>Und wenn etwas schiefgeht?</h2></div>
        <Absicherung />
      </section>
      <div class="himmel"></div>
    </div>
  </div>
  <Passhoehe />
</main>

<style>
  /* Die Bühne klebt am Fenster, der Weg liegt darüber und scrollt normal. */
  .strecke { position: relative; }
  .weg { position: relative; margin-top: -100vh; margin-top: -100lvh; }
  .kehre { min-height: 100vh; min-height: 100svh; margin-top: 45vh; padding: clamp(28px, 7vh, 72px) var(--rand) clamp(20px, 4vh, 44px); display: flex; flex-direction: column; justify-content: space-between; gap: 28px; }
  .kopf p { margin-top: 18px; max-width: 26em; color: var(--tinte2); }
  .kopf h2 { max-width: 13em; }
  .kopf { min-height: clamp(0px, 25vh, 240px); }
  .danach { margin-top: -10px; }
  .himmel { height: 170vh; }
  @media (max-width: 760px) { .kehre { justify-content: flex-start; margin-top: 30vh; } .kopf { min-height: 0; padding-bottom: 24vh; } .kopf p { margin-top: 12px; } }
</style>
