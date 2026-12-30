import type { Ansicht, Ergebnis, Plattform, Ton } from '../typen';

interface Tauri {
  core: { invoke<T>(befehl: string, daten?: object): Promise<T> };
  event: { listen<T>(name: string, f: (e: { payload: T }) => void): Promise<() => void> };
}
declare global { interface Window { __TAURI__?: Tauri } }

/** App für Mac und Windows: Kern, Bluetooth, Uhr und SQLite laufen im Rust-Teil weiter, auch wenn das Fenster verdeckt ist. */
export function desktop(t: Tauri): Plattform {
  let zeige: (a: Ansicht) => void = () => {};
  const rufe = async (eingabe: object) => {
    const r = JSON.parse(await t.core.invoke<string>('aufruf', { eingabe: JSON.stringify(eingabe) })) as Ergebnis;
    if (r.ansicht) zeige(r.ansicht);
    return r;
  };
  return {
    art: 'app',
    dateien: true,
    async starte(e) {
      zeige = e.ansicht;
      await t.event.listen<string>('ansicht', (x) => e.ansicht(JSON.parse(x.payload)));
      await t.event.listen<Ton>('ton', (x) => e.ton(x.payload));
      await t.event.listen<string>('fehler', (x) => e.fehler(x.payload));
      await t.core.invoke('starte', { zoneMin: -new Date().getTimezoneOffset(), sprache: navigator.language });
    },
    rufe,
    stuecke: (id) => t.core.invoke<string[]>('stuecke', { id }),
    speichereDatei: (name, daten) => t.core.invoke<boolean>('speichere_datei', { name, daten: [...daten] }),
  };
}
