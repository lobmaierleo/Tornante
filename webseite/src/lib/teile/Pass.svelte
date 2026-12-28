<script lang="ts">
  // Der Pass hinter der Seite. Ganz oben auf der Seite liegt das Tal, beim Hinunterscrollen wandert der Blick bergauf und eine Linie fährt mit.
  // Die Abschnitte der Strecke tragen `data-kehre`; ihre Mitte bestimmt, wann die Linie an der Tafel ankommt.
  import { onMount } from 'svelte';
  import { asset } from '$app/paths';
  import { anteilVon, punktBei, sicht, stand, type Marke } from '../fahrt.ts';
  import pass from '../pass.json' with { type: 'json' };

  const { breite: B, hoehe: H, strasse, kehren, nebel } = pass, gipfel = strasse[strasse.length - 1];
  const verlauf = nebel.flatMap(([kuppe, dicht, klar]) => [[klar, 1], [dicht, 0], [kuppe, 0], [kuppe, 1]]).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  let buehne: HTMLElement, bild: HTMLElement, spur: SVGPathElement, punkt: SVGCircleElement;

  onMount(() => {
    const strecke = buehne.parentElement!, ruhig = matchMedia('(prefers-reduced-motion: reduce)');
    let marken: Marke[] = [], hoch = 1000, breit = B, bestellt = 0;
    function vermesse() {
      const fb = buehne.clientWidth, fh = buehne.clientHeight, s = Math.max(fb / B, fh / 1000), oben = strecke.getBoundingClientRect().top + scrollY;
      hoch = fh / s; breit = fb / s;
      const tafel = fb > 760 ? 0.27 : 0.34; // schmal liegt die freie Fläche zwischen Text und Karte tiefer
      const mitte = (e: Element) => { const r = e.getBoundingClientRect(); return r.top + r.height / 2 + scrollY - fh / 2; };
      const ende = oben + strecke.clientHeight - fh;
      marken = [
        { bei: oben, anteil: 0.03, x: 1130, y: H },
        ...kehren.map((k, i) => ({ bei: mitte(strecke.querySelector(`[data-kehre="${i + 1}"]`)!), anteil: anteilVon(strasse, k), x: strasse[k][0], y: strasse[k][1] - hoch * tafel })),
        { bei: ende - fh * 0.75, anteil: 1, x: gipfel[0], y: gipfel[1] - hoch * 0.5 },
        { bei: ende, anteil: 1, x: gipfel[0], y: 0 },
      ];
      zeichne();
    }
    function zeichne() {
      bestellt = 0;
      const { anteil, x, y } = stand(marken, scrollY, ruhig.matches), p = punktBei(strasse, ruhig.matches ? 1 : anteil);
      const links = Math.min(B - breit, Math.max(0, x - breit * 0.68)), oben = Math.min(H - hoch, Math.max(0, y));
      bild.style.transform = `translate3d(${(-links / B) * 100}%,${(-oben / H) * 100}%,0)`;
      // Nur das gefahrene Stück zeichnen; eine Strichelung über die ganze Länge stellt WebKit falsch dar.
      spur.setAttribute('d', `M${strasse.slice(0, p.index + 1).map((q) => q.join(' ')).join('L')}L${p.x.toFixed(1)} ${p.y.toFixed(1)}`);
      punkt.style.opacity = String(sicht(nebel, p.y));
      punkt.style.display = ruhig.matches ? 'none' : '';
      punkt.setAttribute('cx', p.x.toFixed(1)); punkt.setAttribute('cy', p.y.toFixed(1));
    }
    const bestelle = () => { bestellt ||= requestAnimationFrame(zeichne); };
    const groesse = new ResizeObserver(vermesse);
    groesse.observe(strecke); groesse.observe(buehne);
    addEventListener('scroll', bestelle, { passive: true });
    ruhig.addEventListener('change', zeichne);
    return () => { groesse.disconnect(); cancelAnimationFrame(bestellt); removeEventListener('scroll', bestelle); ruhig.removeEventListener('change', zeichne); };
  });
</script>

<div class="buehne" bind:this={buehne} aria-hidden="true">
  <div class="bild" data-pruef="pass" bind:this={bild}>
    <picture><source media="(prefers-color-scheme: dark)" srcset={asset('passfahrt-dunkel.svg')} /><img src={asset('passfahrt-hell.svg')} alt="" fetchpriority="high" /></picture>
    <svg viewBox="0 0 {B} {H}">
      <defs><linearGradient id="nebel" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="0" y2={H}>{#each verlauf as [y, da]}<stop offset={y / H} stop-opacity={da} />{/each}</linearGradient></defs>
      <path class="spur" data-pruef="spur" bind:this={spur} />
      {#each kehren as k, i}
        <g class="tafel" transform="translate({strasse[k][0] + 34} {strasse[k][1] + 4})"><path d="M0 4V-34" /><rect x="-19" y="-76" width="38" height="43" rx="4" /><text y="-45">{i + 1}</text></g>
      {/each}
      <circle r="11" bind:this={punkt} style="display:none" />
    </svg>
  </div>
</div>

<style>
  .buehne { position: sticky; top: 0; height: 100vh; height: 100lvh; overflow: hidden; pointer-events: none; }
  /* Ein Fenster ist 1600 breit und 1000 hoch und wird immer ganz gefüllt; ohne JavaScript bleibt das Tal stehen. */
  .bild { position: absolute; top: 0; left: 0; width: max(100vw, 160lvh); aspect-ratio: 1600 / 5500; transform: translate3d(0, calc(-100% + 100lvh), 0); }
  .bild :is(img, svg) { position: absolute; inset: 0; width: 100%; height: 100%; }
  .spur { fill: none; stroke-linejoin: round; stroke-linecap: round; }
  .spur { stroke: url(#nebel); stroke-width: 5; }
  stop { stop-color: var(--tinte); }
  circle { fill: var(--tinte); stroke: var(--himmel); stroke-width: 4; }
  .tafel path { stroke: var(--tinte); stroke-width: 3.5; }
  .tafel rect { fill: var(--platte); stroke: var(--tinte); stroke-width: 3.5; }
  .tafel text { font: 700 29px var(--schrift); text-anchor: middle; fill: var(--tinte); }
  @media (max-width: 760px) { .bild { opacity: .72; } }
</style>
