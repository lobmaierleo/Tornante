<script lang="ts">
  // Kleines Profil einer freien Fahrt aus der gemessenen Leistung
  import { z } from '../zustand.svelte';
  import { zone } from '../zonen';
  let { watt, ftp }: { watt: number[]; ftp: number } = $props();
  const spitze = $derived(Math.max(ftp * 1.25, ...watt));
</script>
<div class="umriss" aria-hidden="true">
  {#each watt as w}<i style:height="{Math.max(3, (w / spitze) * 100)}%" style:background="var(--z{zone(w / ftp, z.a!.profil.zonen)})"></i>{/each}
</div>
<style>
  .umriss { display: flex; align-items: flex-end; height: 40px; }
  i { flex: 1; min-width: 0; }
</style>
