// Sammelt die Texte der Fernsehoberfläche für alle Sprachen: node appletv/texte.mjs <Ziel>. Ohne Ziel wird nur geprüft.
// Was die andere Oberfläche schon übersetzt, kommt von dort; nur Neues steht in texte.json.
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
const KUERZEL = ['en', 'fr', 'it', 'es'], hier = new URL('.', import.meta.url), eigene = JSON.parse(readFileSync(new URL('texte.json', hier)));
const da = {};
for (const s of KUERZEL) da[s] = (await import(new URL(`../ui/src/sprachen/${s}.ts`, hier)))[s];
const swift = readdirSync(new URL('Tornante/', hier)).filter((d) => d.endsWith('.swift')).map((d) => readFileSync(new URL(`Tornante/${d}`, hier), 'utf8')).join('\n');
const benutzt = new Set([...swift.matchAll(/(?<![\w.])t\("((?:[^"\\]|\\.)*)"/g)].map((m) => m[1]));
for (const tafel of swift.matchAll(/^let (?:ARTEN|MODI|GRUENDE) = \[(.*)\]$/gm)) for (const m of tafel[1].matchAll(/: "([^"]*)"/g)) benutzt.add(m[1]);
const aus = {}, fehlt = [];
for (const t of benutzt) {
  const u = KUERZEL.map((s, i) => da[s][t] ?? eigene[t]?.[i]);
  if (u.some((x) => !x)) fehlt.push(t); else aus[t] = Object.fromEntries(KUERZEL.map((s, i) => [s, u[i]]));
}
for (const t of Object.keys(eigene)) if (!benutzt.has(t) || t in da.en) fehlt.push(`überflüssig in texte.json: ${t}`);
if (fehlt.length) { console.error(`error: Texte am Apple TV:\n${fehlt.join('\n')}`); process.exit(1); }
if (process.argv[2]) writeFileSync(process.argv[2], JSON.stringify(aus));
console.log(`✓ ${benutzt.size} Texte am Apple TV`);
