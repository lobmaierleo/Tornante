// Was die Tasten am Zwift Click tun, verkürzt auf die Teile, die die Seite vorführt. Die echte Regel steht im Kern der App (`click::BELEGUNG`).
export type Taste = 'plus' | 'minus' | 'y' | 'a' | 'z' | 'b' | 'hoch' | 'links' | 'rechts' | 'runter';
export type Stand = { gang: number; laeuft: boolean; titel: number };
export const GAENGE = 21;
export const TITEL = [
  { name: 'Kehre um Kehre', interpret: 'Die Serpentinen', lauf: 38 },
  { name: 'Letzte Rampe', interpret: 'Kammlinie', lauf: 4 },
  { name: 'Ohne Bremse ins Tal', interpret: 'Talwind', lauf: 4 },
];
export const ANFANG: Stand = { gang: 11, laeuft: true, titel: 0 };

/** Jede Taste hat genau eine Funktion. */
export function druck(s: Stand, t: Taste): Stand {
  if (t === 'plus') return { ...s, gang: Math.min(GAENGE, s.gang + 1) };
  if (t === 'minus') return { ...s, gang: Math.max(1, s.gang - 1) };
  if (t === 'y') return { ...s, laeuft: !s.laeuft };
  if (t === 'z') return { ...s, titel: (s.titel + 1) % TITEL.length, laeuft: true };
  return s;
}
