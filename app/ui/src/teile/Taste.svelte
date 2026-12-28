<script lang="ts">
  import type { Knopf } from '../typen';
  import { z } from '../zustand.svelte';
  import { tasten, ZEICHEN } from './click';
  /** Zeigt an einem Knopf, welche Taste am Zwift Click ihn drückt. `wege`: mehrere Möglichkeiten, die erste verfügbare zählt; mehrere Tasten heißen nacheinander, `mal` gilt für die letzte. */
  let { wege, mal = 1, innen = false }: { wege: Knopf[][]; mal?: number; innen?: boolean } = $props();
  const da = $derived(tasten(z.a?.click));
  // In diesen Zeiten gehören die Tasten der Musik oder der Auswahl.
  const weg = $derived(z.a?.click?.auswahl || z.a?.musik?.tasten ? undefined : wege.find((w) => w.every((k) => da.has(k))));
</script>

{#if weg}<span class={['taste', { innen }]} aria-hidden="true">{#each weg as k, i}<kbd>{k === 'z' && mal > 1 && i === weg.length - 1 ? `${mal}× ` : ''}{ZEICHEN[k]}</kbd>{/each}</span>{/if}

<style>
  .taste { position: absolute; top: -13px; right: 2px; display: flex; gap: 2px; pointer-events: none; }
  .innen { position: static; }
  kbd { font: 650 15px/1 var(--schrift); letter-spacing: 0; display: grid; place-items: center; min-width: 27px; height: 27px; padding: 0 5px; border-radius: 14px; background: var(--voll); color: var(--tinte); border: 2px solid var(--tinte); }
</style>
