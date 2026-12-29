<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { PUBLIC_ANMELDUNG } from '$app/env/public';
  import { DEMO, MAC, QUELLE, WINDOWS } from '../angaben.ts';
  import { BLOECKE, DAUER, SCHRITT, WERTE, blockBei } from '../fahrbild.ts';
  import { TEXTE, pfad, type Sprache } from '../texte.ts';
  import GitHub from './GitHub.svelte';
  import Online from './Online.svelte';

  const s: Sprache = $derived(page.data.s), t = $derived(TEXTE[s].tal), k = $derived(TEXTE[s].kopf);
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
    <nav aria-label={k.seite}>
      <a class="demo-link" href={DEMO}>{k.demo}</a><a class="laden-link" href="#laden">{k.laden}</a>
      <a href={pfad(s === 'de' ? 'en' : 'de', '/')} hreflang={s === 'de' ? 'en' : 'de'} lang={s === 'de' ? 'en' : 'de'}>{k.andere}</a>
      <a class="github" href={QUELLE} aria-label={k.github}><GitHub /><span>GitHub</span></a>
    </nav>
  </header>
  <div class="mitte">
    <div class="text">
      <h1>{t.zeile1} <br />{t.zeile2}</h1>
      <p class="nebel">{t.text}</p>
      <div class="tun">
        <div class="reihe"><a class="knopf haupt" href={MAC}>{t.mac}</a><a class="knopf" href={WINDOWS}>{t.windows}</a><a class={['knopf', { nurschmal: PUBLIC_ANMELDUNG }]} href={DEMO}>{t.demo}</a></div>
        {#if PUBLIC_ANMELDUNG}<Online ort="tal" />{/if}
      </div>
    </div>
    <div class="rechner">
      <div class="schirm">
      <div class="fahrt" bind:this={plan}>
        <b class="name" aria-hidden="true">{t.workout}</b>
            <div class="jetzt" aria-hidden="true"><b>{watt}<small> W</small></b><span>{t.ziel(ziel, Math.abs(watt - ziel) <= 12)}</span></div>
        <div class="plan" role="img" aria-label={t.bild}>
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
        <div class="fuss"><span class="zeit"><span data-pruef="zeit">{zeit}</span> <span>{t.von} {DAUER}:00</span></span><button onclick={() => (laeuft = !laeuft)}>{laeuft ? t.pause : t.weiter}</button></div>
      </div>
      </div>
      <div class="fussteil" aria-hidden="true"></div>
      <p class="herkunft"><svg viewBox="0 0 30 20" aria-hidden="true"><path fill="#C8102E" d="M0 0H30V20H0Z" /><path fill="#fff" d="M0 6.67H30V13.33H0Z" /></svg><span>{t.herkunft}</span></p>
    </div>
  </div>
  <ol class="schritte flaeche">{#each t.schritte as [was, wie], i}<li><i aria-hidden="true">{i + 1}</i><div><b>{was}</b><span>{wie}</span></div></li>{/each}</ol>
</section>

<style>
  section { min-height: 100vh; min-height: 100svh; padding: 20px var(--rand) 24px; display: flex; flex-direction: column; }
  header { display: flex; justify-content: space-between; align-items: center; gap: 16px; font-weight: 600; }
  header b { font-size: 24px; font-weight: 650; font-stretch: 112%; letter-spacing: -.03em; }
  nav { display: flex; align-items: center; gap: clamp(6px, 1.6vw, 22px); }
  nav a { text-decoration: none; padding: 10px 6px; }
  nav a:not(.github):hover { text-decoration: underline; text-underline-offset: 5px; text-decoration-thickness: 2px; }
  .github { display: flex; align-items: center; gap: 10px; padding: 9px 18px 9px 14px; border-radius: 10px; background: var(--tinte); color: var(--gegen); }
  .mitte { flex: 1; display: grid; grid-template-columns: minmax(0, 1.08fr) minmax(0, 1fr); align-items: center; gap: 32px clamp(32px, 5vw, 88px); padding: clamp(20px, 3.4vh, 44px) 0; }
  h1 { font-size: clamp(min(54px, 15.5vw), 6.5vw, 108px); }
  .text p { max-width: 27em; margin: 20px 0 24px; color: var(--tinte2); }
  .tun { position: relative; z-index: 1; display: grid; gap: 16px; }
  /* Ein Laptop: Die App läuft auf dem Computer, das soll man ohne Lesen sehen. */
  .nurschmal { display: none; }
  .rechner { position: relative; z-index: 1; min-width: 0; }
  .schirm { padding: clamp(16px, 1.7vw, 26px); border: 10px solid #1A1C1E; border-radius: 18px 18px 6px 6px; background: var(--platte); }
  .fussteil { position: relative; height: 18px; margin: 0 -26px; border-radius: 3px 3px 16px 16px; background: linear-gradient(#C3CBCB, #8F9A9A); }
  .fussteil::before { content: ''; position: absolute; top: 0; left: 50%; width: 110px; height: 7px; border-radius: 0 0 8px 8px; background: #7B8686; transform: translateX(-50%); }
  .fahrt { display: grid; grid-template-columns: 1fr auto; align-items: end; }
  .name { align-self: start; white-space: nowrap; font-size: clamp(18px, 1.5vw, 22px); font-weight: 650; }
  .jetzt { margin-bottom: 14px; text-align: right; line-height: 1.2; }
  .jetzt b { display: block; font-size: clamp(min(64px, 16vw), 7vw, 112px); font-weight: 650; font-stretch: 112%; letter-spacing: -.04em; line-height: .9; }
  .jetzt small { font-size: .36em; letter-spacing: 0; }
  .jetzt span { font-size: clamp(16px, 1.2vw, 18px); font-weight: 600; }
  .plan, .fuss { grid-column: 1 / -1; }
  .plan { position: relative; height: clamp(110px, 21vh, 210px); }
  .plan svg { display: block; width: 100%; height: 100%; overflow: visible; }
  .grund { fill: var(--blass); } .blass { opacity: .34; }
  .plan path { fill: none; stroke-linejoin: round; stroke-linecap: round; vector-effect: non-scaling-stroke; }
  .plan .rand { stroke: var(--gegen); stroke-width: 7; } .plan .spur { stroke: var(--tinte); stroke-width: 2.8; }
  em { position: absolute; width: 19px; height: 19px; margin: -9.5px; border-radius: 50%; background: var(--tinte); border: 3px solid var(--gegen); }
  .fuss { display: flex; justify-content: space-between; align-items: center; margin-top: 6px; font-size: clamp(16px, 1.2vw, 18px); font-weight: 600; }
  .zeit [data-pruef] { display: inline-block; min-width: 2.9em; }
  .fuss button { min-height: 44px; padding: 0 6px; font-weight: 600; text-decoration: underline; text-underline-offset: 5px; text-decoration-thickness: 2px; }
  .herkunft { display: flex; align-items: center; gap: 10px; width: fit-content; margin: 18px auto 0; padding: 8px 16px 8px 12px; border-radius: 10px; background: var(--platte); font-size: 17px; font-weight: 600; line-height: 1.2; }
  .herkunft svg { width: 30px; height: 20px; border-radius: 3px; }
  .schritte { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 18px clamp(24px, 3vw, 52px); padding: 20px clamp(18px, 2vw, 30px); list-style: none; }
  .schritte li { display: flex; gap: 14px; }
  .schritte i { flex: none; width: 38px; height: 38px; display: grid; place-items: center; border-radius: 50%; background: var(--tinte); color: var(--gegen); font-style: normal; font-weight: 700; font-size: 20px; }
  .schritte b { display: block; font-size: clamp(20px, 1.6vw, 24px); font-weight: 650; letter-spacing: -.02em; line-height: 38px; }
  .schritte span { display: block; font-size: clamp(16px, 1.2vw, 18px); line-height: 1.35; color: var(--tinte2); }
  @media (max-width: 1000px) { .mitte { grid-template-columns: minmax(0, 1fr); } .rechner { width: min(100% - 40px, 620px); margin-inline: auto; } .schritte { grid-template-columns: minmax(0, 1fr); } }
  @media (max-width: 760px) {
    /* Schmal kreuzt die Straße den Text, deshalb liegt dort Nebel. */
    section { padding-top: 12px; background: linear-gradient(var(--himmel), color-mix(in srgb, var(--himmel) 82%, transparent) 40%, transparent 62%); }
    .demo-link, .laden-link { display: none; } .github { padding: 8px 14px 8px 11px; }
    .text p { margin: 14px 0 20px; }
    /* Am Handy lässt sich die App nicht laden, deshalb zuerst die Anmeldung. */
    .tun :global(form) { order: -1; } .tun .knopf { flex: 1 1 100%; } .nurschmal { display: flex; } .rechner { width: calc(100% - 24px); } .fussteil { margin: 0 -12px; } .schirm { border-width: 8px; }
  }
  @media (max-width: 350px) { .github span { display: none; } .schirm { padding: 12px; } }
</style>
