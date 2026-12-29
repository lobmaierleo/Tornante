<script lang="ts">
  // Kleiner Editor zum Ausprobieren: oben am Block ziehen ändert die Watt, rechts die Dauer. Mit der Maus darf man den ganzen Block greifen;
  // mit dem Finger nur die Griffe, damit die Seite sonst weiter scrollt.
  import { page } from '$app/state';
  import { TEXTE } from '../texte.ts';
  import { DAUER, FTP, WATT, hoehe, spanne, wattBei, zieheDauer, zieheWatt, zone, type Block } from '../editor.ts';

  const t = $derived(TEXTE[page.data.s as 'de'].editor);
  let bloecke = $state<Block[]>([{ watt: 120, dauer: 300 }, { watt: 230, dauer: 360 }, { watt: 120, dauer: 180 }, { watt: 230, dauer: 360 }, { watt: 100, dauer: 300 }]);
  let flaeche: HTMLElement, wahl = $state(1), zug = $state<{ art: 'watt' | 'dauer'; versatz: number; ab: number; achse: number } | null>(null);
  const gesamt = $derived(bloecke.reduce((s, b) => s + b.dauer, 0));
  // Die Zeitachse wächst erst, wenn das Workout nicht mehr hineinpasst. Gerechnet wird beim Ziehen mit dem Maßstab vom Greifen,
  // sonst triebe die wachsende Achse die Dauer von selbst weiter.
  const achse = $derived(Math.max(1620, gesamt));

  function greif(e: PointerEvent, i: number, art: 'watt' | 'dauer') {
    if (e.button) return;
    e.preventDefault(); e.stopPropagation();
    wahl = i;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    const r = flaeche.getBoundingClientRect(), ab = bloecke.slice(0, i).reduce((s, b) => s + b.dauer, 0);
    zug = { art, ab, achse, versatz: art === 'watt' ? e.clientY - (r.bottom - hoehe(bloecke[i].watt) * r.height) : e.clientX - (r.left + ((ab + bloecke[i].dauer) / achse) * r.width) };
  }
  function ziehe(e: PointerEvent, i: number) {
    if (!zug || wahl !== i) return;
    const r = flaeche.getBoundingClientRect();
    bloecke[i] = zug.art === 'watt'
      ? zieheWatt(bloecke[i], wattBei((r.bottom - (e.clientY - zug.versatz)) / r.height))
      : zieheDauer(bloecke[i], ((e.clientX - zug.versatz - r.left) / r.width) * zug.achse - zug.ab);
  }
  const lass = () => (zug = null);
  function taste(e: KeyboardEvent, i: number, art: 'watt' | 'dauer') {
    const um = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1, PageUp: 5, PageDown: -5 }[e.key], b = bloecke[i];
    const ende = e.key === 'Home' ? 'von' : e.key === 'End' ? 'bis' : null;
    if (!um && !ende) return;
    e.preventDefault(); wahl = i;
    bloecke[i] = art === 'watt' ? zieheWatt(b, ende ? WATT[ende] : b.watt + um! * WATT.schritt) : zieheDauer(b, ende ? DAUER[ende] : b.dauer + um! * DAUER.schritt);
  }
</script>

<div class="flaeche editor">
  <div class="zeichnung" bind:this={flaeche}>
    <i class="ftp" style:bottom="{hoehe(FTP) * 100}%"><span>FTP {FTP} W</span></i>
    {#each bloecke as b, i}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class={['block', { wahl: i === wahl, zieht: zug && i === wahl }]} style:width="{(b.dauer / achse) * 100}%" style:height="{hoehe(b.watt) * 100}%" style:--farbe="var(--z{zone(b.watt)})"
        onpointerdown={(e) => { if (e.pointerType === 'mouse') greif(e, i, 'watt'); else wahl = i; }} onpointermove={(e) => ziehe(e, i)} onpointerup={lass} onpointercancel={lass}>
        <span class="wert" aria-hidden="true"><b>{b.watt} W</b>{spanne(b.dauer)}</span>
        <div class="griff oben" role="slider" tabindex="0" aria-label="{t.leistung} {i + 1}" aria-orientation="vertical" aria-valuemin={WATT.von} aria-valuemax={WATT.bis} aria-valuenow={b.watt} aria-valuetext="{b.watt} W"
          onpointerdown={(e) => greif(e, i, 'watt')} onpointermove={(e) => ziehe(e, i)} onpointerup={lass} onpointercancel={lass} onkeydown={(e) => taste(e, i, 'watt')}><i></i></div>
        <div class="griff rechts" role="slider" tabindex="0" aria-label="{t.dauer} {i + 1}" aria-orientation="horizontal" aria-valuemin={DAUER.von} aria-valuemax={DAUER.bis} aria-valuenow={b.dauer} aria-valuetext={spanne(b.dauer)}
          onpointerdown={(e) => greif(e, i, 'dauer')} onpointermove={(e) => ziehe(e, i)} onpointerup={lass} onpointercancel={lass} onkeydown={(e) => taste(e, i, 'dauer')}><i></i></div>
      </div>
    {/each}
  </div>
  <p class="summe"><span class="leise">{t.zusammen}</span> <b>{spanne(gesamt)}</b></p>
</div>

<style>
  .editor { padding: 20px clamp(12px, 2vw, 28px) 16px; }
  .zeichnung { position: relative; display: flex; align-items: flex-end; height: clamp(300px, 43vh, 460px); }
  .block { position: relative; flex: none; padding-right: 3px; user-select: none; -webkit-user-select: none; cursor: ns-resize; }
  .block::before { content: ''; position: absolute; inset: 0 3px 0 0; background: var(--farbe); border-radius: 3px 3px 0 0; }
  .wahl { z-index: 1; }
  .wahl::before { outline: 3px solid var(--tinte); }
  .wert { position: absolute; z-index: 2; bottom: calc(100% + 16px); left: 3px; font-size: clamp(13px, 1.25vw, 18px); line-height: 1.2; color: var(--tinte2); white-space: nowrap; pointer-events: none; }
  .wert b { display: block; font-size: clamp(16px, 1.9vw, 27px); font-weight: 650; letter-spacing: -.02em; color: var(--tinte); }
  .griff { position: absolute; display: grid; place-items: center; touch-action: none; }
  .griff:focus-visible { outline: none; }
  .griff:focus-visible i { outline: 3px solid var(--tinte); outline-offset: 3px; }
  /* Auch ein Block von 30 Sekunden bleibt greifbar. */
  .oben { top: -18px; left: 50%; width: max(100%, 28px); height: 40px; transform: translateX(-50%); cursor: ns-resize; }
  .oben i { width: 24px; height: 24px; border-radius: 50%; }
  .rechts { top: 30px; right: -13px; width: 28px; height: max(100% - 30px, 28px); cursor: ew-resize; }
  .rechts i { width: 11px; height: 50px; max-height: 70%; border-radius: 6px; }
  .griff i { background: var(--platte); border: 3px solid var(--tinte); opacity: 0; }
  .oben i, .wahl .griff i, .griff:focus-visible i { opacity: 1; }
  .block:not(.wahl) .oben i { width: 16px; height: 16px; }
  @media (hover: hover) { .block:hover .griff i { opacity: 1; } }
  .ftp { position: absolute; left: 0; right: 0; border-top: 2px dashed var(--linie); pointer-events: none; }
  .ftp span { position: absolute; right: 0; bottom: 4px; font: 600 clamp(13px, 1.1vw, 16px) var(--schrift); color: var(--tinte2); }
  .summe { margin-top: 12px; text-align: right; font-size: clamp(16px, 1.3vw, 19px); }
  .summe b { font-weight: 650; }
</style>
