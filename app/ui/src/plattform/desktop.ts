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
  // Auf iPhone und iPad stimmen die Ränder aus dem CSS nach dem Drehen oft nicht, darum kommen sie von der App.
  const raender = async () => {
    const r = await t.core.invoke<number[] | null>('raender');
    // Kennt auch das Fenster noch die Ränder vom Hochformat, gehört der Platz für die Kamera nach links und rechts.
    if (r && innerWidth > innerHeight && r[0] >= 40 && !r[1] && !r[3]) [r[0], r[1], r[2], r[3]] = [0, r[0], 21, r[0]];
    if (r) ['oben', 'rechts', 'unten', 'links'].forEach((s, i) => document.documentElement.style.setProperty(`--r-${s}`, `${r[i]}px`));
    return !!r;
  };
  void raender().then((noetig) => {
    if (!noetig) return;
    // Das Fenster dreht sich erst nach dem Start fertig.
    for (const ms of [300, 1000, 3000]) setTimeout(raender, ms);
    for (const was of ['resize', 'focus']) addEventListener(was, raender);
    document.addEventListener('visibilitychange', raender);
  });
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
