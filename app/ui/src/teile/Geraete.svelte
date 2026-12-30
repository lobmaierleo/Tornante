<script lang="ts">
  import { onMount } from 'svelte';
  import type { Geraet, Groesse, Musik } from '../typen';
  import { pz, t } from '../sprache.svelte';
  import { melde, plattform, SYSTEM, tu, z } from '../zustand.svelte';
  import { LINKS, RECHTS, ZEICHEN } from './click';
  import Dialog from './Dialog.svelte';
  import Symbol from './Symbol.svelte';

  const a = $derived(z.a!);
  const GROESSEN: [Groesse, string][] = [['leistung', t('Leistung')], ['trittfrequenz', t('Trittfrequenz')], ['puls', t('Puls')], ['tempo', t('Tempo')], ['kerntemperatur', t('Körperkern- und Hauttemperatur')]];
  const DIENST: Record<number, string> = { 0x1826: t('Trainer'), 0x1818: t('Leistung und Tritt'), 0x1816: t('Tritt oder Tempo'), 0x180d: t('Puls'), 0xe021: t('Körpertemperatur'), 0xe031: t('Lenkertasten'), 0xe041: t('Lenkertasten'), 0xfc82: t('Lenkertasten') };
  // Die Nummern ab 0xe000 vergibt der Kern für Geräte ohne Bluetooth-Normprofil.
  const TRAINER = [0x1826, 0xe001, 0xe011];
  const DEMOTRAINER = [['ftms', t('Trainer mit FTMS')], ['tacx', t('Tacx ohne FTMS')], ['wahoo', t('Älterer Wahoo ohne FTMS')]];
  const art = (g: { dienste: number[] }) => (g.dienste.some((d) => TRAINER.includes(d)) ? t('Trainer') : g.dienste.map((d) => DIENST[d]).filter(Boolean).join(', '));
  const name = (id: string | null) => a.geraete.find((g) => g.id === id)?.name;
  const lage = (g: Geraet) =>
    g.zustand === 'verbunden' ? (g.gewollt ? t('verbunden') : t('wird getrennt …')) : g.auswahl_noetig ? t('bitte neu auswählen') : g.gewollt && a.bluetooth || a.demo && g.gewollt ? t('wird gesucht …') : t('getrennt');
  const clicks = $derived(a.geraete.filter((g) => g.click));
  const batterie = (g: Geraet) => { const p = a.click?.teile.find((t) => t.id === g.id)?.batterie; return p == null ? '' : `, ${t('Batterie {wert}', { wert: pz(p) })}${p <= 20 ? `, ${t('bald wechseln')}` : ''}`; };
  const app = plattform.art === 'app';
  const BLUETOOTH_AUS = {
    mac: t('Bluetooth ist ausgeschaltet oder für diese App nicht erlaubt. Prüfe die Systemeinstellungen unter „Datenschutz & Sicherheit“, „Bluetooth“.'),
    windows: t('Bluetooth ist ausgeschaltet oder fehlt. Prüfe die Windows-Einstellungen unter „Bluetooth und Geräte“.'),
    linux: t('Bluetooth ist ausgeschaltet oder fehlt. Prüfe die Bluetooth-Einstellungen und ob der Dienst „bluetooth“ läuft.'),
    android: t('Bluetooth ist ausgeschaltet oder nicht erlaubt. Schalte es ein und erlaube Tornante in den App-Einstellungen „Geräte in der Nähe“.'),
    fernseher: t('Dieser Fernseher gibt sein Bluetooth nicht für Apps frei, oder es ist nicht erlaubt. LG kann es ab webOS 24, Samsung nicht auf jedem Modell.'),
    ios: t('Bluetooth ist ausgeschaltet oder für Tornante nicht erlaubt. Prüfe die Einstellungen unter „Datenschutz & Sicherheit“, „Bluetooth“.'),
  };
  const musiklage = (m: Musik) =>
    !m.verbunden ? t('nicht verbunden') : a.demo ? t('verbunden, in der Demo nur nachgebaut') : m.lage === 'fehlt' ? t('gerade nicht verfügbar') : t('verbunden');

  // Anders als der Browser sucht die App selbst, solange dieser Dialog offen ist.
  onMount(() => {
    if (!app) return;
    if (!z.a!.demo) void tu('suche', { an: true });
    return () => void tu('suche', { an: false });
  });
  // Beide Temperaturen kommen aus demselben Sensor.
  async function waehleQuelle(g: Groesse, geraet: string | null) {
    await tu('quelle', { groesse: g, geraet });
    if (g === 'kerntemperatur') await tu('quelle', { groesse: 'hauttemperatur', geraet });
  }
  async function waehle() {
    try { await plattform.waehleGeraet!(); }
    catch { melde(t('Bluetooth ist ausgeschaltet oder für den Browser nicht erlaubt.'), true); }
  }
  const demotrainer = $derived(a.geraete[0]?.dienste.includes(0xe001) ? 'tacx' : a.geraete[0]?.dienste.includes(0xe011) ? 'wahoo' : 'ftms');
  const ohneFtms = $derived(a.geraete.some((g) => g.trainer && !g.dienste.includes(0x1826)));
  async function demo() {
    await tu('demo', { an: !a.demo });
    if (app && !z.a!.demo) void tu('suche', { an: true });
  }
</script>

<Dialog titel={t('Geräte')} zu={() => (z.geraeteOffen = false)}>
  <ul class="liste">
    {#each a.geraete as g (g.id)}
      <li>
        <Symbol name={g.zustand === 'verbunden' ? 'haken' : 'leer'} class={g.zustand === 'verbunden' ? 'haken' : 'leise'} />
        <span class="wer">{g.name}<small>{art(g)}, {g.click && g.gewollt && g.zustand !== 'verbunden' && !g.auswahl_noetig ? t('schläft, Taste drücken') : lage(g)}{batterie(g)}</small></span>
        {#if g.auswahl_noetig && plattform.waehleGeraet}
          <button class="klein akzent" data-maus onclick={waehle}>{t('Auswählen')}</button>
        {:else if g.gewollt}
          <button class="klein" onclick={() => tu('geraet_trennen', { id: g.id })}>{t('Trennen')}</button>
        {:else}
          <button class="klein akzent" onclick={() => tu('geraet_verbinden', { id: g.id })}>{t('Verbinden')}</button>
        {/if}
        {#if !a.demo}<button class="klein leise" aria-label={t('{name} vergessen', { name: g.name })} onclick={() => tu('geraet_vergessen', { id: g.id })}>{t('Vergessen')}</button>{/if}
      </li>
    {:else}<li class="leise">{t('Noch kein Gerät verbunden.')}</li>{/each}
  </ul>

  {#if clicks.length}
    <div class="click">
      {#if a.click?.zweiteilig && a.click.teile.length === 1}<p class="hinweis">{t('Dein Click hat zwei Teile. Drück am anderen eine Taste und verbinde ihn auch.')}</p>{/if}
      <button class="platte breit" onclick={() => (z.anleitung = true)}>{t('So bedienst du den Zwift Click')}</button>
    </div>
  {/if}
  {#if ohneFtms}<p class="hinweis">{t('Dieser Trainer spricht kein FTMS und meldet keine Grenzen. Die App stellt deshalb höchstens 400 W und den halben Widerstand ein.')}</p>{/if}
  {#if !a.demo}
    {#if !a.bluetooth}
      <p class="hinweis">{app ? BLUETOOTH_AUS[SYSTEM] : t('Dieser Browser kann kein Bluetooth. Öffne die App in Chrome oder Edge oder nutze die App für den Rechner.')}</p>
    {:else if app}
      <h3>{t('In der Nähe')}</h3>
      <ul class="liste" aria-live="polite">
        {#each a.gefunden as g (g.id)}
          <li><Symbol name="leer" class="leise" /><span class="wer">{g.name || t('Unbenanntes Gerät')}<small>{art(g)}</small></span><button class="klein akzent" onclick={() => tu('geraet_verbinden', { id: g.id })}>{t('Verbinden')}</button></li>
        {:else}<li class="leise">{t('Suche läuft. Tritt kurz an, damit Trainer und Pedale aufwachen. Beim Zwift Click eine Taste drücken.')}</li>{/each}
      </ul>
    {:else}
      <button class="platte breit" data-maus onclick={waehle}>{t('Bluetooth-Gerät auswählen')}</button>
      <p class="hinweis">{t('Tritt kurz an, damit Trainer und Pedale aufwachen. Beim Zwift Click eine Taste drücken, seine zwei Teile sind zwei Geräte. Jedes Gerät wird einzeln ausgewählt.')}</p>
    {/if}
  {/if}

  {#if a.musik}
    <h3>{t('Musik')}</h3>
    <ul class="liste">
      <li>
        <Symbol name={a.musik.verbunden && a.musik.lage !== 'fehlt' ? 'haken' : 'leer'} class={a.musik.verbunden ? 'haken' : 'leise'} />
        <span class="wer">{t('Player')}<small>{musiklage(a.musik)}</small></span>
        <button class={['klein', { akzent: !a.musik.verbunden }]} aria-label={a.musik.verbunden ? t('Musik trennen') : t('Musik verbinden')} onclick={() => tu('musik_verbinden', { an: !a.musik!.verbunden })}>{a.musik.verbunden ? t('Trennen') : t('Verbinden')}</button>
      </li>
    </ul>
    {#if a.musik.verbunden}
      <p class="hinweis">{t('Der Player erscheint beim Fahren, sobald etwas läuft.')}{#if a.click && !a.click.nur_rechts}{' '}{t('Am Click schaltet Y die Musik an und aus, Z zum nächsten Titel, zweimal schnell Z zum vorigen.')}{/if}</p>
    {:else}
      <p class="hinweis">{t('Zeigt und steuert beim Fahren, was auf diesem Rechner gerade spielt: Spotify, Apple Music, YouTube im Browser und andere.')}</p>
    {/if}
  {/if}

  <h3>{t('Woher kommt welcher Wert?')}</h3>
  <div class="quellen">
    {#each GROESSEN.filter(([g]) => g !== 'kerntemperatur' || a.quellen[g].auswahl.length) as [g, titel]}
      {const q = $derived(a.quellen[g])}
      <label>{titel}
        <select class="feld" value={q.wahl ?? ''} onchange={(e) => waehleQuelle(g, e.currentTarget.value || null)}>
          <option value="">{q.wahl == null && q.aktiv ? t('Automatisch: {name}', { name: name(q.aktiv) ?? '' }) : t('Automatisch')}</option>
          {#each q.auswahl as id}<option value={id}>{name(id)}</option>{/each}
        </select>
      </label>
    {/each}
  </div>
  <p class="hinweis">{t('Automatisch nimmt Leistung und Trittfrequenz vom Pedal, wenn es verbunden ist. Der Trainer wird dann nur gesteuert: Im ERG bekommt er so viel mehr oder weniger Ziel, dass die Pedale den Zielwert zeigen.')}</p>

  <h3>{t('Ausprobieren ohne Geräte')}</h3>
  <div class="zeile demo">
    <button class="platte" aria-pressed={a.demo} disabled={!!a.fahrt} onclick={demo}>{a.demo ? t('Demo beenden') : t('Demo-Geräte verwenden')}</button>
    {#if a.demo}
      <label class="art">{t('Demo-Trainer')}<select class="feld" value={demotrainer} disabled={!!a.fahrt} onchange={(e) => tu('demo', { an: true, trainer: e.currentTarget.value })}>{#each DEMOTRAINER as [id, titel]}<option value={id}>{titel}</option>{/each}</select></label>
      <button class="klein" onclick={() => tu('demo_ausfall', { geraet: 'demo:puls', sekunden: 15 })}>{t('Pulsgurt ausfallen lassen')}</button>
      <button class="klein" onclick={() => tu('demo_ausfall', { geraet: 'demo:trainer', sekunden: 8 })}>{t('Trainer ausfallen lassen')}</button>
      <button class="klein" onclick={() => tu('demo_schwach', { sekunden: 8 })}>{t('Tritt einbrechen lassen')}</button>
      <button class="klein" onclick={() => tu('demo_stillstand', { sekunden: 20 })}>{t('Nicht treten')}</button>
      <button class="klein" onclick={() => tu('demo_tasten', { tasten: [1] })}>{t('Lenkertaste: hochschalten')}</button>
      <button class="klein" onclick={() => tu('demo_tasten', { tasten: [2] })}>{t('Lenkertaste: runterschalten')}</button>
      {#if a.click && a.fahrt}{#each [...LINKS, ...RECHTS] as k}<button class="klein" onclick={() => tu('demo_click', { knopf: k })}>Click: {ZEICHEN[k]}</button>{/each}{/if}
      {#if a.click}<button class="klein" onclick={() => tu('demo_click', { knopf: null, gesperrt: !a.click?.teile.some((t) => t.gesperrt) })}>{t(a.click.teile.some((x) => x.gesperrt) ? 'Linken Click freigeben' : 'Linken Click sperren')}</button>{/if}
    {/if}
  </div>
</Dialog>

<style>
  h3 { font-size: 20px; font-weight: 600; margin: 28px 0 10px; }
  li { display: flex; align-items: center; gap: 12px; min-height: 60px; border-bottom: 1px solid var(--linie); font-size: 18px; }
  li:last-child { border: 0; }
  .wer { flex: 1; min-width: 0; font-weight: 500; overflow-wrap: anywhere; }
  small { display: block; font-size: 16px; font-weight: 400; color: var(--tinte2); }
  .klein { min-height: 48px; padding: 0 14px; font-size: 17px; }
  .akzent { color: var(--tinte); }
  .breit { width: 100%; margin-top: 16px; }
  .hinweis { color: var(--tinte2); font-size: 16px; margin-top: 10px; }
  .quellen { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
  label { font-size: 16px; color: var(--tinte2); }
  .feld { margin-top: 4px; }
  .art { flex: 1; min-width: 240px; }
  .demo { flex-wrap: wrap; gap: 8px; }
  @media (max-width: 560px) { .quellen { grid-template-columns: 1fr; } li { flex-wrap: wrap; } .wer { min-width: 90px; overflow-wrap: break-word; } .demo button { white-space: normal; text-align: left; } }
</style>
