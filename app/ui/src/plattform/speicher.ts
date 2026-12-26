// Schlüssel-Wert-Tabellen in IndexedDB; auf dem Mac liegt dieselbe Form in SQLite.
export type Eintrag = [tabelle: string, schluessel: string, wert: string | null];

/** `?demo` öffnet eine Vorführung mit eigenem Speicher; echte Workouts und Fahrten bleiben unberührt. */
export const VORFUEHRUNG = new URLSearchParams(location.search).has('demo');
export const NAME = VORFUEHRUNG ? 'indoor-cycling-demo' : 'indoor-cycling';

let db: Promise<IDBDatabase> | undefined;
function oeffne(): Promise<IDBDatabase> {
  return (db ??= new Promise((ok, fehler) => {
    const a = indexedDB.open(NAME, 1);
    a.onupgradeneeded = () => a.result.createObjectStore('eintraege');
    a.onsuccess = () => ok(a.result);
    a.onerror = () => fehler(a.error);
  }));
}
/** Alles in einer Transaktion: Entweder liegt der ganze Stand vor oder keiner. */
export async function speichere(eintraege: Eintrag[]): Promise<void> {
  const t = (await oeffne()).transaction('eintraege', 'readwrite');
  const s = t.objectStore('eintraege');
  for (const [tabelle, schluessel, wert] of eintraege) {
    if (wert === null) s.delete([tabelle, schluessel]);
    else s.put(wert, [tabelle, schluessel]);
  }
  return new Promise((ok, fehler) => {
    t.oncomplete = () => ok();
    t.onerror = t.onabort = () => fehler(t.error);
  });
}
export async function lade(tabelle: string, praefix = ''): Promise<[string, string, string][]> {
  const s = (await oeffne()).transaction('eintraege').objectStore('eintraege');
  const bereich = IDBKeyRange.bound([tabelle, praefix], [tabelle, praefix + '\uffff']);
  const warte = <T>(r: IDBRequest<T>) => new Promise<T>((ok, fehler) => { r.onsuccess = () => ok(r.result); r.onerror = () => fehler(r.error); });
  const [k, w] = await Promise.all([warte(s.getAllKeys(bereich)), warte(s.getAll(bereich))]);
  return k.map((x, i) => [tabelle, (x as string[])[1], w[i]]);
}
