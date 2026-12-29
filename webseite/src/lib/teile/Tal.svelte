<script lang="ts">
  import { onMount } from 'svelte';
  import { DEMO, MAC, WINDOWS } from '../angaben.ts';
  import { BLOECKE, DAUER, SCHRITT, WERTE, blockBei } from '../fahrbild.ts';

  const START = 39.4, SPITZE = 300;
  let jetzt = $state(START), laeuft = $state(false), plan: HTMLElement;
  const stelle = $derived(Math.min(WERTE.length - 1, Math.floor(jetzt / SCHRITT))), watt = $derived(WERTE[stelle]), ziel = $derived(blockBei(jetzt).watt);
  const x = (min: number) => (min / DAUER) * 1000, y = (w: number) => 100 - (w / SPITZE) * 100;
  const balken = BLOECKE.map((b, i) => ({ ...b, ab: BLOECKE.slice(0, i).reduce((s, v) => s + v.min, 0) }));
  const linie = $derived('M' + WERTE.slice(0, stelle + 1).map((w, i) => `${x(i * SCHRITT).toFixed(1)} ${y(w).toFixed(1)}`).join('L'));
  const zeit = $derived(`${Math.floor(jetzt)}:${String(Math.floor((jetzt % 1) * 60)).padStart(2, '0')}`);

  onMount(() => {
    laeuft = !matchMedia('(prefers-reduced-motion: reduce)').matches;
    let sichtbar = true;
    const blick = new IntersectionObserver(([e]) => (sichtbar = e.isIntersecting));
    blick.observe(plan);
    // Eine Minute Fahrt je Sekunde, danach von vorn.
    const uhr = setInterval(() => { if (laeuft && sichtbar) jetzt = jetzt + SCHRITT > DAUER ? 0 : jetzt + SCHRITT; }, SCHRITT * 1000);
    return () => { clearInterval(uhr); blick.disconnect(); };
  });
</script>

<section id="tal">
  <header>
    <b>Tornante</b>
    <nav aria-label="Seite"><a href={DEMO}>Demo</a><a href="#laden">Laden</a></nav>
  </header>
  <div class="text">
    <h1>Aufsteigen. <br />Losfahren.</h1>
    <p class="nebel">Tornante ist die einfache Trainings-App für deinen Smarttrainer. Für Mac, Windows und Browser, ohne Konto.</p>
    <div class="reihe"><a class="knopf mac" href={MAC}>Für den Mac laden</a><a class="knopf" href={WINDOWS}>Für Windows laden</a><a class="knopf demo" href={DEMO}>Demo ausprobieren</a></div>
  </div>
  <div class="fahrt" bind:this={plan}>
    <div class="jetzt" aria-hidden="true"><b>{watt}<small> W</small></b><span>Ziel {ziel} W{Math.abs(watt - ziel) <= 12 ? ', im Ziel' : ''}</span></div>
    <div class="plan" role="img" aria-label="Vorgeführte Fahrt: Schwelle 4 × 8 Minuten bei 250 Watt, die gefahrene Leistung läuft als Linie über den Plan">
      <svg viewBox="0 0 1000 100" preserveAspectRatio="none">
        {#each balken as b}
          <rect class="grund" x={x(b.ab)} y={y(b.watt)} width={x(b.min) - 2.5} height={100 - y(b.watt)} />
          <rect class="blass" x={x(b.ab)} y={y(b.watt)} width={x(b.min) - 2.5} height={100 - y(b.watt)} fill="var(--z{b.zone})" />
          <rect x={x(b.ab)} y={y(b.watt)} width={Math.max(0, Math.min(1, (jetzt - b.ab) / b.min)) * (x(b.min) - 2.5)} height={100 - y(b.watt)} fill="var(--z{b.zone})" />
        {/each}
        <path class="rand" d={linie} /><path class="spur" d={linie} />
      </svg>
      <em style:left="{x(stelle * SCHRITT) / 10}%" style:top="{y(watt)}%"></em>
    </div>
    <div class="fuss"><span class="zeit"><span data-pruef="zeit">{zeit}</span> <span>von {DAUER}:00</span></span><button onclick={() => (laeuft = !laeuft)}>{laeuft ? 'Pause' : 'Weiter'}</button></div>
  </div>
</section>

<style>
  section { min-height: 100vh; min-height: 100svh; padding: 28px var(--rand) 18px; display: flex; flex-direction: column; }
  header { display: flex; justify-content: space-between; align-items: center; font-weight: 600; }
  header b { font-size: 24px; font-weight: 650; font-stretch: 112%; letter-spacing: -.03em; }
  nav { display: flex; gap: clamp(8px, 2vw, 24px); }
  nav a { text-decoration: none; padding: 10px 6px; }
  nav a:hover { text-decoration: underline; text-underline-offset: 5px; text-decoration-thickness: 2px; }
  .text { padding-top: clamp(28px, 6vh, 64px); }
  .text p { max-width: 25em; margin: 20px 0 28px; color: var(--tinte2); }
  .mac { background: var(--tinte); color: var(--gegen); }
  .fahrt { margin-top: auto; padding-top: 24px; }
  /* Die Zahl steht fest über dem Plan, damit nichts zappelt. */
  .jetzt { width: max-content; margin: 0 0 12px auto; text-align: right; line-height: 1.2; }
  .jetzt b { display: block; font-size: clamp(74px, 8.4vw, 128px); font-weight: 650; font-stretch: 112%; letter-spacing: -.04em; line-height: .9; }
  .jetzt small { font-size: .36em; letter-spacing: 0; }
  .jetzt span { font-size: clamp(16px, 1.35vw, 19px); font-weight: 600; }
  .plan { position: relative; height: clamp(110px, 20vh, 190px); }
  svg { display: block; width: 100%; height: 100%; overflow: visible; }
  .grund { fill: var(--blass); } .blass { opacity: .34; }
  path { fill: none; stroke-linejoin: round; stroke-linecap: round; vector-effect: non-scaling-stroke; }
  .rand { stroke: var(--gegen); stroke-width: 7; } .spur { stroke: var(--tinte); stroke-width: 2.8; }
  em { position: absolute; width: 19px; height: 19px; margin: -9.5px; border-radius: 50%; background: var(--tinte); border: 3px solid var(--gegen); }
  .fuss { display: flex; justify-content: space-between; align-items: center; margin-top: 4px; font-size: clamp(16px, 1.3vw, 19px); font-weight: 600; }
  .zeit [data-pruef] { display: inline-block; min-width: 2.9em; }
  .fuss button { min-height: 44px; padding: 0 6px; font-weight: 600; text-decoration: underline; text-underline-offset: 5px; text-decoration-thickness: 2px; }
  @media (max-width: 760px) {
    /* Schmal kreuzt die Straße den Text, deshalb liegt dort Nebel. */
    section { padding-top: 14px; background: linear-gradient(var(--himmel) 24%, color-mix(in srgb, var(--himmel) 82%, transparent) 33%, transparent 46%); } .text { padding-top: 30px; } .text p { margin: 14px 0 20px; } .knopf { width: 100%; }
    .demo { order: -1; background: var(--tinte); color: var(--gegen); } .mac { background: var(--platte); color: var(--tinte); }
  }
</style>
