<script lang="ts">
  import { page } from '$app/state';
  import Textseite from '#lib/teile/Textseite.svelte';
</script>

<Textseite titel={page.status === 404 ? 'Falsch abgebogen.' : 'Da ging etwas schief.'}><p>{page.status === 404 ? 'Diese Seite gibt es nicht.' : 'Versuch es bitte noch einmal.'}</p></Textseite>
