<script lang="ts">
  import { fest, ganz, minuten, stunden, tag, wochen } from '../format';
  import type { Einheit } from '../typen';
  import { t } from '../sprache.svelte';
  import { tu, z } from '../zustand.svelte';
  import Profil from '../teile/Profil.svelte';
  import Umriss from '../teile/Umriss.svelte';

  let alle = $state.raw<Einheit[] | null>(null);
  void tu('verlauf').then((r) => (alle = r.antwort));
  const gruppen = $derived(wochen(alle ?? []));
  const oeffne = (id: string) => { z.einheit = id; z.seite = 'einheit'; };
</script>

<main>
  <h1>{t('Verlauf')}</h1>
  {#if alle && !alle.length}
    <p class="unter">{t('Noch keine Fahrten. Nach der ersten Einheit stehen sie hier.')}</p>
    <button class="platte erste" onclick={() => (z.seite = 'start')}>{t('Zum Start')}</button>
  {/if}
  {#each gruppen as g}
    <section>
      <div class="woche"><h2>{g.name}</h2><span>{t(g.einheiten.length === 1 ? '{zahl} Fahrt' : '{zahl} Fahrten', { zahl: g.einheiten.length })}, {stunden(g.einheiten.reduce((s, e) => s + e.werte.dauer_s, 0))}</span></div>
      <ul class="liste karte">
        {#each g.einheiten as e (e.id)}
          <li><button class="reihe" onclick={() => oeffne(e.id)}>
            <span class="t">{tag(e)}</span><span class="name">{fest(e.name)}{#if e.demo}<small>{t('Demo')}</small>{/if}</span>
            {#if e.workout}<Profil bloecke={e.workout.bloecke} mini />{:else}<Umriss watt={e.umriss} ftp={e.ftp} />{/if}
            <span class="z">{minuten(e.werte.dauer_s)}<small>min</small></span>
            <span class="z">{ganz(e.werte.leistung)}<small>{t('Ø W')}</small></span>
            <span class="z">{ganz(e.werte.puls)}<small>{e.werte.puls == null ? t('kein Puls') : t('Ø bpm')}</small></span>
          </button></li>
        {/each}
      </ul>
    </section>
  {/each}
</main>

<style>
  main { width: 100%; }
  .erste { margin-top: 28px; }
  .woche { display: flex; justify-content: space-between; align-items: baseline; gap: 20px; margin: 30px 0 10px; }
  .woche h2 { font-size: 23px; font-weight: 600; }
  .woche span { color: var(--tinte2); font-size: 19px; }
  .liste { overflow: hidden; }
  .reihe { grid-template-columns: 140px 1fr 230px 90px 90px 110px; min-height: 80px; padding: 12px 26px; font-size: 20px; border-radius: 0; }
  li:not(:last-child) .reihe { box-shadow: inset 0 -1px var(--linie); }
  .reihe:focus-visible { outline-offset: -4px; }
  .z { text-align: right; }
  .t { color: var(--tinte2); font-weight: 500; font-size: 19px; }
  .name { white-space: normal; overflow-wrap: break-word; font-size: 21px; }
  @media (max-width: 999px) {
    .reihe { grid-template-columns: 1fr 70px 70px 80px; gap: 12px; padding: 12px 18px; }
    .t { grid-column: 1/-1; margin-bottom: -10px; font-size: 16px; }
    .reihe :global(:is(.profil, .umriss)) { display: none; }
  }
  @media (max-width: 560px) { .reihe { grid-template-columns: 1fr 44px 52px 60px; gap: 8px; font-size: 18px; } .z small { white-space: normal; } .name { font-size: 18px; } .woche { flex-wrap: wrap; gap: 2px 20px; } }
  @media (max-height: 500px) and (min-width: 640px) {
    .erste, .woche { margin-top: 10px; }
    .reihe { grid-template-columns: 104px 1fr 56px 56px 64px; min-height: 60px; padding-block: 6px; font-size: 18px; }
    .t { grid-column: auto; margin: 0; }
    .name { font-size: 18px; }
  }
</style>
