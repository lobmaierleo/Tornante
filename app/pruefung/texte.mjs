// Findet Texte der Oberfläche, die an der Übersetzung vorbeigehen, unbenutzte Schlüssel und falsche Platzhalter: node pruefung/texte.mjs
// Dass keiner Sprache ein Text fehlt, prüft schon `npm run check`; die Texte des Kerns prüft ein Test in kern/src/sprache.rs.
import { readdirSync, readFileSync } from 'node:fs';
import { parse } from '../ui/node_modules/svelte/src/compiler/index.js';

const wurzel = new URL('../ui/src/', import.meta.url), lies = (d) => readFileSync(new URL(d, wurzel), 'utf8');
const sprachen = {};
for (const s of ['en', 'fr', 'it', 'es']) sprachen[s] = (await import(new URL(`sprachen/${s}.ts`, wurzel)))[s];
const schluessel = Object.keys(sprachen.en), fehler = [];
// Eigennamen, Einheiten und Tasten heißen überall gleich.
const GLEICH = /^(Tornante|Zwift Click|Cog|ERG|FTP|W|rpm|bpm|min|km|mi|kJ|kg|lb|Ø|W\/kg|°C|% FTP|Click:|A|Alt|(: )?github\.com\/lobmaierleo\/Tornante)$/;
const SICHTBAR = ['aria-label', 'title', 'placeholder', 'titel', 'alt', 'label'];

const dateien = readdirSync(wurzel, { recursive: true }).map((d) => String(d).replaceAll('\\', '/')).filter((d) => /\.(svelte|ts)$/.test(d) && !d.startsWith('sprachen/'));
let alles = '';
for (const datei of dateien) {
  const quelle = lies(datei);
  alles += quelle;
  const melde = (text, ab) => {
    const t = text.replace(/\s+/g, ' ').trim().replace(/^[\s,.;:()×+−%]+|[\s,.;()×+−%]+$/g, '');
    if (/\p{L}/u.test(t) && !GLEICH.test(t)) fehler.push(`${datei}:${quelle.slice(0, ab).split('\n').length}: nicht übersetzt: „${t}“`);
  };
  const literal = (n) => {
    // In Ausdrücken fallen feste Texte an Umlauten oder an Großbuchstabe plus Leerzeichen auf.
    const t = typeof n.value === 'string' ? n.value : n.value?.cooked;
    if (t && !schluessel.includes(t) && (/[äöüßÄÖÜ„]/.test(t) || /(^| )\p{Lu}\p{Ll}+ \p{L}/u.test(t))) melde(t, n.start);
  };
  const gehe = (n, imTag) => {
    if (!n || typeof n !== 'object') return;
    if (Array.isArray(n)) return n.forEach((x) => gehe(x, imTag));
    if (n.type === 'Text') { if (!imTag) melde(n.data, n.start); return; }
    if (n.type === 'Attribute') {
      for (const w of [n.value].flat()) if (w?.type === 'Text') { if (SICHTBAR.includes(n.name)) melde(w.data, w.start); } else if (n.name !== 'style' && n.name !== 'd') gehe(w, true);
      return;
    }
    if (n.type === 'Literal' || n.type === 'TemplateElement') return literal(n);
    if (n.type === 'ImportDeclaration' || n.type === 'StyleSheet' || n.type === 'StyleDirective') return;
    for (const [k, v] of Object.entries(n)) if (k !== 'parent' && k !== 'css') gehe(v, false);
  };
  if (datei.endsWith('.svelte')) gehe(parse(quelle, { modern: true }));
  else for (const m of quelle.replace(/\/\/.*|\/\*[^]*?\*\//g, (x) => x.replace(/[^\n]/g, ' ')).matchAll(/'([^'\n]*)'|`([^`]*)`/g)) if (datei !== 'sprache.svelte.ts') literal({ value: m[1] ?? m[2], start: m.index });
}
const platzhalter = (t) => (t.match(/\{\w+\}|<\/?b>/g) ?? []).sort().join();
for (const k of schluessel) {
  if (!alles.includes(`'${k.replaceAll("'", "\\'")}'`)) fehler.push(`Schlüssel unbenutzt: „${k}“`);
  for (const [s, texte] of Object.entries(sprachen)) if (platzhalter(texte[k]) !== platzhalter(k)) fehler.push(`${s}: andere Platzhalter in „${k}“`);
}
if (fehler.length) { console.error(fehler.join('\n')); process.exit(1); }
console.log(`✓ ${schluessel.length} Texte in ${Object.keys(sprachen).length + 1} Sprachen`);
