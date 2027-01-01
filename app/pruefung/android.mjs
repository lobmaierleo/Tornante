// Fährt in der App auf einem Android-Gerät oder -Emulator eine kurze Demo-Fahrt: node pruefung/android.mjs <Ausgabeordner> <APK> [tv | alt]
// „alt“ ist ein Android mit zu alter WebView: Dort kommt nur der Hinweis, geprüft werden er und die Bluetooth-Brücke.
// Braucht eine Prüffassung (`tauri android build --debug`), nur dort lässt sich die Oberfläche von außen ansehen.
// Löscht vorher die Daten der App auf dem Gerät!
import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
const [aus = 'ausgabe', apk, art] = process.argv.slice(2), tv = art === 'tv', alt = art === 'alt', APP = 'io.github.lobmaierleo.tornante';
mkdirSync(aus, { recursive: true });
const adb = (...a) => execFileSync('adb', a, { encoding: 'utf8', maxBuffer: 1 << 26, timeout: 120_000 });
const schlafe = (ms) => new Promise((r) => setTimeout(r, ms)), ok = (t) => console.log(`✓ ${t}`);
const bild = (n) => writeFileSync(`${aus}/${art ?? 'handy'}-${n}.png`, execFileSync('adb', ['exec-out', 'screencap', '-p'], { maxBuffer: 1 << 26 }));
const taste = async (nr) => { adb('shell', 'input', 'keyevent', String(nr)); await schlafe(500); };
const [HOCH, RUNTER, LINKS, RECHTS, OK, ZURUECK] = [19, 20, 21, 22, 23, 4];
let ws, nr = 0, offen = new Map();
async function oeffne() {
  adb('shell', 'am', 'start', '-W', '-n', `${APP}/.MainActivity`);
  let ziel;
  for (let i = 0; i < 120 && !ziel; i++) {
    await schlafe(500);
    try {
      const pid = adb('shell', 'pidof', APP).trim();
      adb('forward', 'tcp:9444', `localabstract:webview_devtools_remote_${pid}`);
      ziel = (await fetch('http://127.0.0.1:9444/json').then((r) => r.json())).find((s) => s.type === 'page');
    } catch { /* noch nicht so weit */ }
  }
  if (!ziel) throw new Error('Die Oberfläche der App meldet sich nicht');
  ws = new WebSocket(ziel.webSocketDebuggerUrl);
  await new Promise((r, f) => { ws.onopen = r; ws.onerror = () => f(new Error('Keine Verbindung zur Oberfläche')); });
  ws.onmessage = ({ data }) => { const m = JSON.parse(data); offen.get(m.id)?.(m); };
}
const js = (expression) => new Promise((gut, f) => {
  const frist = setTimeout(() => f(new Error(`Keine Antwort: ${expression.slice(0, 80)}`)), 20_000);
  offen.set(++nr, (m) => { clearTimeout(frist); m.result?.exceptionDetails ? f(new Error(m.result.exceptionDetails.exception?.description)) : gut(m.result?.result.value); });
  ws.send(JSON.stringify({ id: nr, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } }));
});
const text = () => js('(document.body?.innerText??"").replace(/\\s+/g," ")');
async function bis(muster, was, ms = 40_000) {
  let t = '';
  for (const ende = Date.now() + ms; Date.now() < ende; await schlafe(150)) if (muster.test((t = await text()))) return t;
  throw new Error(`${was}: ${muster} nicht gesehen. Zuletzt: ${t.slice(0, 400)}`);
}
const ruf = (e) => js(`__TAURI__.core.invoke('aufruf',{eingabe:${JSON.stringify(JSON.stringify(e))}}).then(r=>JSON.parse(r).fehler)`);
const klick = async (n) => { await js(`(()=>{const w=[...document.querySelectorAll('dialog[open]')].pop()??document,b=[...w.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')??b.innerText).trim().startsWith(${JSON.stringify(n)}));if(!b)throw new Error('Knopf fehlt: '+${JSON.stringify(n)});b.click()})()`); await schlafe(300); };
const angewaehlt = () => js('document.activeElement.innerText??""');
const dienst = () => adb('shell', 'dumpsys', 'activity', 'services', APP).includes('FahrtDienst');
// Echte Suche: Hier zeigt sich, ob btleplug und seine Java-Klassen zusammenpassen.
async function suche() {
  const pid = adb('shell', 'pidof', APP).trim();
  await ruf({ art: 'suche', an: true });
  await schlafe(4000);
  let jetzt = '';
  try { jetzt = adb('shell', 'pidof', APP).trim(); } catch { /* läuft nicht mehr */ }
  if (jetzt !== pid) throw new Error('Die App ist bei der Bluetooth-Suche abgestürzt');
  await text();
  await ruf({ art: 'suche', an: false });
  if (/JNI DETECTED ERROR|NoClassDefFound|ClassNotFoundException: com\.nonpoly|FATAL EXCEPTION|Fatal signal/.test(adb('logcat', '-d'))) throw new Error('Bluetooth-Brücke ist kaputt');
  ok('Bluetooth-Suche läuft durch die Brücke zu Android');
}

try {
  if (apk) adb('install', '-r', '-g', apk); // -g erlaubt auch Bluetooth, sonst wartet ein Fenster des Systems
  adb('shell', 'pm', 'clear', APP);
  for (const e of adb('shell', 'getprop', 'ro.build.version.sdk').trim() >= '31' ? ['BLUETOOTH_SCAN', 'BLUETOOTH_CONNECT'] : ['ACCESS_FINE_LOCATION']) adb('shell', 'pm', 'grant', APP, `android.permission.${e}`);
  adb('logcat', '-c');
  await oeffne();
  if (alt) {
    await bis(/Android System WebView/, 'Hinweis zur alten WebView');
    bild('hinweis');
    ok(`Hinweis statt leerer Seite, ${await js('navigator.userAgent')}`);
    await js(`__TAURI__.core.invoke('starte',{zoneMin:0,sprache:'de'})`);
    await suche();
    console.log('BESTANDEN');
    process.exit(0);
  }
  await bis(/Willkommen bei Tornante|Welcome to Tornante/, 'Start');
  const profil = JSON.parse(await js(`__TAURI__.core.invoke('aufruf',{eingabe:'{"art":"takt"}'})`)).ansicht.profil;
  await ruf({ art: 'profil', profil: { ...profil, sprache: 'de' } });
  await bis(/Noch kein Workout/, 'Deutsch');
  await schlafe(1500); bild('start');
  ok(`App startet, Fenster ${await js('`${innerWidth} × ${innerHeight}`')}, ${await js('navigator.userAgent')}`);

  await suche();

  await ruf({ art: 'demo', an: true });
  await bis(/Trainer verbunden/, 'Demo-Geräte');
  if (tv) {
    await js(`document.activeElement.blur()`);
    await schlafe(600);
    for (let i = 0; i < 4 && !/Frei fahren/.test(await angewaehlt()); i++) await taste(RECHTS);
    if (!/Frei fahren/.test(await angewaehlt())) throw new Error(`Steuerkreuz trifft „Frei fahren“ nicht, sondern „${await angewaehlt()}“`);
    bild('auswahl');
    await taste(OK);
  } else await klick('Frei fahren');
  await bis(/Fahrzeit/, 'Fahrt');
  await bis(/0:0[4-9]/, 'Zeit läuft');
  bild('fahrt');
  if (!dienst()) throw new Error('Der Dienst zur Fahrt läuft nicht');
  ok('Fahrt läuft, Dienst im Vordergrund aktiv');
  // Hinter einer anderen App läuft die Fahrt weiter.
  const zeit = async () => JSON.parse(await js(`__TAURI__.core.invoke('aufruf',{eingabe:'{"art":"takt"}'})`)).ansicht.fahrt.zeit_s;
  const vorher = await zeit();
  await taste(3);
  await schlafe(15_000);
  adb('shell', 'am', 'start', '-n', `${APP}/.MainActivity`);
  await schlafe(1500);
  const danach = await zeit();
  if (danach - vorher < 14) throw new Error(`Im Hintergrund stand die Fahrt: ${vorher} s, danach ${danach} s`);
  ok(`Im Hintergrund weitergefahren: ${Math.round(vorher)} s, danach ${Math.round(danach)} s`);
  await taste(ZURUECK);
  await bis(/Fahrt beenden\?/, 'Rückfrage nach Zurück');
  await taste(ZURUECK);
  if (/Fahrt beenden\?/.test(await text())) throw new Error('Zurück schließt die Rückfrage nicht');
  ok('Zurück fragt nach und schließt wieder');

  // Hart beendet: Beim nächsten Start ist die Fahrt noch da.
  adb('shell', 'am', 'force-stop', APP);
  await oeffne();
  await bis(/wurde nach .* unterbrochen/, 'Offene Fahrt nach dem Absturz');
  bild('offen');
  await klick('Speichern');
  await bis(/gespeichert.*Ø Leistung/, 'Zusammenfassung');
  await schlafe(500); bild('einheit');
  ok('Nach dem Absturz ist die Fahrt noch da');
  if (/FATAL EXCEPTION|Fatal signal|panicked at/.test(adb('logcat', '-d'))) throw new Error('Absturz im Protokoll');
  console.log('BESTANDEN');
  ws.close();
} catch (e) {
  console.error(`✗ ${e.message}`);
  try { bild('fehler'); } catch { /* dann ohne */ }
  writeFileSync(`${aus}/protokoll.txt`, adb('logcat', '-d'));
  const zeilen = adb('logcat', '-d').split('\n').filter((z) => !/s_glBind|PackageCache|AppsFilter|Access denied finding/.test(z));
  // Abstürze im Rust-Teil meldet Android unter „libc“ und „DEBUG“, ein Ende durch das System der ActivityManager.
  console.error(zeilen.filter((z) => /FATAL|Fatal signal|panicked|AndroidRuntime|JNI|Tornante|RustStd| DEBUG | libc |lmkd|crash_dump|(ActivityManager|ActivityTaskManager|Zygote).*(tornante|exited|Killing|died)/i.test(z)).slice(-150).join('\n'));
  process.exit(1);
}
process.exit(0);
