// Fernseher von LG (ab webOS 24) und Samsung (Tizen). Beide kennen kein Web Bluetooth, sondern je eine eigene Schnittstelle.
// Hier bekommen ihre Geräte dieselbe Form wie im Browser, damit `bluetooth.ts` für alle gilt. An echten Fernsehern ungetestet.
import type { Geraetearten } from './bluetooth';

type Melde = (eingabe: object) => void;
type Bytes = number[];
interface Merkmal { uuid: string; lesen(): Promise<Bytes>; schreiben(b: Bytes): Promise<void>; hoeren(f: (b: Bytes) => void): Promise<void> }
type Dienste = Map<string, Merkmal[]>;
/** Was ein Hersteller können muss. */
interface Treiber {
  bereit(f: (an: boolean) => void): void;
  suche(an: boolean): void;
  verbinde(id: string, getrennt: () => void): Promise<Dienste>;
  trenne(id: string): void;
}
interface Fund { id: string; name: string; dienste: string[]; zwift: Bytes }

const ZWIFT = 0x094a;
export const langform = (u: string | number) => {
  const s = typeof u === 'number' ? u.toString(16) : u.toLowerCase().replace(/^0x/, '');
  return s.length > 8 ? s : `${s.padStart(8, '0')}-0000-1000-8000-00805f9b34fb`;
};
const hex = (b: Bytes) => b.map((x) => x.toString(16).padStart(2, '0')).join('');
const frist = <T>(p: Promise<T>, ms: number): Promise<T> => Promise.race([p, new Promise<T>((_, f) => setTimeout(() => f(new Error('Frist')), ms))]);

/** Liest Dienste und Zwifts Kennung aus einem rohen Werbepaket: Länge, Art, Inhalt. */
export function werbung(roh: Bytes): { dienste: string[]; zwift: Bytes } {
  const dienste: string[] = [];
  let zwift: Bytes = [];
  for (let i = 0; i < roh.length && roh[i]; i += roh[i] + 1) {
    const art = roh[i + 1], x = roh.slice(i + 2, i + 1 + roh[i]).map((b) => b & 255);
    if (art === 2 || art === 3) for (let k = 0; k + 1 < x.length; k += 2) dienste.push(langform(x[k] | (x[k + 1] << 8)));
    if (art === 6 || art === 7) for (let k = 0; k + 15 < x.length; k += 16) dienste.push(hex(x.slice(k, k + 16).reverse()).replace(/^(.{8})(.{4})(.{4})(.{4})/, '$1-$2-$3-$4-'));
    if (art === 255 && (x[0] | (x[1] << 8)) === ZWIFT) zwift = x.slice(2);
  }
  return { dienste, zwift };
}

// ---- LG: Dienst `com.webos.service.blegatt`

interface Bruecke { onservicecallback: (s: string) => void; call(ziel: string, daten: string): void; cancel(): void }
interface Lgantwort { returnValue?: boolean; errorCode?: number; errorText?: string; event?: string; values?: any; isEnabled?: boolean; devices?: any[] }
type Fenster = { PalmServiceBridge?: new () => Bruecke; WebOSServiceBridge?: new () => Bruecke; tizen?: any; webapis?: any };
const fenster = window as unknown as Fenster;

/** Ein Abo, das bis `cancel` Antworten liefert. */
function luna(methode: string, daten: object, hoere: (a: Lgantwort) => void): Bruecke {
  const b = new (fenster.WebOSServiceBridge ?? fenster.PalmServiceBridge)!();
  b.onservicecallback = (s) => { try { hoere(JSON.parse(s)); } catch { /* unlesbar */ } };
  b.call(`luna://com.webos.service.blegatt/${methode}`, JSON.stringify(daten));
  return b;
}
const offen = new Set<Bruecke>(); // sonst räumt der Browser sie vor der Antwort weg
const frage = (methode: string, daten: object) => frist(new Promise<Lgantwort>((ok, f) => {
  const b = luna(methode, daten, (a) => { offen.delete(b); if (a.returnValue === false) f(new Error(a.errorText)); else ok(a); });
  offen.add(b);
}), 8000);

function lg(gefunden: (f: Fund) => void): Treiber {
  interface Verbindung { abo: Bruecke; steht: boolean; ende(): void; wartet: Set<{ passt(a: Lgantwort): boolean; ok(a: Lgantwort): void; f(e: Error): void }>; hoert: Map<string, (b: Bytes) => void> }
  const offene = new Map<string, Verbindung>();
  let abo: Bruecke | null = null, wieder = 0, bereit: Bruecke;
  const warte = (v: Verbindung, passt: (a: Lgantwort) => boolean, ms: number) => {
    let w: { passt: typeof passt; ok(a: Lgantwort): void; f(e: Error): void };
    return frist(new Promise<Lgantwort>((ok, f) => v.wartet.add((w = { passt, ok, f }))), ms).finally(() => v.wartet.delete(w));
  };
  function schluss(id: string, v: Verbindung) {
    if (offene.get(id) !== v) return;
    offene.delete(id);
    v.abo?.cancel();
    for (const w of v.wartet) w.f(new Error('getrennt'));
    v.ende();
  }
  function scanne() {
    abo?.cancel();
    abo = luna('startScan', { subscribe: true }, (a) => {
      for (const d of a.devices ?? []) gefunden({ id: d.address, name: d.name ?? '', ...werbung(d.scanRecord ?? []) });
    });
  }
  // Im Hintergrund kappt webOS alle Verbindungen, ohne dass die App es sicher erfährt.
  document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'visible') for (const [id, v] of [...offene]) schluss(id, v); });
  return {
    bereit(f) { bereit = luna('isEnabled', { subscribe: true }, (a) => f(a.returnValue !== false && !!a.isEnabled)); void bereit; },
    suche(an) {
      clearInterval(wieder);
      if (an) {
        scanne();
        // Nach 60 s endet die Suche von selbst.
        wieder = window.setInterval(() => void frage('stopScan', {}).catch(() => {}).then(() => abo && scanne()), 55_000);
      } else if (abo) {
        abo.cancel();
        abo = null;
        void frage('stopScan', {}).catch(() => {});
      }
    },
    async verbinde(id, getrennt) {
      const v = { steht: false, ende: getrennt, wartet: new Set(), hoert: new Map() } as unknown as Verbindung;
      offene.set(id, v);
      v.abo = luna('client/connect', { address: id, subscribe: true }, (a) => {
        if (a.returnValue === false && !a.event) return schluss(id, v);
        if (a.event === 'onConnectionStateChange') {
          if (a.values?.connected) v.steht = true;
          else if (v.steht || !a.values?.connecting) return schluss(id, v);
        }
        const c = a.values?.changed;
        for (const x of c ? [c].flat() : []) v.hoert.get(langform(x.characteristic))?.((x.value?.bytes ?? []).map((b: number) => b & 255));
        for (const w of [...v.wartet]) if (w.passt(a)) w.ok(a);
      });
      if (!v.steht) await warte(v, () => v.steht, 15_000);
      const da = warte(v, (a) => a.event === 'onServicesDiscovered', 10_000);
      await Promise.all([frage('client/discoverServices', { address: id }), da]);
      const liste = warte(v, (a) => a.event === 'onServicesDiscovered' && !!a.values?.services, 10_000);
      const [, a] = await Promise.all([frage('client/getServices', { address: id }), liste]);
      const dienste: Dienste = new Map();
      for (const d of a.values.services) dienste.set(langform(d.service), d.characteristics.map((c: any): Merkmal => {
        const uuid = langform(c.characteristic), ort = { address: id, service: d.service, characteristic: c.characteristic };
        // Fehlt nur die Meldung danach, entscheidet der Kern an der Antwort des Trainers.
        const danach = (event: string) => warte(v, (x) => x.event === event && JSON.stringify(x.values).toLowerCase().includes(uuid), 1500);
        return {
          uuid,
          async lesen() {
            const [, x] = await Promise.all([frage('client/readCharacteristic', ort), danach('onCharacteristicRead')]);
            const w = [x.values.values ?? x.values.characteristic ?? []].flat().find((y: any) => langform(y.characteristic ?? '') === uuid);
            return (w?.value?.bytes ?? []).map((b: number) => b & 255);
          },
          async schreiben(b) {
            const fertig = danach('onCharacteristicWrite').then((x) => { if (x.returnValue === false) throw new Error(x.errorText); }, (e) => { if (!v.steht || offene.get(id) !== v) throw e; });
            await Promise.all([frage('client/writeCharacteristic', { ...ort, value: { bytes: b } }), fertig]);
          },
          async hoeren(f) {
            v.hoert.set(uuid, f);
            await frage('client/setCharacteristicNotification', { ...ort, enable: true });
            // Laut LG „falls nötig“; ob ein Modell es selbst tut, sagt die Beschreibung nicht.
            await frage('client/writeDescriptor', { ...ort, descriptor: langform('2902'), notification: 'ENABLE_NOTIFICATION_VALUE' }).catch(() => {});
          },
        };
      }));
      return dienste;
    },
    trenne(id) {
      const v = offene.get(id);
      void frage('client/disconnect', { address: id }).catch(() => {});
      if (v) schluss(id, v);
    },
  };
}

// ---- Samsung: `tizen.bluetooth`

function samsung(gefunden: (f: Fund) => void): Treiber {
  const bt = fenster.tizen.bluetooth, funk = bt.getLEAdapter(), gesehen = new Map<string, any>(), warten = new Map<string, (d: any) => void>();
  let sucht = false, laeuft = false;
  function scanne() {
    const soll = sucht || warten.size > 0;
    if (soll === laeuft) return;
    laeuft = soll;
    if (!soll) return void funk.stopScan();
    funk.startScan((d: any) => {
      gesehen.set(d.address, d);
      warten.get(d.address)?.(d);
      const z = [d.manufacturerData ?? []].flat().find((x: any) => parseInt(x.id, 16) === ZWIFT)?.data;
      if (sucht) gefunden({ id: d.address, name: d.name ?? '', dienste: (d.uuids ?? []).map(langform), zwift: typeof z === 'string' ? (z.replace(/^0x/, '').match(/../g) ?? []).map((x) => parseInt(x, 16)) : [...(z ?? [])] });
    }, () => { laeuft = false; });
  }
  return {
    bereit(f) {
      const a = bt.getDefaultAdapter();
      f(!!a.powered);
      a.setChangeListener?.({ onstatechanged: (an: boolean) => { laeuft = false; f(an); }, onnamechanged() {}, onvisibilitychanged() {} });
    },
    suche(an) { sucht = an; scanne(); },
    async verbinde(id, getrennt) {
      let d = gesehen.get(id);
      if (!d) try { d = await frist(new Promise((ok) => { warten.set(id, ok); scanne(); }), 15_000); } finally { warten.delete(id); scanne(); }
      const abo = d.addConnectStateChangeListener({ onconnected() {}, ondisconnected() { d.removeConnectStateChangeListener(abo); getrennt(); } });
      if (!d.isConnected?.()) await frist(new Promise<void>((ok, f) => d.connect(ok, f)), 15_000);
      const dienste: Dienste = new Map();
      for (const kurz of [...d.getServiceAllUuids()]) dienste.set(langform(kurz), [...d.getService(kurz).characteristics].map((c: any): Merkmal => ({
        uuid: langform(c.uuid),
        lesen: () => frist(new Promise<Bytes>((ok, f) => c.readValue((b: Bytes) => ok([...b].map((x) => x & 255)), f)), 3000),
        schreiben: (b) => frist(new Promise<void>((ok, f) => c.writeValue(b, () => ok(), f)), 3000),
        hoeren: async (f) => void c.addValueChangeListener((b: Bytes) => f([...b].map((x) => x & 255))),
      })));
      return dienste;
    },
    trenne(id) { try { gesehen.get(id)?.disconnect(); } catch { /* war schon getrennt */ } },
  };
}

// ---- Beide: dieselbe Form wie Web Bluetooth

class Geraet extends EventTarget {
  name = '';
  constructor(readonly id: string, private treiber: Treiber) { super(); }
  gatt = {
    connected: false,
    connect: async () => {
      const dienste = await this.treiber.verbinde(this.id, () => {
        if (!this.gatt.connected) return;
        this.gatt.connected = false;
        this.dispatchEvent(new Event('gattserverdisconnected'));
      }).catch((e) => { this.treiber.trenne(this.id); throw e; }); // keine halbe Verbindung stehen lassen
      this.gatt.connected = true;
      const suche = <T>(x: T | undefined) => { if (!x) throw new Error('fehlt'); return x; };
      return {
        ziel: this.gatt,
        get connected() { return this.ziel.connected; },
        getPrimaryService: async (u: string | number) => {
          const merkmale = suche(dienste.get(langform(u)));
          return { getCharacteristic: async (m: string | number) => new Eigenschaft(suche(merkmale.find((x) => x.uuid === langform(m)))) };
        },
      };
    },
    disconnect: () => this.treiber.trenne(this.id),
  };
}
class Eigenschaft extends EventTarget {
  value?: DataView;
  // Die Art des Schreibens wählt der Fernseher selbst.
  properties = { write: true, writeWithoutResponse: false };
  constructor(private m: Merkmal) { super(); }
  readValue = async () => sicht(await this.m.lesen());
  startNotifications = () => this.m.hoeren((b) => { this.value = sicht(b); this.dispatchEvent(new Event('characteristicvaluechanged')); });
  writeValueWithResponse = (b: Uint8Array) => this.m.schreiben([...b]);
}
const sicht = (b: Bytes) => new DataView(new Uint8Array(b).buffer);

export const LG = !!(fenster.WebOSServiceBridge ?? fenster.PalmServiceBridge);
export const SAMSUNG = !!fenster.tizen?.application;
export interface Fernseher { /** Meldet ab jetzt, ob Bluetooth an ist. */ starte(): void; geraet(id: string): BluetoothDevice; suche(an: boolean): void }

export function fernseher(arten: Geraetearten, melde: Melde): Fernseher {
  const nummern = new Map([...arten.dienste.map((d) => [langform(d.nr), d.nr] as const), ...arten.lang.map(([nr, u]) => [u.toLowerCase(), nr] as const)]);
  const erlaubt = new Set(arten.dienste.map((d) => d.nr)), geraete = new Map<string, Geraet>();
  const merke = (id: string): Geraet => { let g = geraete.get(id); if (!g) geraete.set(id, (g = new Geraet(id, treiber!))); return g; };
  const gefunden = (f: Fund) => {
    const dienste = [...new Set(f.dienste.map((u) => nummern.get(u)).filter((n) => n !== undefined && erlaubt.has(n)))];
    if (f.name) merke(f.id).name = f.name;
    if (dienste.length) melde({ art: 'gefunden', id: f.id, name: f.name, dienste, zwift: f.zwift });
  };
  let treiber: Treiber | null = null;
  try { treiber = LG ? lg(gefunden) : samsung(gefunden); } catch { /* Samsung: nicht auf jedem Modell */ }
  const starte = () => { try { treiber?.bereit((an) => melde({ art: 'bluetooth', an })); } catch { /* bleibt aus */ } };
  // Samsung schaltet sonst nach einer Weile den Bildschirmschoner ein. LG regelt das in `appinfo.json`.
  try { fenster.webapis?.appcommon.setScreenSaver(fenster.webapis.appcommon.AppCommonScreenSaverState.SCREEN_SAVER_OFF); } catch { /* dann eben mit */ }
  return { starte, geraet: (id) => merke(id) as unknown as BluetoothDevice, suche: (an) => { try { treiber?.suche(an); } catch { /* Funk aus */ } } };
}
/** Schließt die App, wenn es nichts mehr gibt, wohin „Zurück“ führen könnte. */
export const schliesse = () => { if (SAMSUNG) fenster.tizen.application.getCurrentApplication().exit(); else window.close(); };
