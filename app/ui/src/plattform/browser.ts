import type { Ansicht, Ergebnis, Plattform, Ton } from '../typen';
import { sprache, t } from '../sprache.svelte';
import { aktualisiere } from './offline';
import { Bluetooth } from './bluetooth';
import { fernseher, LG, SAMSUNG } from './tv';
import { lade, NAME, speichere, VORFUEHRUNG, type Eintrag } from './speicher';

interface Kern { memory: WebAssembly.Memory; platz(n: number): number; puffer(): number; aufruf(jetzt: number, unix: number): number }
type Wirkung =
  | { art: 'verbinde' | 'trenne'; id: string }
  | { art: 'schreibe'; id: string; merkmal: number; daten: number[] }
  | { art: 'speichere'; eintraege: Eintrag[] }
  | { art: 'ton'; ton: Ton }
  | { art: 'suche' | 'wach_bleiben'; an: boolean };

// ?tempo=20 lässt die Zeit schneller laufen, aber nur im Demo-Modus.
const TEMPO = Math.min(Math.max(Number(new URLSearchParams(location.search).get('tempo')) || 1, 1), 30);

const FERN = LG || SAMSUNG;
/** Die Fernseher-Apps laufen ohne Server und dürfen nichts nachladen; `tv/baue.mjs` legt den Kern als Text bei. */
const kerndatei = async () => ((window as { tornanteKern?: string }).tornanteKern ? Uint8Array.from(atob((window as { tornanteKern?: string }).tornanteKern!), (c) => c.charCodeAt(0)).buffer : (await fetch('./kern.wasm')).arrayBuffer());

export function browser(): Plattform {
  let kern: Kern, bt: Bluetooth, empfang: Parameters<Plattform['starte']>[0];
  let demo = false, uhr = 0, zuletzt = performance.now();
  let sperre: WakeLockSentinel | null = null, wach = false;
  const enc = new TextEncoder(), dec = new TextDecoder();

  function zeit() {
    const jetzt = performance.now();
    uhr += (jetzt - zuletzt) * (demo ? TEMPO : 1);
    zuletzt = jetzt;
    return uhr;
  }
  function rufe(eingabe: object): Ergebnis {
    const e = enc.encode(JSON.stringify(eingabe));
    const p = kern.platz(e.length);
    new Uint8Array(kern.memory.buffer, p, e.length).set(e);
    const n = kern.aufruf(zeit(), Date.now());
    const r = JSON.parse(dec.decode(new Uint8Array(kern.memory.buffer, kern.puffer(), n))) as Ergebnis & { wirkungen: Wirkung[] };
    if (r.ansicht) {
      demo = r.ansicht.demo;
      empfang.ansicht(r.ansicht as Ansicht);
    }
    for (const w of r.wirkungen) wirke(w);
    return r;
  }
  function wirke(w: Wirkung) {
    switch (w.art) {
      case 'verbinde': return void bt.verbinde(w.id);
      case 'trenne': return bt.trenne(w.id);
      case 'schreibe': return bt.schreibe(w.id, w.merkmal, w.daten);
      case 'suche': return bt.fern?.suche(w.an);
      case 'speichere': return void speichere(w.eintraege).catch(() => empfang.fehler(t('Speichern fehlgeschlagen. Ist der Speicher des Browsers voll?')));
      case 'ton': return empfang.ton(w.ton);
      case 'wach_bleiben': wach = w.an; return void bleibeWach();
    }
  }
  async function bleibeWach() {
    if (!wach) { await sperre?.release(); sperre = null; }
    else if (document.visibilityState === 'visible') sperre = await navigator.wakeLock?.request('screen').catch(() => null) ?? null;
  }

  return {
    art: FERN ? 'app' : 'browser',
    dateien: !FERN,
    async starte(e) {
      empfang = e;
      // Zwei offene Fenster würden sich gegenseitig für abgestürzt halten.
      const allein = await new Promise<boolean>((ok) => {
        if (!navigator.locks) return ok(true);
        void navigator.locks.request(NAME, { ifAvailable: true }, (l) => { ok(!!l); return l ? new Promise(() => {}) : undefined; });
      });
      if (!allein) throw new Error(t('Die App ist schon in einem anderen Fenster offen.'));
      if (await aktualisiere()) return new Promise(() => {}); // Seite lädt gerade neu
      const { instance } = await WebAssembly.instantiate(await kerndatei());
      kern = instance.exports as unknown as Kern;
      const arten = rufe({ art: 'geraetearten' }).antwort;
      bt = new Bluetooth(arten, (x) => void rufe(x));
      if (FERN) bt.fern = fernseher(arten, (x) => void rufe(x)); // vor dem Start: Der Kern verbindet bekannte Geräte sofort
      void navigator.storage?.persist?.();
      if (VORFUEHRUNG && !(await lade('workouts')).length) {
        const { default: beispiele } = await import('../../../kern/tests/daten/workouts.json');
        const { BEISPIELE } = await import('../sprachen/beispiele');
        const code = sprache(), uebersetzt = (id: string) => { const x = code === 'de' ? null : BEISPIELE[id]?.[code]; return x ? { name: x[0], beschreibung: x[1] } : {}; };
        await speichere([...beispiele.map((w): Eintrag => ['workouts', w.id, JSON.stringify({ ...w, ...uebersetzt(w.id) })]), ['einstellungen', 'vorschlag', 'vo2max-5x4']]);
      }
      const eintraege = (await Promise.all(['einstellungen', 'geraete', 'workouts', 'einheiten', 'stand'].map((t) => lade(t)))).flat();
      for (const [t, s] of eintraege.filter(([t]) => t === 'stand')) if (t) eintraege.push(...(await lade('punkte', `${s}/`)));
      if (Bluetooth.verfuegbar()) await bt.bekannte();
      rufe({ art: 'start', sprache: navigator.language, bluetooth: !FERN && Bluetooth.verfuegbar(), zone_min: -new Date().getTimezoneOffset(), eintraege });
      bt.fern?.starte();
      if (VORFUEHRUNG) rufe({ art: 'demo', an: true });
      // Ein Worker taktet auch im Hintergrund zuverlässig, ein Timer der Seite nicht.
      const takt = new Worker(URL.createObjectURL(new Blob(['setInterval(()=>postMessage(0),250)'], { type: 'text/javascript' })));
      takt.onmessage = () => rufe({ art: 'takt' });
      document.addEventListener('visibilitychange', () => {
        // Verdeckt verliert der Fernseher seine Verbindungen: vorher anhalten und die Last lösen.
        if (FERN && document.visibilityState === 'hidden') rufe({ art: 'pause' });
        if (wach) void bleibeWach();
      });
      // Beim Schließen den Widerstand zurücknehmen, soweit der Browser dafür noch Zeit lässt.
      addEventListener('pagehide', () => rufe({ art: 'pause' }));
    },
    rufe: async (e) => rufe(e),
    stuecke: async (id) => (await lade('punkte', `${id}/`)).map((x) => x[2]),
    waehleGeraet: FERN ? undefined : () => bt.waehle(),
    async speichereDatei(name, daten) {
      const a = document.createElement('a');
      a.href = URL.createObjectURL(new Blob([daten as BlobPart], { type: 'application/octet-stream' }));
      a.download = name;
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 10_000);
      return true;
    },
  };
}
