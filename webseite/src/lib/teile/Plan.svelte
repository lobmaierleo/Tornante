<script lang="ts">
  import { page } from '$app/state';
  import { PUBLIC_ANMELDUNG } from '$app/env/public';
  import { TEXTE } from '../texte.ts';
  const t = $derived(TEXTE[page.data.s as 'de'].plan);
</script>

<div class="plan">
  {#each [t.jetzt, t.dann] as [titel, ...punkte], i}
    <div class={['teil', { flaeche: i === 0, spaeter: i === 1 }]}>
      <h3>{titel}</h3>
      <ul>{#each punkte as p}<li>{p}</li>{/each}</ul>
      {#if i === 1 && PUBLIC_ANMELDUNG}<a class="verweis" href="#anmeldung-tal">{t.bescheid}</a>{/if}
    </div>
  {/each}
</div>

<style>
  .plan { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 320px), 1fr)); gap: 16px; margin-block: auto; }
  .teil { padding: clamp(24px, 3vw, 44px); border-radius: 14px; }
  /* Was es noch nicht gibt, ist nur umrissen. */
  .spaeter { background: color-mix(in srgb, var(--platte) 84%, transparent); outline: 3px dashed var(--tinte2); outline-offset: -3px; }
  h3 { font-size: clamp(27px, 2.7vw, 40px); }
  ul { margin: 18px 0 0; padding: 0; list-style: none; }
  li { padding: 12px 0; font-size: clamp(18px, 1.5vw, 22px); }
  li + li { border-top: 2px solid var(--linie); }
  .verweis { display: inline-block; margin-top: 14px; padding: 6px 0; }
</style>
