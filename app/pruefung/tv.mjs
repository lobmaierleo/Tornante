// Die Apps für LG- und Samsung-Fernseher in Chrome: node pruefung/tv.mjs <Ausgabeordner>. Vorher: node tv/baue.mjs.
// Die Bluetooth-Schnittstellen der Hersteller sind nach ihrer Beschreibung nachgebaut, dahinter ein einfacher FTMS-Trainer.
// Verbindet, fährt und beendet nur mit der Fernbedienung und prüft, dass Pause, Verlassen und Ende die Last lösen.
// Über echte Fernseher beweist das nichts.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
const aus = process.argv[2] ?? 'ausgabe', wurzel = new URL('../target/tv/', import.meta.url);
mkdirSync(aus, { recursive: true });
const CHROME = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/usr/bin/google-chrome', '/opt/pw-browsers/chromium'].find((p) => p && existsSync(p));
const schlafe = (ms) => new Promise((r) => setTimeout(r, ms));

/** Läuft in der Seite, bevor die App startet. */
function nachbau(art) {
  const lang = (k) => `0000${k}-0000-1000-8000-00805f9b34fb`, ADRESSE = 'aa:bb:cc:dd:ee:01';
  const p = (window.pruefung = { befehle: [], verbunden: false, tritt: true, geschlossen: false, watt: 100, kappe: null });
  const werte = { '2acc': [2, 0x40, 0, 0, 0x0c, 0x20, 0, 0], '2ad8': [50, 0, 0xe8, 3, 1, 0], '2ad6': [0, 0, 100, 0, 1, 0] };
  const merkmale = ['2acc', '2ad8', '2ad6', '2ad2', '2ad9', '2ada'], hoert = new Map(), melde = (k, b) => hoert.get(k)?.(b);
  const schreibe = (k, b) => {
    if (k !== '2ad9' || b.some((x) => x < 0 || x > 255)) throw new Error('falsch geschrieben');
    p.befehle.push(b);
    if (b[0] === 5) p.watt = b[1] | (b[2] << 8);
    setTimeout(() => melde('2ad9', [0x80, b[0], 1]), 20);
  };
  setInterval(() => { // Indoor Bike Data: Tempo, Trittfrequenz, Leistung
    const w = p.tritt ? p.watt : 0, k = p.tritt ? 180 : 0, v = p.tritt ? 3000 : 0;
    if (p.verbunden) melde('2ad2', [0x44, 0, v & 255, v >> 8, k & 255, k >> 8, w & 255, w >> 8]);
  }, 250);
  if (art === 'lg') {
    const kurz = (u) => u.slice(4, 8);
    let abo;
    const ereignis = (event, values) => setTimeout(() => abo?.({ returnValue: true, subscribed: true, event, values: { address: ADRESSE, ...values } }), 15);
    const merkmal = (k) => ({ characteristic: lang(k), instanceId: k, properties: {}, permissions: {}, value: { bytes: werte[k] ?? [] }, descriptors: [] });
    p.kappe = () => { p.verbunden = false; hoert.clear(); abo?.({ returnValue: true, event: 'onConnectionStateChange', values: { address: ADRESSE, connecting: false, connected: false } }); };
    window.PalmServiceBridge = class {
      cancel() { this.aus = true; }
      call(ziel, daten) {
        const m = ziel.replace('luna://com.webos.service.blegatt/', ''), d = JSON.parse(daten);
        const sende = (x) => setTimeout(() => this.aus || this.onservicecallback(JSON.stringify(x)), 5), gut = () => sende({ returnValue: true });
        if (m === 'isEnabled') return sende({ returnValue: true, isEnabled: true, subscribed: true });
        if (m === 'startScan') return setTimeout(() => sende({ returnValue: true, devices: [{ address: ADRESSE, name: 'Prüftrainer', rssi: -50, scanRecord: [2, 1, 6, 3, 3, 0x26, 0x18] }, { address: '01', name: 'Kopfhörer', scanRecord: [2, 1, 6] }] }), 200);
        if (m === 'client/connect') {
          abo = (x) => sende(x);
          ereignis('onConnectionStateChange', { connecting: true, connected: false });
          return setTimeout(() => { p.verbunden = true; ereignis('onConnectionStateChange', { connecting: false, connected: true }); }, 60);
        }
        if (m !== 'stopScan' && !p.verbunden) return sende({ returnValue: false, errorCode: 401, errorText: 'Device is not connected' });
        gut();
        if (m === 'client/discoverServices') ereignis('onServicesDiscovered', {});
        if (m === 'client/getServices') ereignis('onServicesDiscovered', { services: [{ service: lang('1826'), type: 'primary', includes: [], characteristics: merkmale.map(merkmal) }] });
        if (m === 'client/readCharacteristic') ereignis('onCharacteristicRead', { service: d.service, values: [merkmal(kurz(d.characteristic))] });
        if (m === 'client/writeCharacteristic') { schreibe(kurz(d.characteristic), d.value.bytes); ereignis('onCharacteristicWrite', { service: d.service, characteristic: d.characteristic }); }
        if (m === 'client/setCharacteristicNotification') { const k = kurz(d.characteristic); hoert.set(k, (b) => ereignis('onCharacteristicChanged', { changed: { characteristic: d.characteristic, instanceId: k, value: { bytes: b } } })); }
        if (m === 'client/disconnect') p.kappe();
      }
    };
    window.close = () => { p.geschlossen = true; };
  } else {
    let zu;
    const geraet = {
      address: ADRESSE, name: 'Prüftrainer', uuids: ['1826'], isConnected: () => p.verbunden,
      connect(ok) { setTimeout(() => { p.verbunden = true; ok(); }, 60); }, disconnect() { p.kappe(); },
      addConnectStateChangeListener(l) { zu = l; return 1; }, removeConnectStateChangeListener() { zu = null; },
      getServiceAllUuids: () => ['1826'],
      getService: () => ({ serviceUuid: '1826', characteristics: merkmale.map((k) => ({ uuid: k, readValue: (ok) => setTimeout(() => ok(werte[k]), 10), writeValue: (b, ok, f) => { try { schreibe(k, b); setTimeout(ok, 10); } catch (e) { f(e); } }, addValueChangeListener: (f) => { hoert.set(k, (b) => f(b.map((x) => (x > 127 ? x - 256 : x)))); return 1; } })) }),
    };
    p.kappe = () => { p.verbunden = false; hoert.clear(); zu?.ondisconnected(geraet); };
    window.tizen = { application: { getCurrentApplication: () => ({ exit() { p.geschlossen = true; } }) }, bluetooth: { getDefaultAdapter: () => ({ powered: true, setChangeListener() {} }), getLEAdapter: () => ({ startScan(ok) { setTimeout(() => ok(geraet), 200); }, stopScan() {} }) } };
  }
}

async function fahre(art) {
  const profil = mkdtempSync(`${tmpdir()}/tornante-tv-`);
  const chrome = spawn(CHROME, ['--headless=new', '--no-sandbox', '--remote-debugging-port=0', `--user-data-dir=${profil}`, '--no-first-run', '--accept-lang=de-DE', '--lang=de-DE', '--window-size=1280,720', 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
  try {
    const adresse = await new Promise((ok, f) => { let s = ''; chrome.stderr.on('data', (d) => { s += d; const m = s.match(/ws:\/\/\S+/); if (m) ok(m[0]); }); chrome.on('exit', () => f(new Error(`Chrome endet: ${s}`))); });
    const seite = (await fetch(`http://${new URL(adresse).host}/json`).then((r) => r.json())).find((s) => s.type === 'page');
    const ws = new WebSocket(seite.webSocketDebuggerUrl), offen = new Map(), fehler = [];
    let nr = 0;
    await new Promise((r) => (ws.onopen = r));
    ws.onmessage = ({ data }) => { const m = JSON.parse(data); if (m.id) offen.get(m.id)?.(m); if (m.method === 'Runtime.exceptionThrown') fehler.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text); };
    const cdp = (method, params = {}) => new Promise((ok, f) => { const frist = setTimeout(() => f(new Error(`${method} antwortet nicht`)), 15_000); offen.set(++nr, (m) => { clearTimeout(frist); ok(m); }); ws.send(JSON.stringify({ id: nr, method, params })); });
    const js = async (expression) => { const r = await cdp('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }); if (r.result.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description); return r.result.result.value; };
    const bild = async (was) => writeFileSync(`${aus}/${art}-${was}.png`, Buffer.from((await cdp('Page.captureScreenshot', { format: 'png' })).result.data, 'base64'));
    const bis = async (ausdruck, was, ms = 20_000) => { for (const ende = Date.now() + ms; Date.now() < ende; await schlafe(60)) if (await js(ausdruck)) return; await bild('fehler'); throw new Error(`${was} nicht gesehen. ${(await js("document.body?.innerText??''")).replace(/\s+/g, ' ').slice(0, 400)} ${fehler.join('; ')} Befehle: ${JSON.stringify(await js('pruefung.befehle.slice(-6)'))}`); };
    const text = (muster) => `${muster}.test((document.body?.innerText??'').replace(/\\s+/g,' '))`;
    const taste = async (key, code) => { for (const type of ['keyDown', 'keyUp']) await cdp('Input.dispatchKeyEvent', { type, key, code: key, windowsVirtualKeyCode: code, text: key === 'Enter' && type === 'keyDown' ? '\r' : undefined }); await schlafe(120); };
    // Die Zurück-Taste hat bei beiden nur eine Nummer.
    const zurueck = () => js(`dispatchEvent(new KeyboardEvent('keydown',{keyCode:${art === 'lg' ? 461 : 10009},cancelable:true}))`).then(() => schlafe(400)); // bis die Marke wieder sitzt
    const klick = (n) => js(`(()=>{const w=[...document.querySelectorAll('dialog[open]')].pop()??document,b=[...w.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')??b.innerText).trim().startsWith(${JSON.stringify(n)}));if(!b)throw new Error('Knopf fehlt: '+${JSON.stringify(n)});b.focus()})()`).then(() => taste('Enter', 13));
    // Gelöst heißt: leichteste Vorgabe, dann Zurücksetzen (1) oder Stopp (8).
    const geloest = (seit) => `pruefung.befehle.slice(${seit}).some((b)=>b[0]===1||b[0]===8)`;
    const zahl = () => js('pruefung.befehle.length');
    await cdp('Page.enable'); await cdp('Runtime.enable');
    await cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 720, deviceScaleFactor: 1, mobile: false });
    await cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(${nachbau})(${JSON.stringify(art)})` });
    await cdp('Page.navigate', { url: `${new URL(`${art}/index.html`, wurzel)}` });
    await bis(text(/Kein Trainer/), 'Start');
    await bild('start');

    await klick('Trainer verbinden');
    await bis(text(/Prüftrainer/), 'Trainer in der Suche');
    if (await js(text(/Kopfhörer/))) throw new Error('Fremdes Gerät in der Liste');
    await klick('Verbinden');
    await bis(text(/Prüftrainer Trainer, verbunden/), 'Verbindung');
    await bild('geraete');
    await zurueck();

    await klick('Workouts'); await bis(text(/Noch keine Workouts/), 'Leere Bibliothek');
    if (await js(text(/importieren/))) throw new Error('Dateien gibt es hier nicht');
    await zurueck();
    await klick('Frei fahren');
    await bis('pruefung.befehle.some((b)=>b[0]===0x11)', 'Steigung am Trainer');
    await bis(text(/Trittfrequenz.*90|90.*Trittfrequenz/i), 'Werte vom Trainer');
    await schlafe(2500); await bild('fahrt');

    let vorher = await zahl();
    await klick('Pause'); await bis(text(/Pausiert/), 'Pause'); await bis(geloest(vorher), 'Entlastung bei Pause');
    vorher = await zahl();
    await klick('Weiter'); await bis(`!${text(/Pausiert/)}`, 'Weiter'); await bis(`pruefung.befehle.slice(${vorher}).some((b)=>b[0]===0x11)`, 'Last nach „Weiter“');

    // Abbruch: Die Fahrt pausiert, die App verbindet von selbst neu.
    vorher = await zahl();
    await js('pruefung.kappe()');
    await bis(text(/Pausiert/), 'Pause nach Abbruch'); await bis('pruefung.verbunden', 'Neue Verbindung', 30_000);
    await schlafe(1500); await klick('Weiter'); await bis(`!${text(/Pausiert/)}`, 'Weiter nach Abbruch');
    await bis(`pruefung.befehle.slice(${vorher}).some((b)=>b[0]===0x11)`, 'Last nach neuer Verbindung');

    // App verdeckt, etwa durch die Home-Taste
    vorher = await zahl();
    await js(`Object.defineProperty(document,'visibilityState',{configurable:true,value:'hidden'});document.dispatchEvent(new Event('visibilitychange'))`);
    await bis(geloest(vorher), 'Entlastung beim Verlassen'); await bis(text(/Pausiert/), 'Pause beim Verlassen');
    await js(`delete document.visibilityState;document.dispatchEvent(new Event('visibilitychange'))`);
    await bis('pruefung.verbunden', 'Verbindung nach Rückkehr', 30_000); await schlafe(1000);

    vorher = await zahl();
    await klick('Weiter'); await bis(`!${text(/Pausiert/)}`, 'Weiter nach Rückkehr');
    await bis(`pruefung.befehle.slice(${vorher}).some((b)=>b[0]===0x11)`, 'Last nach Rückkehr');
    vorher = await zahl();
    await zurueck(); await bis(text(/Fahrt beenden\?/), 'Rückfrage');
    await bis(`document.activeElement.closest('dialog') && document.activeElement.matches('.haupt')`, 'Marke in der Rückfrage'); await taste('Enter', 13);
    await bis(text(/Ø Leistung/), 'Zusammenfassung'); await bis(geloest(vorher), 'Entlastung am Ende');
    if (await js(text(/FIT exportieren/))) throw new Error('Dateien gibt es hier nicht');
    await bild('einheit');
    await zurueck(); await klick('Verlauf'); await bis(text(/Freie Fahrt/), 'Verlauf');

    // Gespeichert über einen Neustart hinweg; der Trainer verbindet sich ohne neue Auswahl.
    await cdp('Page.reload'); await bis(`${text(/Losfahren|Frei fahren/)} && pruefung.verbunden`, 'Neustart mit Trainer', 30_000);
    await klick('Verlauf'); await bis(text(/Freie Fahrt/), 'Verlauf nach Neustart');
    await zurueck(); await zurueck();
    if (!(await js('pruefung.geschlossen'))) throw new Error('Zurück auf der Startseite schließt die App nicht');
    if (fehler.length) throw new Error(fehler.join('; '));
    ws.close();
    console.log(`✓ ${art}`);
  } finally {
    chrome.removeAllListeners('exit'); chrome.kill(); await schlafe(300);
    rmSync(profil, { recursive: true, force: true, maxRetries: 5 });
  }
}
let gut = true;
await Promise.all(['lg', 'samsung'].map((a) => fahre(a).catch((e) => { gut = false; console.error(`✗ ${a}: ${e.message}`); })));
console.log(gut ? 'BESTANDEN' : 'FEHLGESCHLAGEN');
process.exit(gut ? 0 : 1);
