<script lang="ts">
  import { DEMO } from '#lib/angaben.ts';
  import { TEXTE, pfad } from '#lib/texte.ts';
  import Click from '#lib/teile/Click.svelte';
  import Editor from '#lib/teile/Editor.svelte';
  import Musik from '#lib/teile/Musik.svelte';
  import Pass from '#lib/teile/Pass.svelte';
  import Passhoehe from '#lib/teile/Passhoehe.svelte';
  import Plan from '#lib/teile/Plan.svelte';
  import Tal from '#lib/teile/Tal.svelte';
  let { data } = $props();
  const t = $derived(TEXTE[data.s]);
</script>

<svelte:head>
  <title>{t.seite.titel}</title>
  <meta name="description" content={t.seite.beschreibung} />
  <meta property="og:title" content={t.seite.titel} />
  <meta property="og:description" content={t.seite.beschreibung} />
  <meta property="og:type" content="website" />
  <meta property="og:locale" content={data.s === 'en' ? 'en_US' : 'de_AT'} />
  {#if data.adresse}
    <link rel="canonical" href={data.adresse + pfad(data.s, '/')} />
    <link rel="alternate" hreflang="de" href="{data.adresse}/" />
    <link rel="alternate" hreflang="en" href="{data.adresse}/en" />
    <link rel="alternate" hreflang="x-default" href="{data.adresse}/en" />
    <meta property="og:url" content={data.adresse + pfad(data.s, '/')} />
    <meta property="og:image" content="{data.adresse}/vorschau{data.s === 'en' ? '-en' : ''}.jpg" />
    <meta property="og:image:alt" content={t.seite.bild} />
    <meta name="twitter:card" content="summary_large_image" />
  {/if}
</svelte:head>

<main>
  <div class="strecke">
    <Pass />
    <div class="weg">
      <Tal />
      <section class="kehre" id="editor" data-kehre="1">
        <div class="kopf"><h2>{t.editor.titel}</h2><p class="nebel">{t.editor.text}</p></div>
        <Editor />
        <p class="danach"><a class="verweis" href={DEMO}>{t.editor.weiter}</a></p>
      </section>
      <section class="kehre" id="click" data-kehre="2">
        <div class="kopf"><h2>{t.click.titel}</h2><p class="nebel">{t.click.text}</p></div>
        <Click />
      </section>
      <section class="kehre" id="musik" data-kehre="3">
        <div class="kopf"><h2>{t.musik.titel}</h2><p class="nebel">{t.musik.text}</p></div>
        <Musik />
      </section>
      <section class="kehre" id="plan" data-kehre="4">
        <div class="kopf"><h2>{t.plan.titel}</h2><p class="nebel">{t.plan.text}</p></div>
        <Plan />
      </section>
      <div class="himmel"></div>
    </div>
  </div>
  <Passhoehe />
</main>

<style>
  /* Die Bühne klebt am Fenster, der Weg liegt darüber und scrollt normal. */
  .strecke { position: relative; }
  .weg { position: relative; overflow-x: clip; margin-top: -100vh; margin-top: -100lvh; }
  .kehre { min-height: 100vh; min-height: 100svh; margin-top: 45vh; padding: clamp(28px, 7vh, 72px) var(--rand) clamp(20px, 4vh, 44px); display: flex; flex-direction: column; justify-content: space-between; gap: 28px; }
  .kopf p { margin-top: 18px; max-width: 30em; color: var(--tinte2); }
  .kopf h2 { max-width: 13em; }
  .kopf { min-height: clamp(0px, 25vh, 240px); }
  :is(#musik, #plan) .kopf { min-height: 0; }
  .danach { margin-top: -10px; }
  .himmel { height: 170vh; }
  @media (max-width: 760px) { .kehre { justify-content: flex-start; margin-top: 30vh; } .kopf { min-height: 0; padding-bottom: 24vh; } :is(#musik, #plan) .kopf { padding-bottom: 8vh; } .kopf p { margin-top: 12px; } }
</style>
