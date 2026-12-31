// Handy, Tablet und Fernseher in Chrome: node pruefung/formate.mjs <Ausgabeordner>. Vorher in ui/: npm run build.
// Prüft in der Demo, dass nichts übersteht und „Pause“ immer erreichbar ist, und fährt am Fernseher nur mit der Fernbedienung.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
const aus = process.argv[2] ?? 'ausgabe', wurzel = new URL('../ui/dist', import.meta.url).pathname.replaceAll('%20', ' ');
mkdirSync(aus, { recursive: true });
const CHROME = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/usr/bin/google-chrome', '/opt/pw-browsers/chromium'].find((p) => p && existsSync(p));
const FORMATE = { 'handy-hoch': [390, 844], 'handy-klein': [360, 640], 'handy-quer': [844, 390], 'tablet-hoch': [768, 1024], 'tablet-quer': [1024, 768], fernseher: [1280, 720],
  // iPhone und iPad gibt es nur quer. Die dritte Zahl ist der Platz für die Kamera links und rechts, die vierte der für den Balken unten.
  'iphone-se': [667, 375, 0, 0], 'iphone': [844, 390, 47, 21], 'iphone-max': [956, 440, 62, 21], 'ipad-klein': [1080, 810, 0, 0], 'ipad-mini': [1133, 744, 0, 20], 'ipad': [1210, 834, 0, 20], 'ipad-gross': [1376, 1032, 0, 20] };
const TYP = { html: 'text/html', js: 'text/javascript', css: 'text/css', svg: 'image/svg+xml', wasm: 'application/wasm', woff2: 'font/woff2' };
const server = createServer((q, a) => {
  const pfad = new URL(q.url, 'http://x').pathname, datei = pfad === '/' ? '/index.html' : pfad;
  try { a.writeHead(200, { 'content-type': TYP[datei.split('.').pop()] ?? 'text/plain' }).end(readFileSync(wurzel + datei)); } catch { a.writeHead(404).end(); }
});
await new Promise((r) => server.listen(0, r));
const profil = mkdtempSync(`${tmpdir()}/tornante-`), schlafe = (ms) => new Promise((r) => setTimeout(r, ms));
const chrome = spawn(CHROME, ['--headless=new', '--no-sandbox', '--remote-debugging-port=0', `--user-data-dir=${profil}`, '--no-first-run', '--accept-lang=de-DE', '--lang=de-DE', 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
const adresse = await new Promise((ok, f) => { let s = ''; chrome.stderr.on('data', (d) => { s += d; const m = s.match(/ws:\/\/\S+/); if (m) ok(m[0]); }); chrome.on('exit', () => f(new Error(`Chrome endet: ${s}`))); });

// Jedes Format bekommt ein eigenes Profil: Die App läuft nur einmal je Speicher.
const zentrale = new WebSocket(adresse), antworten = new Map();
await new Promise((r) => (zentrale.onopen = r));
zentrale.onmessage = ({ data }) => { const m = JSON.parse(data); antworten.get(m.id)?.(m.result); };
const frage = (method, params = {}) => new Promise((ok) => { const id = antworten.size + 1; antworten.set(id, ok); zentrale.send(JSON.stringify({ id, method, params })); });

async function seite(name, breite, hoehe, seitlich = 0, unten = 0) {
  const tv = name === 'fernseher';
  const { browserContextId } = await frage('Target.createBrowserContext');
  const { targetId } = await frage('Target.createTarget', { url: 'about:blank', browserContextId, width: breite, height: hoehe });
  const ws = new WebSocket(`ws://${new URL(adresse).host}/devtools/page/${targetId}`), offen = new Map();
  let nr = 0;
  const fehler = [];
  await new Promise((r) => (ws.onopen = r));
  ws.onmessage = ({ data }) => { const m = JSON.parse(data); if (m.id) offen.get(m.id)?.(m); if (m.method === 'Runtime.exceptionThrown') fehler.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text); };
  const cdp = (method, params = {}) => new Promise((ok, f) => { const frist = setTimeout(() => f(new Error(`${name}: ${method} antwortet nicht`)), 15_000); offen.set(++nr, (m) => { clearTimeout(frist); ok(m); }); ws.send(JSON.stringify({ id: nr, method, params })); });
  const js = async (expression) => { const r = await cdp('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }); if (r.result.exceptionDetails) throw new Error(`${name}: ${r.result.exceptionDetails.exception?.description}`); return r.result.result.value; };
  const bis = async (ausdruck, was, ms = 15_000) => { for (const ende = Date.now() + ms; Date.now() < ende; await schlafe(60)) if (await js(ausdruck)) return; await bild('fehler'); throw new Error(`${name}: ${was} nicht gesehen. ${(await js("document.body?.innerText??''")).replace(/\s+/g, ' ').slice(0, 300)}`); };
  const text = (muster) => `${muster}.test((document.body?.innerText??'').replace(/\\s+/g,' '))`;
  const bild = async (was) => writeFileSync(`${aus}/${name}-${was}.png`, Buffer.from((await cdp('Page.captureScreenshot', { format: 'png' })).result.data, 'base64'));
  const taste = async (key, code) => { for (const type of ['keyDown', 'keyUp']) await cdp('Input.dispatchKeyEvent', { type, key, code: key, windowsVirtualKeyCode: code, text: key === 'Enter' && type === 'keyDown' ? '\r' : undefined }); await schlafe(120); };
  const klick = (n) => js(`(()=>{const w=[...document.querySelectorAll('dialog[open]')].pop()??document,b=[...w.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')??b.innerText).trim().startsWith(${JSON.stringify(n)}));if(!b)throw new Error('Knopf fehlt: '+${JSON.stringify(n)});b.click()})()`).then(() => schlafe(150));
  const passt = async (was) => {
    const u = await js('document.documentElement.scrollWidth-innerWidth');
    if (u > 0) throw new Error(`${name}, ${was}: ragt ${u} px über den Rand`);
  };
  await cdp('Page.enable'); await cdp('Runtime.enable');
  await cdp('Emulation.setDeviceMetricsOverride', { width: breite, height: hoehe, deviceScaleFactor: 1, mobile: !tv });
  if (seitlich || unten) await cdp('Emulation.setSafeAreaInsetsOverride', { insets: { left: seitlich, right: seitlich, bottom: unten } });
  if (!tv) await cdp('Emulation.setTouchEmulationEnabled', { enabled: true });
  await cdp('Page.navigate', { url: `http://localhost:${server.address().port}/?demo&tempo=10${tv ? '&tv' : ''}` });
  await bis(text(/Losfahren/), 'Start');
  await schlafe(400);
  await passt('Start'); await bild('start');
  if (tv) {
    await bis(`document.activeElement.innerText.includes('Losfahren')`, 'Marke auf Losfahren');
    await taste('ArrowRight', 39);
    if (!(await js(`document.activeElement.innerText.includes('Frei fahren')`))) throw new Error('Steuerkreuz rechts trifft „Frei fahren“ nicht');
    await taste('ArrowLeft', 37);
    await taste('Enter', 13);
  } else await klick('Losfahren');
  await bis(text(/Einfahren.*noch im Abschnitt/), 'Fahrt');
  await schlafe(600);
  await passt('Fahrt'); await bild('fahrt');
  const lage = await js(`(()=>{const r=(s)=>{const b=document.querySelector(s).getBoundingClientRect();return [b.left,b.top,b.right,b.bottom]};return {pause:r('.pause'),watt:r('.gross'),hoehe:document.documentElement.scrollHeight-innerHeight,werte:[...document.querySelectorAll('.wert b')].map(b=>b.getBoundingClientRect()).some(b=>b.right>innerWidth||b.left<0)}})()`);
  const drin = ([l, o, r, u]) => l >= 0 && o >= 0 && r <= breite && u <= hoehe;
  if (!drin(lage.pause) || !drin(lage.watt) || lage.werte || lage.hoehe > 0) throw new Error(`${name}: Fahrt passt nicht ins Bild ${JSON.stringify(lage)}`);
  if (tv) {
    // Nach der Ruhezeit pausiert OK sofort, der Pfeil nach rechts überspringt nichts.
    await bis(`document.activeElement.matches('.pause')`, 'Marke auf Pause');
    const titel = await js(`document.querySelector('.kopf').innerText`);
    await taste('Enter', 13); await bis(text(/Pausiert/), 'Pause');
    await taste('Enter', 13); await bis(`!${text(/Pausiert/)}`, 'Weiter');
    await taste('ArrowRight', 39);
    if (!(await js(`document.querySelector('.kopf').innerText`)).startsWith(titel.split('\n')[0].slice(0, 6))) throw new Error('Pfeil hat übersprungen');
    if (!(await js('tornanteZurueck()'))) throw new Error('Zurück ohne Wirkung');
    await bis(text(/Fahrt beenden\?/), 'Rückfrage');
    await bis(`document.activeElement.closest('dialog') && document.activeElement.matches('.haupt')`, 'Marke in der Rückfrage');
    await bild('beenden');
    await taste('Enter', 13);
  } else { await js('tornanteZurueck()'); await schlafe(200); await bild('beenden'); await klick('Beenden'); }
  await bis(text(/Ø Leistung/), 'Zusammenfassung');
  await schlafe(400); await passt('Zusammenfassung'); await bild('einheit');
  await js('tornanteZurueck()');
  for (const s of ['Workouts', 'Verlauf', 'Profil']) { await klick(s); await schlafe(400); await passt(s); await bild(s.toLowerCase()); }
  await klick('Workouts'); await klick('Neues Workout'); await schlafe(400); await passt('Editor'); await bild('editor');
  if (fehler.length) throw new Error(`${name}: ${fehler.join('; ')}`);
  ws.close();
  console.log(`✓ ${name} ${breite} × ${hoehe}`);
}
let gut = true;
try {
  const liste = Object.entries(FORMATE).filter(([n]) => !process.argv[3] || n === process.argv[3]);
  // Drei zugleich
  await Promise.all([0, 1, 2].map(async () => { for (let f; (f = liste.shift());) await seite(f[0], ...f[1]).catch((e) => { gut = false; console.error(`✗ ${e.message}`); }); }));
} finally {
  chrome.removeAllListeners('exit'); chrome.kill(); server.close(); await schlafe(300);
  rmSync(profil, { recursive: true, force: true, maxRetries: 5 });
}
console.log(gut ? 'BESTANDEN' : 'FEHLGESCHLAGEN');
process.exit(gut ? 0 : 1);
