<script lang="ts">
  const FAELLE = [
    ['Tritt schwer geworden?', 'Bricht deine Trittfrequenz ein, gibt der Widerstand nach und kommt über zehn Sekunden zurück.'],
    ['Trainer weg?', 'Das Workout pausiert, bis du weiterfährst.'],
    ['App abgestürzt?', 'Du machst weiter, wo du warst.'],
  ];
</script>

<dl class="flaeche">
  {#each FAELLE as [frage, antwort]}<div><dt>{frage}</dt><dd>{antwort}</dd></div>{/each}
</dl>

<style>
  dl { padding: 6px clamp(20px, 3.4vw, 48px); }
  div { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.1fr); gap: 8px clamp(20px, 4vw, 64px); align-items: baseline; padding: clamp(22px, 3.6vh, 38px) 0; }
  div + div { border-top: 2px solid var(--linie); }
  dt { font-size: clamp(27px, 3vw, 44px); font-weight: 650; font-stretch: 110%; letter-spacing: -.03em; line-height: 1.08; }
  dd { margin: 0; color: var(--tinte2); max-width: 30em; }
  @media (max-width: 760px) { div { grid-template-columns: minmax(0, 1fr); } }
</style>
