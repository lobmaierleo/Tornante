<script lang="ts">
  import { t } from '../sprache.svelte';
  import type { Snippet } from 'svelte';
  import Symbol from './Symbol.svelte';
  let { titel, zu, pflicht = false, children }: { titel: string; zu?: () => void; pflicht?: boolean; children: Snippet } = $props();
  const id = $props.id();
  let d: HTMLDialogElement;
  $effect(() => { d.showModal(); return () => d.close(); });
</script>
<dialog bind:this={d} aria-labelledby={id} oncancel={(e) => { e.preventDefault(); if (!pflicht) zu?.(); }}
  onclick={(e) => !pflicht && e.target === e.currentTarget && zu?.()} onkeydown={(e) => e.stopPropagation()}>
  <div class="kopf"><h2 {id}>{titel}</h2>{#if !pflicht}<button class="rund" aria-label={t('Schließen')} onclick={zu}><Symbol name="zu" /></button>{/if}</div>
  {@render children()}
</dialog>
<style>
  .kopf { display: flex; justify-content: space-between; align-items: flex-start; gap: 16px; }
  .kopf button { margin: -8px -12px 0 0; }
  h2 { min-width: 0; overflow-wrap: anywhere; }
  .kopf .rund { min-width: 40px; }
</style>
