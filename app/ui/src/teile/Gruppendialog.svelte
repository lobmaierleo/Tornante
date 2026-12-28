<script lang="ts">
  import { untrack } from 'svelte';
  import { minuten } from '../format';
  import type { Sammlung, Workout } from '../typen';
  import { t } from '../sprache.svelte';
  import { plattform } from '../zustand.svelte';
  import Dialog from './Dialog.svelte';
  import Symbol from './Symbol.svelte';

  /** `zu` bekommt den Namen der gespeicherten Gruppe, null nach dem Löschen und nichts beim Abbrechen. */
  let { gruppe, vorab = [], zu }: { gruppe: Sammlung | null; vorab?: string[]; zu: (name?: string | null) => void } = $props();
  const alt = untrack(() => gruppe?.name ?? null);
  let name = $state(alt ?? ''), drin = $state(untrack(() => gruppe?.workouts ?? vorab));
  let alle = $state.raw<Workout[]>([]), fehler = $state<string | null>(null), sicher = $state(false);
  void plattform.rufe({ art: 'bibliothek' }).then((r) => (alle = r.antwort ?? []));

  async function sichere(e: SubmitEvent) {
    e.preventDefault();
    const r = await plattform.rufe({ art: 'gruppe_speichern', alt, name, workouts: $state.snapshot(drin) });
    if (r.fehler) fehler = r.fehler;
    else zu(r.antwort.name);
  }
  async function loesche() {
    if (!sicher) return void (sicher = true);
    await plattform.rufe({ art: 'gruppe_loeschen', name: alt });
    zu(null);
  }
</script>

<Dialog titel={alt === null ? t('Neue Gruppe') : t('Gruppe ändern')} zu={() => zu()}>
  <form onsubmit={sichere}>
    <!-- svelte-ignore a11y_autofocus -->
    <label class="name">{t('Name')}<input class="feld" maxlength="40" autocomplete="off" autofocus bind:value={name} oninput={() => (fehler = null)} aria-invalid={!!fehler} /></label>
    {#if fehler}<p class="warnung zeile" role="alert"><Symbol name="warnung" />{fehler}</p>{/if}
    {#if alle.length}
      <fieldset>
        <legend>{t('Workouts in dieser Gruppe')}</legend>
        {#each alle as w (w.id)}<label class="wahl"><input type="checkbox" value={w.id} bind:group={drin} /><span>{w.name}</span><small>{minuten(w.dauer_s)} min</small></label>{/each}
      </fieldset>
    {/if}
    <div class="zeile fuss">
      <button class="haupt">{t('Speichern')}</button><button type="button" class="platte" onclick={() => zu()}>{t('Abbrechen')}</button>
      {#if alt !== null}<button type="button" class="warnung weg" onclick={loesche}>{sicher ? t('Wirklich löschen') : t('Gruppe löschen')}</button>{/if}
    </div>
    {#if sicher}<p role="status">{t('Nur die Gruppe verschwindet, die Workouts bleiben.')}</p>{/if}
  </form>
</Dialog>

<style>
  form { display: grid; gap: 18px; margin-top: 12px; }
  .name, legend { font-size: 17px; color: var(--tinte2); }
  .name .feld { margin-top: 6px; }
  fieldset { border: 0; padding: 0; min-width: 0; max-height: min(340px, 40vh); overflow: auto; }
  legend { padding: 0 0 6px; }
  .wahl { display: flex; align-items: center; gap: 14px; min-height: 48px; padding: 0 10px; border-radius: 10px; font-size: 18px; font-weight: 600; cursor: pointer; }
  .wahl input { width: 22px; height: 22px; flex: none; margin: 0; }
  .wahl span { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .wahl small { font-size: 16px; font-weight: 500; color: var(--tinte2); white-space: nowrap; }
  @media (hover: hover) { .wahl:hover { background: var(--platte); } }
  .fuss .haupt, .fuss .platte { min-height: 60px; }
  .weg { margin-left: auto; }
</style>
