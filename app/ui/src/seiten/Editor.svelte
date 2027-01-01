<script lang="ts">
  import { tick } from 'svelte';
  import { ARTEN, minuten, spanne, uhr } from '../format';
  import type { Block, Blockart, Entwurf, Gruppe, Workout } from '../typen';
  import { region, t } from '../sprache.svelte';
  import { MAC, melde, plattform, tu, z } from '../zustand.svelte';
  import Dialog from '../teile/Dialog.svelte';
  import Plan, { type Platz, type Vorlage } from '../teile/Plan.svelte';
  import Symbol from '../teile/Symbol.svelte';

  type Zeile = Gruppe['bloecke'][number];
  type Vorgabe = 'leistung' | 'steigung' | 'frei';
  let e = $state<Entwurf | null>(null), info = $state.raw<Workout | null>(null), fehler = $state<string | null>(null);
  let wahl = $state<number | null>(null), verlauf = $state.raw<string[]>([]);
  let original = '', fragt = $state(false), sichert = false, zaehler = 0;
  const ftp = $derived(z.a!.profil.ftp);
  // Nur Anzeige und Eingabe. Ob das Workout mit der FTP mitwächst, steht getrennt davon in `e.watt`.
  const watt = $derived(!z.prozent);

  const zeile = (b: Block): Zeile => ({ ...b, k: zaehler++ });
  void tu('workout_entwurf', { ...z.editor }).then((r) => {
    if (r.fehler) return void (z.seite = 'workouts');
    e = { ...r.antwort, gruppen: r.antwort.gruppen.map((g: Gruppe) => ({ k: zaehler++, mal: g.mal, bloecke: g.bloecke.map(zeile) })) };
    original = JSON.stringify(e);
  });

  // Der Kern prüft und rechnet bei jeder Änderung; nur die jüngste Antwort zählt.
  let lauf = 0;
  $effect(() => {
    if (!e) return;
    const nr = ++lauf;
    void plattform.rufe({ art: 'workout_pruefen', entwurf: $state.snapshot(e) }).then((r) => {
      if (nr !== lauf) return;
      fehler = r.fehler;
      if (r.antwort) info = r.antwort;
    });
  });

  async function sichere() {
    if (sichert || !e) return;
    sichert = true;
    const r = await tu('workout_speichern', { entwurf: $state.snapshot(e) });
    sichert = false;
    if (r.fehler) return;
    z.workout = r.antwort.id;
    z.seite = 'workouts';
    melde(t('„{name}“ gespeichert.', { name: r.antwort.name }));
  }
  function abbrechen() {
    if (e && JSON.stringify(e) !== original) fragt = true;
    else z.seite = 'workouts';
  }

  // ---- Rückgängig ----
  const merke = () => { verlauf = [...verlauf.slice(-99), JSON.stringify(e)]; };
  function zurueck() {
    const alt = verlauf.at(-1);
    if (!alt) return;
    verlauf = verlauf.slice(0, -1);
    e!.gruppen = (JSON.parse(alt) as Entwurf).gruppen;
  }

  // ---- Gewählter Block ----
  const ort = $derived.by(() => {
    for (const [gi, g] of (e?.gruppen ?? []).entries()) {
      const bi = g.bloecke.findIndex((b) => b.k === wahl);
      if (bi >= 0) return { gi, bi, g, b: g.bloecke[bi] };
    }
    return null;
  });
  /** 5:00, 1:05:00 oder eine Zahl in Minuten */
  function sekunden(t: string): number | null {
    const teile = t.trim().replace(',', '.').split(':');
    if (teile.length > 3 || teile.some((x) => !/^\d+(\.\d+)?$/.test(x))) return null;
    const s = teile.length === 1 ? Number(teile[0]) * 60 : teile.reduce((a, x) => a * 60 + Number(x), 0);
    return Math.round(s) || null;
  }
  function setzeDauer(b: Zeile, feld: HTMLInputElement) {
    const s = sekunden(feld.value);
    if (s && s !== b.dauer) { merke(); b.dauer = s; }
    feld.value = uhr(b.dauer);
  }
  const stufe = (s: number) => (s < 60 ? 5 : s < 300 ? 15 : s < 1200 ? 30 : 60);
  function aendereDauer(b: Zeile, r: 1 | -1) {
    const s = stufe(r < 0 ? b.dauer - 1 : b.dauer);
    merke();
    b.dauer = Math.max(5, (r < 0 ? Math.ceil(b.dauer / s) - 1 : Math.floor(b.dauer / s) + 1) * s);
  }
  const vorgabe = (b: Block): Vorgabe => (b.leistung ? 'leistung' : b.steigung ? 'steigung' : 'frei');
  /** Glatte Watt, solange in Watt geplant wird. */
  const anteil = (x: number) => (watt ? (Math.round((x * ftp) / 5) * 5) / ftp : x);
  function setzeVorgabe(b: Zeile, v: Vorgabe) {
    merke();
    b.leistung = v === 'leistung' ? [anteil(0.75), anteil(0.75)] : null;
    b.steigung = v === 'steigung' ? [4, 4] : null;
    b.art = v === 'frei' ? 'frei' : b.art === 'frei' ? 'fahren' : b.art;
  }
  const mass = $derived(watt ? ftp : 100);
  const zeige = (b: Block, i: 0 | 1) => (b.leistung ? Math.round(b.leistung[i] * mass * (watt ? 1 : 10)) / (watt ? 1 : 10) : b.steigung![i]);
  const lesbar = (b: Block, i: 0 | 1) => zeige(b, i).toLocaleString(region(), { useGrouping: false }).replace('-', '−');
  /** Eine Rampe hat zwei Werte, sonst gehören Anfang und Ende zusammen. */
  function setzeWert(b: Zeile, i: 0 | 1, x: number) {
    if (Number.isNaN(x) || x === zeige(b, i)) return;
    merke();
    const w = b.leistung ?? b.steigung!, neu = b.leistung ? Math.max(0, x) / mass : x;
    if (w[0] === w[1]) w[1 - i] = neu;
    w[i] = neu;
  }
  function aendereWert(b: Zeile, i: 0 | 1, r: number) {
    const s = b.steigung ? 0.5 : watt ? 5 : 1, x = zeige(b, i) / s;
    setzeWert(b, i, (r > 0 ? Math.floor(x + 1e-6) + r : Math.ceil(x - 1e-6) + r) * s);
  }
  function setzeRampe(b: Zeile, an: boolean) {
    merke();
    const w = b.leistung ?? b.steigung!;
    w[1] = !an ? w[0] : b.steigung ? Math.min(20, w[0] + 3) : anteil(w[0] + 0.2);
  }
  function setzeMal(g: Gruppe, mal: number) {
    mal = Math.min(500, Math.max(1, Math.round(mal) || 1));
    if (mal === g.mal) return;
    merke();
    g.mal = mal;
  }

  // ---- Aufbau ----
  const neu = (art: Blockart, dauer: number, v: number, n = v): Block => ({ dauer, art, leistung: [anteil(v), anteil(n)] });
  const VORLAGEN: Vorlage[] = [
    { name: t('Einfahren'), mal: 1, platz: 'anfang', bloecke: () => [neu('einfahren', 600, 0.45, 0.7)] },
    { name: t('Gleichmäßig'), mal: 1, bloecke: () => [neu('fahren', 600, 0.75)] },
    { name: t('Intervalle'), mal: 4, bloecke: () => [neu('intervall', 180, 1.1), neu('pause', 180, 0.5)] },
    { name: t('Rampe'), mal: 1, bloecke: () => [neu('fahren', 600, 0.6, 0.9)] },
    { name: t('Anstieg'), mal: 1, bloecke: () => [{ dauer: 300, art: 'fahren', leistung: null, steigung: [4, 4] }] },
    { name: t('Frei'), mal: 1, bloecke: () => [{ dauer: 300, art: 'frei', leistung: null }] },
    { name: t('Ausfahren'), mal: 1, platz: 'ende', bloecke: () => [neu('ausfahren', 300, 0.55, 0.4)] },
  ];
  function fuege(v: Vorlage, wohin?: Platz) {
    merke();
    const bloecke = v.bloecke().map(zeile), alle = e!.gruppen;
    if (wohin?.bi !== undefined) alle[wohin.gi].bloecke.splice(wohin.bi, 0, ...bloecke);
    else {
      // Ohne Ziel hinter den gewählten Block, aber vor das Ausfahren am Ende
      const ende = alle.at(-1)?.bloecke.at(-1)?.art === 'ausfahren' ? alle.length - 1 : alle.length;
      const gi = wohin?.gi ?? (v.platz === 'anfang' ? 0 : v.platz === 'ende' ? alle.length : Math.min(ende, ort ? ort.gi + 1 : ende));
      alle.splice(gi, 0, { k: zaehler++, mal: v.mal, bloecke });
    }
    void fokus(bloecke[0].k);
  }
  function versetze(gi: number, wohin: Platz) {
    const alle = e!.gruppen, g = alle[gi];
    if (wohin.bi === undefined && (wohin.gi === gi || wohin.gi === gi + 1)) return;
    merke();
    if (wohin.bi !== undefined) alle[wohin.gi].bloecke.splice(wohin.bi, 0, ...g.bloecke);
    alle.splice(gi, 1);
    if (wohin.bi === undefined) alle.splice(wohin.gi > gi ? wohin.gi - 1 : wohin.gi, 0, g);
    void fokus(g.bloecke[0].k);
  }
  async function fokus(k: number | undefined) {
    wahl = k ?? null;
    await tick();
    const b = document.querySelector<HTMLElement>(`[data-k="${k}"]`);
    b?.focus();
    b?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
  /** Innerhalb der Gruppe rücken; am Rand verlässt der Block die Gruppe. Ein einzelner tauscht mit der Nachbargruppe. */
  function verschiebe(gi: number, bi: number, r: 1 | -1) {
    const alle = e!.gruppen, g = alle[gi], b = g.bloecke[bi];
    if (g.bloecke.length === 1 && !alle[gi + r]) return;
    merke();
    if (g.bloecke.length === 1) {
      alle.splice(gi, 1);
      alle.splice(gi + r, 0, g);
    } else {
      g.bloecke.splice(bi, 1);
      if (bi + r >= 0 && bi + r <= g.bloecke.length) g.bloecke.splice(bi + r, 0, b);
      else alle.splice(r < 0 ? gi : gi + 1, 0, { k: zaehler++, mal: 1, bloecke: [b] });
    }
    void fokus(b.k);
  }
  function nachbar(r: 1 | -1) {
    const alle = e!.gruppen.flatMap((g) => g.bloecke);
    return alle[alle.findIndex((b) => b.k === wahl) + r];
  }
  function loesche(gi: number, bi: number) {
    const danach = nachbar(1) ?? nachbar(-1);
    merke();
    e!.gruppen[gi].bloecke.splice(bi, 1);
    if (!e!.gruppen[gi].bloecke.length) e!.gruppen.splice(gi, 1);
    void fokus(danach?.k);
  }
  function verdopple(gi: number, bi: number) {
    const g = e!.gruppen[gi], kopie = zeile($state.snapshot(g.bloecke[bi]) as Block);
    merke();
    if (g.mal === 1 && g.bloecke.length === 1) e!.gruppen.splice(gi + 1, 0, { k: zaehler++, mal: 1, bloecke: [kopie] });
    else g.bloecke.splice(bi + 1, 0, kopie);
    void fokus(kopie.k);
  }
  function amBlock(t: KeyboardEvent, gi: number, bi: number) {
    if (t.metaKey || t.ctrlKey) return;
    const b = e!.gruppen[gi].bloecke[bi], r = t.key === 'ArrowLeft' || t.key === 'ArrowDown' ? -1 : 1;
    if (t.key === 'ArrowLeft' || t.key === 'ArrowRight') {
      if (t.altKey) verschiebe(gi, bi, r);
      else if (t.shiftKey) aendereDauer(b, r);
      else if (nachbar(r)) void fokus(nachbar(r).k);
    } else if (t.key === 'ArrowUp' || t.key === 'ArrowDown') {
      if (vorgabe(b) === 'frei') return;
      const rampe = (b.leistung ?? b.steigung!)[0] !== (b.leistung ?? b.steigung!)[1];
      aendereWert(b, 0, r);
      if (rampe) { aendereWert(b, 1, r); verlauf = verlauf.slice(0, -1); }
    } else if (t.key === 'Delete' || t.key === 'Backspace') loesche(gi, bi);
    else if (t.key.toLowerCase() === 'd') verdopple(gi, bi);
    else return;
    t.preventDefault();
  }
  function taste(t: KeyboardEvent) {
    if (document.querySelector('dialog[open]')) return;
    if (t.key === 'Escape') { t.preventDefault(); abbrechen(); }
    if (!(t.metaKey || t.ctrlKey)) return;
    if (t.key.toLowerCase() === 's') {
      t.preventDefault();
      (document.activeElement as HTMLElement | null)?.blur(); // Laufende Eingabe übernehmen
      void sichere();
    }
    // In Textfeldern macht das System die Eingabe rückgängig.
    if (t.key.toLowerCase() === 'z' && !t.shiftKey && !(document.activeElement as HTMLElement | null)?.matches('input, textarea')) { t.preventDefault(); zurueck(); }
  }
</script>

<svelte:window onkeydown={taste} />

{#snippet regler(name: string, feld: string, wert: string | number, einheit: string, setze: (x: HTMLInputElement) => void, dreh: (r: 1 | -1) => void, text = false)}
  <div class="regler"><label for="r-{feld}">{name}</label>
    <span class="dreher">
      <button aria-label={t('{name} verringern', { name })} onclick={() => dreh(-1)}><Symbol name="minus" /></button>
      <input id="r-{feld}" data-feld={feld} inputmode={text ? undefined : 'decimal'} value={wert}
        onchange={(x) => setze(x.currentTarget)} onkeydown={(t) => { if (t.key === 'Enter') t.currentTarget.blur(); if (!text && (t.key === 'ArrowUp' || t.key === 'ArrowDown')) { t.preventDefault(); setze(t.currentTarget); dreh(t.key === 'ArrowUp' ? 1 : -1); } }} />
      {#if einheit}<small>{einheit}</small>{/if}
      <button aria-label={t('{name} erhöhen', { name })} onclick={() => dreh(1)}><Symbol name="plus" /></button>
    </span>
  </div>
{/snippet}

{#if e}
  <header>
    <input class="name" aria-label={t('Name des Workouts')} maxlength="120" placeholder={t('Name des Workouts')} bind:value={e.name} />
    <div class="zeile"><button class="rund" aria-label={t('Rückgängig')} title={t('Rückgängig ({taste})', { taste: MAC ? '⌘ Z' : `${t('Strg')} Z` })} disabled={!verlauf.length} onclick={zurueck}><Symbol name="rueckgaengig" /></button><button class="leise" aria-keyshortcuts="Escape" onclick={abbrechen}>{t('Abbrechen')}</button><button class="haupt" disabled={!!fehler} aria-keyshortcuts="Meta+S Control+S" onclick={sichere}>{t('Speichern')}</button></div>
  </header>
  <main>
    <p class="unter" role="status">
      {#if fehler}<span class="zeile warnung"><Symbol name="warnung" />{fehler}</span>
      {:else if info}{minuten(info.dauer_s)} min{info.hoechst_w ? `, ${t('im Schnitt {watt} W', { watt: info.mittel_w })}, ${t('höchstens {watt} W', { watt: info.hoechst_w })}` : ''}{info.steigung ? `, ${t('Steigung {wert}', { wert: spanne(info.steigung) })}` : ''}{/if}
    </p>
    <Plan {e} {ftp} {watt} bind:wahl vorlagen={VORLAGEN} {merke} {fuege} {versetze} taste={amBlock} />

    <section class="blockfeld" aria-label={t('Gewählter Block')}>
      {#if ort}
        {const { g, b, gi, bi } = $derived(ort)}
        {const v = $derived(vorgabe(b))}
        {const w = $derived(b.leistung ?? b.steigung)}
        {const rampe = $derived(!!w && w[0] !== w[1])}
        {const einheit = $derived(v === 'steigung' ? '%' : watt ? 'W' : '% FTP')}
        {const lies = (i: 0 | 1) => (x: HTMLInputElement) => { setzeWert(b, i, Number(x.value.replace(',', '.').replace('−', '-') || NaN)); x.value = lesbar(b, i); }}
        {#key b.k}
          <div class="gruppe">
            {@render regler(t('Dauer'), 'dauer', uhr(b.dauer), '', (x) => setzeDauer(b, x), (r) => aendereDauer(b, r), true)}
            {#if w}
              {@render regler(rampe ? t('Von') : v === 'steigung' ? t('Steigung') : t('Leistung'), 'von', lesbar(b, 0), einheit, lies(0), (r) => aendereWert(b, 0, r))}
              {#if rampe}{@render regler(t('Bis'), 'bis', lesbar(b, 1), einheit, lies(1), (r) => aendereWert(b, 1, r))}{/if}
              <label class="rampe"><input type="checkbox" checked={rampe} onchange={(x) => setzeRampe(b, x.currentTarget.checked)} />{t('Rampe')}</label>
            {/if}
            <span class="knoepfe">
              <button class="rund links" aria-label={t('Block nach vorn')} title={t('Nach vorn (Alt ←)')} disabled={gi === 0 && g.bloecke.length === 1} onclick={() => verschiebe(gi, bi, -1)}><Symbol name="hoch" /></button>
              <button class="rund links" aria-label={t('Block nach hinten')} title={t('Nach hinten (Alt →)')} disabled={gi === e.gruppen.length - 1 && g.bloecke.length === 1} onclick={() => verschiebe(gi, bi, 1)}><Symbol name="tief" /></button>
              <button class="rund" aria-label={t('Block verdoppeln')} title={t('Verdoppeln (D)')} onclick={() => verdopple(gi, bi)}><Symbol name="kopie" /></button>
              <button class="rund" aria-label={t('Block löschen')} title={t('Löschen (Entf)')} onclick={() => loesche(gi, bi)}><Symbol name="zu" /></button>
            </span>
          </div>
          <div class="gruppe">
            {@render regler(t('Wiederholen'), 'mal', g.mal, '×', (x) => { setzeMal(g, Number(x.value)); x.value = String(g.mal); }, (r) => setzeMal(g, g.mal + r))}
            <label class="regler">{t('Vorgabe')}<select class="feld" data-feld="vorgabe" value={v} onchange={(x) => setzeVorgabe(b, x.currentTarget.value as Vorgabe)}><option value="leistung">{t('Leistung')}</option><option value="steigung">{t('Steigung')}</option><option value="frei">{t('Keine')}</option></select></label>
            {#if w}<label class="regler">{t('Name')}<select class="feld" data-feld="art" value={b.art} onchange={(x) => { merke(); b.art = x.currentTarget.value as Blockart; }}>{#each Object.entries(ARTEN).filter(([id]) => id !== 'frei') as [id, name]}<option value={id}>{t(name)}</option>{/each}</select></label>{/if}
            <label class="regler">{t('Trittfrequenz')}<input class="feld tf" data-feld="tf" type="number" min="20" max="200" placeholder={t('frei')} value={b.trittfrequenz ?? ''} onchange={(x) => { merke(); b.trittfrequenz = Math.round(x.currentTarget.valueAsNumber) || null; }} /></label>
            {#if b.leistung}
              <div class="regler"><span id="r-einheit">{t('Leistung in')}</span>
                <span class="wechsel" role="group" aria-labelledby="r-einheit"><button aria-pressed={watt} onclick={() => (z.prozent = false)}>{t('Watt')}</button><button aria-pressed={!watt} onclick={() => (z.prozent = true)}>% FTP</button></span></div>
            {/if}
          </div>
        {/key}
      {:else}<p class="leise">{t('Zieh einen Block hoch oder runter für die Leistung, an der rechten Kante für die Dauer, seitwärts zum Verschieben.')}</p>{/if}
    </section>

    <details>
      <summary>{t('Beschreibung und FTP')}</summary>
      <div class="angaben">
        <label class="breit haken"><input type="checkbox" checked={!e.watt} onchange={(x) => (e!.watt = !x.currentTarget.checked)} />{t('Watt anpassen, wenn sich meine FTP ändert')}</label>
        <label class="breit">{t('Beschreibung')}<textarea class="feld" rows="2" maxlength="1000" bind:value={e.beschreibung}></textarea></label>
      </div>
    </details>
  </main>
{/if}
{#if fragt}
  <Dialog titel={t('Änderungen verwerfen?')} zu={() => (fragt = false)}>
    <p>{t('Der Entwurf wurde noch nicht gespeichert.')}</p>
    <div class="zeile" style="margin-top:28px"><button class="platte" onclick={() => (fragt = false)}>{t('Weiter bearbeiten')}</button><button class="warnung" onclick={() => (z.seite = 'workouts')}>{t('Verwerfen')}</button></div>
  </Dialog>
{/if}

<style>
  header { display: flex; align-items: center; justify-content: space-between; gap: 24px; }
  .name { flex: 1; min-width: 0; font: 650 46px/1.2 var(--schrift); font-stretch: 112%; letter-spacing: -0.035em; color: var(--tinte); background: none; border: 0; border-radius: 10px; padding: 6px 12px; margin-left: -12px; }
  .name:hover { background: var(--platte); }
  .unter { font-size: 18px; min-height: 28px; margin-top: 0; }
  .blockfeld { display: grid; gap: 14px; min-height: 212px; margin-top: 16px; padding: 18px 24px; background: var(--karte); border-radius: 14px; }
  .blockfeld p { align-self: center; font-size: 18px; }
  .gruppe { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 14px 18px; }
  .regler { display: grid; gap: 4px; font-size: 16px; color: var(--tinte2); }
  .regler select { width: 184px; }
  .regler .tf { width: 104px; padding: 0 12px; }
  .dreher { display: flex; align-items: center; min-height: 52px; background: var(--platte); border-radius: 10px; }
  .dreher button { min-height: 50px; width: 44px; padding: 0; border-radius: 10px; }
  .dreher button:focus-visible, .dreher input:focus-visible { outline-offset: -3px; }
  .dreher input { width: 62px; min-height: 50px; padding: 0; text-align: center; font: 600 20px var(--schrift); color: var(--tinte); background: none; border: 0; border-radius: 8px; }
  .dreher small { font-size: 16px; }
  .wechsel { display: flex; gap: 2px; padding: 4px; background: var(--platte); border-radius: 10px; }
  .wechsel button { min-height: 44px; padding: 0 14px; border-radius: 7px; }
  .wechsel [aria-pressed='true'] { background: var(--tinte); color: var(--gegen); }
  .rampe { display: flex; align-items: center; gap: 10px; min-height: 52px; font-size: 18px; }
  .rampe input { width: 20px; height: 20px; }
  .knoepfe { display: flex; margin-left: auto; }
  .knoepfe .rund { width: 48px; min-height: 52px; }
  .links :global(svg) { transform: rotate(-90deg); }
  details { margin: 20px 0 32px; }
  summary { font-size: 18px; font-weight: 500; padding: 12px 4px; cursor: pointer; color: var(--tinte2); }
  .angaben { display: grid; grid-template-columns: 1fr 1fr; gap: 16px 24px; margin-top: 8px; }
  .breit { grid-column: 1 / -1; }
  textarea { resize: vertical; padding: 12px 16px; display: block; }
  .angaben label { font-size: 16px; color: var(--tinte2); }
  .angaben .haken { display: flex; align-items: center; gap: 12px; font-size: 18px; }
  .haken input { width: 22px; height: 22px; flex: none; }
  .angaben .feld { margin-top: 4px; }
  /* Schmal bekommt der Name eine eigene Zeile, sonst schneiden ihn die Knöpfe ab. */
  @media (max-width: 999px) { header { flex-direction: column; align-items: stretch; gap: 12px; } header .zeile { flex-wrap: nowrap; } }
  @media (max-width: 620px) { header .haupt { min-height: 52px; padding: 0 24px; font-size: 18px; } header .zeile { gap: 4px; } .name { font-size: 34px; } .angaben { grid-template-columns: 1fr; } .knoepfe { margin-left: 0; } }
  @media (max-height: 500px) and (min-width: 540px) {
    header { flex-direction: row; align-items: center; }
    .name { font-size: 28px; padding-block: 4px; }
    .unter { min-height: 0; }
    .blockfeld { min-height: 0; margin-top: 10px; padding: 12px 16px; }
  }
</style>
