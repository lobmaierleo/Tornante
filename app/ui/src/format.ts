import { pz, region, t, type Text } from './sprache.svelte';
import type { Block, Blockart, Einheit, Modus, Stellwert } from './typen';

const zwei = (n: number) => String(n).padStart(2, '0');
/** 6:42 oder 1:06:42 */
export function uhr(s: number): string {
  s = Math.max(0, Math.floor(s));
  const h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60;
  return h ? `${h}:${zwei(m)}:${zwei(s % 60)}` : `${m}:${zwei(s % 60)}`;
}
export const minuten = (s: number) => Math.max(1, Math.round(s / 60));
export const stunden = (s: number) => { const m = Math.round(s / 60); return `${Math.floor(m / 60)}:${zwei(m % 60)} h`; };
export const ganz = (x: number | null | undefined) => (x == null ? '–' : String(Math.round(x)));
export const komma = (x: number, stellen = 1) => x.toLocaleString(region(), { minimumFractionDigits: stellen, maximumFractionDigits: stellen });
export const strecke = (m: number, imperial: boolean) => `${komma(m / (imperial ? 1609.344 : 1000))} ${imperial ? 'mi' : 'km'}`;
export const tempo = (kmh: number | null, imperial: boolean) => (kmh == null ? '–' : `${komma(imperial ? kmh / 1.609344 : kmh)} ${imperial ? 'mph' : 'km/h'}`);

export const MODI: Record<Modus, [kurz: Text, lang: Text]> = {
  erg: ['ERG', 'Trainer hält die Zielleistung'],
  steigung: ['Steigung', 'Widerstand wie am Berg'],
  widerstand: ['Widerstand', 'Fester Widerstand'],
  ohne: ['Ohne', 'Trainer nicht steuern'],
};
export function stellwert(s: Stellwert): string {
  if (s.was === 'leistung') return `${Math.round(s.wert)} W`;
  if (s.was === 'gang') return t('Gang {nr}', { nr: s.wert });
  if (s.was === 'steigung') return pz(komma(s.wert));
  return pz(Math.round(s.wert));
}
export const STELLNAME: Record<Stellwert['was'], Text> = { intensitaet: 'Intensität', leistung: 'Zielleistung', steigung: 'Steigung', widerstand: 'Widerstand', gang: 'Gang' };
export const ARTEN: Record<Blockart, Text> = { einfahren: 'Einfahren', intervall: 'Intervall', pause: 'Pause#Abschnitt', fahren: 'Gleichmäßig', ausfahren: 'Ausfahren', frei: 'Frei fahren' };
/** Höhe einer Steigung im Balkenbild: Ebene wie ein freier Abschnitt, 10 % etwa wie ein hartes Intervall. */
export const berg = (s: number) => Math.max(0.12, 0.45 + s * 0.06);
/** Höhe eines Abschnitts am Anfang und Ende, 1 = FTP. */
export const hoehen = (b: Block): [number, number] => b.leistung ?? (b.steigung ? [berg(b.steigung[0]), berg(b.steigung[1])] : [0.45, 0.45]);
/** 4 oder −2,5 */
export const prozent = (x: number) => x.toLocaleString(region(), { maximumFractionDigits: 1 }).replace('-', '−');
export const spanne = ([a, b]: [number, number]) => pz(a === b ? prozent(a) : t('{von} bis {bis}', { von: prozent(a), bis: prozent(b) }));
export const grad = (x: number | null | undefined) => (x == null ? '–' : komma(x));

// ---- Datum ----
/** Ortszeit am Tag der Fahrt, auch wenn der Rechner inzwischen woanders steht. */
const ort = (e: Einheit) => new Date((e.start + e.zone_min * 60) * 1000);
const tagNr = (d: Date) => Math.floor(d.getTime() / 864e5);
const heute = () => tagNr(new Date(Date.now() - new Date().getTimezoneOffset() * 6e4));
const datum = (o: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat(region(), { ...o, timeZone: 'UTC' });
const jahr = (d: Date) => (d.getUTCFullYear() === new Date().getFullYear() ? undefined : 'numeric');
export function tag(e: Einheit): string {
  const d = ort(e), h = heute() - tagNr(d);
  if (h === 0) return t('Heute');
  if (h === 1) return t('Gestern');
  return datum({ weekday: 'short', day: 'numeric', month: 'numeric', year: jahr(d) }).format(d);
}
/** Montag der Woche als Tagesnummer; der 1.1.1970 war ein Donnerstag. */
const montag = (nr: number) => nr - ((nr + 3) % 7);
export function wochen(alle: Einheit[]): { name: string; einheiten: Einheit[] }[] {
  const jetzt = montag(heute()), map = new Map<number, Einheit[]>();
  for (const e of alle) {
    const w = montag(tagNr(ort(e)));
    map.set(w, [...(map.get(w) ?? []), e]);
  }
  return [...map].map(([w, einheiten]) => {
    const von = new Date(w * 864e5), bis = new Date((w + 6) * 864e5);
    const name = w === jetzt ? t('Diese Woche') : w === jetzt - 7 ? t('Letzte Woche') : datum({ day: 'numeric', month: 'long', year: jahr(bis) }).formatRange(von, bis);
    return { name, einheiten };
  });
}
export const dateiname = (name: string) => name.replace(/[/\\:*?"<>|\p{Cc}]/gu, ' ').trim() || 'Workout';
export function fitName(e: Einheit): string {
  const d = ort(e).toISOString();
  return `${d.slice(0, 10)} ${d.slice(11, 16).replace(':', '-')} ${dateiname(e.name)}.fit`;
}

// ---- Überschriften ----
/** „4 × 8“ bleibt beim Umbruch zusammen. */
export const fest = (t: string) => t.replace(/ × /g, '\u00a0×\u00a0');
/** Schriftgröße, mit der ein Titel möglichst in eine Zeile der Breite `platz` passt */
export const titelgroesse = (t: string, platz: string, von: number, bis: number) => `clamp(${von}px,calc((${platz}) / ${(Math.max(6, t.length) * 0.6).toFixed(1)}),${bis}px)`;
