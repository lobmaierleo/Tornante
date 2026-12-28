// Was die Tasten am Zwift Click tun, verkürzt auf die Teile, die die Seite vorführt. Die echte Regel steht im Kern der App.
export type Taste = 'plus' | 'minus' | 'y' | 'a' | 'z' | 'b' | 'hoch' | 'links' | 'rechts' | 'runter';
export type Stand = { gang: number; musikBis: number; laeuft: boolean; titel: number; laut: number };
export const GAENGE = 21, MUSIKZEIT = 5000;
export const TITEL = [
  { name: 'Kehre um Kehre', interpret: 'Die Serpentinen', lauf: 38 },
  { name: 'Letzte Rampe', interpret: 'Kammlinie', lauf: 4 },
  { name: 'Ohne Bremse ins Tal', interpret: 'Talwind', lauf: 4 },
];
export const ANFANG: Stand = { gang: 11, musikBis: 0, laeuft: true, titel: 0, laut: 60 };

export const musikAn = (s: Stand, jetzt: number) => jetzt < s.musikBis;
const begrenzt = (x: number, von: number, bis: number) => Math.min(bis, Math.max(von, x));

export function druck(s: Stand, t: Taste, jetzt: number): Stand {
  if (musikAn(s, jetzt) || t === 'y') {
    const n = { ...s, musikBis: jetzt + MUSIKZEIT };
    if (t === 'a') n.laeuft = !s.laeuft;
    if (t === 'z' || t === 'b') { n.titel = (s.titel + (t === 'z' ? 1 : TITEL.length - 1)) % TITEL.length; n.laeuft = true; }
    if (t === 'plus' || t === 'minus') n.laut = begrenzt(s.laut + (t === 'plus' ? 10 : -10), 0, 100);
    return n;
  }
  const um = t === 'plus' ? 1 : t === 'minus' || t === 'b' ? -1 : 0;
  return um ? { ...s, gang: begrenzt(s.gang + um, 1, GAENGE) } : s;
}
