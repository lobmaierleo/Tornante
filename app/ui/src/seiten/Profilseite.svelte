<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { Profil } from '../typen';
  import { NAMEN } from '../zonen';
  import { SPRACHEN, t } from '../sprache.svelte';
  import { melde, plattform, tu, z } from '../zustand.svelte';

  const LB = 2.2046226218;
  let p = $state<Profil>(structuredClone(z.a!.profil));
  const gewicht = $derived(Math.round(p.gewicht_kg * (p.imperial ? LB : 1) * 10) / 10);
  const watt = (prozent: number) => Math.round(((p.ftp || 0) * prozent) / 100);
  let geaendert = false;

  async function sichere() {
    geaendert = false;
    if ([p.ftp, p.gewicht_kg, p.radumfang_mm, p.mittel_s, ...p.zonen].some((x) => !Number.isFinite(x))) {
      p = structuredClone(z.a!.profil);
      return melde(t('Ohne Zahl geht es nicht. Der alte Wert gilt weiter.'), true);
    }
    p.radumfang_mm = Math.round(p.radumfang_mm);
    p.mittel_s = Math.round(p.mittel_s);
    p.zonen = p.zonen.map(Math.round);
    // Das Thema kann inzwischen oben umgeschaltet worden sein.
    const r = await tu('profil', { profil: $state.snapshot(p) });
    if (r.fehler) p = structuredClone(z.a!.profil);
    else melde(t('Gespeichert.'));
  }
  $effect(() => { const t = z.a!.profil.thema; p.thema = t; });
  onDestroy(() => { if (geaendert) void sichere(); });
  const TASTEN = $derived([[t('Leertaste'), t('Pause und Weiter')], ['→', t('Überspringen, frei: neue Runde')], ['←', t('Zurück vor das Überspringen')], [t('+ und −'), t('Intensität, Watt, Steigung oder Widerstand')], [t('H und R'), t('Hoch- und runterschalten, auch Bild ↑ und Bild ↓')], ['M', t('Betriebsart')], ['W', t('Mehr Werte')], ['G', t('Geräte')], [t('Esc'), t('Beenden')], ['1, 2, 3', t('Start, Workouts, Verlauf')], [t('Eingabe'), t('auf der Startseite: Losfahren')]]);
</script>

<main oninput={() => (geaendert = true)} onchange={sichere}>
  <h1>{t('Profil')}</h1>
  <div class="spalten">
    <section>
      <h2>{t('Über dich')}</h2>
      <label>{t('FTP in Watt')}<input class="feld" type="number" min="50" max="600" inputmode="numeric" bind:value={p.ftp} /><small>{t('Die Leistung, die du etwa eine Stunde halten kannst. Alle Ziele rechnen damit.')}</small></label>
      <label>{t('Gewicht in {einheit}', { einheit: p.imperial ? 'lb' : 'kg' })}<input class="feld" type="number" step="0.1" value={gewicht} oninput={(e) => (p.gewicht_kg = e.currentTarget.valueAsNumber / (p.imperial ? LB : 1))} /></label>
      <h2>{t('Einstellungen')}</h2>
      <label>{t('Sprache')}<select class="feld" data-feld="sprache" bind:value={p.sprache}><option value="system">{t('Wie das System')}</option>{#each Object.entries(SPRACHEN) as [id, name]}<option value={id} lang={id}>{name}</option>{/each}</select></label>
      <label>{t('Einheiten')}<select class="feld" bind:value={p.imperial}><option value={false}>{t('Kilometer und Kilogramm')}</option><option value={true}>{t('Meilen und Pfund')}</option></select></label>
      <label>{t('Darstellung')}<select class="feld" bind:value={p.thema}><option value="system">{t('Wie das System')}</option><option value="hell">{t('Hell')}</option><option value="dunkel">{t('Dunkel')}</option></select></label>
      <label>{t('Leistung glätten, in Sekunden')}<input class="feld" type="number" min="1" max="30" inputmode="numeric" bind:value={p.mittel_s} /><small>{t('3 reagiert schnell, 10 zeigt eine ruhige Zahl. Möglich sind 1 bis 30. Aufgezeichnet wird immer jede Sekunde.')}</small></label>
      <label class="haken"><input type="checkbox" bind:checked={p.toene} />{t('Signalton vor dem Intervallwechsel')}</label>
      <fieldset><legend>{t('Beim Fahren anzeigen, wenn ein Sensor es misst')}</legend>
        <label class="haken"><input type="checkbox" value="kerntemperatur" bind:group={p.extras} />{t('Körperkerntemperatur')}</label>
        <label class="haken"><input type="checkbox" value="hauttemperatur" bind:group={p.extras} />{t('Hauttemperatur')}</label>
      </fieldset>
      <label>{t('Radumfang in mm')}<input class="feld" type="number" min="500" max="3500" bind:value={p.radumfang_mm} /><small>{t('Nur für Geschwindigkeitssensoren am Rad.')}</small></label>
    </section>
    <section>
      <h2>{t('Leistungszonen')}</h2>
      <table>
        <thead><tr><th>{t('Zone')}</th><th>{t('bis % der FTP')}</th><th>{t('Watt')}</th></tr></thead>
        <tbody>
          {#each NAMEN as name, i}
            <tr><td><i style:background="var(--z{i + 1})"></i>{i + 1} {t(name)}</td>
              <td>{#if i < 6}<input class="feld" type="number" aria-label={t('Obergrenze Zone {nr} in Prozent', { nr: i + 1 })} min="20" max="400" bind:value={p.zonen[i]} />{:else}{t('darüber')}{/if}</td>
              <td>{i === 0 ? t('bis {watt}', { watt: watt(p.zonen[0]) }) : i === 6 ? t('ab {watt}', { watt: watt(p.zonen[5]) + 1 }) : t('{von} bis {bis}', { von: watt(p.zonen[i - 1]) + 1, bis: watt(p.zonen[i]) })}</td></tr>
          {/each}
        </tbody>
      </table>
      <h2>{t('Tasten')}</h2>
      <dl>{#each TASTEN as [taste, was]}<dt><kbd>{taste}</kbd></dt><dd>{was}</dd>{/each}</dl>
    </section>
  </div>
  <div class="zeile unten"><button class="platte" onclick={() => (z.geraeteOffen = true)}>{t('Geräte und Quellen')}</button>{#if z.a!.geraete.some((g) => g.click)}<button class="platte" onclick={() => (z.anleitung = true)}>{t('Anleitung zum Zwift Click')}</button>{/if}</div>
  <p class="ueber markierbar">Tornante {__VERSION__}{#if __TESTVERSION__}{' '}({t('Testversion')}){/if}, {t('freie Software unter der AGPL-3.0')}.
    {#if plattform.art === 'browser'}<a href="https://github.com/lobmaierleo/Tornante" target="_blank" rel="noreferrer">{t('Quellcode')}</a>, <a href="./lizenzen.txt" target="_blank">{t('Lizenzen')}</a>{:else}{t('Quellcode')}: github.com/lobmaierleo/Tornante{/if}</p>
</main>

<style>
  main { width: 100%; }
  h2 { font-size: 23px; font-weight: 600; margin: 34px 0 16px; }
  section > h2:first-child { margin-top: 0; }
  .spalten { display: grid; grid-template-columns: 1fr 1.2fr; gap: 20px; margin-top: 26px; align-items: start; }
  section { background: var(--karte); border-radius: 14px; padding: 28px 32px 14px; }
  label { display: block; font-size: 17px; color: var(--tinte2); margin-bottom: 18px; }
  label .feld { margin-top: 6px; }
  fieldset { border: 0; padding: 0; margin-bottom: 18px; }
  legend { font-size: 17px; color: var(--tinte2); padding: 0; }
  fieldset .haken { margin: 0; }
  small { display: block; font-size: 16px; margin-top: 6px; }
  .haken { display: flex; align-items: center; gap: 12px; min-height: 44px; color: var(--tinte); font-weight: 600; }
  .haken input { width: 24px; height: 24px; }
  table { width: 100%; border-collapse: collapse; font-size: 18px; }
  th { text-align: left; font-weight: 500; font-size: 17px; color: var(--tinte2); padding-bottom: 8px; }
  td { padding: 5px 0; height: 56px; font-weight: 600; }
  td i { display: inline-block; width: 12px; height: 34px; margin-right: 14px; vertical-align: middle; }
  td:last-child, th:last-child { text-align: right; }
  td .feld { width: 96px; min-height: 46px; }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 14px 20px; align-items: center; margin: 0 0 18px; font-size: 17px; }
  dt, dd { margin: 0; }
  kbd { font: 600 16px var(--schrift); background: var(--platte); border-radius: 7px; padding: 6px 11px; display: inline-block; line-height: 1.2; }
  dd { color: var(--tinte2); }
  .unten { margin: 20px 0; }
  .ueber { font-size: 16px; color: var(--tinte2); }
  .ueber a { color: inherit; display: inline-block; padding: 12px 2px; }
  @media (max-width: 900px) { .spalten { grid-template-columns: 1fr; } }
  @media (max-width: 560px) { section { padding-inline: 16px; } td { font-size: 16px; } td i { margin-right: 8px; } td .feld { width: 76px; } }
  @media (max-height: 500px) and (min-width: 540px) {
    .spalten { grid-template-columns: 1fr 1.15fr; gap: 12px; margin-top: 12px; }
    section { padding: 16px 16px 8px; }
    h2 { font-size: 20px; margin: 20px 0 10px; }
    label, fieldset { margin-bottom: 12px; }
    td { font-size: 16px; height: 50px; padding: 3px 0; }
    td i { height: 28px; margin-right: 8px; }
    td .feld { width: 64px; min-height: 44px; padding: 0 10px; }
    td:last-child { white-space: nowrap; }
  }
</style>
