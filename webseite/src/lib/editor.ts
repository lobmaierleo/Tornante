// Regeln für das Ziehen im kleinen Editor. Raster und Zonen wie in der App, FTP fest 200 W.
export type Block = { watt: number; dauer: number };
export const FTP = 200, WATT = { von: 50, bis: 400, schritt: 5 }, DAUER = { von: 30, bis: 1200, schritt: 30 };
/** Obergrenzen der Zonen 1 bis 6 in Prozent der FTP */
const GRENZEN = [55, 75, 90, 105, 120, 150];
/** Watt, die die ganze Höhe füllen; darüber bleibt Platz für die Beschriftung. */
const SPITZE = 470;

const raste = (x: number, { von, bis, schritt }: typeof WATT) => Math.min(bis, Math.max(von, Math.round(x / schritt) * schritt));
export const zieheWatt = (b: Block, watt: number): Block => ({ ...b, watt: raste(watt, WATT) });
export const zieheDauer = (b: Block, sekunden: number): Block => ({ ...b, dauer: raste(sekunden, DAUER) });
export function zone(watt: number): 1 | 2 | 3 | 4 | 5 | 6 | 7 {
  const i = GRENZEN.findIndex((g) => Math.round((watt / FTP) * 100) <= g);
  return (i < 0 ? 7 : i + 1) as 1;
}
/** Anteil der Zeichenhöhe und zurück. Die Krümmung gibt den üblichen Werten um 200 W mehr Platz. */
export const hoehe = (watt: number) => (watt / SPITZE) ** 0.8;
export const wattBei = (anteil: number) => Math.max(0, anteil) ** 1.25 * SPITZE;
export function spanne(s: number): string {
  if (s < 60) return `${s} s`;
  return s % 60 ? `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')} min` : `${s / 60} min`;
}
