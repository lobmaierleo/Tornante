<script lang="ts">
  import Textseite from '#lib/teile/Textseite.svelte';
  let { data } = $props();
</script>

<Textseite titel={data.titel}><p>{data.text}</p></Textseite>
