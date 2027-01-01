<script lang="ts">
  import { fest, fitName, ganz, grad, komma, minuten, strecke, tag, tempo, titelgroesse, uhr } from '../format';
  import type { Auswertung } from '../typen';
  import { t } from '../sprache.svelte';
  import { exportiereFit, melde, plattform, tu, z } from '../zustand.svelte';
  import Dialog from '../teile/Dialog.svelte';
  import Kurve from '../teile/Kurve.svelte';
  import Symbol from '../teile/Symbol.svelte';
  import Zonen from '../teile/Zonen.svelte';

  let { id }: { id: string } = $props();
  let d = $state.raw<Auswertung | null>(null), fragt = $state(false), arbeitet = $state(false);
  const frisch = z.a?.zuletzt === (() => id)();
  const imperial = $derived(z.a!.profil.imperial);
  $effect(() => {
    const i = id;
    void plattform.stuecke(i).then((stuecke) => tu('auswertung', { id: i, stuecke })).then((r) => (r.fehler ? (z.seite = 'verlauf') : (d = r.antwort)));
  });
  const zurueck = () => (z.seite = frisch ? 'start' : 'verlauf');
  async function verwirf() {
    fragt = false;
    if (!(await tu('verwerfen', { id })).fehler) { melde(t('Einheit gelöscht.')); zurueck(); }
  }
  async function fit() { arbeitet = true; await exportiereFit(id, fitName(d!.einheit)); arbeitet = false; }
</script>

{#if d}
  {const w = $derived(d.werte)}
  <header><h1 style:--gross={titelgroesse(d.einheit.name, '100vw - 96px', 34, 76)}>{fest(d.einheit.name)}</h1><p class="unter"><Symbol name="haken" class="haken" /> {tag(d.einheit)}, {minuten(w.dauer_s)} min, {t('gespeichert')}{d.einheit.demo ? `, ${t('Demo')}` : ''}</p></header>
  <div class="zeile werte">
    <div class="wert"><b>{uhr(w.dauer_s)}</b><span>{t('Dauer')}</span></div>
    <div class="wert"><b>{ganz(w.leistung)} W</b><span>{t('Ø Leistung')}</span></div>
    <div class="wert"><b>{ganz(w.puls)} bpm</b><span>{t('Ø Puls')}</span></div>
    <div class="wert"><b>{ganz(w.trittfrequenz)} rpm</b><span>{t('Ø Trittfrequenz')}</span></div>
  </div>
  <div class="karte bild"><Kurve {d} /><Zonen sekunden={d.zonen} titel={t('Zeit je Leistungszone')} /></div>
  <details class="karte">
    <summary>{t('Mehr Details')}</summary>
    <div class="mehr">
      <dl>
        <dt>{t('Höchste Leistung')}</dt><dd>{ganz(w.leistung_max)} W</dd>
        <dt>{t('Arbeit')}</dt><dd>{Math.round(w.arbeit_kj)} kJ</dd>
        <dt>{t('Höchster Puls')}</dt><dd>{ganz(w.puls_max)} bpm</dd>
        <dt>{t('Strecke')}</dt><dd>{strecke(w.distanz_m, imperial)}</dd>
        <dt>{t('Ø Tempo')}</dt><dd>{tempo(w.dauer_s && w.distanz_m ? (w.distanz_m / w.dauer_s) * 3.6 : null, imperial)}</dd>
        {#if w.kern != null}<dt>{t('Körperkern Ø, höchstens')}</dt><dd>{grad(w.kern)}, {grad(w.kern_max)} °C</dd>{/if}
        {#if w.rr}<dt>{t('RR-Intervalle in der FIT-Datei')}</dt><dd>{w.rr}</dd>{/if}
        <dt>{t('Mit Pausen')}</dt><dd>{uhr(w.vergangen_s)}</dd>
      </dl>
      <table>
        <thead><tr><th>{t('Runde')}</th><th>{t('Zeit')}</th><th>{t('Ø W')}</th><th>{t('Ø bpm')}</th><th>{t('Ø rpm')}</th></tr></thead>
        <tbody>{#each d.runden as r, i}<tr><td>{i + 1}</td><td>{uhr(r.werte.dauer_s)}</td><td>{ganz(r.werte.leistung)}</td><td>{ganz(r.werte.puls)}</td><td>{ganz(r.werte.trittfrequenz)}</td></tr>{/each}</tbody>
      </table>
    </div>
    <p class="leise klein">{t('FTP bei dieser Fahrt: {ftp} W', { ftp: komma(d.einheit.ftp, 0) })}</p>
  </details>
  <div class="zeile fuss"><button class="haupt" onclick={zurueck}>{frisch ? t('Fertig') : t('Zurück')}</button>{#if plattform.dateien}<button class="platte" disabled={arbeitet} onclick={fit}><Symbol name="export" />{t('FIT exportieren')}</button>{/if}<button class="leise weg" onclick={() => (fragt = true)}>{t('Verwerfen')}</button></div>
{/if}
{#if fragt}
  <Dialog titel={t('Einheit verwerfen?')} zu={() => (fragt = false)}>
    <p>{t('Die Aufzeichnung wird endgültig gelöscht. Das lässt sich nicht rückgängig machen.')}</p>
    <div class="zeile" style="margin-top:28px"><button class="platte" onclick={() => (fragt = false)}>{t('Behalten')}</button><button class="warnung" onclick={verwirf}>{t('Endgültig löschen')}</button></div>
  </Dialog>
{/if}

<style>
  h1 { font-size: var(--gross); overflow-wrap: anywhere; text-wrap: balance; }
  .werte { gap: 20px clamp(28px, 5.5vw, 80px); }
  .wert b { font-size: 50px; margin-bottom: 8px; }
  .wert span { font-size: 18px; }
  .bild { padding: 24px 28px 22px; }
  .fuss .platte { min-height: 68px; }
  .weg { margin-left: auto; }
  details { padding: 6px 28px; }
  summary { cursor: pointer; font-size: 18px; font-weight: 600; min-height: 48px; display: flex; align-items: center; border-radius: 10px; }
  .mehr { display: grid; grid-template-columns: 1fr 1.3fr; gap: 24px 72px; align-items: start; padding: 10px 0 16px; font-size: 17px; }
  dl { display: grid; grid-template-columns: 1fr auto; gap: 10px 20px; }
  dt, th { color: var(--tinte2); font-weight: 500; }
  dd, td { font-weight: 600; }
  th, td { text-align: right; }
  table { width: 100%; border-collapse: collapse; }
  th:first-child, td:first-child { text-align: left; }
  td { padding: 6px 0; border-top: 1px solid var(--linie); }
  .klein { font-size: 16px; padding-bottom: 14px; }
  @media (max-width: 999px) { .mehr { grid-template-columns: 1fr; } .wert b { font-size: 38px; } .bild, details { padding-inline: 16px; } }
  /* Handy quer: „Fertig“ bleibt erreichbar, ohne an der Kurve vorbeizuscrollen. */
  @media (max-height: 500px) and (min-width: 540px) {
    h1 { font-size: min(var(--gross), 38px); }
    .werte { gap: 10px 36px; }
    .wert b { font-size: 32px; margin-bottom: 2px; }
    .wert span { font-size: 16px; }
    .bild { padding-block: 8px 12px; }
    .bild :global(svg[role=img]) { max-height: calc(100dvh - 240px); }
    .fuss { position: sticky; bottom: calc(8px + var(--r-unten)); z-index: 1; padding: 6px; border-radius: 14px; background: var(--voll); }
    .fuss .platte { min-height: 54px; }
  }
</style>
