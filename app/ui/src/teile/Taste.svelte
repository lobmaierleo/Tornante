<script lang="ts">
  import type { Funktion, Knopf } from '../typen';
  import { z } from '../zustand.svelte';
  import { ZEICHEN } from './click';
  /** Zeigt an einem Knopf die Taste am Zwift Click, die ihn drückt: `f` nach der Belegung beim Fahren oder `knopf` fest, `zweimal` für schnelles Doppeldrücken. */
  let { f, knopf, innen = false, zweimal = false }: { f?: Funktion; knopf?: Knopf; innen?: boolean; zweimal?: boolean } = $props();
  // In einem offenen Menü gehören die Tasten dem Menü.
  const k = $derived(knopf ?? (f && !z.a?.click?.auswahl ? z.a?.click?.belegung[f] : undefined));
</script>

{#if k}<span class={['taste', { innen }]} aria-hidden="true"><kbd>{ZEICHEN[k]}{zweimal ? ZEICHEN[k] : ''}</kbd></span>{/if}

<style>
  .taste { position: absolute; top: -13px; right: 2px; pointer-events: none; }
  .innen { position: static; }
  kbd { font: 650 15px/1 var(--schrift); letter-spacing: 0; display: grid; place-items: center; min-width: 27px; height: 27px; padding: 0 5px; border-radius: 14px; background: var(--voll); color: var(--tinte); border: 2px solid var(--tinte); }
</style>
