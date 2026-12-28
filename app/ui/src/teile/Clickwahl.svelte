<script lang="ts">
  import { tick } from 'svelte';
  import type { Knopf } from '../typen';
  import { tu, z, type Seite } from '../zustand.svelte';
  import { tasten, ZEICHEN } from './click';
  /** Bedient Seiten und Dialoge mit dem Zwift Click: Eine Marke wandert von Knopf zu Knopf, A drückt ihn.
      Beim Fahren gehören die Tasten dem Rad, dort gilt das erst in der Pause nach Z (`click.auswahl`). Im Workout-Editor ist es aus, dort arbeitet man mit Maus und Tastatur. */
  const a = $derived(z.a!), da = $derived(tasten(a.click));
  const an = $derived(da.has('a') && !z.anleitung && (a.fahrt ? !!a.click?.auswahl : z.seite !== 'editor'));
  /** Z springt in der Pause durch diese Knöpfe, in der Reihenfolge ihrer Zeichen in Fahrt.svelte (Z, 2× Z, 3× Z …). */
  const PAUSE = ['[data-ende]', '[data-modus]', '[data-mehr]', '[data-zurueck]'];
  const REIHE: Seite[] = ['start', 'workouts', 'verlauf'];
  // `data-maus`: Datei- und Gerätewahl verlangen einen echten Mausklick; die Papierkörbe der Liste hielten beim Blättern auf, „Löschen“ steht auch daneben.
  const ZIELE = 'button:not(:disabled):not([data-maus]), select, summary, input[type=checkbox]';

  // Das gewählte Workout in der Liste: Dort beginnt die Auswahl, A führt weiter zu „Losfahren“ und B wieder her.
  const LISTE = '.reihe[aria-pressed=true]';

  let flaeche = $state<HTMLDivElement>(), marke = $state<{ x: number; y: number; b: number; h: number } | null>(null), imDialog = $state(false), zurueckGeht = $state(true);
  let el: HTMLElement | null = null, wurzel: Element | null = null, ort = '', offenBis = 0;
  const gemerkt = new WeakMap<Element, HTMLElement>();

  const oberste = () => [...document.querySelectorAll('dialog[open]')].pop() ?? document.querySelector('[role=menu]') ?? document.getElementById('app')!;
  const sichtbar = (e: HTMLElement) => e.isConnected && e.getClientRects().length > 0 && !flaeche?.contains(e);
  const ziele = () => [...oberste().querySelectorAll<HTMLElement>(ZIELE)].filter(sichtbar);
  function erstes(alle: HTMLElement[]) {
    const mit = (s: string) => alle.find((e) => e.matches(s));
    // In Rückfragen ohne Hauptknopf ist die harmlose Antwort die Platte. Unter „Geräte“ soll A nichts trennen.
    return (a.fahrt && mit('[data-ende]')) || mit('[role=menuitemradio][aria-checked=true]') || mit(LISTE) || mit('.haupt') || (oberste() instanceof HTMLDialogElement && (mit('.akzent') || mit('.platte'))) || alle.find((e) => !e.closest('header') && !e.matches('.rund')) || alle[0] || null;
  }
  function setze(e: HTMLElement | null) {
    el = e;
    if (!e) return;
    gemerkt.set(oberste(), e);
    e.focus({ preventScroll: true });
    e.scrollIntoView({ block: 'nearest' });
  }
  function pruefe() {
    const w = oberste(), o = `${!!a.fahrt} ${z.seite} ${z.einheit}`;
    if (w !== wurzel || o !== ort || !el || !sichtbar(el) || !w.contains(el) || el.matches(':disabled')) {
      const alt = o === ort ? gemerkt.get(w) : null;
      wurzel = w; ort = o;
      const wieder = !!alt && sichtbar(alt);
      offenBis = wieder ? 0 : performance.now() + 1000;
      setze(wieder ? alt : erstes(ziele()));
      // Dialoge liegen in der obersten Ebene; nur wer sich danach zeigt, liegt darüber.
      flaeche?.hidePopover?.(); flaeche?.showPopover?.();
    }
    // Listen kommen kurz nach der Seite an. Solange niemand gedrückt hat, rückt die Marke noch auf den richtigen Anfang.
    if (performance.now() < offenBis) { const e = erstes(ziele()); if (e !== el) setze(e); }
    imDialog = w instanceof HTMLDialogElement;
    zurueckGeht = w instanceof HTMLDialogElement ? !!w.querySelector('.kopf .rund') : z.seite !== 'start' || !!a.fahrt;
    const r = el?.getBoundingClientRect();
    marke = r ? { x: r.left, y: r.top, b: r.width, h: r.height } : null;
  }

  $effect(() => {
    if (!an) return;
    document.documentElement.dataset.clickwahl = '';
    let lauf = 0;
    const immer = () => { pruefe(); lauf = requestAnimationFrame(immer); };
    void tick().then(immer);
    const fokus = (e: FocusEvent) => { const t = e.target as HTMLElement; if (oberste() === wurzel && t.matches?.(ZIELE)) { el = t; gemerkt.set(wurzel!, t); } };
    document.addEventListener('focusin', fokus);
    return () => { cancelAnimationFrame(lauf); lauf = -1; document.removeEventListener('focusin', fokus); delete document.documentElement.dataset.clickwahl; marke = null; el = wurzel = null; ort = ''; };
  });

  function weiter(n: number) {
    offenBis = 0;
    const alle = ziele();
    if (alle.length) setze(alle[(alle.indexOf(el!) + n + alle.length) % alle.length]);
  }
  function druecke() {
    pruefe();
    offenBis = 0;
    if (el instanceof HTMLSelectElement) {
      el.selectedIndex = (el.selectedIndex + 1) % el.options.length;
      el.dispatchEvent(new Event('change', { bubbles: true }));
    } else {
      const reihe = z.seite === 'workouts' && el?.matches('.reihe[aria-pressed]');
      el?.click();
      if (reihe) void tick().then(() => setze(ziele().find((e) => e.matches('.haupt')) ?? el));
    }
  }
  function zurueck() {
    const w = oberste();
    if (w instanceof HTMLDialogElement) w.dispatchEvent(new Event('cancel', { cancelable: true }));
    else if (w.matches('[role=menu]')) window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }));
    else if (a.fahrt) void tu('click_auswahl', { an: false });
    else if (z.seite === 'einheit') document.querySelector<HTMLElement>('.fuss .haupt')?.click();
    else {
      const liste = z.seite === 'workouts' && !el?.matches('.reihe') ? ziele().find((e) => e.matches(LISTE)) : null;
      if (liste) setze(liste); else z.seite = 'start';
    }
  }
  const wirke: Partial<Record<Knopf, () => void>> = {
    plus: () => weiter(1), runter: () => weiter(1), rechts: () => weiter(1), minus: () => weiter(-1), hoch: () => weiter(-1), links: () => weiter(-1), a: druecke, b: zurueck,
    z: () => {
      pruefe();
      if (wurzel !== document.getElementById('app')) return;
      if (!a.fahrt) { z.seite = REIHE[(REIHE.indexOf(z.seite) + 1) % REIHE.length]; return; }
      const da = PAUSE.map((s) => document.querySelector<HTMLElement>(s)).filter((e) => !!e);
      offenBis = 0;
      setze(da[(da.indexOf(el!) + 1) % da.length]);
    },
  };

  // Die Zähler des Kerns zeigen auch sehr kurze Drücke. Was vor dem Einschalten geschah, zählt nicht.
  let gesehen: Partial<Record<Knopf, number>> = { ...z.a?.click?.zaehler }, warAn = false;
  $effect(() => {
    const neu = Object.entries(a.click?.zaehler ?? {}) as [Knopf, number][];
    for (const [k, n] of neu) {
      if (n > (gesehen[k] ?? 0) && an && warAn) wirke[k]?.();
      gesehen[k] = n;
    }
    warAn = an;
  });

  const hilfe = $derived<[Knopf[], string][]>([
    [da.has('minus') ? ['minus', 'plus'] : ['plus'], 'Wählen'], [['a'], 'Drücken'],
    ...(zurueckGeht ? [[['b'], 'Zurück'] as [Knopf[], string]] : []),
    ...(!imDialog ? [[['z'], a.fahrt ? 'Weiterspringen' : 'Nächste Seite'] as [Knopf[], string]] : []),
  ]);
</script>

{#if an}
  <!-- Reine Anzeige: Wer mit Bildschirmleser arbeitet, hört den Fokus, der mitwandert. -->
  <div class="flaeche" popover="manual" bind:this={flaeche} aria-hidden="true">
    {#if marke}<div class="marke" style:left="{marke.x - 6}px" style:top="{marke.y - 6}px" style:width="{marke.b + 12}px" style:height="{marke.h + 12}px"><kbd>A</kbd></div>{/if}
    <div class="hilfe">{#each hilfe as [k, text]}<span>{#each k as x}
      {#if a.demo}<button tabindex="-1" onclick={(e) => { e.stopPropagation(); void tu('demo_click', { knopf: x }); }}><kbd>{ZEICHEN[x]}</kbd></button>{:else}<kbd>{ZEICHEN[x]}</kbd>{/if}{/each}{text}</span>{/each}</div>
  </div>
{/if}

<style>
  .flaeche { position: fixed; inset: 0; width: auto; height: auto; margin: 0; padding: 0; border: 0; background: none; pointer-events: none; overflow: hidden; color: var(--tinte); }
  .marke { position: absolute; border: 3px solid var(--tinte); border-radius: 14px; }
  .marke kbd { position: absolute; top: -15px; right: -13px; }
  kbd { font: 650 16px/1 var(--schrift); display: grid; place-items: center; width: 30px; height: 30px; border-radius: 50%; background: var(--tinte); color: var(--gegen); border: 2px solid var(--gegen); }
  .hilfe { position: absolute; bottom: 14px; left: 50%; translate: -50%; display: flex; gap: 24px; padding: 9px 22px; border-radius: 28px; background: var(--voll); border: 1px solid var(--linie); font-size: 17px; font-weight: 600; white-space: nowrap; }
  .hilfe span { display: flex; align-items: center; gap: 6px; }
  .hilfe button { all: unset; pointer-events: auto; cursor: pointer; }
  @media (prefers-reduced-motion: no-preference) { .marke { transition: left .1s, top .1s, width .1s, height .1s; } }
  @media (max-width: 620px) { .hilfe { gap: 12px; padding: 7px 12px; font-size: 14px; } .hilfe kbd { width: 26px; height: 26px; } }
</style>
