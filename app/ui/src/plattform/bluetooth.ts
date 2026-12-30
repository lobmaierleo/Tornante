// Web Bluetooth: verbindet, abonniert und reicht Bytes durch. Was sie bedeuten, weiß nur der Kern.
import type { Fernseher } from './tv';
const FRIST_MS = 20_000;

type Melde = (eingabe: object) => void;
/** Welche Dienste und Merkmale es gibt, sagt der Kern (`geraetearten`). */
export interface Geraetearten {
  dienste: { nr: number; lesen: number[]; hoeren: number[]; schreiben: number[]; allein: boolean; nur_mit: number[] }[];
  /** Lange Kennungen zu den eigenen Nummern des Kerns */
  lang: [number, string][];
  /** Merkmale, die ein Gerät erst verraten; sie zählen als Dienst. */
  kennzeichen: number[];
  /** Hier nicht auf eine Bestätigung warten, wenn das Merkmal es zulässt. */
  ohne_antwort: number[];
}
interface Verbindung { geraet: BluetoothDevice; schreibt: Map<number, BluetoothRemoteGATTCharacteristic>; kette: Promise<unknown>; lauf: number }

export class Bluetooth {
  private geraete = new Map<string, Verbindung>();
  private lang: Map<number, string>;
  /** Fernseher holen Geräte über ihre Kennung statt über eine Auswahl. */
  fern: Fernseher | null = null;
  constructor(private arten: Geraetearten, private melde: Melde) { this.lang = new Map(arten.lang); }
  private uuid = (n: number) => this.lang.get(n) ?? n;

  static verfuegbar = () => 'bluetooth' in navigator;

  /** Früher erlaubte Geräte, falls der Browser sie herausgibt. */
  async bekannte(): Promise<void> {
    try {
      for (const g of (await navigator.bluetooth.getDevices?.()) ?? []) this.merke(g);
    } catch { /* dann eben neue Auswahl */ }
  }
  async waehle(): Promise<void> {
    let g: BluetoothDevice;
    const dienste = this.arten.dienste.map((d) => this.uuid(d.nr)), gesucht = this.arten.dienste.filter((d) => !d.nur_mit.length).map((d) => this.uuid(d.nr));
    try {
      g = await navigator.bluetooth.requestDevice({ filters: gesucht.map((d) => ({ services: [d] })), optionalServices: dienste });
    } catch (e) {
      if (e instanceof DOMException && e.name === 'NotFoundError') return; // abgebrochen
      throw e;
    }
    this.merke(g);
    await this.verbinde(g.id);
  }
  private merke(g: BluetoothDevice): Verbindung {
    let v = this.geraete.get(g.id);
    if (!v || v.geraet !== g) {
      v = { geraet: g, schreibt: new Map(), kette: Promise.resolve(), lauf: 0 };
      this.geraete.set(g.id, v);
      g.addEventListener('gattserverdisconnected', () => {
        v!.lauf++;
        v!.schreibt.clear();
        this.melde({ art: 'getrennt', id: g.id });
      });
    }
    return v;
  }
  async verbinde(id: string): Promise<void> {
    const v = this.geraete.get(id) ?? (this.fern && this.merke(this.fern.geraet(id)));
    if (!v) return this.melde({ art: 'fehlgeschlagen', id, auswahl_noetig: true });
    const lauf = ++v.lauf;
    const frist = setTimeout(() => v.lauf === lauf && v.geraet.gatt!.disconnect(), FRIST_MS);
    try {
      const gatt = await v.geraet.gatt!.connect();
      const dienste: number[] = [], start: { merkmal: number; daten: number[] }[] = [];
      for (const d of this.arten.dienste) {
        // Dieselbe Regel wie `zu_oeffnen` im Kern
        if ((d.allein && dienste.length) || (d.nur_mit.length && !d.nur_mit.some((n) => dienste.includes(n)))) continue;
        const dienst = await gatt.getPrimaryService(this.uuid(d.nr)).catch(() => null);
        if (!dienst) {
          if (!gatt.connected) throw new Error('getrennt');
          continue;
        }
        dienste.push(d.nr);
        for (const m of d.lesen) {
          const wert = await dienst.getCharacteristic(this.uuid(m)).then((c) => c.readValue()).catch(() => null);
          if (wert) start.push({ merkmal: m, daten: bytes(wert) });
        }
        for (const m of new Set([...d.hoeren, ...d.schreiben])) {
          const c = await dienst.getCharacteristic(this.uuid(m)).catch(() => null);
          if (!c) continue;
          if (this.arten.kennzeichen.includes(m)) dienste.push(m);
          if (d.schreiben.includes(m)) v.schreibt.set(m, c);
          if (!d.hoeren.includes(m)) continue;
          c.addEventListener('characteristicvaluechanged', () => {
            if (v.lauf === lauf && c.value) this.melde({ art: 'daten', id, merkmal: m, daten: bytes(c.value) });
          });
          await c.startNotifications();
        }
      }
      if (v.lauf !== lauf || !gatt.connected) throw new Error('getrennt');
      this.melde({ art: 'verbunden', id, name: v.geraet.name ?? '', dienste });
      for (const s of start) this.melde({ art: 'daten', id, ...s });
    } catch {
      if (v.geraet.gatt!.connected) v.geraet.gatt!.disconnect();
      this.melde({ art: 'fehlgeschlagen', id });
    } finally {
      clearTimeout(frist);
    }
  }
  trenne(id: string): void {
    const v = this.geraete.get(id);
    // Erst ausstehende Befehle (Reset) fertig senden
    v?.kette.finally(() => v.geraet.gatt!.disconnect());
  }
  schreibe(id: string, merkmal: number, daten: number[]): void {
    const v = this.geraete.get(id), c = v?.schreibt.get(merkmal);
    if (!v || !c) return;
    const b = new Uint8Array(daten);
    // Wiederholung und Fehlermeldung übernimmt der Kern.
    v.kette = v.kette.then(() => (c.properties.write && !(this.arten.ohne_antwort.includes(merkmal) && c.properties.writeWithoutResponse) ? c.writeValueWithResponse(b) : c.writeValueWithoutResponse(b))).catch(() => this.melde({ art: 'schreibfehler', id }));
  }
}
const bytes = (d: DataView) => [...new Uint8Array(d.buffer, d.byteOffset, d.byteLength)];
