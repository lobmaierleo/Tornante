// Geht die Demo in jeder Sprache durch: node pruefung/sprachen.mjs <Ausgabeordner> [Sprachen, etwa fr es]
// Vorher in ui/: npm run build. Jede Sprache läuft in einem eigenen Tab mit eigenem Speicher und passender Systemsprache.
// Gesucht werden deutsche Reste und Texte, die in einer Sprache nicht in ihren Platz passen, auf Deutsch aber schon.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { en } from '../ui/src/sprachen/en.ts';
const aus = process.argv[2] ?? 'ausgabe', nur = process.argv.slice(3), PORT = 9335, WEB = 5195;
const wurzel = new URL('../ui/dist', import.meta.url).pathname.replaceAll('%20', ' ');
rmSync(`${aus}/sprachen-profil`, { recursive: true, force: true });
mkdirSync(aus, { recursive: true });
const schlafe = (ms) => new Promise((r) => setTimeout(r, ms));
const TYP = { html: 'text/html', js: 'text/javascript', css: 'text/css', svg: 'image/svg+xml', png: 'image/png', wasm: 'application/wasm', woff2: 'font/woff2', webmanifest: 'application/manifest+json' };
const server = createServer((q, a) => {
  const pfad = new URL(q.url, 'http://x').pathname, datei = pfad === '/' ? '/index.html' : pfad;
  try { a.writeHead(200, { 'content-type': TYP[datei.split('.').pop()] ?? 'text/plain' }).end(readFileSync(wurzel + datei)); } catch { a.writeHead(404).end(); }
});
await new Promise((r) => server.listen(WEB, r));
const CHROME = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/usr/bin/google-chrome', '/opt/pw-browsers/chromium'].find((p) => p && existsSync(p));
const chrome = spawn(CHROME, ['--headless=new', '--no-sandbox', `--remote-debugging-port=${PORT}`, `--user-data-dir=${aus}/sprachen-profil`, '--no-first-run', 'about:blank'], { stdio: 'ignore' });
const offen = new Map(), fehler = [];
let ws, nr = 0;
const cdp = (method, params = {}, sessionId) => new Promise((ok, f) => {
  const frist = setTimeout(() => f(new Error(`${method} antwortet nicht`)), 20_000);
  offen.set(++nr, (m) => { clearTimeout(frist); m.error ? f(new Error(`${method}: ${m.error.message}`)) : ok(m.result); });
  ws.send(JSON.stringify({ id: nr, method, params, sessionId }));
});
// Läuft in der Seite: liefert sichtbare Texte und alles, was über seinen Platz ragt.
const SCHAU = `(()=>{const w=[...document.querySelectorAll('dialog[open]')].pop()??document.body,texte=[],ragt=[];
  const sicht=(e)=>e.getClientRects().length&&getComputedStyle(e).visibility!=='hidden';
  const lauf=document.createTreeWalker(w,NodeFilter.SHOW_TEXT);
  for(let n;(n=lauf.nextNode());)if(n.data.trim()&&sicht(n.parentElement))texte.push(n.data.replace(/\\s+/g,' ').trim());
  for(const e of w.querySelectorAll('[aria-label],[title],[placeholder]'))for(const a of ['aria-label','title','placeholder'])if(e.getAttribute(a))texte.push(e.getAttribute(a));
  const wo=(e)=>{const p=[];for(let x=e;x&&x!==w;x=x.parentElement)p.unshift(x.tagName.toLowerCase()+(x.classList[0]&&!x.classList[0].startsWith('svelte')?'.'+x.classList[0]:''));return p.slice(-4).join(' ')};
  for(const e of w.querySelectorAll('button,label,h1,h2,h3,p,dt,dd,th,td,span,small,b,summary,select,text')){if(!sicht(e)||e.closest('.flaeche,.achse,.nurvorlesen,.pass,.hilfe'))continue;
    const r=e.getBoundingClientRect();
    if(r.right>innerWidth+1||r.left<-1)ragt.push('Rand: '+wo(e)+' „'+(e.textContent||'').trim().slice(0,50)+'“');
    else if(e.scrollWidth>e.clientWidth+1&&e.clientWidth&&getComputedStyle(e).display!=='inline')ragt.push('Platz: '+wo(e)+' „'+(e.textContent||'').trim().slice(0,50)+'“');}
  const d=w.tagName==='DIALOG'?w:document.scrollingElement;if(d.scrollWidth>d.clientWidth+1){const g=d.getBoundingClientRect().left+d.clientLeft+d.clientWidth-d.scrollLeft;
    ragt.push('Seite rollt seitwärts, '+d.scrollWidth+' statt '+d.clientWidth+' px: '+[...d.querySelectorAll('*')].filter((e)=>e.getBoundingClientRect().right>g+1).slice(-3).map(wo).join(', '));}
  return{texte,ragt}})()`;
const TASTEN = { Escape: 27, Enter: 13 };

async function geheDurch(code, system) {
  const { browserContextId } = await cdp('Target.createBrowserContext'), { targetId } = await cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await cdp('Target.attachToTarget', { targetId, flatten: true });
  const c = (m, p) => cdp(m, p, sessionId), befunde = {};
  const js = async (expression) => {
    const { result, exceptionDetails: x } = await c('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (x) throw new Error(`${code}: ${x.exception?.description ?? x.text}`);
    return result.value;
  };
  const da = async (bedingung, was) => { for (let i = 0; i < 160; i++) { if (await js(`!!(${bedingung})`)) return; await schlafe(50); } await bild('fehler'); throw new Error(`${code}: ${was} nicht gesehen`); };
  const klick = async (auswahl) => { await da(`document.querySelector(${JSON.stringify(auswahl)})`, auswahl); await js(`document.querySelector(${JSON.stringify(auswahl)}).click()`); await schlafe(120); };
  const taste = async (key) => { for (const type of ['keyDown', 'keyUp']) await c('Input.dispatchKeyEvent', { type, key, windowsVirtualKeyCode: TASTEN[key] ?? key.toUpperCase().charCodeAt(0), text: type === 'keyDown' && key.length === 1 ? key : undefined }); await schlafe(150); };
  const groesse = (width, height) => c('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  const bild = async (name) => writeFileSync(`${aus}/${code}-${name}.png`, Buffer.from((await c('Page.captureScreenshot', { format: 'png' })).data, 'base64'));
  const schau = async (name) => {
    for (const [b, h] of [[1440, 900], [720, 640], [360, 780]]) {
      await groesse(b, h);
      await schlafe(150);
      // Erst das Bild: Es erzwingt einen gezeichneten Stand, und erst dann hat die Fahrt ihre Schrift an die neue Größe angepasst.
      await bild(`${name}-${b}`);
      befunde[`${name} ${b}`] = await js(SCHAU);
    }
    await groesse(1440, 900);
  };
  await c('Runtime.enable');
  const { userAgent } = await cdp('Browser.getVersion');
  await c('Emulation.setUserAgentOverride', { userAgent, acceptLanguage: system });
  await groesse(1440, 900);
  await c('Page.navigate', { url: `http://localhost:${WEB}/?demo&tempo=20` });
  await da(`document.querySelector('main .haupt')`, 'Startseite');
  // Feste Rollbalken wie unter Windows und mit Maus am Mac: Sie nehmen Platz weg, und überall wird dasselbe gemessen.
  await js(`document.head.append(Object.assign(document.createElement('style'), { textContent: '::-webkit-scrollbar{width:15px;height:15px}::-webkit-scrollbar-thumb{background:#8888}' }))`);
  if ((await js('document.documentElement.lang')) !== code) throw new Error(`${code}: Systemsprache ${system} ergibt ${await js('document.documentElement.lang')}`);
  await schau('start');
  await taste('g'); await schau('geraete');
  await js(`[...document.querySelectorAll('dialog[open] .liste .akzent')].forEach((b) => b.click())`);
  await taste('Escape');
  await da(`document.querySelector('dialog[open] figure')`, 'Anleitung');
  for (let i = 1; i <= 4; i++) { await schau(`click${i}`); await klick('dialog[open] .fuss .haupt'); }
  await klick('nav button:nth-child(2)'); await da(`document.querySelector('.reihe')`, 'Liste'); await schau('workouts');
  await klick('.filter > .leise'); await schau('gruppe'); await taste('Escape');
  await klick('.teil section .haupt ~ .platte'); await da(`document.querySelector('[data-k]')`, 'Editor'); await klick('[data-k]');
  await js(`document.querySelector('[data-k]').focus(); document.querySelector('details').open = true`); await schau('editor');
  await taste('Escape');
  await klick('.kopfleiste .rechts button:last-child'); await da(`document.querySelector('[data-feld=sprache]')`, 'Profil'); await schau('profil');
  await klick('nav button:nth-child(1)'); await klick('main .haupt'); await da(`document.querySelector('.steuer')`, 'Fahrt');
  await klick('.mehrzeile button'); await schlafe(1500); await schau('fahrt');
  await klick('.steuer .wahl > button'); await schau('betriebsart'); await taste('Escape');
  await schlafe(1500);
  await taste('Escape'); await schau('beenden'); await klick('dialog[open] .haupt');
  await da(`document.querySelector('.fuss .haupt')`, 'Zusammenfassung'); await js(`document.querySelector('details').open = true`); await schau('einheit');
  await klick('.fuss .haupt'); await klick('nav button:nth-child(3)'); await da(`document.querySelector('.reihe')`, 'Verlauf'); await schau('verlauf');
  // Umschalten im Profil wirkt sofort und überall.
  const andere = code === 'fr' ? 'it' : 'fr';
  await klick('.kopfleiste .rechts button:last-child');
  await js(`{const s=document.querySelector('[data-feld=sprache]');s.value='${andere}';s.dispatchEvent(new Event('change',{bubbles:true}))}`);
  await da(`document.documentElement.lang==='${andere}'&&document.querySelector('nav button').innerText==='${andere === 'fr' ? 'Accueil' : 'Home'}'`, 'Umschalten');
  return befunde;
}

try {
  let adresse;
  for (let i = 0; i < 80 && !adresse; i++) { await schlafe(200); adresse = await fetch(`http://127.0.0.1:${PORT}/json/version`).then((r) => r.json()).then((x) => x.webSocketDebuggerUrl, () => null); }
  ws = new WebSocket(adresse);
  await new Promise((r) => (ws.onopen = r));
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) { offen.get(m.id)?.(m); offen.delete(m.id); }
    if (m.method === 'Runtime.exceptionThrown') fehler.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
  };
  const SYSTEM = { de: 'de-AT', en: 'en-US', fr: 'fr-FR', it: 'it-IT', es: 'es-ES' };
  const alle = Object.fromEntries(await Promise.all(Object.entries(SYSTEM).filter(([c]) => c === 'de' || !nur.length || nur.includes(c)).map(async ([c, s]) => [c, await geheDurch(c, s)])));
  const ort = (r) => r.replace(/ „.*|, \d+ statt.*/, '');
  for (const code of Object.keys(alle).filter((c) => c !== 'de')) {
    const { [code]: ziel } = await import(`../ui/src/sprachen/${code}.ts`), erlaubt = new Set(Object.values(ziel));
    const deutsch = new Set(Object.keys(en).map((k) => k.replace(/#.*/, '')).filter((k) => !erlaubt.has(k)));
    for (const [seite, { texte, ragt }] of Object.entries(alle[code])) {
      for (const t of new Set(texte)) if (deutsch.has(t) || (/[äöüßÄÖÜ„]/.test(t) && !['Deutsch', 'Die Passhöhe'].includes(t) && !(code === 'es' && /[äöß]/.test(t) === false))) fehler.push(`${code} ${seite}: deutsch: „${t}“`);
      const schonDeutsch = new Set(alle.de[seite].ragt.map(ort));
      for (const r of new Set(ragt)) if (!schonDeutsch.has(ort(r))) fehler.push(`${code} ${seite}: ${r}`);
    }
  }
  for (const [seite, { ragt }] of Object.entries(alle.de)) if (process.env.ALLES) for (const r of new Set(ragt)) console.log(`de ${seite}: ${r}`);
  if (fehler.length) throw new Error(fehler.join('\n'));
  console.log(`✓ Demo in ${Object.keys(alle).length} Sprachen, je ${Object.keys(alle.de).length} Bilder: Systemsprache, keine deutschen Reste, alles passt, Umschalten wirkt sofort`);
} catch (e) {
  console.error(`✗ ${e.message}`);
  process.exitCode = 1;
} finally {
  chrome.kill();
  setTimeout(() => process.exit(), 300);
}
