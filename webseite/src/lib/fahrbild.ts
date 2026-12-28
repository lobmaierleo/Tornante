// Die vorgeführte Fahrt: „Schwelle 4 × 8“ aus der App, Zeiten in Minuten. Feste Werte, damit Server und Browser dasselbe Bild zeigen.
import { zone } from './editor.ts';
export type Teil = { min: number; watt: number; zone: number };
export const SCHRITT = 0.2;
// Gezeichnet für eine FTP von 250 W, die Zonenrechnung der Seite kennt nur 200 W.
const teil = (min: number, watt: number): Teil => ({ min, watt, zone: zone(watt * 0.8) });
export const BLOECKE: Teil[] = [teil(5, 115), teil(5, 170), teil(2, 215), teil(8, 250), teil(4, 120), teil(8, 250), teil(4, 120), teil(8, 250), teil(4, 120), teil(8, 250), teil(6, 105)];
export const DAUER = BLOECKE.reduce((s, b) => s + b.min, 0);
export function blockBei(min: number): Teil {
  let ab = 0;
  return BLOECKE.find((b) => (ab += b.min) > min) ?? BLOECKE[BLOECKE.length - 1];
}
/** Gefahrene Watt je Schritt: folgt dem Ziel mit etwas Trägheit und Schwankung. */
export const WERTE: number[] = (() => {
  let watt = 90;
  return Array.from({ length: Math.round(DAUER / SCHRITT) + 1 }, (_, i) => {
    watt += (blockBei(i * SCHRITT).watt - watt) * 0.6;
    return Math.round(watt + 4 * Math.sin(i * 1.7) + 3 * Math.sin(i * 0.61 + 1));
  });
})();
