<script lang="ts">
  import { untrack } from 'svelte';
  import type { Knopf } from '../typen';
  import { zone } from '../zonen';
  import { pz, t } from '../sprache.svelte';
  import { tu, z } from '../zustand.svelte';
  import { funktion, LINKS, RECHTS, tasten, TUT, ZEICHEN } from './click';
  import Clickteil from './Clickteil.svelte';
  import Dialog from './Dialog.svelte';
  import Symbol from './Symbol.svelte';
  import Taste from './Taste.svelte';

  const GAENGE = 21, MITTE = 11, PLAN = [0.6, 1, 0.6, 1, 0.6, 1, 0.55];
  const a = $derived(z.a!), c = $derived(a.click);
  // Fällt der Click mittendrin aus, bleibt das Bild stehen.
  let zweiteilig = $state(z.a?.click?.zweiteilig ?? z.a?.geraete.some((g) => g.click && g.dienste.includes(0xfc82)) ?? false);
  $effect(() => { if (c) zweiteilig = c.zweiteilig; });
  const gesperrt = $derived(!!c?.teile.some((t) => t.gesperrt)), leichterTaste = $derived(c?.belegung.leichter ?? 'minus');
  const fehlt = $derived(zweiteilig && c && c.teile.length === 1 ? (c.teile[0].seite === 'links' ? t('Der rechte Teil ist noch nicht verbunden. Drück dort eine Taste und verbinde ihn unter „Geräte“.')
    : c.teile[0].seite === 'rechts' ? t('Der linke Teil ist noch nicht verbunden. Drück dort eine Taste und verbinde ihn unter „Geräte“.')
    : t('Der zweite Teil ist noch nicht verbunden. Drück dort eine Taste und verbinde ihn unter „Geräte“.')) : null);

  const titel = $derived([t('Kette einmal gerade stellen'), t('Am Lenker schalten'), ...(zweiteilig ? [t('Das tun die Tasten')] : []), t('So wirkt es im Training')]);
  let seite = $state(0);
  const letzte = $derived(seite === titel.length - 1), was = $derived(!zweiteilig && seite === 2 ? 3 : seite);

  // Übungsgang und Übungsintensität; die Zähler des Kerns zeigen auch sehr kurze Drücke.
  let gang = $state(MITTE), prozent = $state(100), schwerer = $state(false), leichter = $state(false), blitz = $state.raw(new Set<Knopf>()), probiert = $state.raw(new Set<Knopf>());
  let gesehen: Partial<Record<Knopf, number>> = { ...z.a?.click?.zaehler };
  const an = $derived(new Set<Knopf>([...(c?.gedrueckt ?? []), ...blitz]));
  $effect(() => {
    const neu = Object.entries(c?.zaehler ?? {}) as [Knopf, number][];
    untrack(() => { for (const [k, n] of neu) if (n > (gesehen[k] ?? 0)) { gesehen[k] = n; druck(k); } });
  });
  function druck(k: Knopf) {
    blitz = new Set([...blitz, k]);
    // Beim Ausprobieren aller Tasten blättert erst das zweite A weiter.
    if (blaettert && k === 'a' && !a.fahrt) return letzte ? zu() : geh(seite + 1);
    setTimeout(() => (blitz = new Set([...blitz].filter((x) => x !== k))), 350);
    probiert = new Set([...probiert, k]);
    const tut = funktion(c, k), um = tut === 'schwerer' ? 1 : tut === 'leichter' ? -1 : 0;
    if (um) {
      gang = Math.min(GAENGE, Math.max(1, gang + um));
      prozent = Math.min(150, Math.max(50, prozent + um * 5));
      if (was === 1) { if (um > 0) schwerer = true; else leichter = true; }
    }
  }
  const tippe = $derived(a.demo && c ? (k: Knopf) => void tu('demo_click', { knopf: k }) : undefined);
  const ruft = $derived<Knopf[]>(was !== 1 ? [] : !schwerer ? ['plus'] : !leichter ? [leichterTaste] : []);
  const blaettert = $derived(tasten(c).has('a') && (was !== 2 || probiert.has('a')));
  const zu = () => (z.anleitung = false);
  let inhalt: HTMLDivElement;
  function geh(n: number) { seite = n; inhalt.closest('dialog')?.scrollTo(0, 0); }
</script>

<div class="huelle">
<Dialog titel={titel[seite]} {zu}>
  <div class="inhalt" bind:this={inhalt}>
    {#if was === 0}
      <p>{t('Der Zwift Cog hat nur ein Ritzel. Ab jetzt ändert der Trainer den Widerstand, die Schaltung am Rad bleibt stehen.')}</p>
      <div class="paar">
        {#each [false, true] as gerade}
          <figure>
            <svg viewBox="0 0 400 190" role="img" aria-label={gerade ? t('Kette von oben: läuft gerade vom Kettenblatt zum Cog') : t('Kette von oben: läuft schräg')}>
              <g class="rad"><rect x="78" y="36" width="8" height="118" rx="4" /><rect x="44" y="70" width="76" height="10" rx="5" /></g>
              <text x="82" y="26">Cog</text>
              <g class="blaetter"><rect x="258" y="46" width="120" height="9" rx="4.5" /><rect x="274" y="70" width="90" height="10" rx="5" /></g>
              <text x="318" y="32">{t('Kettenblätter')}</text>
              <path class="kette" d={gerade ? 'M82 75 L318 75' : 'M82 75 L142 128 L318 51'} />
              <rect class="werk" x="126" y={gerade ? 63 : 116} width="32" height="24" rx="7" />
              <text x="142" y={gerade ? 112 : 164}>{t('Schaltwerk')}</text>
            </svg>
            <figcaption><Symbol name={gerade ? 'haken' : 'zu'} />{gerade ? t('Gerade: läuft leise') : t('Schräg: rattert und verschleißt')}</figcaption>
          </figure>
        {/each}
      </div>
      <ol>
        <li>{t('Schalte vorn auf das kleine Kettenblatt, falls du zwei hast.')}</li>
        <li>{t('Schalte hinten, bis das Schaltwerk genau unter dem Cog steht.')}</li>
        <li>{t('Kurbel langsam und hör hin. Rattert es, einen Gang weiter probieren.')}</li>
        <li>{t('Fass die Schaltung am Rad danach nicht mehr an.')}</li>
      </ol>
    {:else if was === 1}
      <p aria-live="polite">{#if !c}{t('Drück eine Taste am Click, damit er aufwacht.')}{:else if schwerer && leichter}{t('Das war’s schon. Drück ruhig noch ein paar Mal.')}{:else if !schwerer}{@html t('Drück jetzt <b>+</b> am Lenker.')}{:else}{@html t('Und jetzt <b>{taste}</b>.', { taste: ZEICHEN[leichterTaste] })}{/if}{#if tippe}{' '}{t('In der Demo tippst du auf die Tasten im Bild.')}{/if}</p>
      <svg class="lenker" viewBox="0 0 860 300" role={tippe ? undefined : 'img'} aria-label={zweiteilig ? t('Lenker von vorn: Minus sitzt links, Plus rechts') : t('Lenker von vorn mit dem Click neben dem Vorbau')}>
        <path class="rohr" d="M120 276 C70 262 74 190 118 160 C150 138 176 128 220 128 H640 C684 128 710 138 742 160 C786 190 790 262 740 276" />
        <rect class="vorbau" x="396" y="104" width="68" height="48" rx="14" />
        {#if zweiteilig}
          <g transform="translate(212 24)"><Clickteil teil="links" {an} {ruft} {tippe} /></g>
          <g transform="translate(488 24)"><Clickteil teil="rechts" {an} {ruft} {tippe} /></g>
          <text x="180" y="60" text-anchor="end">{t('Leichter')}</text><text x="680" y="60">{t('Schwerer')}</text>
        {:else}
          <g transform="translate(500 24)"><Clickteil teil="beide" {an} {ruft} {tippe} /></g>
          <text x="680" y="92">{t('Schwerer')}</text><text x="680" y="230">{t('Leichter')}</text>
        {/if}
      </svg>
      <div class="gaenge">
        <strong>{t('Gang {nr}', { nr: gang })}</strong>
        <div class="stufen" aria-hidden="true">{#each { length: GAENGE } as _, i}<i class={{ aktiv: i + 1 === gang, mitte: i + 1 === MITTE }} style:height="{22 + i * 3.9}%"></i>{/each}</div>
        <span>{t('von {zahl}', { zahl: GAENGE })}</span>
      </div>
      <ul class="erledigt">
        <li class={{ ok: schwerer }}><Symbol name={schwerer ? 'haken' : 'leer'} />{t('Schwerer geschaltet')}</li>
        <li class={{ ok: leichter }}><Symbol name={leichter ? 'haken' : 'leer'} />{t('Leichter geschaltet')}</li>
      </ul>
    {:else if was === 2}
      <p>{t(c?.nur_rechts ? 'Solange nur der rechte Teil geht, übernimmt er das Wichtigste. Drück jede einmal, sie leuchtet hier auf.' : 'Beim Fahren bleibt die Belegung immer gleich, und jeder Knopf auf dem Bildschirm zeigt seine Taste. Drück jede einmal, sie leuchtet hier auf.')}</p>
      <div class="belegung">
        {#each [['links', LINKS], ['rechts', RECHTS]] as const as [teil, tasten]}
          {const aus = $derived(teil === 'links' && !!c?.nur_rechts)}
          <section class={{ aus }}>
            <svg viewBox="0 0 160 220" role={tippe ? undefined : 'img'} aria-label={teil === 'links' ? t('Linker Teil') : t('Rechter Teil')}><Clickteil {teil} {an} {tippe} /></svg>
            {#if aus}<p>{gesperrt ? t('Von Zwift gesperrt') : t('Nicht verbunden')}</p>{:else}<dl>{#each tasten as k}{const tut = $derived(funktion(c, k))}<div class={{ an: an.has(k) }}><dt>{ZEICHEN[k]}</dt><dd><span>{tut ? t(TUT[tut]) : ''}{#if tut === 'modus'}<small>{t('ERG, Steigung, Widerstand')}</small>{/if}{#if (tut === 'musik' || tut === 'titel') && !a.musik?.verbunden}<small>{t('sobald der Player verbunden ist')}</small>{/if}{#if tut === 'titel' && a.musik?.verbunden}<small>{t('zweimal schnell: voriger Titel')}</small>{/if}{#if tut === 'ueberspringen'}<small>{t('frei gefahren: neue Runde')}</small>{/if}</span>{#if probiert.has(k)}<Symbol name="haken" />{/if}</dd></div>{/each}</dl>{/if}
          </section>
        {/each}
      </div>
      <p class="klein">{@html t(c?.nur_rechts ? 'Ist ein Menü oder eine Rückfrage offen, gilt überall dasselbe: <b>+</b> wählt, <b>A</b> drückt, <b>B</b> geht zurück. So bedienst du auch die Seiten vor und nach der Fahrt.' : 'Ist ein Menü oder eine Rückfrage offen, gilt überall dasselbe: <b>+</b> und − wählt, <b>A</b> drückt, <b>B</b> geht zurück. So bedienst du auch die Seiten vor und nach der Fahrt.')}</p>
    {:else}
      <p>{t('Drück + und − und schau, was sich bewegt.')}</p>
      <div class="paar">
        <figure class="kachel">
          <h3>{t('Frei fahren und Anstiege')}</h3>
          <svg viewBox="0 0 400 150" aria-hidden="true"><path class="berg" d="M0 150 L0 126 L120 112 L300 44 L400 30 L400 150 Z" /></svg>
          <strong>{t('Gang {nr}', { nr: gang })}</strong>
          <figcaption>{t('+ macht das Treten schwerer, − leichter. Wie am Berg auf der Straße.')}</figcaption>
        </figure>
        <figure class="kachel">
          <h3>{t('Intervalle nach Watt')}</h3>
          <div class="plan" aria-hidden="true">{#each PLAN as p}<i style:height="{((p * prozent) / 165) * 100}%" style:background="var(--z{zone((p * prozent) / 100, a.profil.zonen)})"></i>{/each}</div>
          <strong>{pz(prozent)}</strong>
          <figcaption>{t('Der Trainer hält die Watt von selbst. + und − ändern das ganze Workout um {wert}.', { wert: pz(5) })}</figcaption>
        </figure>
      </div>
      <p class="klein">{t('Schläft der Click unterwegs ein, weckt ihn ein Tastendruck. Nach wenigen Sekunden ist er wieder da.')}</p>
    {/if}

    {#if fehlt && was !== 0}<p class="hinweis"><Symbol name="warnung" /><span>{fehlt} <button class="link" onclick={() => { zu(); z.geraeteOffen = true; }}>{t('Geräte öffnen')}</button></span></p>{/if}
    {#if zweiteilig && (was === 2 || (gesperrt && was === 1))}
      <p class="hinweis"><Symbol name="warnung" /><span>{gesperrt ? t('Der linke Teil ist gerade gesperrt.') : t('Links reagiert nicht?')} {t('Zwift gibt ihn immer nur für etwa einen Tag frei. Verbinde ihn kurz in der Zwift-App und schließ sie wieder. Bis dahin schaltest du rechts mit B leichter und überspringst mit Z.')}</span></p>
    {/if}
  </div>
  <div class="zeile fuss">
    <span class="leise">{t('{nr} von {zahl}', { nr: seite + 1, zahl: titel.length })}</span>
    {#if seite}<button class="platte" onclick={() => geh(seite - 1)}>{t('Zurück')}</button>{/if}
    <!-- svelte-ignore a11y_autofocus -->
    <button class="haupt" autofocus onclick={() => (letzte ? zu() : geh(seite + 1))}>{letzte ? t('Fertig') : t('Weiter')}{#if blaettert && !a.fahrt}<Taste innen knopf="a" />{/if}</button>
  </div>
</Dialog>
</div>

<style>
  .huelle { display: contents; }
  .huelle :global(dialog) { width: min(960px, calc(100vw - 32px)); }
  .inhalt { min-height: 470px; display: flex; flex-direction: column; gap: 20px; }
  .inhalt p { font-size: 20px; }
  svg { display: block; width: 100%; }
  svg text { font: 600 17px var(--schrift); fill: var(--tinte2); }
  figure { margin: 0; }
  .paar { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
  .paar figure { background: var(--platte); border-radius: 14px; padding: 18px 20px; }
  .paar text { text-anchor: middle; }
  figcaption { font-size: 18px; display: flex; gap: 10px; align-items: center; line-height: 1.4; }
  .rad rect, .blaetter rect { fill: var(--tinte2); }
  .rad rect:first-child { opacity: .3; }
  .kette { fill: none; stroke: var(--tinte); stroke-width: 5; stroke-dasharray: 9 5; stroke-linejoin: round; }
  .werk { fill: var(--voll); stroke: var(--tinte); stroke-width: 3; }
  ol { padding-left: 24px; font-size: 18px; line-height: 1.7; }
  .lenker { max-height: 300px; }
  .lenker text { font-size: 22px; fill: var(--tinte); }
  .rohr { fill: none; stroke: var(--tinte2); stroke-width: 22; stroke-linecap: round; opacity: .55; }
  .vorbau { fill: var(--tinte2); }
  .gaenge { display: flex; align-items: flex-end; gap: 20px; font-size: 18px; color: var(--tinte2); }
  strong { font-size: 34px; font-weight: 650; font-stretch: 108%; letter-spacing: -.02em; line-height: 1; color: var(--tinte); }
  .gaenge strong { min-width: 128px; }
  .stufen { flex: 1; height: 64px; display: flex; align-items: flex-end; gap: 5px; }
  .stufen i { flex: 1; background: var(--tinte2); opacity: .3; border-radius: 3px; }
  .stufen .mitte { opacity: .6; }
  .stufen .aktiv { background: var(--tinte); opacity: 1; }
  .erledigt { list-style: none; padding: 0; display: flex; gap: 32px; font-size: 18px; font-weight: 600; color: var(--tinte2); }
  .erledigt li { display: flex; gap: 10px; align-items: center; }
  .erledigt .ok { color: var(--tinte); }
  .belegung { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; }
  .belegung section { display: grid; grid-template-columns: 130px 1fr; gap: 18px; align-items: center; background: var(--platte); border-radius: 14px; padding: 18px; }
  .belegung .aus svg { opacity: .4; }
  .belegung svg { --platte: var(--blass); }
  dl { margin: 0; font-size: 17px; }
  dl div { display: grid; grid-template-columns: 34px 1fr; align-items: center; min-height: 46px; border-radius: 7px; padding: 0 8px; }
  dl .an { background: var(--tinte); color: var(--gegen); }
  dt { font-weight: 650; font-size: 19px; }
  dd small { display: block; font-size: 15px; opacity: .75; }
  dd { margin: 0; display: flex; align-items: center; justify-content: space-between; gap: 8px; line-height: 1.25; }
  .kachel { display: flex; flex-direction: column; gap: 14px; }
  .kachel h3 { font-size: 20px; font-weight: 600; }
  .kachel svg, .plan { height: 130px; }
  .berg { fill: var(--berg); }
  .plan { display: flex; align-items: flex-end; gap: 4px; }
  .plan i { flex: 1; border-radius: 3px 3px 0 0; }
  .inhalt .klein { font-size: 18px; color: var(--tinte2); }
  .hinweis { display: flex; gap: 12px; align-items: flex-start; background: var(--blass); border-radius: 10px; padding: 14px 18px; }
  .inhalt .hinweis { font-size: 17px; }
  .link { min-height: 0; padding: 0; font-size: 17px; text-decoration: underline; text-underline-offset: 4px; }
  .fuss { margin-top: 26px; justify-content: flex-end; }
  .fuss span { margin-right: auto; font-size: 18px; }
  .fuss button { min-height: 60px; }
  @media (prefers-reduced-motion: no-preference) { .plan i { transition: height .2s ease-out; } }
  @media (max-width: 760px) {
    .paar, .belegung { grid-template-columns: minmax(0, 1fr); }
    .belegung section { grid-template-columns: 84px minmax(0, 1fr); gap: 10px; padding: 14px 12px; }
    .belegung dd { hyphens: auto; }
    .lenker text { font-size: 30px; }
    .erledigt { flex-wrap: wrap; gap: 10px 24px; }
    .gaenge { gap: 12px; } .stufen { gap: 2px; }
  }
</style>
