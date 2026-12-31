<script lang="ts">
  import { untrack } from 'svelte';
  import { ARTEN, ganz, grad, komma, minuten, MODI, prozent, stellwert, STELLNAME, strecke, tempo, uhr } from '../format';
  import { entsperre } from '../toene';
  import type { Funktion, Knopf, Modus } from '../typen';
  import { pz, t } from '../sprache.svelte';
  import { tu, z } from '../zustand.svelte';
  import { funktion } from '../teile/click';
  import Dialog from '../teile/Dialog.svelte';
  import Leistungsverlauf from '../teile/Leistungsverlauf.svelte';
  import Musik from '../teile/Musik.svelte';
  import Profil from '../teile/Profil.svelte';
  import Symbol from '../teile/Symbol.svelte';
  import Taste from '../teile/Taste.svelte';

  const a = $derived(z.a!), f = $derived(a.fahrt!), imperial = $derived(a.profil.imperial);
  let mehr = $state(false), menue = $state(false), endet = $state(false), wurzel: HTMLDivElement;
  const GRUND = { nutzer: t('Pausiert'), trainer_getrennt: t('Pausiert: Trainer getrennt'), steuerfehler: t('Pausiert: Trainer reagiert nicht'), unterbrochen: t('Pausiert'), wiederhergestellt: t('Bereit zum Weiterfahren'), stillstand: t('Tritt los') };
  const fehlt = $derived(f.ziel_w != null && a.werte.leistung != null ? Math.abs(Math.round(f.ziel_w - a.werte.leistung)) : 0);

  const pause = () => { entsperre(); void tu(f.pausiert ? 'weiter' : 'pause'); };
  const ueberspringe = () => { void tu(f.workout ? 'ueberspringen' : 'runde'); };
  const zurueck = () => { if (f.zurueck) void tu('zurueckspringen'); };
  const stelle = (stufen: number) => void tu('stelle', { stufen });
  const schalte = (stufen: number) => void tu('schalte', { stufen });
  // Zeigt die App große Schalttasten, braucht die Leiste unten keine zweiten.
  const leiste = $derived(f.stellwert?.was === 'gang' ? null : f.stellwert);
  const extras = $derived(([['kerntemperatur', t('Körperkern')], ['hauttemperatur', t('Haut')]] as const).filter(([g]) => a.profil.extras.includes(g) && a.werte[g] != null));
  const setze = (modus: Modus) => { menue = false; void tu('modus', { modus }); };
  /** Der große Wert in der Mitte: im Workout die Restzeit, sonst der Gang, sonst die Fahrzeit. */
  const mitte = $derived(f.rest_s != null ? 'rest' : f.schaltung ? 'gang' : 'zeit');
  const HOEHE = 'clamp(56px,24vh - 54px,250px)';

  // Ruhige Leiste: Wer nur fährt, sieht unten nur „Pause“. Jede Bewegung und jede Taste holt den Rest zurück.
  const RUHE_MS = 6000;
  let ruhig = $state(false), wecker: ReturnType<typeof setTimeout>, zeiger = '';
  const beschaeftigt = $derived(!!f.pausiert || menue || endet || z.geraeteOffen || z.anleitung);
  function wecke() {
    ruhig = false;
    clearTimeout(wecker);
    if (!beschaeftigt) wecker = setTimeout(schlafe, RUHE_MS);
  }
  function schlafe() {
    // Unter einer ruhenden Maus oder dem Tastaturfokus verschwindet kein Knopf.
    const benutzt = '.weicht:focus-visible, .weicht :focus-visible' + (matchMedia('(hover: hover)').matches ? ', .weicht:is(button):hover, .weicht button:hover' : '');
    if (document.querySelector(benutzt)) wecke(); else ruhig = true;
  }
  $effect(() => { void beschaeftigt; untrack(wecke); return () => clearTimeout(wecker); });
  function bewegt(e: PointerEvent) {
    // Browser melden auch dann eine Bewegung, wenn sich nur die Seite unter der Maus ändert.
    const ort = `${e.screenX} ${e.screenY}`;
    if (ort !== zeiger) wecke();
    zeiger = ort;
  }

  // Was der Kern nicht selbst ausführt: Menüs und Fenster. Seine Zähler zeigen auch sehr kurze Drücke.
  const OEFFNET: Partial<Record<Funktion, () => void>> = { beenden: () => (endet = true), modus: () => (menue = true), werte: () => (mehr = !mehr) };
  let gesehen: Partial<Record<Knopf, number>> = { ...z.a?.click?.zaehler };
  $effect(() => {
    const c = a.click;
    for (const [k, n] of Object.entries(c?.zaehler ?? {}) as [Knopf, number][]) {
      if (n > (gesehen[k] ?? 0) && !c!.auswahl && !z.anleitung) {
        const was = funktion(c, k)!, oeffne = OEFFNET[was];
        // Schalten geschieht dauernd und zeigt sich am Gang, dafür bleibt die Leiste ruhig.
        if (!(f.schaltung && (was === 'schwerer' || was === 'leichter'))) untrack(wecke);
        if (oeffne) { z.geraeteOffen = false; oeffne(); }
      }
      gesehen[k] = n;
    }
  });
  const waehlt = $derived(!!a.click && (endet || menue));
  $effect(() => { const an = waehlt; untrack(() => void tu('click_auswahl', { an })); });

  $effect(() => { if (menue) wurzel.querySelector<HTMLButtonElement>('[role=menuitemradio][aria-checked=true]')?.focus(); });

  function taste(e: KeyboardEvent) {
    if (!['h', 'r', 'PageUp', 'PageDown'].includes(e.key)) wecke();
    if (e.metaKey || e.ctrlKey || e.altKey || endet || z.geraeteOffen || e.target instanceof HTMLSelectElement) return;
    if (e.key === 'Escape' && menue) { menue = false; return; }
    const auf_knopf = e.target instanceof HTMLButtonElement;
    const tun: Record<string, () => void> = {
      ArrowRight: ueberspringe, ArrowLeft: zurueck, '+': () => stelle(1), '=': () => stelle(1), ArrowUp: () => stelle(1), '-': () => stelle(-1), ArrowDown: () => stelle(-1),
      h: () => schalte(1), PageUp: () => schalte(1), r: () => schalte(-1), PageDown: () => schalte(-1),
      m: () => (menue = !menue), w: () => (mehr = !mehr), Escape: () => (endet = true),
    };
    // Auf einem angewählten Knopf löst die Leertaste diesen Knopf aus.
    if (e.key === ' ' && !auf_knopf) tun[' '] = pause;
    if (menue && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
      const alle = [...wurzel.querySelectorAll<HTMLButtonElement>('[role=menuitemradio]')], i = alle.indexOf(document.activeElement as HTMLButtonElement);
      alle[(i + (e.key === 'ArrowDown' ? 1 : -1) + alle.length) % alle.length]?.focus();
      return e.preventDefault();
    }
    const los = tun[e.key.length === 1 ? e.key.toLowerCase() : e.key];
    if (los && !(e.repeat && (e.key === ' ' || e.key === 'ArrowRight' || e.key === 'ArrowLeft'))) { e.preventDefault(); los(); }
  }
</script>

<svelte:window onkeydown={taste} onpointermove={bewegt} onpointerdown={wecke} onfocusin={wecke} onclick={(e) => menue && !(e.target as HTMLElement).closest('.wahl') && (menue = false)} />

<div class="zeile zwischen kopf">
  <span aria-live="polite">{f.pausiert ? GRUND[f.pausiert] : f.titel}</span>
  {#if f.danach}
    <span class="danach"><small>{t('danach')}</small> {t(ARTEN[f.danach.art])} {uhr(f.danach.dauer_s)}{#if f.danach.watt != null}<small class="vorgabe">{f.danach.watt} W</small>{:else if f.danach.steigung != null}<small class="vorgabe">{pz(prozent(f.danach.steigung))}</small>{/if}</span>
  {:else if f.workout}<span class="danach"><small>{t('letzter Abschnitt')}</small></span>
  {:else}<span>{f.runde.nr > 1 ? uhr(f.runde.dauer_s) : ''}</span>{/if}
</div>

{#if a.musik?.sichtbar}<div class="ecke"><Musik m={a.musik} /></div>{/if}

<div class={['mitte', { ruht: f.pausiert, mitmusik: a.musik?.sichtbar }]}>
  {#if f.schaltung}
    <button class="platte gang leichter" disabled={f.schaltung.gang <= 1} aria-label={t('Leichterer Gang')} aria-keyshortcuts="R" onclick={() => schalte(-1)}>−<small>{t('leichter')}</small><Taste f="leichter" /></button>
    <button class="platte gang schwerer" disabled={f.schaltung.gang >= f.schaltung.gaenge} aria-label={t('Schwererer Gang')} aria-keyshortcuts="H" onclick={() => schalte(1)}>+<small>{t('schwerer')}</small><Taste f="schwerer" /></button>
  {/if}
  <div class="gross {f.abweichung ?? ''}">{ganz(a.werte.leistung)}<span>W</span></div>
  <p class="zeile zielzeile">
    {#if f.ziel_w != null}{t('Ziel {watt} W', { watt: f.ziel_w })}{:else if f.ziel_steigung != null}{t('Steigung')} {pz(prozent(f.ziel_steigung))}{:else if f.stellwert && f.stellwert.was !== 'intensitaet' && f.stellwert.was !== 'gang'}{t(STELLNAME[f.stellwert.was])} {stellwert(f.stellwert)}{:else}{t('Ohne Zielleistung')}{/if}
    {#if f.abweichung === 'im_ziel'}<Symbol name="haken" class="haken" /> {t('im Ziel')}
    {:else if f.abweichung === 'zu_niedrig'}<span class="zeile tief"><Symbol name="hoch" /> {t('{watt} W mehr', { watt: fehlt })}</span>
    {:else if f.abweichung === 'zu_hoch'}<span class="zeile hoch"><Symbol name="tief" /> {t('{watt} W weniger', { watt: fehlt })}</span>{/if}
    {#if f.schaltung && mitte !== 'gang'}<span class="leise" aria-live="polite">{t('Gang {nr}', { nr: f.schaltung.gang })}</span>{/if}
    {#if f.ziel_tf}<span class="leise">{f.ziel_tf} rpm</span>{/if}
  </p>
  <div class="hinweise" role="status">
    {#each f.hinweise as h (h)}<p><Symbol name="warnung" />{h}</p>{/each}
    {#if a.meldung}<p><Symbol name="warnung" />{a.meldung}</p>{/if}
    {#if a.geraete.some((g) => g.auswahl_noetig && g.gewollt)}<button class="link" onclick={() => (z.geraeteOffen = true)}>{t('Geräte öffnen')}</button>{/if}
    {#if f.text}<p class="text">{f.text}</p>{/if}
  </div>
</div>

<div>
  <div class="werte">
    <div class="gruppe">
      <div class="wert"><b>{ganz(a.werte.trittfrequenz)}<small>rpm</small></b><span>{t('Trittfrequenz')}</span></div>
      <div class="wert"><b>{ganz(a.werte.puls)}<small>bpm</small></b><span>{t('Puls')}</span></div>
    </div>
    <div class="wert haupt-wert">
      {#if mitte === 'rest'}<b>{uhr(f.rest_s!)}</b><span>{t('noch im Abschnitt')}</span>
      {:else if mitte === 'gang'}<b aria-live="polite">{f.schaltung!.gang}</b><span>{t('Gang')}</span>
      {:else}<b>{uhr(f.zeit_s)}</b><span>{t('Fahrzeit')}</span>{/if}
    </div>
    <div class="gruppe">
      {#if mitte !== 'zeit'}<div class="wert zeit"><b>{uhr(f.zeit_s)}</b><span>{t('Fahrzeit')}</span></div>{/if}
      {#each extras as [g, titel]}<div class="wert"><b>{grad(a.werte[g])}<small>°C</small></b><span>{titel}</span></div>{/each}
    </div>
  </div>
  <div class="mehrzeile">
    <button class="link leise weicht" aria-expanded={mehr} aria-keyshortcuts="W" onclick={() => (mehr = !mehr)}>{mehr ? t('Weniger Werte') : t('Mehr Werte')}<Taste innen f="werte" /></button>
    {#if mehr}
      <dl>
        <div><dt>{t('Ø Leistung')}</dt><dd>{ganz(f.gesamt.leistung)} W</dd></div>
        <div><dt>{t(f.workout ? 'Ø Abschnitt' : 'Ø Runde')}</dt><dd>{ganz(f.runde.leistung)} W</dd></div>
        <div><dt>{t('Zone')}</dt><dd>{f.zone ?? '–'}</dd></div>
        <div><dt>W/kg</dt><dd>{f.watt_pro_kg == null ? '–' : komma(f.watt_pro_kg)}</dd></div>
        <div><dt>{t('Arbeit')}</dt><dd>{Math.round(f.gesamt.arbeit_kj)} kJ</dd></div>
        <div><dt>{t('Tempo')}</dt><dd>{tempo(a.werte.tempo, imperial)}</dd></div>
        <div><dt>{t('Strecke')}</dt><dd>{strecke(f.gesamt.distanz_m, imperial)}</dd></div>
      </dl>
    {/if}
  </div>
</div>

<div class="plan">{#if f.workout}
  <Profil bloecke={f.workout.bloecke} hoehe={HOEHE} position={f.position_s} spur={f.spur} ftp={f.ftp} label={t('Workout-Profil, {jetzt} von {ganz} Minuten', { jetzt: minuten(f.position_s ?? 0), ganz: minuten(f.workout.dauer_s) })} />
{:else if f.verlauf}
  <Leistungsverlauf {...f.verlauf} ftp={f.ftp} hoehe={HOEHE} label={t('Leistung bisher')} />
{/if}</div>

<div class={['steuer', { ruhig }]} bind:this={wurzel}>
  <div class="zeile weicht">
    {#if leiste}
      <button class="platte stufe" aria-label={t('{name} senken', { name: t(STELLNAME[leiste.was]) })} aria-keyshortcuts="-" onclick={() => stelle(-1)}>−{#if !f.schaltung}<Taste f="leichter" />{/if}</button>
      <span class="stand" aria-label="{t(STELLNAME[leiste.was])} {stellwert(leiste)}">{stellwert(leiste)}</span>
      <button class="platte stufe" aria-label={t('{name} erhöhen', { name: t(STELLNAME[leiste.was]) })} aria-keyshortcuts="+" onclick={() => stelle(1)}>+{#if !f.schaltung}<Taste f="schwerer" />{/if}</button>
    {/if}
    <div class="wahl">
      <button class="platte" aria-haspopup="menu" aria-expanded={menue} aria-keyshortcuts="M" onclick={() => (menue = !menue)}><span class="nurvorlesen">{t('Betriebsart')}</span>{t(MODI[f.modus][0])} <Symbol name="runter" /><Taste f="modus" /></button>
      {#if menue}
        <div class="menue" role="menu" aria-label={t('Betriebsart')}>
          {#each f.modi as m}
            <button role="menuitemradio" aria-checked={m === f.modus} onclick={() => setze(m)}><Symbol name={m === f.modus ? 'haken' : 'leer'} class={m === f.modus ? 'haken' : 'unsichtbar'} /><span>{t(MODI[m][0])}<small>{t(MODI[m][1])}</small></span></button>
          {/each}
        </div>
      {/if}
    </div>
  </div>
  <button class="haupt pause" aria-keyshortcuts="Space" onclick={pause}><Symbol name={f.pausiert ? 'start' : 'pause'} voll={!!f.pausiert} dick={!f.pausiert} />{f.pausiert ? t('Weiter#Fahrt') : t('Pause')}<Taste f="pause" /></button>
  <div class="zeile weicht rechts">
    <button class="platte" aria-label={f.workout ? t('Überspringen') : t('Neue Runde')} aria-keyshortcuts="ArrowRight" onclick={ueberspringe}><Symbol name={f.workout ? 'weiter' : 'runde'} /><span class="lang">{f.workout ? t('Überspringen') : t('Runde')}</span><Taste f="ueberspringen" /></button>
    {#if f.zurueck}<button class="platte" data-zurueck aria-label={t('Zurück vor das Überspringen')} aria-keyshortcuts="ArrowLeft" onclick={zurueck}><span class="spiegel"><Symbol name="weiter" /></span><span class="lang">{t('Zurück')}</span><Taste f="zurueck" /></button>{/if}
    <button class={f.geschafft ? 'platte' : 'leise'} aria-keyshortcuts="Escape" onclick={() => (endet = true)}>{t('Beenden')}<Taste f="beenden" /></button>
  </div>
</div>

{#if endet}
  <Dialog titel={t('Fahrt beenden?')} zu={() => (endet = false)}>
    <p>{t('Die Aufzeichnung wird gespeichert und der Widerstand zurückgenommen.')}</p>
    <div class="zeile" style="margin-top:28px"><button class="haupt" onclick={() => { endet = false; void tu('beenden'); }}>{t('Beenden')}</button><button class="platte" onclick={() => (endet = false)}>{t('Weiterfahren')}</button></div>
  </Dialog>
{/if}

<style>
  button { min-height: 60px; font-size: 20px; }
  .steuer button { position: relative; }
  .spiegel { display: grid; transform: scaleX(-1); }
  .danach { text-align: right; }
  .danach small { font-size: .62em; font-weight: 600; letter-spacing: 0; color: var(--tinte2); }
  .danach .vorgabe { margin-left: .5em; }
  .kopf { align-items: baseline; font-size: 40px; font-weight: 600; font-stretch: 106%; letter-spacing: -0.02em; line-height: 1.1; }
  .plan { display: contents; }
  .mitte { text-align: center; position: relative; }
  .gang { position: absolute; top: clamp(20px, 6vh, 60px); width: 120px; height: 120px; padding: 0; font-size: 52px; border-radius: 14px; flex-direction: column; gap: 6px; line-height: 1; }
  .gang small { font-size: 17px; font-weight: 600; }
  .ecke { position: absolute; top: calc(88px + var(--r-oben)); right: calc(var(--rand) + var(--r-rechts)); z-index: 1; }
  .mitmusik .gang { top: 172px; }
  .leichter { left: 0; }
  .schwerer { right: 0; }
  .ruht .gross { opacity: 0.5; }
  .gross { font-size: clamp(160px, 26.8vh, 300px); font-weight: 650; font-stretch: 112%; line-height: 0.82; letter-spacing: -0.045em; }
  .gross span { font-size: 44px; font-weight: 500; color: var(--tinte2); letter-spacing: 0; margin-left: 14px; }
  .hoch, .tief { gap: 6px; }
  .zielzeile { justify-content: center; font-size: 27px; font-weight: 600; margin-top: 30px; }
  .hinweise { min-height: 30px; margin-top: 8px; font-size: 20px; }
  .hinweise p { display: flex; justify-content: center; align-items: center; gap: 10px; line-height: 1.5; }
  .hinweise .text { font-weight: 600; font-size: 24px; }
  /* Die Mitte steht immer genau unter der Leistung, egal wie viele Werte es links und rechts gibt. */
  .werte { display: grid; grid-template-columns: 1fr auto 1fr; align-items: end; gap: 24px; }
  .gruppe { display: flex; justify-content: space-evenly; gap: 16px; }
  .wert { text-align: center; }
  .wert b { font-size: clamp(34px, 5vw, 66px); white-space: nowrap; }
  .haupt-wert { min-width: 270px; }
  .haupt-wert b { font-size: clamp(76px, 12.4vh, 118px); line-height: .9; }
  .wert small { font-size: 26px; font-weight: 500; letter-spacing: 0; margin-left: 7px; }
  .wert span { font-size: 20px; font-weight: 600; color: var(--tinte); display: block; margin-top: 8px; }
  .mehrzeile { text-align: center; margin-top: 2px; }
  .link { min-height: 44px; font-size: 17px; }
  .hinweise .link { text-decoration: underline; text-underline-offset: 5px; }
  dl { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px 36px; font-size: 20px; }
  dt { color: var(--tinte2); font-size: 16px; }
  dd { font-weight: 600; }
  /* Bleibt am unteren Rand, auch wenn der Rest nicht ins Fenster passt: Pause muss immer erreichbar sein. */
  .steuer { display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 10px; width: 100%; position: sticky; bottom: calc(12px + var(--r-unten)); z-index: 1; }
  .steuer > .zeile { gap: 10px; }
  .rechts > :last-child { margin-left: auto; }
  /* Unsichtbar, aber für Tastatur und Vorleser noch da. */
  .weicht, .weicht > * { transition: opacity .25s, background-color .15s; }
  :global(.seite:has(> .ruhig)) { cursor: none; }
  :global(.seite:has(> .ruhig) .weicht), :global(.seite:has(> .ruhig) .weicht > *) { opacity: 0; pointer-events: none; transition-duration: .9s; }
  @media (prefers-reduced-motion: reduce) { .weicht, .weicht > * { transition: none; } }
  .stufe { width: 60px; padding: 0; font-size: 28px; }
  .stand { font-size: 20px; font-weight: 600; min-width: 86px; text-align: center; }
  .pause { padding: 0 40px; }
  .wahl { position: relative; }
  .menue { position: absolute; bottom: calc(100% + 12px); left: 0; padding: 8px; min-width: 330px; background: var(--voll); border: 1px solid var(--linie); border-radius: 14px; z-index: 2; }
  .menue button { width: 100%; justify-content: flex-start; text-align: left; padding: 6px 16px; }
  .menue button:hover { background: var(--druck); }
  .menue small { display: block; font-size: 16px; font-weight: 500; color: var(--tinte2); }
  .menue :global(.unsichtbar) { visibility: hidden; }
  /* Die Fahrt füllt immer genau das Fenster. In kleinen schrumpfen Zahl und Plan, nicht die Bedienung. */
  :global(.seite:has(> .steuer)) { height: 100dvh; min-height: 0; gap: 0; }
  @media (max-width: 1080px), (max-height: 680px) {
    :global(.seite:has(> .steuer)) { --rand-oben: 16px; --rand-unten: 16px; }
    .gross { font-size: clamp(84px, 24dvh, 300px); }
    .zielzeile { margin-top: clamp(12px, 3dvh, 30px); }
    .hinweise { margin-top: 0; }
  }
  /* Der Player steht hier als Zeile im Fluss, siehe Musik.svelte. */
  @media (max-width: 1080px), (max-height: 760px) {
    .ecke { position: static; width: 100%; }
    .mitmusik { padding-top: 6px; }
    .mitmusik .gang { top: clamp(0px, 3dvh, 40px); }
    .mitmusik .gross { font-size: clamp(84px, 20dvh, 300px); }
  }
  @media (max-width: 1080px) {
    .wert small { font-size: 18px; margin-left: 4px; }
    .wert span { font-size: clamp(16px, 2.2vw, 20px); white-space: nowrap; }
    .werte { gap: 12px; }
    .haupt-wert { min-width: 0; }
    .haupt-wert b { font-size: clamp(56px, 9vw, 104px); }
    .kopf { font-size: clamp(24px, 5vw, 40px); }
    .steuer, .steuer .zeile { flex-wrap: nowrap; gap: 6px; }
    .steuer button { padding: 0 14px; }
  }
  @media (max-width: 1240px) { .lang { display: none; } .steuer button { font-size: 18px; } }
  @media (max-width: 620px) {
    .gross, .mitmusik .gross { font-size: min(34vw, 18dvh); }
    .gang { position: static; width: 44%; height: 72px; margin: 0 2% 20px; font-size: 36px; }
    .steuer { display: flex; flex-wrap: wrap; justify-content: center; }
    .steuer .zeile { display: contents; }
    .rechts > :last-child { margin-left: 0; }
    .gang { flex-direction: row; }
    .danach .vorgabe { display: none; }
    /* Oben die zwei Zeiten, darunter der Rest. */
    .werte { grid-template-columns: repeat(6, 1fr); }
    .wert { grid-column: span 2; }
    .zeit { grid-column: span 3; order: -1; }
    .haupt-wert:not(:has(~ .gruppe .zeit)) { grid-column: 1 / -1; }
    .mitmusik { padding-top: 14px; }
    .gruppe { display: contents; }
    .haupt-wert { grid-column: span 3; order: -2; }
    .menue { min-width: 0; width: min(300px, calc(100vw - 90px)); }
    .menue small { white-space: normal; }
  }
  @media (max-width: 380px) {
    .kopf { font-size: clamp(18px, 5.6vw, 21px); flex-wrap: nowrap; gap: 10px; }
    .danach small:first-child { display: block; }
    .haupt-wert b { font-size: 50px; }
    .wert span { font-size: 15px; white-space: normal; }
    .steuer button { padding: 0 10px; font-size: 16px; min-height: 52px; }
    .steuer .stufe { width: 48px; }
    .steuer .stand { min-width: 64px; }
    .steuer .pause { padding: 0 18px; }
  }
  /* Handy quer: Zahlen und Bedienung zuerst, der Plan nur als schmales Band. */
  @media (max-height: 500px) and (min-width: 640px) {
    :global(.seite:has(> .steuer)) { --rand-oben: 12px; --rand-unten: 12px; }
    .plan :global(:is(.profil, .verlauf)) { height: clamp(28px, 11dvh, 48px) !important; }
    /* Braucht ein Hinweis oder der Player Platz, weicht das Band. */
    :global(.seite:has(> .steuer):is(:has(.hinweise > *), :has(> .ecke)) .plan), .mehrzeile, .hinweise:not(:has(> *)) { display: none; }
    .kopf { font-size: 24px; }
    .gross, .mitmusik .gross { font-size: 29dvh; }
    .mitmusik .gross { font-size: 23dvh; }
    .gross span { font-size: 32px; margin-left: 8px; }
    .zielzeile { font-size: 20px; margin-top: 8px; }
    .hinweise { min-height: 0; font-size: 17px; }
    .hinweise .text { font-size: 19px; }
    .wert b { font-size: 34px; }
    .wert.haupt-wert b { font-size: 58px; }
    .wert span { font-size: 16px; margin-top: 3px; }
    .steuer button { min-height: 50px; font-size: 17px; }
    .steuer .stufe { width: 48px; padding: 0; font-size: 26px; }
    .steuer .stand { min-width: 60px; font-size: 18px; }
    .steuer .pause { padding: 0 24px; font-size: 19px; }
    .gang { width: 104px; height: 88px; top: 0; font-size: 38px; }
    .menue { max-height: calc(100dvh - 100px); overflow: auto; }
    .menue button { min-height: 48px; }
  }
  @media (max-height: 500px) and (min-width: 640px) and (max-width: 720px) { .steuer .stufe { width: 44px; } .steuer .stand { min-width: 54px; } .steuer button { padding: 0 10px; } .steuer .pause { padding: 0 16px; } }
</style>
