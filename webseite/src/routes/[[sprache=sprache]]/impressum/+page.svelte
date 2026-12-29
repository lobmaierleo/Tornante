<script lang="ts">
  import Textseite from '#lib/teile/Textseite.svelte';
  import { TEXTE } from '#lib/texte.ts';
  let { data } = $props();
  const en = $derived(data.s === 'en'), w = $derived(data.wer);
</script>

<Textseite titel={TEXTE[data.s].ende.impressum}>
  <p>{en ? 'Information under Section 5 of the Austrian E-Commerce Act (ECG) and disclosure under Section 25 of the Austrian Media Act (MedienG)' : 'Angaben nach § 5 ECG und Offenlegung nach § 25 Mediengesetz'}</p>
  <h2>{en ? 'Media owner and publisher' : 'Medieninhaber und Herausgeber'}</h2>
  <p>{w.name}{#each w.anschrift as z}<br />{z}{/each}</p>
  <p>{#if w.telefon}{en ? 'Phone' : 'Telefon'}: <a href="tel:{w.telefon.replace(/[^+\d]/g, '')}">{w.telefon}</a>{/if}{#if w.telefon && w.email}<br />{/if}{#if w.email}{en ? 'Email' : 'E-Mail'}: <a href="mailto:{w.email}">{w.email}</a>{/if}</p>
  <h2>{en ? 'About this site' : 'Worum es hier geht'}</h2>
  <p>{en ? 'This site presents Tornante, a free and open source training app for smart trainers. It is a private, independent project.' : 'Diese Seite stellt Tornante vor, eine kostenlose, quelloffene Trainings-App für Smarttrainer. Tornante ist ein privates, unabhängiges Projekt.'}</p>
  <h2>{en ? 'Trademarks' : 'Marken'}</h2>
  <p>{TEXTE[data.s].ende.marken}</p>
</Textseite>
