<script lang="ts">
  import { page } from '$app/state';
  import Textseite from '#lib/teile/Textseite.svelte';
  import { TEXTE } from '#lib/texte.ts';
  const t = $derived(TEXTE[page.url.pathname.startsWith('/en') ? 'en' : 'de'].verirrt), weg = $derived(page.status === 404);
</script>

<Textseite titel={weg ? t.titel : t.kaputt}><p>{weg ? t.text : t.nochmal}</p></Textseite>
