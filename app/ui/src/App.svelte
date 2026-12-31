<script lang="ts">
  import { untrack } from 'svelte';
  import { uhr } from './format';
  import { entsperre } from './toene';
  import { t } from './sprache.svelte';
  import { melde, tu, TV, z } from './zustand.svelte';
  import Dialog from './teile/Dialog.svelte';
  import Clickwahl from './teile/Clickwahl.svelte';
  import ClickAnleitung from './teile/ClickAnleitung.svelte';
  import Fernbedienung from './teile/Fernbedienung.svelte';
  import Geraete from './teile/Geraete.svelte';
  import Kopfleiste from './teile/Kopfleiste.svelte';
  import Pass from './teile/Pass.svelte';
  import Symbol from './teile/Symbol.svelte';
  import Editor from './seiten/Editor.svelte';
  import Einheit from './seiten/Einheit.svelte';
  import Fahrt from './seiten/Fahrt.svelte';
  import Profilseite from './seiten/Profilseite.svelte';
  import Start from './seiten/Start.svelte';
  import Verlauf from './seiten/Verlauf.svelte';
  import Workouts from './seiten/Workouts.svelte';

  const nacht = matchMedia('(prefers-color-scheme: dark)');
  let systemDunkel = $state(nacht.matches);
  nacht.onchange = (e) => (systemDunkel = e.matches);
  const thema = $derived(z.a?.profil.thema ?? 'system');
  const dunkel = $derived(thema === 'system' ? systemDunkel : thema === 'dunkel');
  $effect(() => { document.documentElement.dataset.thema = dunkel ? 'dunkel' : 'hell'; });
  // Als abgeleiteter Wert, sonst liefe der Effekt bei jeder neuen Ansicht und nicht nur beim Wechsel.
  const ort = $derived(z.a?.fahrt ? 'fahrt' : z.seite);
  $effect(() => {
    void ort;
    // Eine Meldung, die den Wechsel selbst ankündigt („gespeichert“), bleibt stehen.
    untrack(() => { if (z.toast && Date.now() - z.toast.seit > 300) z.toast = null; });
    scrollTo(0, 0);
  });

  // Erste Verbindung mit einem Zwift Click: erklären, sobald der Gerätedialog zu ist (dort fehlt oft noch der zweite Teil).
  const erklaere = $derived(!!z.a?.click?.neu && !z.geraeteOffen && !z.a.offen);
  $effect(() => { if (erklaere) { z.anleitung = true; void tu('click_erklaert'); } });

  let verwerfen = $state(false);
  async function verwirf(id: string) {
    verwerfen = false;
    if (!(await tu('verwerfen', { id })).fehler) melde(t('Fahrt verworfen.'));
  }

  function taste(e: KeyboardEvent) {
    if (!z.a || e.metaKey || e.ctrlKey || e.altKey || e.repeat || document.querySelector('dialog[open]')) return;
    const ziel = e.target as HTMLElement;
    if (ziel.matches?.('input,select,textarea')) return;
    if (e.key.toLowerCase() === 'g') z.geraeteOffen = true;
    if (z.a.fahrt || z.seite === 'editor') return; // Ein Tastendruck soll keinen Entwurf verwerfen.
    const seite = ({ 1: 'start', 2: 'workouts', 3: 'verlauf' } as const)[e.key];
    if (seite) z.seite = seite;
    if (e.key === 'Enter' && z.seite === 'start' && !(ziel instanceof HTMLButtonElement) && z.a.vorschlag) {
      entsperre();
      void tu('losfahren', { workout: z.a.vorschlag.id });
    }
  }
</script>

<!-- Eine danebengefallene Datei soll die App nicht ersetzen. Annehmen kann sie nur die Workout-Seite. -->
<svelte:window onkeydown={taste} ondragover={(e) => e.preventDefault()} ondrop={(e) => e.preventDefault()} />

<Pass {ort} {dunkel} />
{#if z.startfehler}
  <div class="seite"><main class="fehler"><h1>{t('Start nicht möglich')}</h1><p class="unter">{z.startfehler}</p><button class="platte" onclick={() => location.reload()}>{t('Erneut versuchen')}</button></main></div>
{:else if z.a}
  {#if z.a.fahrt}
    <div class="seite"><Fahrt /></div>
  {:else}
    <div class={['seite', { ruhig: ['workouts', 'verlauf', 'profil', 'editor'].includes(z.seite), lang: z.seite !== 'start' && z.seite !== 'workouts' }]}>
      {#if z.seite !== 'einheit' && z.seite !== 'editor'}<Kopfleiste {dunkel} />{/if}
      {#if z.seite === 'start'}<Start />
      {:else if z.seite === 'workouts'}<Workouts />
      {:else if z.seite === 'verlauf'}<Verlauf />
      {:else if z.seite === 'profil'}<Profilseite />
      {:else if z.seite === 'editor'}<Editor />
      {:else if z.einheit}<Einheit id={z.einheit} />{/if}
    </div>
  {/if}
  {#if z.geraeteOffen}<Geraete />{/if}
  {#if z.anleitung}<ClickAnleitung />{/if}
  <Clickwahl />
  {#if TV}<Fernbedienung />{/if}
  {#if z.a.meldung && !z.a.fahrt}
    <Dialog titel={t('Trainer prüfen')} zu={() => tu('meldung_gelesen')}>
      <p>{z.a.meldung} {t('Tritt vorsichtig an. Bleibt er schwer, zieh kurz seinen Netzstecker.')}</p>
      <button class="haupt" style="margin-top:28px" onclick={() => tu('meldung_gelesen')}>{t('Verstanden')}</button>
    </Dialog>
  {/if}
  {#if z.a.offen && verwerfen}
    {const id = z.a.offen.id}
    <Dialog titel={t('Fahrt verwerfen?')} zu={() => (verwerfen = false)}>
      <p>{t('Die Aufzeichnung wird endgültig gelöscht. Das lässt sich nicht rückgängig machen.')}</p>
      <div class="zeile" style="margin-top:28px"><button class="platte" onclick={() => (verwerfen = false)}>{t('Behalten')}</button><button class="warnung" onclick={() => verwirf(id)}>{t('Endgültig löschen')}</button></div>
    </Dialog>
  {:else if z.a.offen}
    <Dialog titel={t('Eine Fahrt ist noch offen')} pflicht>
      <p>{t('„{name}“ wurde nach {zeit} unterbrochen. Alles bis dahin ist gesichert.', { name: z.a.offen.name, zeit: uhr(z.a.offen.dauer_s) })}</p>
      <div class="zeile" style="margin-top:28px"><button class="haupt" onclick={() => { entsperre(); void tu('fortsetzen'); }}><Symbol name="start" voll />{t('Fortsetzen')}</button>
        <button class="platte" onclick={async () => { await tu('sichern'); if (z.a?.zuletzt) { z.einheit = z.a.zuletzt; z.seite = 'einheit'; } }}>{t('Speichern')}</button>
        <button class="leise" onclick={() => (verwerfen = true)}>{t('Verwerfen')}</button></div>
    </Dialog>
  {/if}
{/if}
<div class={['toast', { oben: z.a?.fahrt }]} role="status">{#if z.toast}<p>{#if z.toast.fehler}<Symbol name="warnung" class="warnung" />{/if}{z.toast.text}</p>{/if}</div>

<style>
  .lang { height: auto; min-height: 100dvh; gap: 26px; }
  @media (max-height: 500px) and (min-width: 640px) { .lang { gap: 12px; } }
  .fehler { margin: auto; text-align: center; }
  .fehler .unter { justify-content: center; margin-bottom: 28px; }
  .toast { position: fixed; top: calc(104px + var(--r-oben)); left: 0; right: 0; display: flex; justify-content: center; pointer-events: none; z-index: 5; }
  .toast.oben { top: calc(24px + var(--r-oben)); }
  .toast p { display: flex; gap: 10px; align-items: center; max-width: min(640px, 90vw); background: var(--voll); border: 1px solid var(--linie); border-radius: 10px; padding: 16px 24px; font-size: 18px; font-weight: 600; }
</style>
