// Nimmt die Bilder für die README auf: node pruefung/bilder.mjs [Zielordner]
// Vorher in ui/: npm run build. Braucht Google Chrome und ffmpeg. Alle Werte stammen aus dem Demo-Modus.
import { execFile, spawn } from 'node:child_process';
import { promisify } from 'node:util';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
const ziel = process.argv[2] ?? new URL('../../docs/bilder', import.meta.url).pathname.replaceAll('%20', ' ');
const wurzel = new URL('../ui/dist', import.meta.url).pathname.replaceAll('%20', ' ');
const tmp = mkdtempSync(`${tmpdir()}/tornante-`), PORT = 9334, WEB = 5196, ADRESSE = `http://localhost:${WEB}/?demo&tempo=30`;
mkdirSync(ziel, { recursive: true });
const schlafe = (ms) => new Promise((r) => setTimeout(r, ms));
const TYP = { html: 'text/html', js: 'text/javascript', css: 'text/css', svg: 'image/svg+xml', png: 'image/png', wasm: 'application/wasm', woff2: 'font/woff2', webmanifest: 'application/manifest+json' };
const server = createServer((q, a) => {
  const pfad = new URL(q.url, 'http://x').pathname, datei = pfad === '/' ? '/index.html' : pfad;
  try { a.writeHead(200, { 'content-type': TYP[datei.split('.').pop()] ?? 'text/plain' }).end(readFileSync(wurzel + datei)); } catch { a.writeHead(404).end(); }
});
await new Promise((r) => server.listen(WEB, r));
const chrome = spawn('/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', ['--headless=new', `--remote-debugging-port=${PORT}`, `--user-data-dir=${tmp}/profil`, '--no-first-run', '--window-size=1440,900', ADRESSE], { stdio: 'ignore' });
let ws, nr = 0;
const offen = new Map();
const cdp = (method, params = {}) => new Promise((ok) => { offen.set(++nr, ok); ws.send(JSON.stringify({ id: nr, method, params })); });
async function js(expression) {
  const { result: r } = await cdp('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? 'JS-Fehler');
  return r.result.value;
}
async function bis(muster) {
  let t;
  for (let i = 0; i < 400; i++) { if (muster.test((t = await js(`document.body?.innerText.replace(/\\s+/g," ") ?? ""`)))) return; await schlafe(50); }
  throw new Error(`${muster} nicht gesehen: ${t.slice(0, 400)}`);
}
async function klick(name) {
  if (!(await js(`(()=>{const w=[...document.querySelectorAll('dialog[open]')].pop()??document;const b=[...w.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')??b.innerText).trim().startsWith(${JSON.stringify(name)}));b?.click();return !!b})()`))) throw new Error(`Knopf „${name}“ fehlt`);
  await schlafe(150);
}
async function taste(key, code = `Key${key.toUpperCase()}`, vk = key.toUpperCase().charCodeAt(0)) {
  for (const type of ['keyDown', 'keyUp']) await cdp('Input.dispatchKeyEvent', { type, key, code, windowsVirtualKeyCode: vk, text: type === 'keyDown' && key.length === 1 ? key : undefined });
  await schlafe(150);
}
const eingabe = () => js(`document.activeElement?.blur?.()`).then(() => taste('Enter', 'Enter', 13));
const weiter = () => taste('ArrowRight', 'ArrowRight', 39);
const farbe = (value) => cdp('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value }] });
const groesse = (deviceScaleFactor) => cdp('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor, mobile: false });
const aufnahme = async (format, quality) => Buffer.from((await cdp('Page.captureScreenshot', { format, quality })).result.data, 'base64');
async function bild(name, themen = ['light', 'dark']) {
  await groesse(2);
  for (const t of themen) {
    await farbe(t);
    await schlafe(500);
    writeFileSync(`${ziel}/${name}-${t === 'light' ? 'hell' : 'dunkel'}.webp`, await aufnahme('webp', 88));
  }
  await farbe('light');
}
/** Einzelbilder sammeln und zu einem bewegten WebP verbinden. */
function film(name, fps) {
  const ordner = `${tmp}/${name}`;
  let n = 0;
  mkdirSync(ordner);
  return {
    async nimm() { writeFileSync(`${ordner}/${String(n++).padStart(4, '0')}.png`, await aufnahme('png')); },
    fertig: () => promisify(execFile)('ffmpeg', ['-y', '-loglevel', 'error', '-framerate', String(fps), '-i', `${ordner}/%04d.png`, '-vf', 'scale=1200:-1:flags=lanczos', '-c:v', 'libwebp_anim', '-quality', '72', '-compression_level', '4', '-loop', '0', `${ziel}/${name}.webp`]),
  };
}

try {
  let seite;
  for (let i = 0; i < 80 && !seite; i++) {
    await schlafe(250);
    seite = await fetch(`http://127.0.0.1:${PORT}/json`).then((r) => r.json()).then((s) => s.find((x) => x.type === 'page' && x.url.includes(String(WEB)))).catch(() => null);
  }
  ws = new WebSocket(seite.webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  ws.onmessage = ({ data }) => { const m = JSON.parse(data); offen.get(m.id)?.(m); offen.delete(m.id); };
  await cdp('Page.enable');
  await groesse(1);
  await farbe('light');
  await bis(/Trainer verbunden/);

  // Workout aussuchen, dann Start und Fahrt
  await taste('2');
  await bis(/ZWO importieren.*max 5 × 4/);
  await js(`[...document.querySelectorAll('.liste .reihe')].find(b=>/max 5 × 4/.test(b.innerText.replace(/\\s+/g,' '))).click()`);
  await bild('workouts', ['light']);
  await taste('1');
  await bis(/Losfahren/);
  await schlafe(1300);
  await bild('start');
  await groesse(1);
  await eingabe();
  await bis(/Einfahren noch/);
  await schlafe(6000);
  await weiter();
  const fahrt = film('fahrt', 12);
  for (let i = 0, t0 = Date.now(); i < 130; i++) { await fahrt.nimm(); await schlafe(Math.max(0, t0 + (i + 1) * 150 - Date.now())); }
  await bis(/Intervall \d von 5.*im Ziel/);
  await schlafe(3000);
  await bild('fahrt');
  for (let i = 0; i < 3; i++) await weiter().then(() => schlafe(4000));
  await taste('Escape', 'Escape', 27);
  await klick('Beenden');
  await bis(/gespeichert.*Ø Leistung/);
  await schlafe(1300);
  await bild('zusammenfassung', ['light']);
  await klick('Fertig');

  // Editor: einen Block in Zeitlupe ziehen
  await taste('2');
  await klick('Neues Workout');
  await bis(/Zieh einen Block/);
  await groesse(1);
  await schlafe(1300);
  const editor = film('editor', 20);
  // Der unsichtbare Browser zeigt keinen Mauszeiger; ein Punkt macht die Bewegung sichtbar.
  await js(`(()=>{const p=document.createElement('div');p.id='zeiger';p.style='position:fixed;z-index:99;width:26px;height:26px;margin:-13px;border-radius:50%;background:#1c1d1f99;border:2px solid #fff;pointer-events:none;left:-99px';document.body.append(p)})()`);
  const maus = async (type, x, y) => {
    await cdp('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' ? 'none' : 'left', buttons: type === 'mouseReleased' ? 0 : 1, clickCount: 1 });
    await js(`(()=>{const p=document.getElementById('zeiger');p.style.left='${x}px';p.style.top='${y}px'})()`);
  };
  const ziehe = async (von, ax, ay, dx, dy) => {
    const [x, y] = await js(`(()=>{const r=(${von}).getBoundingClientRect();return [r.left+r.width*${ax},r.top+r.height*${ay}]})()`);
    await maus('mousePressed', x, y);
    for (let i = 0; i < 5; i++) await editor.nimm();
    for (let i = 1; i <= 24; i++) { const s = (1 - Math.cos((Math.PI * i) / 24)) / 2; await maus('mouseMoved', x + dx * s, y + dy * s); await editor.nimm(); }
    await maus('mouseReleased', x + dx, y + dy);
    for (let i = 0; i < 12; i++) await editor.nimm();
  };
  await ziehe(`document.querySelectorAll('.block')[1]`, 0.5, 0.5, 0, -45);
  await ziehe(`document.querySelectorAll('.block')[1].querySelector('.kante')`, 0.5, 0.5, 40, 0);
  const knopf = `[...document.querySelectorAll('.palette button')].find(b=>b.innerText.includes('Anstieg'))`;
  const [dx, dy] = await js(`(()=>{const p=(${knopf}).getBoundingClientRect(),f=document.querySelector('.flaeche').getBoundingClientRect();return [f.right-20-p.left-p.width/2,f.top+140-p.top-p.height/2]})()`);
  await ziehe(knopf, 0.5, 0.5, dx, dy);
  await js(`document.getElementById('zeiger').remove()`);
  await bild('editor', ['light']);
  await taste('Escape', 'Escape', 27);
  await klick('Abbrechen').catch(() => {});
  await klick('Verwerfen').catch(() => {});

  // Anleitung für Zwift Cog und Click
  await cdp('Page.navigate', { url: ADRESSE });
  await bis(/Trainer verbunden/);
  await taste('g');
  await klick('Verbinden');
  await klick('Verbinden');
  await bis(/rechts Lenkertasten, verbunden/);
  await klick('Schließen');
  await bis(/1 von 4/);
  await klick('Weiter');
  for (const k of ['+', '+', '+']) { await js(`[...document.querySelectorAll('dialog[open] g[role=button]')].find(g=>g.getAttribute('aria-label')==='Demo-Taste ${k}').dispatchEvent(new MouseEvent('click',{bubbles:true}))`); await schlafe(250); }
  await bild('click', ['light']);
  await Promise.all([fahrt.fertig(), editor.fertig()]); // erst jetzt, sonst liefe die Fahrt weiter
  console.log(`Bilder in ${ziel}`);
} catch (e) {
  console.error(`✗ ${e.message}`);
  if (ws) writeFileSync(`${tmp}/fehler.png`, await aufnahme('png'));
  console.error(`${tmp}/fehler.png`);
  process.exitCode = 1;
} finally {
  chrome.kill();
  if (!process.exitCode) await schlafe(500).then(() => rmSync(tmp, { recursive: true, force: true })).catch(() => {});
  process.exit();
}
