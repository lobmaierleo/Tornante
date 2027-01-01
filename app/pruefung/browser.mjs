// Fährt eine komplette simulierte Einheit in Chrome durch: node pruefung/browser.mjs <Ausgabeordner>
// Vorher in ui/: npm run build. Einen kleinen Server startet die Prüfung selbst. Chrome läuft unsichtbar mit eigenem, leerem Profil.
import { spawn } from 'node:child_process';
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
const aus = process.argv[2] ?? 'ausgabe', PORT = 9333, WEB = 5197, PFAD = '/Tornante/', URL_ = `http://localhost:${WEB}${PFAD}?tempo=20`;
const wurzel = new URL('../ui/dist', import.meta.url).pathname.replaceAll('%20', ' ');
rmSync(`${aus}/profil`, { recursive: true, force: true });
rmSync(`${aus}/fit`, { recursive: true, force: true });
mkdirSync(`${aus}/fit`, { recursive: true });
const schlafe = (ms) => new Promise((r) => setTimeout(r, ms));
// Mit `neu` liefert der Server eine zweite Version der App aus.
let neu = false;
const TYP = { html: 'text/html', js: 'text/javascript', css: 'text/css', svg: 'image/svg+xml', png: 'image/png', wasm: 'application/wasm', woff2: 'font/woff2', webmanifest: 'application/manifest+json' };
const server = createServer((q, a) => {
  // Unterordner; alles außerhalb fehlt.
  const pfad = new URL(q.url, 'http://x').pathname, datei = !pfad.startsWith(PFAD) ? '/fehlt' : pfad === PFAD ? '/index.html' : `/${pfad.slice(PFAD.length)}`;
  try {
    let d = readFileSync(wurzel + datei);
    if (neu && datei === '/index.html') d = d.toString().replace('<html', '<html data-version="2"');
    if (neu && datei === '/sw.js') d = d.toString().replace(/tornante-\w+'/, "tornante-zwei'");
    a.writeHead(200, { 'content-type': TYP[datei.split('.').pop()] ?? 'text/plain' }).end(d);
  } catch { a.writeHead(404).end(); }
});
await new Promise((r) => server.listen(WEB, r));
let chrome, ws, nr = 0, offen = new Map(), fehlerliste = [];

async function oeffne() {
  chrome = spawn('/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', ['--headless=new', `--remote-debugging-port=${PORT}`, `--user-data-dir=${aus}/profil`, '--no-first-run', '--accept-lang=de-DE', '--window-size=1440,900', URL_], { stdio: 'ignore' });
  let seite;
  for (let i = 0; i < 80 && !seite; i++) {
    await schlafe(250);
    seite = await fetch(`http://127.0.0.1:${PORT}/json`).then((r) => r.json()).then((s) => s.find((x) => x.type === 'page' && x.url.includes(String(WEB)))).catch(() => null);
  }
  ws = new WebSocket(seite.webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) { offen.get(m.id)?.(m); offen.delete(m.id); }
    if (m.method === 'Runtime.exceptionThrown') fehlerliste.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
    if (m.method === 'Runtime.consoleAPICalled' && m.params.type === 'error') fehlerliste.push(JSON.stringify(m.params.args.map((a) => a.value ?? a.description)));
  };
  await cdp('Runtime.enable');
  await cdp('Page.enable');
  await cdp('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });
  await cdp('Browser.setDownloadBehavior', { behavior: 'allow', downloadPath: `${aus}/fit` });
}
const cdp = (method, params = {}, ms = 20_000) => new Promise((r, f) => {
  const frist = setTimeout(() => f(new Error(`${method} antwortet nicht: ${JSON.stringify(params).slice(0, 200)}`)), ms);
  offen.set(++nr, (m) => { clearTimeout(frist); r(m); });
  ws.send(JSON.stringify({ id: nr, method, params }));
});
async function js(ausdruck) {
  const r = await cdp('Runtime.evaluate', { expression: ausdruck, awaitPromise: true, returnByValue: true });
  if (r.result.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description ?? 'JS-Fehler');
  return r.result.result.value;
}
const text = () => js('(document.body?.innerText??"").replace(/\\s+/g," ")');
async function bis(muster, was, ms = 30_000) {
  const ende = Date.now() + ms;
  let t;
  while (Date.now() < ende) { if (muster.test((t = await text()))) return t; await schlafe(60); }
  throw new Error(`${was}: ${muster} nicht gesehen. Zuletzt: ${t.slice(0, 500)}`);
}
async function klick(name) {
  const da = await js(`(()=>{const n=${JSON.stringify(name)};const w=[...document.querySelectorAll('dialog[open]')].pop()??document;const b=[...w.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')??b.innerText).trim().startsWith(n));b?.click();return !!b})()`);
  if (!da) throw new Error(`Knopf „${name}“ fehlt`);
  await schlafe(60);
}
const TASTEN = { ' ': ['Space', 32], ArrowRight: ['ArrowRight', 39], ArrowLeft: ['ArrowLeft', 37], Escape: ['Escape', 27], Enter: ['Enter', 13], ArrowDown: ['ArrowDown', 40], ArrowUp: ['ArrowUp', 38], PageUp: ['PageUp', 33], Tab: ['Tab', 9] };
async function taste(key, modifiers = 0) {
  const [code, vk] = TASTEN[key] ?? [`Key${key.toUpperCase()}`, key.toUpperCase().charCodeAt(0)];
  const t = key === 'Enter' ? '\r' : key.length === 1 && !modifiers ? key : undefined;
  await cdp('Input.dispatchKeyEvent', { type: 'keyDown', modifiers, key, code, windowsVirtualKeyCode: vk, text: t });
  await cdp('Input.dispatchKeyEvent', { type: 'keyUp', modifiers, key, code, windowsVirtualKeyCode: vk });
  await schlafe(80);
}
async function bild(name) {
  const r = await cdp('Page.captureScreenshot', { format: 'png' }, 60_000); // das erste Bild dauert auf frisch gestarteten Rechnern lange
  writeFileSync(`${aus}/${name}.png`, Buffer.from(r.result.data, 'base64'));
}
async function hellUndDunkel(name) {
  for (const t of ['light', 'dark']) {
    await cdp('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: t }] });
    await schlafe(250);
    await bild(`${name}-${t === 'light' ? 'hell' : 'dunkel'}`);
  }
  await cdp('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'light' }] });
}
const ok = (t) => console.log(`✓ ${t}`);

try {
  await oeffne();
  // Erster Start: keine Workouts, keine Gruppen
  await bis(/Willkommen.*Trainer verbinden.*Workout bauen.*Frei fahren/, 'Leerer Start');
  await hellUndDunkel('start-leer');
  await taste('Enter');
  await taste('2');
  await bis(/Noch keine Workouts/, 'Leere Bibliothek');
  await hellUndDunkel('workouts-leer');
  await klick('Workout bauen');
  await bis(/Zieh einen Block/, 'Editor aus der leeren Bibliothek');
  await taste('Escape');
  await klick('Abbrechen').catch(() => {});
  await bis(/Noch keine Workouts/, 'Zurück aus dem Editor');
  // Beispiele nur für die Prüfung in den Speicher legen
  const beispiele = JSON.parse(readFileSync(new URL('../kern/tests/daten/workouts.json', import.meta.url), 'utf8'));
  const speicher = [...beispiele.map((w) => ['workouts', w.id, JSON.stringify(w)]), ['einstellungen', 'vorschlag', 'schwelle-3x10']];
  await js(`new Promise((ok, f) => { const a = indexedDB.open('indoor-cycling', 1); a.onerror = f;
    a.onsuccess = () => { const t = a.result.transaction('eintraege', 'readwrite'); for (const [x, y, w] of ${JSON.stringify(speicher)}) t.objectStore('eintraege').put(w, [x, y]); t.oncomplete = () => { a.result.close(); ok(1); }; }; })`);
  await cdp('Page.reload');
  ok('Erster Start ohne Workouts und Gruppen');
  await bis(/Losfahren/, 'Start');
  await taste('g');
  await klick('Demo-Geräte verwenden');
  await bis(/Demo-Pedale Leistung und Tritt, verbunden/, 'Demo-Geräte');
  await klick('Schließen');
  await bis(/Trainer verbunden.*Puls \d+ bpm/, 'Gerätestatus');
  await hellUndDunkel('start');
  ok('Start mit drei simulierten Geräten');

  // Zwift Click: erste Verbindung öffnet die Anleitung, Tasten wirken dort und auf der Fahrt
  await taste('g');
  await klick('Verbinden');
  await bis(/zwei Teile.*verbinde ihn auch/, 'Hinweis auf den zweiten Teil');
  await klick('Verbinden');
  await bis(/Demo-Click rechts Lenkertasten, verbunden, Batterie 90 %/, 'Click verbunden');
  await klick('Schließen');
  await bis(/Kette einmal gerade stellen.*1 von 4/, 'Anleitung öffnet sich');
  await hellUndDunkel('click-1');
  await klick('Weiter');
  await hellUndDunkel('click-2');
  const druecke = (k) => js(`(()=>{const g=[...document.querySelectorAll('dialog[open] g[role=button]')].find(g=>g.getAttribute('aria-label')==='Demo-Taste ${k}');g.dispatchEvent(new MouseEvent('click',{bubbles:true}))})()`);
  await druecke('+');
  await bis(/Und jetzt −.*Gang 12/, 'Plus in der Anleitung');
  await druecke('−');
  await bis(/Das war’s schon.*Gang 11/, 'Minus in der Anleitung');
  await klick('Weiter');
  await druecke('B');
  for (let i = 0; i < 20 && !(await js(`[...document.querySelectorAll('dl div')].some(d=>d.innerText.includes('Fahrt beenden')&&d.querySelector('svg'))`)); i++) await schlafe(50);
  await hellUndDunkel('click-3');
  await klick('Weiter');
  await bis(/So wirkt es im Training.*4 von 4/, 'Letzte Seite');
  await hellUndDunkel('click-4');
  await cdp('Emulation.setDeviceMetricsOverride', { width: 390, height: 844, deviceScaleFactor: 1, mobile: false });
  for (let i = 4; i >= 1; i--) {
    await bis(new RegExp(`${i} von 4`), 'Seite');
    await bild(`click-${i}-schmal`);
    const b = await js('(()=>{const d=[...document.querySelectorAll("dialog[open]")].pop();return d.scrollWidth-d.clientWidth})()');
    if (b > 0) throw new Error(`Anleitung Seite ${i} ragt ${b} px über den Rand`);
    if (i > 1) await klick('Zurück');
  }
  await cdp('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });
  await klick('Schließen');
  await bis(/Zwift Click/, 'Click auf der Startseite');
  await schlafe(500);
  if (await js('!!document.querySelector("dialog[open]")')) throw new Error('Anleitung öffnet sich zweimal');
  await taste('g');
  await klick('Linken Click sperren');
  await klick('So bedienst du');
  await klick('Weiter');
  await druecke('+');
  await bis(/Und jetzt B.*gerade gesperrt/, 'Gesperrter linker Teil');
  await druecke('B');
  await bis(/Das war’s schon/, 'B schaltet als Ersatz leichter');
  await klick('Weiter');
  await bis(/übernimmt er das Wichtigste.*Leichter/, 'Ersatzbelegung');
  await bild('click-gesperrt');
  await klick('Schließen');
  await klick('Linken Click freigeben');
  await klick('Trennen'); // Trainer steht oben, gleich wieder verbinden
  await klick('Verbinden');
  await js(`[...document.querySelectorAll('dialog[open] li')].filter(l=>l.innerText.includes('Demo-Click')).forEach(l=>[...l.querySelectorAll('button')].find(b=>b.innerText.startsWith('Trennen')).click())`);
  await klick('Schließen');
  await bis(/Trainer verbunden/, 'Trainer wieder da');
  ok('Zwift Click: Verbinden, Anleitung mit Live-Tasten, gesperrter Teil, schmales Fenster');

  // Papierkorb und eigene Gruppen
  await taste('2');
  await bis(/Workouts/, 'Workouts');
  const anzahl = () => js(`document.querySelectorAll('.liste .reihe').length`);
  for (let i = 0; i < 20 && !(await anzahl()); i++) await schlafe(50);
  const alleWorkouts = await anzahl(), name = await js(`document.querySelector('.liste [aria-label$="löschen"]').getAttribute('aria-label')`);
  await hellUndDunkel('workouts');
  // Maus über Name und über Papierkorb: die ganze Zeile hebt sich gleich ab
  const zeile = async (wo) => {
    const [x, y] = await js(`(()=>{const r=document.querySelectorAll('.liste li')[1].querySelector('${wo}').getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]})()`);
    await cdp('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
    await schlafe(300);
    return js(`(()=>{const l=document.querySelectorAll('.liste li');const f=(e)=>getComputedStyle(e).backgroundColor;return [f(l[1]),f(l[2]),f(l[1].querySelector('.reihe')),f(l[1].querySelector('.rund'))].join('|')})()`);
  };
  const ueberName = await zeile('.name'), ueberKorb = await zeile('.rund'), [hell, normal, ...innen] = ueberName.split('|');
  await bild('workouts-hover');
  if (ueberName !== ueberKorb || hell === normal || innen.some((f) => f !== 'rgba(0, 0, 0, 0)')) throw new Error(`Zeile leuchtet ungleich: ${ueberName} / ${ueberKorb}`);
  await cdp('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 1, y: 1 });
  await klick(name);
  await bis(/Workout löschen\?.*nicht rückgängig/, 'Rückfrage');
  await klick('Behalten');
  await klick(name);
  await klick('Löschen');
  await bis(/gelöscht\./, 'Gelöscht');
  await schlafe(200);
  if ((await anzahl()) !== alleWorkouts - 1) throw new Error('Workout ist noch da');
  const nenne = async (n) => { await js(`(()=>{const i=document.querySelector('dialog[open] .name input');i.focus();i.select()})()`); await cdp('Input.insertText', { text: n }); };
  const kreuze = (n) => js(`[...document.querySelectorAll('dialog[open] .wahl')].find(l=>l.innerText.startsWith('${n}')).click()`);
  const zahl = async (n) => { for (let i = 0; i < 30 && (await anzahl()) !== n; i++) await schlafe(50); if ((await anzahl()) !== n) throw new Error(`${await anzahl()} statt ${n} Workouts`); };
  if (await js(`!!document.querySelector('.gruppen')`)) throw new Error('Gruppen ohne Zutun');
  await klick('Neue Gruppe');
  await klick('Speichern');
  await bis(/Gib der Gruppe einen Namen/, 'Name fehlt');
  await nenne('Winter');
  await kreuze('Hügelland');
  await kreuze('Schwelle 3 × 10');
  await hellUndDunkel('gruppe-neu');
  await taste('Enter');
  await zahl(2);
  await klick('Alle');
  await zahl(alleWorkouts - 1);
  await js(`[...document.querySelectorAll('.liste .reihe')].find(b=>b.innerText.startsWith('Hügelland')).click()`);
  await klick('In neue Gruppe');
  await nenne('winter');
  await klick('Speichern');
  await bis(/Die Gruppe „winter“ gibt es schon/, 'Doppelter Name');
  await nenne('Berge');
  await klick('Speichern');
  await bis(/Hügelland Winter, Berge/, 'Gruppen in der Liste');
  await hellUndDunkel('workouts-gruppen');
  await js(`[...document.querySelectorAll('.marken button')].find(b=>b.innerText.trim()==='Berge').click()`);
  await klick('Berge');
  await bis(/Hier ist noch nichts/, 'Leere Gruppe');
  await klick('Gruppe ändern');
  await klick('Gruppe löschen');
  await klick('Wirklich löschen');
  await zahl(alleWorkouts - 1);
  await klick('Winter');
  await zahl(2);
  await klick('Gruppe ändern');
  await nenne('Hart');
  await klick('Speichern');
  await bis(/Alle Hart Jede Dauer|Alle Hart/, 'Umbenannt');
  await zahl(2);
  await taste('1');
  await bis(/Losfahren/, 'Zurück zum Start');
  ok('Workout mit Papierkorb löschen, eigene Gruppen anlegen, zuordnen, umbenennen, löschen');

  await taste('Enter');
  await bis(/Einfahren.*noch im Abschnitt/, 'Losfahren per Eingabetaste');
  await taste('ArrowRight');
  await bis(/Intervall 1 von 3.*im Ziel/, 'Überspringen per Pfeiltaste');
  await hellUndDunkel('fahrt');
  ok('Workout läuft, Überspringen, Leistung im Ziel');
  // In jedem Fenster muss Pause ohne Scrollen erreichbar sein und darf den Plan nicht verdecken.
  for (const [width, height] of [[1360, 612], [1024, 700], [720, 612], [375, 812], [1440, 900]]) {
    await cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
    await schlafe(250);
    const [oben, unten, plan] = await js(`(()=>{const k=(s)=>document.querySelector(s).getBoundingClientRect();return [k('.steuer').top,k('.pause').bottom,k('.profil').bottom]})()`);
    if (unten > height || plan > oben) throw new Error(`Bedienung bei ${width} × ${height}: Leiste ab ${oben}, Pause bis ${unten}, Plan bis ${plan}`);
  }
  ok('Pause in jedem Fenster erreichbar');
  // Auch wenn lange nichts passiert, bleiben alle Knöpfe und der Mauszeiger sichtbar.
  await cdp('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 700, y: 300 }); await schlafe(7600);
  const blass = await js("[...document.querySelectorAll('.steuer button, .mehrzeile button')].filter(e=>{for(let x=e;x;x=x.parentElement){const s=getComputedStyle(x);if(+s.opacity<1||s.visibility==='hidden'||s.cursor==='none')return true}}).map(e=>e.textContent.trim()).join()");
  if (blass) throw new Error(`Knöpfe beim Fahren ausgeblendet: ${blass}`);
  ok('Alle Knöpfe bleiben beim Fahren sichtbar');
  await taste(' ');
  await bis(/Pausiert/, 'Pause');
  const zeit = async () => (await text()).match(/([\d:]+) Fahrzeit/)[1];
  const z1 = await zeit();
  await schlafe(1000);
  if ((await zeit()) !== z1) throw new Error('Zeit läuft in der Pause');
  await taste(' ');
  await bis(/noch.*Pause/, 'Weiter');
  ok('Pause hält die Zeit an, Leertaste setzt fort');

  const ausfall = async (n) => { await taste('g'); await klick(n); await klick('Schließen'); };
  await ausfall('Pulsgurt ausfallen');
  await bis(/Demo-Pulsgurt getrennt, wird neu verbunden.*–\s*bpm/, 'Pulsausfall');
  await bild('fahrt-sensorausfall');
  await bis(/\d\s*bpm/, 'Puls wieder da');
  ok('Pulsgurt fällt aus, Fahrt läuft weiter, Wert kommt zurück');
  await ausfall('Tritt einbrechen');
  await bis(/Ziel kurz gesenkt/, 'Ergschutz');
  ok('Einbruch der Trittfrequenz senkt das Ziel');
  await ausfall('Nicht treten');
  await bis(/Tritt los.*Die Uhr läuft, sobald du trittst/, 'Stillstand');
  await bis(/^(Einfahren|Intervall \d von \d|Pause|Erholung) danach/, 'Weiter beim Treten');
  ok('Ohne Tritt hält die Uhr an, beim Treten läuft sie weiter');
  await ausfall('Trainer ausfallen');
  await bis(/Pausiert: Trainer getrennt/, 'Trainerabbruch');
  await schlafe(1500);
  await taste(' ');
  await bis(/noch.*Pause/, 'Weiter nach Trainerabbruch');
  ok('Trainerabbruch pausiert, danach geht es weiter');

  const vorher = await bis(/([\d:]+) Fahrzeit/, 'Fahrzeit').then((t) => t.match(/([\d:]+) Fahrzeit/)[1]);
  chrome.kill('SIGKILL');
  await new Promise((r) => chrome.once('exit', r));
  await schlafe(1000);
  await oeffne();
  const nachher = await bis(/wurde nach ([\d:]+) unterbrochen/, 'Wiederherstellung').then((t) => t.match(/nach ([\d:]+) unterbrochen/)[1]);
  await bild('wiederherstellung');
  await klick('Fortsetzen');
  await bis(/Bereit zum Weiterfahren/, 'Fortgesetzt');
  await taste(' ');
  await bis(/im Ziel.*noch im Abschnitt/, 'Weiterfahrt', 40_000);
  ok(`Absturz (Prozess getötet) bei ${vorher}, gesichert bis ${nachher}, fortgesetzt`);

  await taste('Escape');
  await klick('Beenden');
  await bis(/gespeichert.*Ø Leistung/, 'Zusammenfassung');
  await hellUndDunkel('zusammenfassung');
  await klick('FIT exportieren');
  await bis(/FIT-Datei gespeichert/, 'FIT');
  for (let i = 0; i < 40 && !readdirSync(`${aus}/fit`).some((f) => f.endsWith('.fit')); i++) await schlafe(100);
  const datei = readdirSync(`${aus}/fit`).find((f) => f.endsWith('.fit'));
  if (!datei) throw new Error('FIT-Datei fehlt');
  ok(`Zusammenfassung und FIT-Export: ${datei}`);

  await klick('Fertig');
  await taste('2');
  await bis(/Sweet Spot/, 'Workouts');
  await schlafe(200);
  await hellUndDunkel('workouts');
  await taste('3');
  await bis(/Diese Woche/, 'Verlauf');
  await hellUndDunkel('verlauf');
  await klick('Profil und');
  await bis(/Leistungszonen/, 'Profil');
  // Die Glättung steht nur hier und bleibt gespeichert
  const glatt = "[...document.querySelectorAll('label')].find((l)=>l.innerText.startsWith('Leistung glätten')).querySelector('input')";
  await js(`(()=>{const i=${glatt};i.value='10';i.dispatchEvent(new Event('input',{bubbles:true}));i.dispatchEvent(new Event('change',{bubbles:true}))})()`);
  await bis(/Gespeichert\./, 'Glättung gespeichert');
  await taste('1'); await schlafe(300); await klick('Profil'); await bis(/Leistungszonen/, 'Profil');
  if (await js(`${glatt}.value`) !== '10') throw new Error('Glättung nicht übernommen');
  await hellUndDunkel('profil');
  const ftp = () => js(`document.querySelector('main input[type=number]').value`);
  const vorherFtp = await ftp();
  await js(`(()=>{const i=document.querySelector('main input[type=number]');i.value='';i.dispatchEvent(new Event('input',{bubbles:true}));i.dispatchEvent(new Event('change',{bubbles:true}));i.blur()})()`);
  await bis(/Ohne Zahl geht es nicht/, 'Leeres Feld im Profil');
  if ((await ftp()) !== vorherFtp) throw new Error(`Leeres Feld: ${await ftp()} statt ${vorherFtp}`);
  ok('Workouts, Verlauf und Profil');
  await js('scrollTo(0, 200)');
  await schlafe(700);
  if ((await js('scrollY')) === 0) throw new Error('Profil springt beim Scrollen nach oben');
  // Import, freie Fahrt und schmales Fenster
  const zwo = '<workout_file><name>Probe-Import</name><workout><Warmup Duration="300" PowerLow="0.4" PowerHigh="0.7"/><IntervalsT Repeat="3" OnDuration="120" OffDuration="60" OnPower="1.1" OffPower="0.5"/></workout></workout_file>';
  await taste('2');
  await bis(/ZWO importieren/, 'Workouts');
  await js(`(()=>{const d=new DataTransfer();d.items.add(new File([${JSON.stringify(zwo)}],'probe.zwo'));const i=document.querySelector('input[type=file]');i.files=d.files;i.dispatchEvent(new Event('change',{bubbles:true}))})()`);
  await bis(/Probe-Import/, 'Import');
  await js(`(()=>{const d=new DataTransfer();d.items.add(new File(['kein xml'],'kaputt.zwo'));const i=document.querySelector('input[type=file]');i.files=d.files;i.dispatchEvent(new Event('change',{bubbles:true}))})()`);
  await schlafe(400);
  await bild('import-kaputt');
  // In % gespeichert, öffnet trotzdem in Watt; Umschalten ändert nur die Anzeige
  await js(`[...document.querySelectorAll('.liste .reihe')].find(b=>b.innerText.startsWith('Probe-Import')).click()`);
  await klick('Ändern');
  await bis(/Zieh einen Block/, 'Import im Editor');
  await js(`document.querySelector('.block').focus()`);
  await schlafe(150);
  const feld = (n) => js(`document.querySelector('[data-feld="${n}"]').value`), beschriftung = () => js(`document.querySelector('.block').getAttribute('aria-label')`);
  if ((await feld('von')) !== '80' || !/80 bis 140 W/.test(await beschriftung())) throw new Error(`Import nicht in Watt: ${await feld('von')}, ${await beschriftung()}`);
  await hellUndDunkel('editor-import-watt');
  await klick('% FTP');
  if ((await feld('bis')) !== '70' || !/40 bis 70 % FTP/.test(await beschriftung())) throw new Error(`Umschalten auf %: ${await beschriftung()}`);
  await klick('Watt');
  if (!(await js(`document.querySelector('.haken input').checked`))) throw new Error('Import wächst nicht mehr mit');
  await taste('Escape');
  await bis(/ZWO importieren/, 'Ohne Rückfrage zurück, nichts geändert');
  ok('ZWO-Import, auch mit kaputter Datei; Editor öffnet in Watt und schaltet auf % um');
  // Musik: verbinden, Player bedienen, mit dem Click umschalten. Der Spieler ist in der Demo nachgebaut.
  await taste('1');
  await taste('g');
  if (/Demo-Geräte verwenden/.test(await text())) await klick('Demo-Geräte verwenden');
  await klick('Verbinden');
  await bis(/verbinde ihn auch/, 'Erster Teil des Click');
  await klick('Verbinden');
  await bis(/Demo-Click rechts Lenkertasten, verbunden/, 'Click für die Musik');
  await klick('Musik verbinden');
  await bis(/Player verbunden/, 'Musik verbunden');
  await klick('Schließen');
  await bis(/Kette einmal gerade stellen/, 'Anleitung');
  await klick('Schließen');
  await klick('Frei fahren');
  await bis(/Kehre um Kehre Die Passhöhe/, 'Player');
  await klick('Nächster Titel');
  await bis(/Rückenwind/, 'Nächster Titel');
  await hellUndDunkel('musik');
  const lage = () => js(`(()=>{const m=document.querySelector('.musik');return !!m.querySelector('[aria-label="Musik abspielen"]')+' '+document.querySelector('.haupt-wert').innerText.replace(/\\s+/g,' ')})()`);
  const lageVorher = await lage();
  await taste('g'); await klick('Click: Z'); await klick('Click: Y'); await klick('Schließen');
  await bis(/Letzter Kilometer vor dem Gipfel/, 'Click schaltet den Titel weiter');
  for (let i = 0; i < 30 && !(await lage()).startsWith('true'); i++) await schlafe(100);
  if (!lageVorher.startsWith('false') || await lage() !== lageVorher.replace('false', 'true')) throw new Error(`Musiktasten: ${await lage()}, vorher ${lageVorher}`);
  await hellUndDunkel('musik-click');
  const laut = () => js("document.querySelector('.musik .pegel i').style.height");
  const lautVorher = parseInt(await laut());
  await taste('g'); await klick('Click: ↑'); await klick('Schließen'); await schlafe(300);
  if (parseInt(await laut()) !== lautVorher + 10) throw new Error(`↑ macht nicht lauter: ${await laut()} statt ${lautVorher + 10} %`);
  await taste('g'); await klick('Click: ↓'); await klick('Schließen'); await schlafe(300);
  if (parseInt(await laut()) !== lautVorher) throw new Error(`↓ macht nicht leiser: ${await laut()} statt ${lautVorher} %`);
  await taste('g'); await klick('Click: Z'); await klick('Click: Z'); await klick('Schließen');
  await bis(/Rückenwind/, 'Zweimal Z spielt den vorigen Titel');
  for (const [width, height] of [[1360, 612], [1024, 700], [720, 612], [375, 812], [1440, 900]]) {
    await cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
    await schlafe(250);
    const [unten, stoss] = await js(`(()=>{const k=(s)=>document.querySelector(s).getBoundingClientRect(),m=k('.musik'),x=[...document.querySelectorAll('.gross,.gang,.pause,.kopf span')].filter((e)=>{const t=document.createRange();t.selectNodeContents(e);const b=e.getBoundingClientRect(),i=t.getBoundingClientRect(),r=e.matches('.gross')?{left:i.left,right:i.right,top:b.top,bottom:b.bottom}:b;return r.left<m.right-1&&r.right>m.left+1&&r.top+8<m.bottom&&r.bottom>m.top+1}).map((e)=>e.className);return [k('.pause').bottom,x.join()]})()`);
    await bild(`musik-${width}`);
    if (unten > height || stoss) throw new Error(`Player bei ${width} × ${height}: Pause bis ${unten}, überdeckt ${stoss}`);
  }
  // Angehalten verschwindet der Player nach 30 s, mit der Musik kommt er wieder.
  const player = async (da, was) => { for (let i = 0; i < 400; i++) { if ((await js(`!!document.querySelector('.musik')`)) === da) return; await schlafe(100); } throw new Error(was); };
  await player(false, 'Player bleibt ohne Musik stehen');
  await bild('musik-aus');
  await taste('g'); await klick('Click: Y'); await klick('Schließen');
  await player(true, 'Player kommt mit der Musik nicht zurück');
  await taste('Escape');
  await klick('Beenden');
  await bis(/gespeichert|verworfen|zu kurz/i, 'Ende der Musikfahrt');
  await klick('Fertig').catch(() => {});
  await taste('g');
  await klick('Musik trennen');
  await js(`[...document.querySelectorAll('dialog[open] li')].filter(l=>l.innerText.includes('Demo-Click')).forEach(l=>[...l.querySelectorAll('button')].find(b=>b.innerText.startsWith('Trennen'))?.click())`);
  await klick('Schließen');
  ok('Musik: Player in jedem Fenster und nur, wenn etwas läuft, am Click Y an und aus, Z nächster und zweimal Z voriger Titel');
  // Mit verbundenem Click: Jeder Knopf zeigt seine Taste, Seiten und Dialoge gehen ganz ohne Maus.
  const ohneTasten = async () => { for (let i = 0; i < 40; i++) { if (!await js("!!document.querySelector('.hilfe,.taste')")) return; await schlafe(100); } throw new Error(`Tasten ohne Click: ${(await text()).slice(0, 900)}`); };
  await ohneTasten();
  await taste('g');
  await klick('Verbinden');
  await bis(/verbinde ihn auch/, 'Erster Teil des Click');
  await klick('Verbinden');
  await bis(/Wählen A Drücken B Zurück/, 'Tastenhilfe im Dialog');
  const click = async (k) => { if (!await js(`(()=>{const b=[...document.querySelectorAll('.hilfe button')].find(b=>b.innerText.trim()==='${k}');b?.click();return !!b})()`)) throw new Error(`Taste ${k} wird nicht angeboten. Marke: ${await marke()}, Hilfe: ${await js("document.querySelector('.hilfe')?.innerText.replace(/\\s+/g,' ')")}, ${(await text()).slice(0, 200)}`); await schlafe(350); };
  const marke = () => js("(document.activeElement.getAttribute('aria-label')??document.activeElement.innerText).trim().split('\\n')[0]");
  const steht = async (soll, wo) => { const m = await marke(); if (!m.startsWith(soll)) throw new Error(`${wo}: Marke auf „${m}“ statt „${soll}“`); };
  await klick('Schließen');
  await schlafe(400);
  if (/Kette einmal gerade/.test(await text())) { await klick('Schließen'); await schlafe(300); }
  await taste('1'); await schlafe(300);
  await steht('Losfahren', 'Start');
  await hellUndDunkel('wahl-start');
  await click('→'); await bis(/Workout suchen|Workouts/, 'Workouts mit →');
  await click('+');
  const reihe = await marke();
  await click('A'); await steht('Losfahren', 'Nach dem Wählen');
  await click('B'); if (await marke() !== reihe) throw new Error(`B führt nicht zurück in die Liste: ${await marke()} statt ${reihe}`);
  await hellUndDunkel('wahl-workouts');
  await klick('Ändern');
  await bis(/Speichern/, 'Editor');
  await ohneTasten();
  await klick('Abbrechen');
  await bis(/Wählen A Drücken B Zurück/, 'Tastenhilfe nach dem Editor');
  await schlafe(300);
  if (await marke() !== reihe) throw new Error(`Nach dem Editor steht die Marke auf „${await marke()}“ statt in der Liste`);
  await click('A'); await steht('Losfahren', 'Nach dem Editor'); await click('A');
  await bis(/Pause/, 'Losfahren mit dem Click');
  const zeichen = () => js("[...document.querySelectorAll('.taste')].map(t=>t.parentElement.innerText.replace(/\\s+/g,' ').trim()).join('|')");
  let zeigt = await zeichen();
  for (const z of ['Pause A', 'Beenden B', 'Überspringen →', 'Betriebsart ERG ↑', 'Mehr Werte ↓', '− −', '+ +']) if (!zeigt.split('|').includes(z)) throw new Error(`Tastenzeichen „${z}“ fehlt: ${zeigt}`);
  for (const [width, height] of [[1360, 612], [1024, 700], [720, 612], [375, 812], [1440, 900]]) {
    await cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
    await schlafe(250);
    await bild(`tasten-${width}`);
  }
  const drueck = async (k) => { await taste('g'); await klick(`Click: ${k}`); await schlafe(500);
    // B, ↑ und ↓ schließen das Gerätefenster selbst.
    if (/^Geräte/.test(await js("[...document.querySelectorAll('dialog[open]')].pop()?.innerText??''"))) await klick('Schließen');
    await schlafe(200); };
  await drueck('A');
  await bis(/Pausiert/, 'Pause mit A');
  await drueck('A');
  await bis(/noch.*Pause/, 'Weiter mit A');
  // Betriebsart und Werte, während die Fahrt läuft
  await drueck('↓'); await bis(/Ø Leistung/, 'Mehr Werte mit ↓');
  await drueck('↓'); if (/Ø Leistung/.test(await text())) throw new Error('↓ schließt die Werte nicht');
  await drueck('↑'); await bis(/Fester Widerstand/, 'Menü mit ↑'); await steht('ERG', 'Menü');
  await bild('wahl-menue');
  await click('+'); await click('−'); await steht('ERG', 'Im Menü gewählt');
  await click('B');
  if (await js("!!document.querySelector('.hilfe,[role=menu]')")) throw new Error('B schließt das Menü nicht');
  // B beim Fahren fragt, B in der Rückfrage fährt weiter
  await drueck('B'); await bis(/Fahrt beenden\?/, 'Rückfrage mit B'); await steht('Beenden', 'Rückfrage');
  await hellUndDunkel('wahl-ende');
  await click('B');
  if (/Fahrt beenden\?/.test(await text())) throw new Error('B schließt die Rückfrage nicht');
  await klick('Pause'); await bis(/Pausiert/, 'Pause');
  // Aus Versehen übersprungen: zurück an dieselbe Stelle
  const rest = () => js("(document.querySelector('.kopf').innerText+' '+document.querySelector('.haupt-wert').innerText).replace(/\\s+/g,' ')");
  const vorSprung = await rest();
  if (await js("!!document.querySelector('[data-zurueck]')")) throw new Error('„Zurück“ ohne Sprung');
  await klick('Überspringen'); await klick('Überspringen');
  await bis(/Zurück/, 'Knopf Zurück');
  for (const width of [375, 720, 1440]) {
    await cdp('Emulation.setDeviceMetricsOverride', { width, height: width === 1440 ? 900 : 700, deviceScaleFactor: 1, mobile: false });
    await schlafe(250);
    await bild(`zurueck-${width}`);
    if (await js("document.documentElement.scrollWidth>innerWidth||[...document.querySelectorAll('.steuer button')].some(b=>{const r=b.getBoundingClientRect();return r.bottom>innerHeight||r.right>innerWidth})")) throw new Error(`Leiste passt bei ${width} nicht`);
  }
  await klick('Zurück vor'); await taste('ArrowLeft'); await schlafe(200);
  if (await rest() !== vorSprung) throw new Error(`Zurück: „${await rest()}“ statt „${vorSprung}“`);
  if (await js("!!document.querySelector('[data-zurueck]')")) throw new Error('„Zurück“ bleibt stehen');
  // Das Workout endet, die Fahrt nicht
  await klick('Weiter');
  for (let i = 0; i < 40 && !/Workout geschafft/.test(await text()); i++) await klick('Überspringen');
  await bis(/Workout geschafft.*frei weiter.*Runde/, 'Frei weiter');
  await schlafe(1200);
  await hellUndDunkel('geschafft');
  await drueck('B');
  await bis(/Fahrt beenden\?/, 'Rückfrage'); await steht('Beenden', 'Rückfrage');
  await click('A');
  await bis(/gespeichert|zu kurz|Fertig/i, 'Beendet nur mit dem Click');
  await schlafe(300); await click('A'); await schlafe(300);
  await taste('1'); await taste('g');
  await js(`[...document.querySelectorAll('dialog[open] li')].filter(l=>l.innerText.includes('Demo-Click')).forEach(l=>[...l.querySelectorAll('button')].find(b=>b.innerText.startsWith('Trennen'))?.click())`);
  await klick('Schließen');
  await ohneTasten();
  ok('Zwift Click: Tastenzeichen, Seiten und Beenden ohne Maus, ohne Click unsichtbar');
  // Offene Fahrt verwerfen: Sie ist auch nach einem Neustart weg.
  await taste('1');
  await klick('Frei fahren');
  await bis(/Steigung/, 'Freie Fahrt');
  await schlafe(4000);
  await cdp('Page.reload');
  await bis(/unterbrochen.*Verwerfen/, 'Offene Fahrt');
  await bild('offene-fahrt');
  await klick('Verwerfen');
  await bis(/endgültig gelöscht/, 'Rückfrage');
  await klick('Endgültig');
  await bis(/Fahrt verworfen/, 'Verworfen');
  await cdp('Page.reload');
  await schlafe(1500);
  if (/unterbrochen/.test(await bis(/Losfahren|Frei fahren/, 'Neustart'))) throw new Error('Verworfene Fahrt kommt zurück');
  ok('Offene Fahrt verwerfen');
  await taste('g');
  await klick('Demo-Geräte verwenden');
  await bis(/Demo-Pedale Leistung und Tritt, verbunden/, 'Demo-Geräte');
  await klick('Schließen');
  await taste('1');
  await klick('Frei fahren');
  await bis(/Steigung/, 'Freie Fahrt');
  await taste('+'); await taste('+');
  await taste('w');
  await bis(/Weniger Werte/, 'Mehr Werte');
  await taste('m');
  if ((await js('document.activeElement.getAttribute("role")')) !== 'menuitemradio') throw new Error('Menü bekommt den Fokus nicht');
  await hellUndDunkel('frei-menue');
  await taste('Escape');
  if (await js('!!document.querySelector("[role=menu]")')) throw new Error('Escape schließt das Menü nicht');
  const schmal = async (name) => {
    await cdp('Emulation.setDeviceMetricsOverride', { width: 390, height: 844, deviceScaleFactor: 1, mobile: true });
    await schlafe(300);
    await bild(`schmal-${name}`);
    const b = await js('document.documentElement.scrollWidth');
    const eng = await js(`(()=>{const n=document.querySelector('.kopfleiste nav'),r=document.querySelector('.kopfleiste .rechts');return !!n&&n.getBoundingClientRect().right>r.getBoundingClientRect().left})()`);
    if (eng) throw new Error(`${name}: Navigation überlappt die Knöpfe`);
    if (b > 390) throw new Error(`${name}: ${b} px breit im schmalen Fenster`);
  };
  await schmal('frei');
  await taste('Escape');
  await klick('Beenden');
  await bis(/gespeichert|verworfen|zu kurz/i, 'Ende der freien Fahrt');
  await schmal('zusammenfassung');
  await klick('Fertig');
  for (const [t, n] of [['1', 'start'], ['2', 'workouts'], ['3', 'verlauf']]) { await taste(t); await schmal(n); }
  ok('Freie Fahrt, Betriebsartmenü und schmales Fenster');
  await cdp('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });

  // Workout-Editor
  const tippe = async (t) => { await js('document.activeElement.select?.()'); await cdp('Input.insertText', { text: t }); };
  const fokus = (feld, n = 0) => js(`(()=>{const x=[...document.querySelectorAll('[data-feld="${feld}"]')].at(${n});x.focus();return !!x})()`);
  const dateien = async (endung) => {
    for (let i = 0; i < 40 && !readdirSync(`${aus}/fit`).some((f) => f.endsWith(endung)); i++) await schlafe(100);
    return readdirSync(`${aus}/fit`).filter((f) => f.endsWith(endung));
  };
  await taste('2');
  await klick('Neues Workout');
  await bis(/Zieh einen Block/, 'Editor');
  const plan = () => js(`[...document.querySelectorAll('.block')].map((x) => x.getAttribute('aria-label')).join(' | ')`);
  const erwarte = async (muster, was) => { for (let i = 0; i < 20; i++) { if (muster.test(await plan())) return; await schlafe(50); } throw new Error(`${was}: ${await plan()}`); };
  /** Echte Mausbewegung in Schritten, `von` ist ein Ausdruck, der ein Element liefert. */
  const ziehe = async (von, ax, ay, dx, dy, foto) => {
    const [x, y] = await js(`(()=>{const r=(${von}).getBoundingClientRect();return [r.left+r.width*${ax},r.top+r.height*${ay}]})()`);
    const maus = (type, mx, my) => cdp('Input.dispatchMouseEvent', { type, x: mx, y: my, button: type === 'mouseMoved' ? 'none' : 'left', buttons: type === 'mouseReleased' ? 0 : 1, clickCount: 1 });
    await maus('mousePressed', x, y);
    for (let i = 1; i <= 8; i++) await maus('mouseMoved', x + (dx * i) / 8, y + (dy * i) / 8);
    await schlafe(80);
    if (foto) await bild(foto);
    await maus('mouseReleased', x + dx, y + dy);
    await schlafe(120);
  };
  const block = (n) => `document.querySelectorAll('.block')[${n}]`;
  await erwarte(/^10:00, 90 bis 140 W \| 5:00, 190 W \| 3:00, 110 W/, 'Neuer Plan in Watt');
  // 100-W-Linie und Pausenblock (110 W) auf derselben Skala
  const watt = await js(`(()=>{const u=document.querySelector('.flaeche').getBoundingClientRect().bottom,l=[...document.querySelectorAll('.linie')].find(x=>x.innerText==='100 W').getBoundingClientRect().top,b=${block(2)}.getBoundingClientRect().top;return (u-b)/(u-l)*100})()`);
  if (Math.abs(watt - 110) > 1) throw new Error(`Watt-Linien passen nicht: ${watt}`);
  // Körper hoch: mehr Watt, in allen Wiederholungen. 280 px Höhe sind 125 % von 200 W.
  await ziehe(block(1), 0.5, 0.5, 0, -28, 'editor-ziehen');
  await erwarte(/5:00, 215 W \| 3:00, 110 W \| 5:00, 215 W/, 'Leistung ziehen');
  // Rechte Kante der zweiten Runde: Der Rand folgt der Maus, die Dauer wächst je Runde um die Hälfte.
  await ziehe(`${block(3)}.querySelector('.kante')`, 0.5, 0.5, 60, 0);
  const dauer = (await plan()).split(' | ')[1];
  if (!/^(5:4|5:5|6:0|6:1)/.test(dauer)) throw new Error(`Dauer ziehen: ${dauer}`);
  await js(`document.querySelector('[aria-label="Rückgängig"]').click()`);
  await erwarte(/\| 5:00, 215 W/, 'Rückgängig');
  // Rampe an einem Ende
  await js(`${block(0)}.focus()`);
  await schlafe(100);
  await ziehe(`[...document.querySelectorAll('.griff')].at(-1)`, 0.5, 0.5, 0, -28);
  await erwarte(/^10:00, 90 bis 165 W/, 'Rampenende ziehen');
  // Seitwärts verschieben: Ausfahren nach ganz vorn und zurück
  await ziehe(block(7), 0.5, 0.6, -1200, 0);
  await erwarte(/^5:00, 115 bis 80 W \| 10:00/, 'Block verschieben');
  await taste('z', 2);
  await erwarte(/^10:00/, 'Rückgängig per Tastatur');
  // Neuen Block aus der Leiste an den Anfang ziehen
  const abstand = await js(`(()=>{const p=[...document.querySelectorAll('.palette button')].find(b=>b.innerText.includes('Anstieg')).getBoundingClientRect(),f=document.querySelector('.flaeche').getBoundingClientRect();return [f.left+4-p.left-p.width/2,f.top+140-p.top-p.height/2]})()`);
  await ziehe(`[...document.querySelectorAll('.palette button')].find(b=>b.innerText.includes('Anstieg'))`, 0.5, 0.5, ...abstand, 'editor-einfuegen');
  await erwarte(/^5:00, 4 % \| 10:00/, 'Block einfügen');
  ok('Workout-Editor mit der Maus: Leistung, Dauer, Rampe, Reihenfolge, Einfügen, Rückgängig');

  // Dasselbe ohne Maus
  await js('document.querySelector(".name").focus()');
  await tippe('Prüfberg');
  await js(`${block(0)}.focus()`);
  await taste('ArrowRight', 1);
  await erwarte(/^10:00, 90 bis 165 W \| 5:00, 4 %/, 'Alt und Pfeil');
  await taste('ArrowLeft', 1);
  await taste('ArrowUp');
  await taste('ArrowRight', 8);
  await erwarte(/^5:30, 4,5 %/, 'Pfeiltasten');
  await fokus('dauer');
  await tippe('4:00');
  await taste('Tab');
  await js(`document.querySelector('.rampe input').click()`);
  await fokus('von');
  await tippe('3');
  await fokus('bis');
  await tippe('7');
  await taste('Tab');
  await erwarte(/^4:00, 3 bis 7 %/, 'Werte eintippen');
  await bis(/43 min.*Steigung 3 bis 7 %/, 'Kennzahlen rechnen mit');
  await hellUndDunkel('editor');
  await fokus('von');
  await tippe('90');
  await taste('Tab');
  await bis(/Steigung muss zwischen −10 und 20 % liegen/, 'Fehlerhinweis');
  await fokus('von');
  await tippe('3');
  await taste('Tab');
  await bis(/Steigung 3 bis 7 %/, 'Fehler behoben');
  await cdp('Emulation.setDeviceMetricsOverride', { width: 390, height: 844, deviceScaleFactor: 1, mobile: true });
  await schlafe(300);
  await bild('schmal-editor');
  if ((await js('document.documentElement.scrollWidth')) > 390) throw new Error('Editor zu breit im schmalen Fenster');
  await cdp('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });
  await taste('s', 2);
  await bis(/Prüfberg.*„Prüfberg“ gespeichert/, 'Speichern per Tastatur');
  await klick('Als ZWO exportieren');
  await bis(/ZWO-Datei gespeichert/, 'ZWO-Export');
  const zwoDatei = readFileSync(`${aus}/fit/${(await dateien('.zwo'))[0]}`, 'utf8');
  if (!/SlopeLow="3" SlopeHigh="7"/.test(zwoDatei) || !/IntervalsT Repeat="3"/.test(zwoDatei)) throw new Error(`ZWO: ${zwoDatei}`);
  await klick('Kopieren');
  await bis(/Zieh einen Block/, 'Kopie');
  if ((await js('document.querySelector(".name").value')) !== 'Prüfberg (Kopie)') throw new Error('Kopie heißt falsch');
  await js('document.querySelector(".name").focus()');
  await tippe('x');
  await taste('Escape');
  await bis(/Änderungen verwerfen/, 'Rückfrage');
  await klick('Verwerfen');
  ok('Workout-Editor per Tastatur: anlegen, verschieben, prüfen, speichern, kopieren, als ZWO exportieren');

  // Trainer ohne FTMS, Steigung im Workout, Schalten, Kerntemperatur
  for (const art of ['tacx', 'wahoo']) {
    await taste('g');
    await js(`(()=>{const s=document.querySelector('dialog .art select');s.value='${art}';s.dispatchEvent(new Event('change',{bubbles:true}))})()`);
    await bis(/spricht kein FTMS/, 'Hinweis auf feste Grenzen');
    if (art === 'tacx') await hellUndDunkel('geraete');
    await klick('Schließen');
    await taste('2');
    await js(`[...document.querySelectorAll('.liste .reihe')].find(b=>b.innerText.startsWith('Prüfberg')).click()`);
    await klick('Losfahren');
    await bis(/Anstieg danach.*Steigung \d.*Gang 11.*Körperkern/, `${art}: Steigung, Gang und Kerntemperatur`);
    await taste('h'); await taste('PageUp');
    await bis(/Gang 13/, 'Schalten per Taste');
    await klick('Leichterer Gang');
    await bis(/Gang 12/, 'Schalten per Knopf');
    await taste('g'); await klick('Lenkertaste: hochschalten'); await klick('Schließen');
    await bis(/Gang 13/, 'Schalten per Lenkertaste');
    if (art === 'tacx') await hellUndDunkel('fahrt-steigung');
    await taste('ArrowRight');
    await bis(/Einfahren.*im Ziel.*noch im Abschnitt/, `${art}: Zielleistung`);
    if (/Gang/.test(await text())) throw new Error('Gang bei fester Zielleistung');
    await taste(' ');
    await bis(/Pausiert/, 'Pause');
    if (art === 'wahoo') {
      // Neue Version während der Fahrt: Sie darf nur warten.
      neu = true;
      await js('window.__fahrt = 1; navigator.serviceWorker.getRegistration().then((r) => r.update())');
      for (let i = 0; i < 50 && !(await js('navigator.serviceWorker.getRegistration().then((r) => !!r.waiting)')); i++) await schlafe(100);
      if (!(await js('navigator.serviceWorker.getRegistration().then((r) => !!r.waiting)'))) throw new Error('Update kam nicht an');
      await taste(' ');
      await bis(/im Ziel.*noch im Abschnitt/, 'Fahrt läuft trotz Update weiter');
      await schlafe(1500);
      if (!(await js('window.__fahrt === 1'))) throw new Error('Update hat die Fahrt unterbrochen');
      await taste(' ');
    }
    await taste('Escape');
    await klick('Beenden');
    await bis(/gespeichert.*Ø Leistung/, 'Zusammenfassung');
    await js('document.querySelector("details").open = true');
    await bis(/Körperkern Ø, höchstens 3\d,\d.*RR-Intervalle/, 'Kerntemperatur und RR in der Zusammenfassung');
    if (art === 'wahoo') {
      const vorher = (await dateien('.fit')).length;
      await klick('FIT exportieren');
      await bis(/FIT-Datei gespeichert/, 'FIT');
      for (let i = 0; i < 40 && (await dateien('.fit')).length === vorher; i++) await schlafe(100);
    }
    await klick('Fertig');
    ok(`Trainer ohne FTMS (${art}): Steigung, Schalten per Taste, Knopf und Lenkertaste, Zielleistung, Pause`);
  }

  // Neue Version beim nächsten Start, danach ohne Netz
  await cdp('Page.reload');
  await bis(/Losfahren|Fahrt ist noch offen/, 'Neustart');
  for (let i = 0; i < 50 && (await js('document.documentElement.dataset.version')) !== '2'; i++) await schlafe(100);
  if ((await js('document.documentElement.dataset.version')) !== '2') throw new Error('Neue Version übernimmt beim Start nicht');
  await bis(/Losfahren/, 'Neue Version läuft');
  const anlage = await cdp('Page.getAppManifest'), installierbar = await cdp('Page.getInstallabilityErrors');
  if (anlage.result.errors.length || installierbar.result.installabilityErrors.length) throw new Error(`Manifest: ${JSON.stringify([anlage.result.errors, installierbar.result.installabilityErrors])}`);
  ok('Update wartet während der Fahrt und übernimmt beim nächsten Start; App ist installierbar');
  server.closeAllConnections();
  await new Promise((r) => server.close(r));
  if (await fetch(`http://localhost:${WEB}/`).then(() => true, () => false)) throw new Error('Server läuft noch');
  await cdp('Network.clearBrowserCache');
  await cdp('Page.reload', { ignoreCache: false });
  await schlafe(500);
  await bis(/Losfahren/, 'Start ohne Netz');
  await js(`document.fonts.load('18px "Archivo Variable"').then((f) => { if (!f.length) throw new Error('Schrift fehlt') })`);
  await taste('Enter');
  await bis(/Anstieg.*noch im Abschnitt/, 'Fahrt ohne Netz');
  await taste('Escape');
  await klick('Beenden');
  await bis(/gespeichert|zu kurz/, 'Ende ohne Netz');
  ok('Start und Fahrt mit abgeschaltetem Server');

  // Daten aus Version 1 unter einer zweiten Adresse mit eigenem, leerem Speicher
  neu = false;
  await new Promise((r) => server.listen(WEB, r));
  await cdp('Page.navigate', { url: `http://127.0.0.1:${WEB}${PFAD}icon.svg` });
  await schlafe(500);
  const alt = readFileSync(new URL('../kern/tests/daten/v1.json', import.meta.url), 'utf8');
  await js(`new Promise((ok, f) => { const a = indexedDB.open('indoor-cycling', 1); a.onupgradeneeded = () => a.result.createObjectStore('eintraege'); a.onerror = f;
    a.onsuccess = () => { const t = a.result.transaction('eintraege', 'readwrite'); for (const [x, y, w] of ${alt}) t.objectStore('eintraege').put(w, [x, y]); t.oncomplete = () => { a.result.close(); ok(1); }; }; })`);
  await cdp('Page.navigate', { url: `http://127.0.0.1:${WEB}${PFAD}` });
  await bis(/wurde nach 1:\d\d unterbrochen/, 'Offene Fahrt aus Version 1');
  await klick('Speichern');
  await bis(/gespeichert.*Ø Leistung/, 'Alte offene Fahrt gesichert');
  await klick('Fertig');
  await taste('2');
  await bis(/Alt importiert/, 'Altes Workout');
  await taste('3');
  await js(`document.querySelector('main .reihe')?.click()`);
  await bis(/Ø Leistung/, 'Alte Einheit');
  await klick('Fertig').catch(() => klick('Zurück'));
  await klick('Profil und');
  await bis(/Leistungszonen/, 'Profil');
  if ((await js('document.querySelector("input[type=number]").value')) !== '251') throw new Error('Altes Profil fehlt');
  ok('Daten aus Version 1: Profil, Workout, Einheit und offene Fahrt lesbar');
  if (fehlerliste.length) throw new Error(`Fehler in der Konsole:\n${fehlerliste.join('\n')}`);
  ok('Keine Fehler in der Konsole');
} catch (e) {
  console.error(`✗ ${e.message}`);
  if (fehlerliste.length) console.error(fehlerliste.join('\n'));
  await bild('fehler').catch(() => {});
  process.exitCode = 1;
} finally {
  chrome?.kill();
  setTimeout(() => process.exit(), 300);
}
