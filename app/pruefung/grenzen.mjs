// Schwierige Fälle in Chrome: node pruefung/grenzen.mjs <Ausgabeordner> [Muster für Fall oder Format]. Vorher in ui/: npm run build.
// Zeigt erfundene Extremwerte (lange Namen, vierstellige Watt, fehlende Werte, leere Listen …) in vielen Bildschirmgrößen und Sprachen.
// Gesucht wird, was übersteht, sich überdeckt, abgeschnitten ist oder sich nicht antippen lässt. Der Kern rechnet normal, nur die Ansicht wird verändert.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
const aus = process.argv[2] ?? 'ausgabe', nur = new RegExp(process.argv[3] ?? '.'), wurzel = new URL('../ui/dist', import.meta.url).pathname.replaceAll('%20', ' ');
mkdirSync(aus, { recursive: true });
const CHROME = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/usr/bin/google-chrome', '/opt/pw-browsers/chromium'].find((p) => p && existsSync(p));
// Breite, Höhe, Rand seitlich, oben, unten; 'maus' ohne Berührung; schrift vergrößert wie die Schriftgröße von Android (höchstens 1,15, siehe MainActivity.kt)
const FORMATE = {
  'handy-320': [320, 568], 'handy-360': [360, 640], 'handy-360-schrift': [360, 640, 0, 0, 0, { schrift: 1.15 }], 'handy-hoch': [390, 844], 'falthandy-zu': [344, 882], 'falthandy-auf': [717, 512], geteilt: [412, 420],
  'quer-568': [568, 320], 'quer-640': [640, 360], 'quer-740': [740, 360], 'quer-740-schrift': [740, 360, 0, 0, 0, { schrift: 1.15 }], 'iphone-se': [667, 375], iphone: [844, 390, 47, 0, 21], 'iphone-max': [956, 440, 62, 0, 21],
  'tablet-hoch': [768, 1024], 'tablet-600': [600, 960], ipad: [1180, 820, 0, 0, 25], 'ipad-gross': [1376, 1032, 0, 0, 25],
  'rechner-klein': [720, 640, 0, 0, 0, { maus: true }], rechner: [1360, 880, 0, 0, 0, { maus: true }], 'rechner-gross': [2560, 1440, 0, 0, 0, { maus: true }],
};
const LANG = 'Schwellenintervalle mit Überbelastungsspitzen und Trittfrequenzwechseln, Woche 12 von 16', WORT = 'Donaudampfschifffahrtsgesellschaftskapitaensmuetze';
// `a` ist die Ansicht des Kerns. Die Funktionen laufen in der Seite.
const FAELLE = {
  start: { ort: 'start' },
  'start-langer-name': { ort: 'start', aendere: `a.vorschlag&&(a.vorschlag={...a.vorschlag,name:LANG});a.demo=false;a.geraete=a.geraete.map((g,i)=>({...g,name:['KICKR CORE 2 5A3F','ASSIOMA DUO-Shi 48213L','Garmin HRM-Pro Plus 3319','CORE body temperature 7','Lenkertasten links'][i%5],zustand:i%2?'getrennt':'verbunden',gewollt:true}))` },
  'start-ein-wort': { ort: 'start', aendere: `a.vorschlag&&(a.vorschlag={...a.vorschlag,name:WORT})` },
  willkommen: { ort: 'start', aendere: `a.vorschlag=null;a.geraete=[];a.demo=false;a.bluetooth=true;a.zuletzt=null;a.profil.eingerichtet=false` },
  'start-leer': { ort: 'start', aendere: `a.vorschlag=null;a.geraete=[];a.demo=false;a.bluetooth=true;a.profil.eingerichtet=true` },
  'start-ohne-bluetooth': { ort: 'start', aendere: `a.vorschlag=null;a.geraete=[];a.demo=false;a.bluetooth=false` },
  meldung: { ort: 'start', aendere: `a.meldung='Der Trainer hat auf das Lösen der Last nicht geantwortet.'` },
  offen: { ort: 'start', aendere: `a.offen={id:'1',name:LANG,start:1,dauer_s:20399}` },
  geraete: { ort: 'geraete', aendere: `a.geraete=a.geraete.map((g,i)=>({...g,name:i?g.name:WORT,auswahl_noetig:i===1,zustand:i===1?'getrennt':g.zustand}));a.gefunden=[{id:'x',name:'KICKR BIKE SHIFT 99A1 Wohnzimmer',dienste:[0x1826],click:false}];a.sucht=true` },
  workouts: { ort: 'workouts', aendere: `a.gruppen=[{name:LANG,workouts:[]},...Array.from({length:9},(_,i)=>({name:'Aufbau '+(i+1),workouts:['vo2max-5x4']}))]` },
  'workouts-lang': { ort: 'workouts', antwort: `(x)=>Array.isArray(x)&&x[0]?.bloecke?x.map((w,i)=>({...w,name:i%3===0?LANG:i%3===1?WORT:w.name,beschreibung:(w.beschreibung+' ').repeat(6)})):x` },
  'workouts-leer': { ort: 'workouts', antwort: `(x)=>Array.isArray(x)&&x[0]?.bloecke?[]:x` },
  'verlauf-leer': { ort: 'verlauf' },
  profil: { ort: 'profil' },
  editor: { ort: 'editor' },
  fahrt: { ort: 'fahrt' },
  'fahrt-extrem': { ort: 'fahrt', aendere: `if(a.fahrt){Object.assign(a.werte,{leistung:1888,trittfrequenz:188,puls:208,kerntemperatur:39.9,hauttemperatur:38.8,tempo:88.8});a.profil={...a.profil,extras:['kerntemperatur','hauttemperatur']};Object.assign(a.fahrt,{ziel_w:1500,abweichung:'zu_hoch',rest_s:5399,zeit_s:21599,ziel_tf:110,abweichung_tf:'zu_hoch',zurueck:true,titel:'Intervall 12 von 15',danach:{art:'ausfahren',dauer_s:5400,watt:1250,steigung:null,tf:125}})}` },
  'fahrt-tf': { ort: 'fahrt', aendere: `if(a.fahrt){Object.assign(a.fahrt,{ziel_tf:110,abweichung_tf:'zu_niedrig',danach:{art:'fahren',dauer_s:60,watt:226,steigung:null,tf:115}})}` },
  'fahrt-hinweise': { ort: 'fahrt', aendere: `if(a.fahrt){Object.assign(a.fahrt,{hinweise:['Demo-Pulsgurt getrennt, wird neu verbunden …','Trittfrequenz kommt jetzt vom Trainer.'],text:'Noch zwei Minuten, Schultern locker lassen und gleichmäßig weitertreten.',zurueck:true})}` },
  'fahrt-ohne-werte': { ort: 'fahrt', aendere: `if(a.fahrt){for(const k in a.werte)a.werte[k]=null;Object.assign(a.fahrt,{pausiert:'trainer_getrennt',abweichung:null})}` },
  'fahrt-musik': { ort: 'fahrt', aendere: `if(a.fahrt)a.musik={verbunden:true,sichtbar:true,lage:'laeuft',titel:{name:LANG,interpret:WORT,bild:null,dauer_s:300},position_s:99,lautstaerke:.5,vor:true,zurueck:true}` },
  'fahrt-mehr': { ort: 'fahrt-mehr' },
  'fahrt-betriebsart': { ort: 'fahrt-betriebsart' },
  'fahrt-beenden': { ort: 'fahrt-beenden' },
  frei: { ort: 'frei' },
  'frei-extrem': { ort: 'frei', aendere: `if(a.fahrt){Object.assign(a.werte,{leistung:1888,puls:208});Object.assign(a.fahrt,{zeit_s:21599,runde:{nr:12,dauer_s:5399,leistung:300},hinweise:['Trainer reagiert nicht, neuer Versuch …']})}` },
  einheit: { ort: 'einheit' },
};
const SPRACHEN = ['de-DE', 'fr-FR'];

const TYP = { html: 'text/html', js: 'text/javascript', css: 'text/css', svg: 'image/svg+xml', wasm: 'application/wasm', woff2: 'font/woff2' };
const server = createServer((q, a) => {
  const pfad = new URL(q.url, 'http://x').pathname, datei = pfad === '/' ? '/index.html' : pfad;
  try { a.writeHead(200, { 'content-type': TYP[datei.split('.').pop()] ?? 'text/plain' }).end(readFileSync(wurzel + datei)); } catch { a.writeHead(404).end(); }
});
await new Promise((r) => server.listen(0, r));
const profil = mkdtempSync(`${tmpdir()}/tornante-`), schlafe = (ms) => new Promise((r) => setTimeout(r, ms));
const chrome = spawn(CHROME, ['--headless=new', '--no-sandbox', '--hide-scrollbars', '--remote-debugging-port=0', `--user-data-dir=${profil}`, '--no-first-run', 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
const adresse = await new Promise((ok, f) => { let s = ''; chrome.stderr.on('data', (d) => { s += d; const m = s.match(/ws:\/\/\S+/); if (m) ok(m[0]); }); chrome.on('exit', () => f(new Error(`Chrome endet: ${s}`))); });
const ws = new WebSocket(adresse), offen = new Map();
let nr = 0;
await new Promise((r) => (ws.onopen = r));
const ausnahmen = new Map();
ws.onmessage = ({ data }) => { const m = JSON.parse(data); if (m.id) { offen.get(m.id)?.(m); offen.delete(m.id); } if (m.method === 'Runtime.exceptionThrown') ausnahmen.get(m.sessionId)?.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text); };
const cdp = (method, params = {}, sessionId) => new Promise((ok, f) => { const id = ++nr, frist = setTimeout(() => f(new Error(`${method} antwortet nicht`)), 30_000); offen.set(id, (m) => { clearTimeout(frist); m.error ? f(new Error(`${method}: ${m.error.message}`)) : ok(m.result); }); ws.send(JSON.stringify({ id, method, params, sessionId })); });

// Verändert, was der Kern liefert, bevor die Oberfläche es sieht.
const VORHER = `(()=>{const LANG=${JSON.stringify(LANG)},WORT=${JSON.stringify(WORT)},p=JSON.parse;window.__a=null;window.__x=null;
  JSON.parse=(s,...r)=>{const o=p(s,...r);if(o&&typeof o==='object'&&'ansicht'in o&&'antwort'in o){const a=o.ansicht;if(a&&window.__a)window.__a(a,LANG,WORT);if(window.__x)o.antwort=window.__x(o.antwort,LANG,WORT);}return o}})()`;
// Text, der über den Rand ragt, abgeschnitten ist oder anderen Text oder Knöpfe überdeckt.
const SCHAU = `(()=>{const dialog=[...document.querySelectorAll('dialog[open]')].pop(),w=dialog??document.body,b=[],fahrt=!dialog&&!!document.querySelector('.steuer');
  const sicht=(e)=>{if(!e.getClientRects().length)return false;for(let x=e;x&&x!==document;x=x.parentElement){const s=getComputedStyle(x);if(s.visibility==='hidden'||+s.opacity<.1)return false}return true};
  const aus='.flaeche,.achse,.nurvorlesen,.pass,.hilfe,.toast,svg,option,.rolle';
  const kurz=(e)=>(e.getAttribute?.('aria-label')||e.textContent||'').replace(/\\s+/g,' ').trim().slice(0,40);
  const wo=(e)=>{const p=[];for(let x=e;x&&x!==w&&p.length<3;x=x.parentElement)p.unshift(x.tagName.toLowerCase()+[...x.classList].filter((c)=>!c.startsWith('svelte')).slice(0,1).map((c)=>'.'+c));return p.join(' ')};
  // Was ein rollender Bereich abschneidet, ist erreichbar; gezählt wird nur der sichtbare Teil.
  const teil=(r,e)=>{let {left:l,top:o,right:re,bottom:u}=r;for(let x=e;x&&x!==document.body;x=x.parentElement){const s=getComputedStyle(x);if(s.overflowX!=='visible'||s.overflowY!=='visible'){const g=x.getBoundingClientRect();l=Math.max(l,g.left);re=Math.min(re,g.right);o=Math.max(o,g.top);u=Math.min(u,g.bottom)}}return{l,o,r:re,u}};
  const dinge=[];
  const lauf=document.createTreeWalker(w,NodeFilter.SHOW_TEXT);
  for(let n;(n=lauf.nextNode());){const e=n.parentElement;if(!n.data.trim()||e.closest(aus)||!sicht(e))continue;const g=document.createRange();g.selectNodeContents(n);
    for(const r of g.getClientRects()){if(r.width<2)continue;
      const v=teil(r,e);if(v.r>v.l&&(v.r>innerWidth+1||v.l<-1)&&!(()=>{for(let x=e;x;x=x.parentElement)if(/auto|scroll/.test(getComputedStyle(x).overflowX)&&x!==document.documentElement&&x.scrollWidth>x.clientWidth)return true})())b.push('Rand: '+wo(e)+' „'+kurz(e)+'“');
      if(fahrt&&(r.bottom>innerHeight+1||r.top<-1))b.push('Nicht im Bild: '+wo(e)+' „'+kurz(e)+'“');
      const t=teil(r,e);if(t.r-t.l>1&&t.u-t.o>1){const h=(t.u-t.o)*.14;dinge.push({e,l:t.l,r:t.r,o:t.o+h,u:t.u-h,fest:!!e.closest('.steuer,.fuss,.menue,section')})}}}
  for(const e of w.querySelectorAll('button,select,input,a')){if(!sicht(e)||e.closest(aus)||e.disabled)continue;const r=e.getBoundingClientRect();
    if(fahrt&&(r.bottom>innerHeight+1||r.top<-1||r.right>innerWidth+1||r.left<-1))b.push('Knopf nicht im Bild: '+wo(e)+' „'+kurz(e)+'“');
    if((r.height<40||r.width<36)&&!/checkbox|search/.test(e.type)&&!e.closest('p')&&matchMedia('(hover: none)').matches)b.push('Knopf zu klein ('+Math.round(r.width)+' × '+Math.round(r.height)+'): '+wo(e)+' „'+kurz(e)+'“');
    const s=getComputedStyle(e),t=teil(r,e);if(t.r-t.l>2&&t.u-t.o>2&&(s.backgroundColor!=='rgba(0, 0, 0, 0)'))dinge.push({e,l:t.l+2,r:t.r-2,o:t.o+2,u:t.u-2,fest:!!e.closest('.steuer,.fuss,.menue,section')})}
  for(const e of w.querySelectorAll('button,label,h1,h2,h3,p,dt,dd,th,td,span,small,b,summary,select')){if(!sicht(e)||e.closest(aus))continue;const s=getComputedStyle(e);
    if(e.clientWidth&&s.display!=='inline'&&s.overflowX!=='visible'&&s.textOverflow!=='ellipsis'&&e.scrollWidth>e.clientWidth+1&&!/auto|scroll/.test(s.overflowX)&&e.tagName!=='SELECT')b.push('Abgeschnitten: '+wo(e)+' „'+kurz(e)+'“')}
  const menue=document.querySelector('.menue');
  for(let i=0;i<dinge.length;i++)for(let j=i+1;j<dinge.length;j++){const x=dinge[i],y=dinge[j];if(x.e===y.e||x.e.contains(y.e)||y.e.contains(x.e)||x.e.closest('button')&&x.e.closest('button')===y.e.closest('button'))continue;
    if(menue&&menue.contains(x.e)!==menue.contains(y.e))continue;if(!fahrt&&x.fest!==y.fest)continue;
    const bw=Math.min(x.r,y.r)-Math.max(x.l,y.l),bh=Math.min(x.u,y.u)-Math.max(x.o,y.o);if(bw>2&&bh>2)b.push('Überdeckt: '+wo(x.e)+' „'+kurz(x.e)+'“ und '+wo(y.e)+' „'+kurz(y.e)+'“')}
  const d=dialog??document.scrollingElement;if(d.scrollWidth>d.clientWidth+1)b.push('Rollt seitwärts: '+d.scrollWidth+' statt '+d.clientWidth+' px');
  if(fahrt&&document.documentElement.scrollHeight>innerHeight+1)b.push('Fahrt rollt: '+document.documentElement.scrollHeight+' statt '+innerHeight+' px');
  return [...new Set(b)]})()`;

// Android vergrößert jede Schrift (`textZoom`), auch in px. Nachgestellt wird das in den Regeln selbst; em und % wachsen schon mit.
const GROSS = (k) => k === 1 ? '1' : `(()=>{const geh=(r)=>{for(const x of r){if(x.style?.fontSize&&!/[0-9.]em|%|inherit/.test(x.style.fontSize))x.style.setProperty('font-size','calc(('+x.style.fontSize+') * ${k})',x.style.getPropertyPriority('font-size'));if(x.cssRules?.length)geh(x.cssRules)}};for(const s of document.styleSheets)geh(s.cssRules)})()`;

const befunde = [];
let bilder = 0;
async function laufe(format, sprache, orte) {
  const [breite, hoehe, seitlich = 0, oben = 0, unten = 0, { maus = false, schrift = 1 } = {}] = FORMATE[format];
  const { browserContextId } = await cdp('Target.createBrowserContext');
  const { targetId } = await cdp('Target.createTarget', { url: 'about:blank', browserContextId, width: breite, height: hoehe });
  const { sessionId } = await cdp('Target.attachToTarget', { targetId, flatten: true });
  const c = (m, p) => cdp(m, p, sessionId), fehler = [];
  ausnahmen.set(sessionId, fehler);
  const js = async (expression) => { const { result, exceptionDetails: x } = await c('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }); if (x) throw new Error(x.exception?.description ?? x.text); return result.value; };
  const da = async (was) => { for (const ende = Date.now() + 15_000; Date.now() < ende; await schlafe(50)) if (await js(`!!document.querySelector(${JSON.stringify(was)})`)) return; throw new Error(`${was} nicht gesehen`); };
  const klick = async (was) => { await da(was); await js(`document.querySelector(${JSON.stringify(was)}).click()`); await schlafe(80); };
  await c('Page.enable'); await c('Runtime.enable');
  await c('Emulation.setDeviceMetricsOverride', { width: breite, height: hoehe, deviceScaleFactor: 1, mobile: !maus });
  if (!maus) await c('Emulation.setTouchEmulationEnabled', { enabled: true });
  if (seitlich || unten || oben) await c('Emulation.setSafeAreaInsetsOverride', { insets: { left: seitlich, right: seitlich, top: oben, bottom: unten } });
  const { userAgent } = await cdp('Browser.getVersion');
  await c('Emulation.setUserAgentOverride', { userAgent, acceptLanguage: sprache });
  await c('Page.addScriptToEvaluateOnNewDocument', { source: VORHER });
  const neu = async () => { await c('Page.navigate', { url: 'about:blank' }); await c('Storage.clearDataForOrigin', { origin: `http://localhost:${server.address().port}`, storageTypes: 'all' }); await c('Page.navigate', { url: `http://localhost:${server.address().port}/?demo&tempo=5` }); await da('main button'); await js(GROSS(schrift)); };
  const STAND = { start: async () => {}, geraete: async () => klick('.leiste button'), workouts: async () => klick('nav button:nth-child(2)'), verlauf: async () => klick('nav button:nth-child(3)'), profil: async () => klick('.kopfleiste .rechts button:last-child'),
    editor: async () => { await klick('nav button:nth-child(2)'); await klick('.teil section .haupt ~ .platte'); await klick('[data-k]'); await js(`document.querySelector('details').open=true`); },
    fahrt: async () => { await klick('main .haupt'); await da('.steuer'); }, frei: async () => { await klick('main .platte'); await da('.steuer'); },
    'fahrt-mehr': async () => { await STAND.fahrt(); if (await js(`!!document.querySelector('.mehrzeile button')?.getClientRects().length`)) await klick('.mehrzeile button'); },
    'fahrt-betriebsart': async () => { await STAND.fahrt(); await klick('.steuer .wahl > button'); }, 'fahrt-beenden': async () => { await STAND.fahrt(); await klick('.rechts > :last-child'); },
    einheit: async () => { await STAND.fahrt(); await schlafe(2500); await klick('.rechts > :last-child'); await klick('dialog .haupt'); await da('.fuss'); await js(`document.querySelector('details').open=true`); } };
  let vorher = null;
  for (const [name, f] of orte) {
    try {
      await js(`window.__a=null;window.__x=null`).catch(() => {});
      // Jeder Fall beginnt frisch; nur derselbe Ort hintereinander spart den Neustart.
      if (vorher !== f.ort || f.antwort) { await neu(); await js(`window.__x=${f.antwort ? `(x,LANG,WORT)=>(${f.antwort})(x)` : 'null'}`); await STAND[f.ort](); }
      await js(`window.__a=${f.aendere ? `(a,LANG,WORT)=>{${f.aendere}}` : 'null'}`);
      vorher = f.antwort || /start/.test(f.ort) && /meldung|offen/.test(name) ? null : f.ort;
      await schlafe(700);
      const b = await js(SCHAU);
      writeFileSync(`${aus}/${name}~${format}~${sprache.slice(0, 2)}.png`, Buffer.from((await c('Page.captureScreenshot', { format: 'png' })).data, 'base64'));
      bilder++;
      for (const x of b) befunde.push([name, format, sprache.slice(0, 2), x]);
      for (const x of fehler.splice(0)) befunde.push([name, format, sprache.slice(0, 2), `Ausnahme: ${x}`]);
    } catch (e) { befunde.push([name, format, sprache.slice(0, 2), `Abbruch: ${e.message}`]); vorher = null; }
  }
  await cdp('Target.disposeBrowserContext', { browserContextId });
}
try {
  const liste = Object.keys(FORMATE).flatMap((f) => SPRACHEN.map((s) => [f, s, Object.entries(FAELLE).filter(([n]) => nur.test(`${n}~${f}~${s}`))])).filter((x) => x[2].length);
  await Promise.all(Array.from({ length: 10 }, async () => { for (let x; (x = liste.shift());) await laufe(...x); }));
} finally {
  chrome.removeAllListeners('exit'); chrome.kill(); server.close(); await schlafe(300);
  rmSync(profil, { recursive: true, force: true, maxRetries: 5 });
}
writeFileSync(`${aus}/befunde.txt`, befunde.map((x) => x.join(' | ')).sort().join('\n'));
if (befunde.length) { console.error(befunde.map((x) => `✗ ${x.join(' | ')}`).sort().slice(0, 60).join('\n')); console.error(`${befunde.length} Befunde in ${bilder} Bildern, alle in befunde.txt`); }
else console.log(`BESTANDEN: ${bilder} Bilder ohne Befund`);
process.exit(befunde.length ? 1 : 0);
