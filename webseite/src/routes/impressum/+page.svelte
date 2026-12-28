<script lang="ts">
  import Textseite from '#lib/teile/Textseite.svelte';
  let { data } = $props();
</script>

<Textseite titel="Impressum">
  <p>{data.wer.name}{#each data.wer.anschrift as z}<br />{z}{/each}</p>
  <p>E-Mail: {data.wer.email}</p>
  <p>Tornante ist ein unabhängiges, quelloffenes Projekt und steht in keiner Verbindung zu den auf dieser Seite genannten Marken.</p>
</Textseite>
