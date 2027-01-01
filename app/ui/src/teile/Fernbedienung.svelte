<script lang="ts">
  import { onMount } from 'svelte';
  import { tu, z } from '../zustand.svelte';
  import { oberste } from './zurueck';
  /** Am Fernseher: Das Steuerkreuz wandert zum nächsten Knopf in seiner Richtung, OK drückt ihn. */
  const ZIELE = 'button:not(:disabled), select, summary, a[href], input:not([type=file]), textarea, [tabindex="0"]';
  const RICHTUNG: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

  const ziele = () => [...oberste().querySelectorAll<HTMLElement>(ZIELE)].filter((e) => e.getClientRects().length > 0);
  function setze(e?: HTMLElement) {
    e?.focus({ preventScroll: true });
    e?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
  /** Der Hauptknopf, sonst der erste, der nicht im Seitenkopf steht. */
  function erstes() {
    const alle = ziele();
    return alle.find((e) => e.matches('[role=menuitemradio][aria-checked=true]')) ?? alle.find((e) => e.matches('.haupt')) ?? alle.find((e) => !e.closest('header') && !e.matches('.rund')) ?? alle[0];
  }
  function gehe([dx, dy]: [number, number], von: HTMLElement) {
    const a = von.getBoundingClientRect();
    let bestes: HTMLElement | undefined, kosten = Infinity;
    for (const e of ziele()) {
      if (e === von) continue;
      const b = e.getBoundingClientRect();
      // Abstand der Kanten in Laufrichtung und quer dazu. Quer zählt mehr, sonst springt die Marke schräg.
      const laengs = dx ? (dx > 0 ? b.left - a.right : a.left - b.right) : dy > 0 ? b.top - a.bottom : a.top - b.bottom;
      const quer = dx ? Math.max(0, b.top - a.bottom, a.top - b.bottom) : Math.max(0, b.left - a.right, a.left - b.right);
      const mitte = dx ? Math.abs(b.top + b.bottom - a.top - a.bottom) : Math.abs(b.left + b.right - a.left - a.right);
      if (laengs < -2) continue;
      const k = Math.max(0, laengs) + quer * 4 + mitte / 20;
      if (k < kosten) { kosten = k; bestes = e; }
    }
    setze(bestes);
  }
  function taste(e: KeyboardEvent) {
    if (e.key === 'MediaPlayPause' && z.a?.fahrt) { e.preventDefault(); return void tu(z.a.fahrt.pausiert ? 'weiter' : 'pause'); }
    const wohin = RICHTUNG[e.key], jetzt = document.activeElement as HTMLElement;
    if (!wohin || e.altKey) return;
    // Im Textfeld bewegen links und rechts die Schreibmarke, im Zahlenfeld geht es seitlich weiter.
    if (wohin[0] && jetzt.matches('textarea, input[type=text], input[type=search], input:not([type])')) return;
    e.preventDefault();
    e.stopPropagation();
    if (oberste().contains(jetzt) && jetzt.matches(ZIELE)) gehe(wohin, jetzt); else setze(erstes());
  }
  onMount(() => {
    // Vor allen anderen Tastenbelegungen: Beim Fahren hieße der Pfeil nach rechts sonst „Überspringen“.
    addEventListener('keydown', taste, true);
    // Es ist immer etwas angewählt, auch nach dem Wechsel der Seite und wenn ein Dialog aufgeht.
    let vorn = oberste();
    const wache = setInterval(() => {
      const w = oberste(), j = document.activeElement;
      if (w !== vorn || !j || j === document.body || !w.contains(j)) setze(erstes());
      vorn = w;
    }, 250);
    return () => { removeEventListener('keydown', taste, true); clearInterval(wache); };
  });
</script>

<style>
  /* Aus drei Metern Abstand muss die Marke auffallen. */
  :global(:is(button, a, input, select, summary, textarea, [tabindex='0']):focus) { outline: 4px solid var(--tinte) !important; outline-offset: 4px; }
</style>
