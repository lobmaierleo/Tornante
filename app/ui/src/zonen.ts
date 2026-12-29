// Zonen als Farbe. Grenzen wie im Kern (aufzeichnung.rs, `zone`): Obergrenzen der Zonen 1 bis 6 in Prozent der FTP.
import type { Text } from './sprache.svelte';
import type { Block } from './typen';

export const NAMEN: Text[] = ['Erholung', 'Grundlage', 'Tempo#Zone', 'Schwelle', 'VO₂max', 'Anaerob', 'Sprint'];
/** 1 bis 7; `anteil` 1 = FTP */
export function zone(anteil: number, grenzen: number[]): number {
  const i = grenzen.findIndex((g) => Math.round(anteil * 100) <= g);
  return i < 0 ? 7 : i + 1;
}
/** Teile einer Rampe mit fester Zone, `ab` und `bis` als Anteil der Dauer */
function teile([v, n]: [number, number], grenzen: number[]): { zone: number; ab: number; bis: number }[] {
  if (v === n) return [{ zone: zone(v, grenzen), ab: 0, bis: 1 }];
  const schnitte = grenzen.map((g) => ((g + 0.5) / 100 - v) / (n - v)).filter((x) => x > 0 && x < 1).sort((a, b) => a - b);
  const p = [0, ...schnitte, 1];
  return p.slice(1).map((bis, i) => ({ zone: zone(v + ((p[i] + bis) / 2) * (n - v), grenzen), ab: p[i], bis }));
}
/** CSS-Hintergrund eines Abschnitts; eine Rampe wechselt die Farbe genau an der Zonengrenze. */
export function farbe(b: Block, grenzen: number[]): string {
  if (b.steigung) return 'var(--berg)';
  if (!b.leistung) return 'repeating-linear-gradient(135deg,var(--z1) 0 5px,color-mix(in srgb,var(--z1) 45%,transparent) 5px 10px)';
  const t = teile(b.leistung, grenzen);
  if (t.length === 1) return `var(--z${t[0].zone})`;
  return `linear-gradient(90deg,${t.map((x) => `var(--z${x.zone}) ${(x.ab * 100).toFixed(2)}% ${(x.bis * 100).toFixed(2)}%`).join(',')})`;
}
/** Geplante Sekunden je Zone; Steigung und freies Fahren zählen nicht. */
export function zonenzeit(bloecke: Block[], grenzen: number[]): number[] {
  const s = Array<number>(7).fill(0);
  for (const b of bloecke) if (b.leistung) for (const t of teile(b.leistung, grenzen)) s[t.zone - 1] += (t.bis - t.ab) * b.dauer;
  return s;
}
