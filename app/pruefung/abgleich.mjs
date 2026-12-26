// Vergleicht den Kern nativ und als WebAssembly: gleiche Eingaben, jede Antwort Byte für Byte.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
const wurzel = new URL('..', import.meta.url).pathname.replaceAll('%20', ' ');
const nativ = `${wurzel}target/release/examples/abgleich`;
const cargo = (...a) => execFileSync('cargo', ['build', '-q', '--release', ...a], { cwd: wurzel, stdio: 'inherit' });
cargo('-p', 'kern', '--example', 'abgleich');
cargo('-p', 'kern-wasm', '--target', 'wasm32-unknown-unknown');
const viel = { maxBuffer: 2 ** 31 - 1 };
const eingaben = execFileSync(nativ, ['eingaben'], viel);
const soll = execFileSync(nativ, [], { input: eingaben, ...viel });

const { instance } = await WebAssembly.instantiate(readFileSync(`${wurzel}target/wasm32-unknown-unknown/release/kern_wasm.wasm`));
const k = instance.exports, enc = new TextEncoder();
let ort = 0, zeilen = 0;
for (const zeile of eingaben.toString().split('\n')) {
  if (!zeile) continue;
  const [jetzt, unix, text] = zeile.split('\t');
  const e = enc.encode(text), p = k.platz(e.length);
  new Uint8Array(k.memory.buffer, p, e.length).set(e);
  const n = k.aufruf(+jetzt, +unix);
  const ist = Buffer.from(k.memory.buffer, k.puffer(), n);
  if (soll.compare(ist, 0, n, ort, ort + n) !== 0 || soll[ort + n] !== 10) {
    console.error(`Abweichung in Antwort ${zeilen + 1} auf ${text.slice(0, 80)}`);
    process.exit(1);
  }
  ort += n + 1;
  zeilen++;
}
if (ort !== soll.length) { console.error('Unterschiedlich viele Antworten'); process.exit(1); }
console.log(`Nativ und WebAssembly identisch: ${zeilen} Antworten, ${(ort / 1e6).toFixed(1)} MB`);
