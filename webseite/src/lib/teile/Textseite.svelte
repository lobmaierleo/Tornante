<script lang="ts">
  import type { Snippet } from 'svelte';
  import { page } from '$app/state';
  import { pfad, type Sprache } from '../texte.ts';
  let { titel, children }: { titel: string; children: Snippet } = $props();
  const s: Sprache = $derived(page.url.pathname.startsWith('/en') ? 'en' : 'de');
</script>

<svelte:head><title>{titel} – Tornante</title><meta name="robots" content="noindex" /></svelte:head>
<main><a class="verweis" href={pfad(s, '/')}>Tornante</a><h1>{titel}</h1>{@render children()}</main>

<style>
  main { max-width: 44em; padding: 28px var(--rand) 96px; }
  h1 { font-size: clamp(42px, 5vw, 72px); margin: 56px 0 28px; }
  main :global(h2) { font-size: 27px; letter-spacing: -.02em; margin: 40px 0 8px; }
  main :global(p) { margin-top: 12px; overflow-wrap: anywhere; }
</style>
