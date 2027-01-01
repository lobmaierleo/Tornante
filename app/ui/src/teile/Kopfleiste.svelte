<script lang="ts">
  import { t } from '../sprache.svelte';
  import { tu, z, type Seite } from '../zustand.svelte';
  import Symbol from './Symbol.svelte';
  const BEREICHE = $derived<[Seite, string][]>([['start', t('Start')], ['workouts', t('Workouts')], ['verlauf', t('Verlauf')]]);
  let { dunkel }: { dunkel: boolean } = $props();
</script>
<header class="kopfleiste">
  <nav aria-label={t('Hauptnavigation')}>
    {#each BEREICHE as [seite, name], i}
      <button aria-current={z.seite === seite ? 'page' : undefined} aria-keyshortcuts={String(i + 1)} onclick={() => (z.seite = seite)}>{name}</button>
    {/each}
  </nav>
  <div class="rechts">
    <button class="rund" aria-label={dunkel ? t('Heller Modus') : t('Dunkler Modus')} onclick={() => z.a && tu('profil', { profil: { ...z.a.profil, thema: dunkel ? 'hell' : 'dunkel' } })}><Symbol name="mond" /></button>
    <button aria-label={t('Profil und Einstellungen')} aria-current={z.seite === 'profil' ? 'page' : undefined} onclick={() => (z.seite = 'profil')}>{t('Profil')}</button>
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
  @media (max-width: 560px) { nav { gap: clamp(0px, 1.6vw, 12px); } button { min-width: 44px; font-size: clamp(13px, 3.9vw, 17px); } .rechts { gap: 4px; } .rund { width: 44px; } }
  @media (max-height: 500px) and (min-width: 540px) { .kopfleiste { margin: -4px 0; } button { min-height: 44px; font-size: 18px; } }
</style>
