<script lang="ts">
  import { fest, minuten, spanne, titelgroesse } from '../format';
  import { entsperre } from '../toene';
  import type { Sammlung, Workout } from '../typen';
  import { t } from '../sprache.svelte';
  import { exportiereZwo, melde, plattform, tu, z } from '../zustand.svelte';
  import Dialog from '../teile/Dialog.svelte';
  import Gruppendialog from '../teile/Gruppendialog.svelte';
  import Profil from '../teile/Profil.svelte';
  import Symbol from '../teile/Symbol.svelte';
  import Zonen from '../teile/Zonen.svelte';
  import { zonenzeit } from '../zonen';

  const DAUERN = [[t('Jede Dauer'), 0, null], [t('Bis 45 min'), 0, 45], [t('46 bis 75 min'), 46, 75], [t('Über 75 min'), 76, null]] as const;
  let suche = $state(''), gruppe = $state<string | null>(null), dauer = $state(0), wahl = $state(z.workout ?? z.a?.vorschlag?.id ?? '');
  let liste = $state.raw<Workout[] | null>(null), stand = $state(0), loeschen = $state.raw<Workout | null>(null), datei: HTMLInputElement;
  let dialog = $state.raw<{ gruppe: Sammlung | null; vorab?: string[] } | null>(null);
  const gruppen = $derived(z.a!.gruppen), leer = $derived(!z.a!.vorschlag);
  const w = $derived(liste?.find((x) => x.id === wahl) ?? liste?.[0]);

  let lauf = 0;
  $effect(() => {
    void stand;
    const nr = ++lauf, [, von_min, bis_min] = DAUERN[dauer];
    void tu('bibliothek', { suche, gruppe, von_min, bis_min }).then((r) => nr === lauf && r.antwort && (liste = r.antwort));
  });
  function zuruecksetzen() { suche = ''; gruppe = null; dauer = 0; }
  function gruppeFertig(name?: string | null) {
    // Aus der Detailansicht angelegt: Die Liste bleibt, wie sie ist.
    if (name !== undefined && !dialog!.vorab) gruppe = name;
    dialog = null;
    stand++;
  }
  async function ordne(g: Sammlung, id: string) {
    const workouts = g.workouts.includes(id) ? g.workouts.filter((x) => x !== id) : [...g.workouts, id];
    if (!(await tu('gruppe_speichern', { alt: g.name, name: g.name, workouts })).fehler) stand++;
  }
  async function importiere(dateien: FileList | null) {
    for (const d of dateien ?? []) {
      const r = await tu('importiere', { dateiname: d.name, text: await d.text() });
      if (r.fehler) continue;
      const { id, name, schon_da, uebersprungen } = r.antwort;
      zuruecksetzen();
      wahl = id;
      melde(schon_da ? t('„{name}“ ist schon in der Bibliothek.', { name }) : `${t('„{name}“ importiert.', { name })}${uebersprungen.length ? ` ${t('Nicht unterstützt und ausgelassen: {was}.', { was: [...new Set(uebersprungen)].join(', ') })}` : ''}`);
    }
    datei.value = '';
    stand++;
  }
  function bearbeite(id: string | null, kopie = false) {
    z.workout = id;
    z.editor = { id, kopie };
    z.seite = 'editor';
  }
  async function loesche() {
    const x = loeschen!, alle = liste ?? [], i = alle.findIndex((y) => y.id === x.id);
    loeschen = null;
    if ((await tu('workout_loeschen', { id: x.id })).fehler) return;
    if (w?.id === x.id) wahl = (alle[i + 1] ?? alle[i - 1])?.id ?? '';
    stand++;
    melde(t('„{name}“ gelöscht.', { name: x.name }));
  }
  function pfeil(e: KeyboardEvent) {
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
    const alle = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>('.reihe')], i = alle.indexOf(document.activeElement as HTMLButtonElement);
    const n = alle[i + (e.key === 'ArrowDown' ? 1 : -1)];
    if (n) { e.preventDefault(); n.focus(); n.click(); }
  }
</script>

<svelte:window ondrop={(e) => { e.preventDefault(); void importiere(e.dataTransfer?.files ?? null); }} />

<div class="zeile zwischen fest"><h1>{t('Workouts')}</h1><div class="zeile">{#if !leer}<button class="platte" onclick={() => bearbeite(null)}><Symbol name="plus" />{t('Neues Workout')}</button>{/if}{#if plattform.dateien}<button class="platte" data-maus onclick={() => datei.click()}><Symbol name="import" />{t('ZWO importieren')}</button>{/if}</div>
  <input bind:this={datei} type="file" accept=".zwo,.xml" multiple hidden onchange={() => importiere(datei.files)} /></div>
{#if leer}
  <main class="karte leer">
    <h2>{t('Noch keine Workouts')}</h2>
    <p class="unter">{plattform.dateien ? t('Bau dir dein erstes selbst oder zieh eine ZWO-Datei in dieses Fenster.') : t('Bau dir hier dein erstes. Frei fahren geht immer.')}</p>
    <button class="haupt" onclick={() => bearbeite(null)}><Symbol name="plus" />{t('Workout bauen')}</button>
  </main>
{:else}
<div class="zeile filter">
  <label class="platte suche"><Symbol name="suche" /><input type="search" placeholder={t('Workout suchen')} aria-label={t('Workout suchen')} bind:value={suche} /></label>
  {#if gruppen.length}
    <div class="platte gruppen" role="group" aria-label={t('Gruppe')}>
      <button aria-pressed={gruppe === null} onclick={() => (gruppe = null)}>{t('Alle')}</button>
      {#each gruppen as g (g.name)}<button aria-pressed={gruppe === g.name} onclick={() => (gruppe = g.name)}><span>{g.name}</span></button>{/each}
    </div>
  {/if}
  <label class="platte zeit"><select aria-label={t('Dauer')} bind:value={dauer}>{#each DAUERN as [name], i}<option value={i}>{name}</option>{/each}</select></label>
  {#if gruppe !== null}<button class="platte" onclick={() => (dialog = { gruppe: gruppen.find((g) => g.name === gruppe) ?? null })}>{t('Gruppe ändern')}</button>{/if}
  <button class="leise" onclick={() => (dialog = { gruppe: null })}><Symbol name="plus" />{t('Neue Gruppe')}</button>
</div>
<main class="teil">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <ul class="liste karte" onkeydown={pfeil}>
    {#each liste ?? [] as x (x.id)}
      <li><button class="reihe" aria-pressed={x === w} onclick={() => (wahl = x.id)}><span class="name">{fest(x.name)}<small>{gruppen.filter((g) => g.workouts.includes(x.id)).map((g) => g.name).join(', ')}</small></span><Profil bloecke={x.bloecke} mini /><b>{minuten(x.dauer_s)} min</b></button><button class="rund leise" data-maus aria-label={t('„{name}“ löschen', { name: x.name })} title={t('Löschen')} onclick={() => (loeschen = x)}><Symbol name="muell" /></button></li>
    {/each}
  </ul>
  <section class="karte" aria-live="polite">
    {#if w}
      <h2 style:font-size={titelgroesse(w.name, '50vw - 100px', 30, 50)}>{fest(w.name)}</h2>
      <p class="unter">{minuten(w.dauer_s)} min{w.hoechst_w ? `${w.steigung ? '' : `, ${t('Ø {watt} W', { watt: w.mittel_w })}`}, ${t('höchstens {watt} W', { watt: w.hoechst_w })}` : ''}{w.steigung ? `, ${t('Steigung {wert}', { wert: spanne(w.steigung) })}` : ''}</p>
      <div class="bild"><Profil bloecke={w.bloecke} hoehe="100%" /></div>
      <Zonen sekunden={zonenzeit(w.bloecke, z.a!.profil.zonen)} titel={t('Geplante Zeit je Zone')} />
      {#if w.beschreibung}<p class="schritte">{w.beschreibung}</p>{/if}
      <div class="marken" role="group" aria-label={t('In Gruppen')}>
        {#each gruppen as g (g.name)}<button aria-pressed={g.workouts.includes(w.id)} onclick={() => ordne(g, w.id)}>{#if g.workouts.includes(w.id)}<Symbol name="haken" />{/if}<span>{g.name}</span></button>{/each}
        <button class="leise" onclick={() => (dialog = { gruppe: null, vorab: [w.id] })}><Symbol name="plus" />{t('In neue Gruppe')}</button>
      </div>
      <div class="zeile"><button class="haupt" onclick={() => { entsperre(); void tu('losfahren', { workout: w.id }); }}><Symbol name="start" voll />{t('Losfahren')}</button>
        <button class="platte" onclick={() => bearbeite(w.id)}>{t('Ändern')}</button>
        <button class="platte" onclick={() => bearbeite(w.id, true)}>{t('Kopieren')}</button></div>
      <div class="zeile klein">{#if plattform.dateien}<button class="leise" onclick={() => exportiereZwo(w.id)}><Symbol name="export" />{t('Als ZWO exportieren')}</button>{/if}
        <button class="leise" onclick={() => (loeschen = w)}><Symbol name="muell" />{t('Löschen')}</button></div>
    {:else if liste && gruppe !== null && !suche && !dauer}
      <h2>{t('Hier ist noch nichts')}</h2>
      <p class="unter">{t('Leg Workouts in die Gruppe „{name}“.', { name: gruppe })}</p>
      <button class="platte weg" onclick={() => (dialog = { gruppe: gruppen.find((g) => g.name === gruppe) ?? null })}>{t('Workouts auswählen')}</button>
    {:else if liste}
      <h2>{t('Kein Workout gefunden')}</h2>
      <p class="unter">{t('Mit diesen Filtern gibt es keine Treffer.')}</p>
      <button class="platte weg" onclick={zuruecksetzen}>{t('Filter zurücksetzen')}</button>
    {/if}
  </section>
</main>
{/if}
{#if dialog}<Gruppendialog {...dialog} zu={gruppeFertig} />{/if}
{#if loeschen}
  <Dialog titel={t('Workout löschen?')} zu={() => (loeschen = null)}>
    <p>{t('„{name}“ verschwindet aus der Bibliothek. Gefahrene Einheiten bleiben erhalten. Das lässt sich nicht rückgängig machen.', { name: loeschen.name })}</p>
    <div class="zeile weg"><button class="platte" onclick={() => (loeschen = null)}>{t('Behalten')}</button><button class="warnung" onclick={loesche}>{t('Löschen')}</button></div>
  </Dialog>
{/if}

<style>
  .fest, .filter { flex: none; }
  .suche { flex: 1; max-width: 340px; display: flex; align-items: center; gap: 10px; padding: 0 18px; }
  .suche:focus-within { outline: 3px solid var(--tinte); outline-offset: 3px; }
  .suche input:focus-visible { outline: 0; }
  input[type='search'], select { font: 600 18px var(--schrift); color: var(--tinte); background-color: transparent; border: 0; min-height: 56px; width: 100%; border-radius: 10px; }
  input[type='search'] { -webkit-appearance: none; appearance: none; }
  input::placeholder { color: var(--tinte2); opacity: 1; }
  .zeit { padding: 0 0 0 18px; }
  .filter { flex-wrap: wrap; }
  .gruppen { padding: 5px; display: flex; flex-wrap: wrap; gap: 2px; min-width: 0; }
  .gruppen button { min-height: 46px; padding: 0 16px; border-radius: 7px; }
  .gruppen [aria-pressed='true'] { background: var(--tinte); color: var(--gegen); }
  .gruppen span, .marken span { max-width: 220px; overflow: hidden; text-overflow: ellipsis; }
  .marken { display: flex; flex-wrap: wrap; gap: 8px; margin: 18px 0 20px; }
  .marken button { min-height: 44px; padding: 0 14px; font-size: 17px; gap: 8px; box-shadow: inset 0 0 0 1px var(--linie); }
  .marken .leise { box-shadow: none; }
  .marken [aria-pressed='true'] { background: var(--platte); }
  .leer { padding: 48px; margin-top: 8px; }
  .leer .unter { margin: 14px 0 32px; }
  .teil { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.2fr); gap: 20px; }
  .liste { overflow: auto; }
  .reihe { grid-template-columns: 1fr 150px 70px; padding: 12px 24px; border-radius: 0; }
  li { display: flex; align-items: center; }
  li:not(:last-child) { box-shadow: inset 0 -1px var(--linie); }
  /* Die Farbe trägt die ganze Zeile, damit der Papierkorb dazugehört. */
  li .reihe[aria-pressed] { background: none; }
  li:has([aria-pressed='true']) { background: var(--platte); }
  @media (hover: hover) { li:has([aria-pressed='false']):hover { background: var(--druck); } }
  @media (prefers-reduced-motion: no-preference) { li { transition: background-color .15s; } }
  li .rund { flex: none; margin-right: 8px; }
  .reihe:focus-visible { outline-offset: -4px; }
  .reihe b { font-weight: 600; text-align: right; }
  .reihe .name { white-space: normal; overflow-wrap: anywhere; font-size: 19px; }
  section { overflow: auto; padding: 28px 32px 20px; display: flex; flex-direction: column; }
  section > :global(*) { flex: none; }
  h2 { font-weight: 650; font-stretch: 112%; letter-spacing: -0.03em; line-height: 1.08; overflow-wrap: anywhere; text-wrap: balance; }
  section .bild { flex: 1 0 130px; max-height: 260px; margin: 24px 0 18px; }
  .schritte { color: var(--tinte2); font-size: 18px; line-height: 1.5; margin: 18px 0 0; }
  section .platte { min-height: 68px; }
  .klein { margin: 6px 0 0 -24px; }
  .weg { margin-top: 28px; align-self: flex-start; }
  @media (max-width: 1180px) { .reihe { grid-template-columns: 1fr 90px 64px; gap: 14px; padding-inline: 18px; } }
  @media (max-width: 999px) {
    .teil { grid-template-columns: 1fr; }
    section { order: -1; }
    section .bild { flex: none; height: 180px; }
    .suche { max-width: none; flex-basis: 100%; }
    .klein { margin-left: -18px; }
  }
  @media (max-width: 560px) { section { padding: 22px 18px; } .reihe { grid-template-columns: 1fr 70px; padding-inline: 18px; } .reihe :global(.profil) { display: none; } }
  /* Auf dem iPad wie auf dem Handy: „Losfahren“ gleich unter dem Namen, sonst läge es unter dem Rand der Karte. */
  @media (hover: none) and (min-width: 1000px) and (max-height: 1100px) { section > :is(h2, .unter) { order: -2; } section > .zeile:not(.klein) { order: -1; margin-top: 18px; } }
  /* Handy quer: Liste und Workout nebeneinander. Die Liste scrollt mit der Seite, das Workout bleibt stehen. */
  @media (max-height: 500px) and (min-width: 540px) {
    .suche { flex: 1 0 190px; }
    .filter { flex-wrap: nowrap; }
    .zeit { flex: none; }
    .gruppen span { max-width: 130px; }
    .filter .gruppen { flex-wrap: nowrap; overflow-x: auto; }
    .gruppen button, .gruppen span { flex: none; }
    input[type='search'], select { min-height: 48px; font-size: 17px; }
    .teil { grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr); gap: 12px; align-items: start; }
    .liste { overflow: hidden; }
    .reihe { grid-template-columns: 1fr 64px; padding: 6px 14px; gap: 10px; }
    .reihe :global(.profil) { display: none; }
    .reihe .name { font-size: 17px; }
    section { order: 0; position: sticky; top: 12px; max-height: calc(100dvh - 24px - var(--r-unten)); padding: 14px 18px; }
    section .bild { height: 90px; margin: 12px 0 10px; }
    section .platte { min-height: 54px; }
    /* „Losfahren“ steht gleich unter dem Namen, sonst läge es unter dem Bildrand. */
    section > :is(h2, .unter) { order: -2; }
    section > .zeile:not(.klein) { order: -1; margin-top: 10px; gap: 6px; }
    section .zeile button { padding: 0 11px; }
    .schritte { font-size: 16px; margin-top: 8px; }
    .marken { margin: 8px 0 10px; }
    .leer { padding: 24px; }
  }
  @media (max-height: 500px) and (min-width: 540px) and (max-width: 700px) { .filter { flex-wrap: wrap; } .filter .gruppen { max-width: 100%; } }
</style>
