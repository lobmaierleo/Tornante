<script lang="ts">
  // Zeit je Zone als ein durchgehender Balken mit Legende
  import { uhr } from '../format';
  import { t } from '../sprache.svelte';
  import { NAMEN } from '../zonen';
  let { sekunden, titel }: { sekunden: number[]; titel: string } = $props();
  const da = $derived(sekunden.map((s, i) => ({ s: Math.round(s), i })).filter((x) => x.s > 0));
</script>
{#if da.length}
  <div class="balken" role="img" aria-label="{titel}: {da.map((x) => `${t(NAMEN[x.i])} ${uhr(x.s)}`).join(', ')}">{#each da as x}<i style:flex-grow={x.s} style:background="var(--z{x.i + 1})"></i>{/each}</div>
  <ul aria-hidden="true">{#each da as x}<li><i style:background="var(--z{x.i + 1})"></i>{t(NAMEN[x.i])} <b>{uhr(x.s)}</b></li>{/each}</ul>
{/if}
<style>
  .balken { display: flex; height: 22px; }
  .balken i { flex: 0 1 0; min-width: 3px; }
  ul { list-style: none; padding: 0; margin-top: 12px; display: flex; flex-wrap: wrap; gap: 6px 24px; font-size: 16px; color: var(--tinte2); }
  li { display: flex; align-items: center; gap: 8px; }
  li i { width: 14px; height: 14px; }
  b { font-weight: 600; color: var(--tinte); }
</style>
