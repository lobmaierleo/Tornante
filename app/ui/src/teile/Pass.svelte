<script lang="ts">
  // Der Pass hinter der App: ein langes Panorama (pass.py), jede Seite steht an einer anderen Stelle der Straße.
  import type { Seite } from '../zustand.svelte';
  let { ort, dunkel }: { ort: Seite | 'fahrt'; dunkel: boolean } = $props();
  /** Mitte des Ausschnitts in Prozent der Breite; Schleier von 0 bis 1 */
  const STELLEN: Record<Seite | 'fahrt', [mitte: number, schleier: number]> = {
    start: [20, 0], workouts: [35, 0.55], editor: [37, 0.6], fahrt: [46.75, 0.56], profil: [64, 0.55], verlauf: [79, 0.55], einheit: [80, 0.6],
  };
  const s = $derived(STELLEN[ort]);
</script>
<div class="pass" aria-hidden="true"><img src="./pass-{dunkel ? 'dunkel' : 'hell'}.svg" alt="" style:transform="translateX(-{s[0]}%)" /><i style:--schleierdichte={s[1]}></i></div>
<style>
  .pass { position: fixed; inset: 0; z-index: -1; overflow: hidden; pointer-events: none; }
  /* Ein Ausschnitt ist 1600 von 4000 breit und 1000 hoch und füllt das Fenster immer ganz. */
  img { position: absolute; bottom: 0; left: 50%; height: max(100vh, 62.5vw); aspect-ratio: 4; max-width: none; }
  i { position: absolute; inset: 0; background: var(--schleier); opacity: var(--schleierdichte); }
  /* Schmal liegt Text auch über der Landschaft. */
  @media (max-width: 1080px) { i { opacity: max(var(--schleierdichte), 0.45); } }
  @media (prefers-reduced-motion: no-preference) { img { transition: transform 1.1s cubic-bezier(0.3, 0, 0.1, 1); } i { transition: opacity 0.6s; } }
  @media (prefers-contrast: more) { i { opacity: 0.85; } }
</style>
