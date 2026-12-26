<script lang="ts">
  import { tu, z, type Seite } from '../zustand.svelte';
  import Symbol from './Symbol.svelte';
  const BEREICHE: [Seite, string][] = [['start', 'Start'], ['workouts', 'Workouts'], ['verlauf', 'Verlauf']];
  let { dunkel }: { dunkel: boolean } = $props();
</script>
<header class="kopfleiste">
  <nav aria-label="Hauptnavigation">
    {#each BEREICHE as [seite, name], i}
      <button aria-current={z.seite === seite ? 'page' : undefined} aria-keyshortcuts={String(i + 1)} onclick={() => (z.seite = seite)}>{name}</button>
    {/each}
  </nav>
  <div class="rechts">
    <button class="rund" aria-label={dunkel ? 'Heller Modus' : 'Dunkler Modus'} onclick={() => z.a && tu('profil', { profil: { ...z.a.profil, thema: dunkel ? 'hell' : 'dunkel' } })}><Symbol name="mond" /></button>
    <button aria-label="Profil und Einstellungen" aria-current={z.seite === 'profil' ? 'page' : undefined} onclick={() => (z.seite = 'profil')}>Profil</button>
  </div>
</header>
<style>
  .kopfleiste { display: flex; justify-content: space-between; align-items: center; flex: none; margin: -8px 0; }
  nav { display: flex; gap: 34px; }
  button { min-height: 48px; padding: 0; font-size: 20px; color: var(--tinte2); }
  button:hover, [aria-current] { color: var(--tinte); }
  [aria-current] { text-decoration: underline; text-decoration-thickness: 3px; text-underline-offset: 9px; }
  .rechts { display: flex; gap: 14px; }
  .rund { width: 48px; }
  @media (max-width: 560px) { nav { gap: 16px; } button { font-size: 17px; } .rechts { gap: 4px; } .rund { width: 44px; } }
</style>
