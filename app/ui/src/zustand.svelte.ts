import { browser } from './plattform/browser';
import { desktop } from './plattform/desktop';
import { LG, SAMSUNG } from './plattform/tv';
import { dateiname } from './format';
import { stelleSprache, t } from './sprache.svelte';
import { spiele } from './toene';
import type { Ansicht, Ergebnis } from './typen';

export type Seite = 'start' | 'workouts' | 'verlauf' | 'profil' | 'einheit' | 'editor';

class Zustand {
  a = $state.raw<Ansicht | null>(null);
  seite = $state<Seite>('start');
  einheit = $state<string | null>(null);
  /** Was der Editor öffnet; `id: null` heißt neu. */
  editor = $state<{ id: string | null; kopie: boolean }>({ id: null, kopie: false });
  workout = $state<string | null>(null);
  /** Editor zeigt % der FTP statt Watt; gilt bis zum Beenden der App. */
  prozent = $state(false);
  startfehler = $state<string | null>(null);
  toast = $state<{ text: string; fehler: boolean; seit: number } | null>(null);
  geraeteOffen = $state(false);
  /** Anleitung zum Zwift Click */
  anleitung = $state(false);
}
export const z = new Zustand();
export const plattform = window.__TAURI__ ? desktop(window.__TAURI__) : browser();
/** Nur für Texte, die Tasten oder Einstellungen des Systems nennen. Das iPad gibt sich als Mac aus, hat aber einen Berührungsbildschirm. */
export const SYSTEM = LG || SAMSUNG ? 'fernseher' : ((u) => /Android/.test(u) ? 'android' : /iPhone|iPad/.test(u) || (/Mac/.test(u) && navigator.maxTouchPoints > 1) ? 'ios' : /Mac/.test(u) ? 'mac' : /Linux/.test(u) ? 'linux' : 'windows')(navigator.userAgent);
export const MAC = SYSTEM === 'mac';
/** Bedient wird mit der Fernbedienung. Die Kennung setzt bei Android `MainActivity.kt`; `?tv` ist für die Prüfung. */
export const TV = LG || SAMSUNG || /TornanteTV/.test(navigator.userAgent) || new URLSearchParams(location.search).has('tv');

let ausblenden: ReturnType<typeof setTimeout>;
export function melde(text: string, fehler = false) {
  z.toast = { text, fehler, seit: Date.now() };
  clearTimeout(ausblenden);
  ausblenden = setTimeout(() => (z.toast = null), fehler ? 9000 : 5000);
}

/** Gibt `neu` zurück, aber mit den alten Objekten überall, wo sich nichts geändert hat.
    Der Kern schickt viermal in der Sekunde alles; so rechnet und zeichnet die Oberfläche nur, was wirklich anders ist. */
function behalte<T>(alt: T, neu: T): T {
  if (Object.is(alt, neu) || !alt || !neu || typeof alt !== 'object' || typeof neu !== 'object' || Array.isArray(alt) !== Array.isArray(neu)) return neu;
  const k = Object.keys(neu) as (keyof T)[];
  let gleich = k.length === Object.keys(alt).length;
  for (const x of k) {
    neu[x] = behalte(alt[x], neu[x]);
    gleich &&= x in alt && Object.is(alt[x], neu[x]);
  }
  return gleich ? alt : neu;
}

function zeige(neu: Ansicht) {
  const vorher = z.a, a = behalte(vorher, neu)!;
  stelleSprache(a.sprache);
  z.a = a;
  // Fahrt zu Ende: direkt zur Zusammenfassung
  if (vorher?.fahrt && !a.fahrt) {
    if (a.zuletzt) {
      z.einheit = a.zuletzt;
      z.seite = 'einheit';
    } else {
      z.seite = 'start';
      melde(t('Die Fahrt war zu kurz zum Speichern.'));
    }
  }
  if (a.fahrt && !vorher?.fahrt) z.geraeteOffen = false;
}

/** Schickt eine Eingabe an den Kern und zeigt Fehler an. */
export async function tu(art: string, daten: object = {}): Promise<Ergebnis> {
  const r = await plattform.rufe({ art, ...daten });
  if (r.fehler) melde(r.fehler, true);
  return r;
}

export async function starte() {
  try {
    await plattform.starte({ ansicht: zeige, ton: spiele, fehler: (text) => melde(text, true) });
  } catch (e) {
    z.startfehler = e instanceof Error ? e.message : String(e);
  }
}

export async function exportiereZwo(id: string) {
  const r = await tu('workout_export', { id });
  if (r.fehler) return;
  try {
    if (await plattform.speichereDatei(`${dateiname(r.antwort.name)}.zwo`, new TextEncoder().encode(r.antwort.text))) melde(t('ZWO-Datei gespeichert.'));
  } catch {
    melde(t('Die Datei ließ sich nicht speichern.'), true);
  }
}

export async function exportiereFit(id: string, name: string) {
  const r = await tu('fit', { id, stuecke: await plattform.stuecke(id) });
  if (r.fehler) return;
  try {
    if (await plattform.speichereDatei(name, new Uint8Array(r.antwort.bytes))) melde(t('FIT-Datei gespeichert.'));
  } catch {
    melde(t('Die Datei ließ sich nicht speichern.'), true);
  }
}
