// Der Zwift Click in der Oberfläche. Welche Taste was tut, bestimmt der Kern (`click::BELEGUNG`) und liefert es in der Ansicht mit.
import type { Text } from '../sprache.svelte';
import type { Click, Funktion, Knopf } from '../typen';

/** Tasten je Teil, von oben nach unten wie auf dem Click. */
export const LINKS: Knopf[] = ['minus', 'hoch', 'links', 'rechts', 'runter'];
export const RECHTS: Knopf[] = ['plus', 'y', 'z', 'a', 'b'];
export const ZEICHEN: Record<Knopf, string> = { plus: '+', minus: '−', a: 'A', b: 'B', y: 'Y', z: 'Z', links: '←', hoch: '↑', rechts: '→', runter: '↓' };
export const TUT: Record<Funktion, Text> = {
  schwerer: 'Schwerer', leichter: 'Leichter', pause: 'Pause und Weiter', beenden: 'Fahrt beenden', ueberspringen: 'Abschnitt überspringen', zurueck: 'Überspringen zurücknehmen',
  modus: 'Betriebsart', werte: 'Mehr Werte', musik: 'Musik an und aus', titel: 'Nächster Titel', lauter: 'Lauter', leiser: 'Leiser',
};

export const funktion = (c: Click | null | undefined, k: Knopf) => (Object.entries(c?.belegung ?? {}) as [Funktion, Knopf][]).find(([, x]) => x === k)?.[0];
/** Alle Tasten, die der Click gerade brauchbar hat. */
export const tasten = (c: Click | null | undefined) => new Set<Knopf>(Object.values(c?.belegung ?? {}));
