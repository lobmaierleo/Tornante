// Was die Tasten am Zwift Click tun. Die Wirkung selbst steht im Kern (`click_druecke` in app.rs), die Auswahl außerhalb der Fahrt in Clickwahl.svelte.
import type { Click, Knopf } from '../typen';

export const LINKS: [Knopf, string][] = [['minus', 'Leichter'], ['hoch', 'Mehr Steigung oder Watt'], ['runter', 'Weniger Steigung oder Watt'], ['links', 'Zurück vor das Überspringen'], ['rechts', 'Überspringen oder neue Runde']];
export const RECHTS: [Knopf, string][] = [['plus', 'Schwerer'], ['b', 'Leichter, wie −'], ['y', 'Zurück auf Mitte'], ['a', 'Pause und Weiter'], ['z', 'Überspringen oder neue Runde']];
export const ZEICHEN: Record<Knopf, string> = { plus: '+', minus: '−', a: 'A', b: 'B', y: 'Y', z: 'Z', links: '←', hoch: '↑', rechts: '→', runter: '↓' };

/** Welche Tasten gerade wirklich da sind: nur verbundene Teile, links nicht, solange Zwift ihn sperrt. */
export function tasten(c: Click | null | undefined): Set<Knopf> {
  const da = new Set<Knopf>();
  for (const t of c?.teile ?? []) {
    if (!c!.zweiteilig) da.add('plus').add('minus');
    else if (t.gesperrt) continue;
    else for (const [k] of t.seite === 'links' ? LINKS : t.seite === 'rechts' ? RECHTS : []) da.add(k);
  }
  return da;
}
