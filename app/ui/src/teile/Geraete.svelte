<script lang="ts">
  import { onMount } from 'svelte';
  import type { Geraet, Groesse, Musik } from '../typen';
  import { MAC, melde, plattform, tu, z } from '../zustand.svelte';
  import { RECHTS, ZEICHEN } from './click';
  import Dialog from './Dialog.svelte';
  import Symbol from './Symbol.svelte';

  const a = $derived(z.a!);
  const GROESSEN: [Groesse, string][] = [['leistung', 'Leistung'], ['trittfrequenz', 'Trittfrequenz'], ['puls', 'Puls'], ['tempo', 'Tempo'], ['kerntemperatur', 'Körperkern- und Hauttemperatur']];
  const DIENST: Record<number, string> = { 0x1826: 'Trainer', 0x1818: 'Leistung und Tritt', 0x1816: 'Tritt oder Tempo', 0x180d: 'Puls', 0xe021: 'Körpertemperatur', 0xe031: 'Lenkertasten', 0xe041: 'Lenkertasten', 0xfc82: 'Lenkertasten' };
  // Die Nummern ab 0xe000 vergibt der Kern für Geräte ohne Bluetooth-Normprofil.
  const TRAINER = [0x1826, 0xe001, 0xe011];
  const DEMOTRAINER = [['ftms', 'Trainer mit FTMS'], ['tacx', 'Tacx ohne FTMS'], ['wahoo', 'Älterer Wahoo ohne FTMS']];
  const art = (g: { dienste: number[] }) => (g.dienste.some((d) => TRAINER.includes(d)) ? 'Trainer' : g.dienste.map((d) => DIENST[d]).filter(Boolean).join(', '));
  const name = (id: string | null) => a.geraete.find((g) => g.id === id)?.name;
  const lage = (g: Geraet) =>
    g.zustand === 'verbunden' ? (g.gewollt ? 'verbunden' : 'wird getrennt …') : g.auswahl_noetig ? 'bitte neu auswählen' : g.gewollt && a.bluetooth || a.demo && g.gewollt ? 'wird gesucht …' : 'getrennt';
  const clicks = $derived(a.geraete.filter((g) => g.click));
  const batterie = (g: Geraet) => { const p = a.click?.teile.find((t) => t.id === g.id)?.batterie; return p == null ? '' : `, Batterie ${p} %${p <= 20 ? ', bald wechseln' : ''}`; };
  const app = plattform.art === 'app';
  const musiklage = (m: Musik) =>
    !m.verbunden ? 'nicht verbunden' : a.demo ? 'verbunden, in der Demo nur nachgebaut' : m.lage === 'fehlt' ? 'auf diesem Rechner nicht installiert' : m.lage === 'aus' ? 'verbunden, Spotify ist nicht geöffnet' : m.lage === 'verweigert' ? 'Zugriff nicht erlaubt' : m.lage ? 'verbunden' : 'wartet auf Erlaubnis …';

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
    catch { melde('Bluetooth ist ausgeschaltet oder für den Browser nicht erlaubt.', true); }
  }
  const demotrainer = $derived(a.geraete[0]?.dienste.includes(0xe001) ? 'tacx' : a.geraete[0]?.dienste.includes(0xe011) ? 'wahoo' : 'ftms');
  const ohneFtms = $derived(a.geraete.some((g) => g.trainer && !g.dienste.includes(0x1826)));
  async function demo() {
    await tu('demo', { an: !a.demo });
    if (app && !z.a!.demo) void tu('suche', { an: true });
  }
</script>

<Dialog titel="Geräte" zu={() => (z.geraeteOffen = false)}>
  <ul class="liste">
    {#each a.geraete as g (g.id)}
      <li>
        <Symbol name={g.zustand === 'verbunden' ? 'haken' : 'leer'} class={g.zustand === 'verbunden' ? 'haken' : 'leise'} />
        <span class="wer">{g.name}<small>{art(g)}, {g.click && g.gewollt && g.zustand !== 'verbunden' && !g.auswahl_noetig ? 'schläft, Taste drücken' : lage(g)}{batterie(g)}</small></span>
        {#if g.auswahl_noetig && plattform.waehleGeraet}
          <button class="klein akzent" data-maus onclick={waehle}>Auswählen</button>
        {:else if g.gewollt}
          <button class="klein" onclick={() => tu('geraet_trennen', { id: g.id })}>Trennen</button>
        {:else}
          <button class="klein akzent" onclick={() => tu('geraet_verbinden', { id: g.id })}>Verbinden</button>
        {/if}
        {#if !a.demo}<button class="klein leise" aria-label="{g.name} vergessen" onclick={() => tu('geraet_vergessen', { id: g.id })}>Vergessen</button>{/if}
      </li>
    {:else}<li class="leise">Noch kein Gerät verbunden.</li>{/each}
  </ul>

  {#if clicks.length}
    <div class="click">
      {#if a.click?.zweiteilig && a.click.teile.length === 1}<p class="hinweis">Dein Click hat zwei Teile. Drück am anderen eine Taste und verbinde ihn auch.</p>{/if}
      <button class="platte breit" onclick={() => (z.anleitung = true)}>So bedienst du den Zwift Click</button>
    </div>
  {/if}
  {#if ohneFtms}<p class="hinweis">Dieser Trainer spricht kein FTMS und meldet keine Grenzen. Die App stellt deshalb höchstens 400 W und den halben Widerstand ein.</p>{/if}
  {#if !a.demo}
    {#if !a.bluetooth}
      <p class="hinweis">{app ? (MAC ? 'Bluetooth ist ausgeschaltet oder für diese App nicht erlaubt. Prüfe die Systemeinstellungen unter „Datenschutz & Sicherheit“, „Bluetooth“.' : 'Bluetooth ist ausgeschaltet oder fehlt. Prüfe die Windows-Einstellungen unter „Bluetooth und Geräte“.') : 'Dieser Browser kann kein Bluetooth. Öffne die App in Chrome oder Edge oder nutze die App für den Rechner.'}</p>
    {:else if app}
      <h3>In der Nähe</h3>
      <ul class="liste" aria-live="polite">
        {#each a.gefunden as g (g.id)}
          <li><Symbol name="leer" class="leise" /><span class="wer">{g.name || 'Unbenanntes Gerät'}<small>{art(g)}</small></span><button class="klein akzent" onclick={() => tu('geraet_verbinden', { id: g.id })}>Verbinden</button></li>
        {:else}<li class="leise">Suche läuft. Tritt kurz an, damit Trainer und Pedale aufwachen. Beim Zwift Click eine Taste drücken.</li>{/each}
      </ul>
    {:else}
      <button class="platte breit" data-maus onclick={waehle}>Bluetooth-Gerät auswählen</button>
      <p class="hinweis">Tritt kurz an, damit Trainer und Pedale aufwachen. Beim Zwift Click eine Taste drücken, seine zwei Teile sind zwei Geräte. Jedes Gerät wird einzeln ausgewählt.</p>
    {/if}
  {/if}

  {#if a.musik}
    <h3>Musik</h3>
    <ul class="liste">
      <li>
        <Symbol name={a.musik.verbunden && a.musik.lage !== 'verweigert' && a.musik.lage !== 'fehlt' ? 'haken' : 'leer'} class={a.musik.verbunden ? 'haken' : 'leise'} />
        <span class="wer">Spotify<small>{musiklage(a.musik)}</small></span>
        <button class={['klein', { akzent: !a.musik.verbunden }]} aria-label={a.musik.verbunden ? 'Spotify trennen' : 'Spotify verbinden'} onclick={() => tu('musik_verbinden', { an: !a.musik!.verbunden })}>{a.musik.verbunden ? 'Trennen' : 'Verbinden'}</button>
      </li>
    </ul>
    {#if a.musik.verbunden && a.musik.lage === 'verweigert'}
      <p class="hinweis">Schalte in den Systemeinstellungen unter „Datenschutz & Sicherheit“, „Automation“ bei Tornante „Spotify“ ein.</p>
    {:else if a.musik.verbunden}
      <p class="hinweis">Der Player erscheint beim Fahren.{#if a.click}{' '}Drück am Click Y, dann steuern die Tasten für fünf Sekunden die Musik: A Play und Pause, Z nächster, B voriger Titel, + und − Lautstärke.{/if}</p>
    {:else}
      <p class="hinweis">Steuert die Spotify-App auf diesem Rechner, ohne Anmeldung.{#if MAC}{' '}macOS fragt einmal, ob Tornante das darf.{/if}</p>
    {/if}
  {/if}

  <h3>Woher kommt welcher Wert?</h3>
  <div class="quellen">
    {#each GROESSEN.filter(([g]) => g !== 'kerntemperatur' || a.quellen[g].auswahl.length) as [g, titel]}
      {const q = $derived(a.quellen[g])}
      <label>{titel}
        <select class="feld" value={q.wahl ?? ''} onchange={(e) => waehleQuelle(g, e.currentTarget.value || null)}>
          <option value="">Automatisch{q.wahl == null && q.aktiv ? `: ${name(q.aktiv)}` : ''}</option>
          {#each q.auswahl as id}<option value={id}>{name(id)}</option>{/each}
        </select>
      </label>
    {/each}
  </div>
  <p class="hinweis">Automatisch nimmt Leistung und Trittfrequenz vom Pedal, wenn es verbunden ist. Der Trainer wird dann nur gesteuert: Im ERG bekommt er so viel mehr oder weniger Ziel, dass die Pedale den Zielwert zeigen.</p>

  <h3>Ausprobieren ohne Geräte</h3>
  <div class="zeile demo">
    <button class="platte" aria-pressed={a.demo} disabled={!!a.fahrt} onclick={demo}>{a.demo ? 'Demo beenden' : 'Demo-Geräte verwenden'}</button>
    {#if a.demo}
      <label class="art">Demo-Trainer<select class="feld" value={demotrainer} disabled={!!a.fahrt} onchange={(e) => tu('demo', { an: true, trainer: e.currentTarget.value })}>{#each DEMOTRAINER as [id, titel]}<option value={id}>{titel}</option>{/each}</select></label>
      <button class="klein" onclick={() => tu('demo_ausfall', { geraet: 'demo:puls', sekunden: 15 })}>Pulsgurt ausfallen lassen</button>
      <button class="klein" onclick={() => tu('demo_ausfall', { geraet: 'demo:trainer', sekunden: 8 })}>Trainer ausfallen lassen</button>
      <button class="klein" onclick={() => tu('demo_schwach', { sekunden: 8 })}>Tritt einbrechen lassen</button>
      <button class="klein" onclick={() => tu('demo_stillstand', { sekunden: 20 })}>Nicht treten</button>
      <button class="klein" onclick={() => tu('demo_tasten', { tasten: [1] })}>Lenkertaste: hochschalten</button>
      <button class="klein" onclick={() => tu('demo_tasten', { tasten: [2] })}>Lenkertaste: runterschalten</button>
      {#if a.click && a.fahrt}{#each RECHTS as [k]}<button class="klein" onclick={() => tu('demo_click', { knopf: k })}>Click: {ZEICHEN[k]}</button>{/each}{/if}
      {#if a.click}<button class="klein" onclick={() => tu('demo_click', { knopf: null, gesperrt: !a.click?.teile.some((t) => t.gesperrt) })}>Linken Click {a.click.teile.some((t) => t.gesperrt) ? 'freigeben' : 'sperren'}</button>{/if}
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
  @media (max-width: 560px) { .quellen { grid-template-columns: 1fr; } li { flex-wrap: wrap; } }
</style>
