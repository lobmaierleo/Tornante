// Vom Scrollstand zur Stelle auf der Passstraße. Reine Rechnung, gezeichnet wird in teile/Pass.svelte.
export type Weg = readonly (readonly number[])[];
/** `bei` ist ein Scrollstand, `anteil` die gefahrene Weglänge von 0 bis 1, `x` und `y` die Stelle, auf die das Bild blickt. */
export type Marke = { bei: number; anteil: number; x: number; y: number };

const laengen = new WeakMap<Weg, number[]>();
/** Weglänge vom Tal bis zu jedem Punkt */
function laenge(weg: Weg): number[] {
  let l = laengen.get(weg);
  if (!l) {
    l = [0];
    for (let i = 1; i < weg.length; i++) l.push(l[i - 1] + Math.hypot(weg[i][0] - weg[i - 1][0], weg[i][1] - weg[i - 1][1]));
    laengen.set(weg, l);
  }
  return l;
}
const begrenzt = (x: number) => Math.min(1, Math.max(0, x));

/** Punkt nach `anteil` der Weglänge; `index` ist der letzte erreichte Stützpunkt. */
export function punktBei(weg: Weg, anteil: number): { x: number; y: number; index: number } {
  const l = laenge(weg), ziel = begrenzt(anteil) * l[l.length - 1];
  let index = 0;
  while (index < weg.length - 1 && l[index + 1] <= ziel) index++;
  if (index === weg.length - 1) return { x: weg[index][0], y: weg[index][1], index };
  const u = (ziel - l[index]) / (l[index + 1] - l[index]), [a, b] = [weg[index], weg[index + 1]];
  return { x: a[0] + (b[0] - a[0]) * u, y: a[1] + (b[1] - a[1]) * u, index };
}
export const anteilVon = (weg: Weg, index: number) => laenge(weg)[index] / laenge(weg)[weg.length - 1];

/** Stand zwischen den Marken. An jeder Marke wird die Fahrt langsam, dort steht der Text. `springend` hält immer an der nächsten Marke. */
export function stand(marken: readonly Marke[], bei: number, springend = false): Omit<Marke, 'bei'> {
  const i = Math.max(0, marken.findLastIndex((m) => m.bei <= bei)), a = marken[i], b = marken[Math.min(i + 1, marken.length - 1)];
  const u = a === b ? 0 : begrenzt((bei - a.bei) / (b.bei - a.bei)), t = springend ? Math.round(u) : u * u * (3 - 2 * u);
  const misch = (v: number, n: number) => v + (n - v) * t;
  return { anteil: misch(a.anteil, b.anteil), x: misch(a.x, b.x), y: misch(a.y, b.y) };
}

/** Sichtbarkeit in der Höhe `y`: Zwischen zwei Hängen liegt Nebel über der Straße. Je Nebel Kuppe, dichte und klare Höhe. */
export function sicht(nebel: readonly (readonly number[])[], y: number): number {
  const n = nebel.find(([kuppe, , klar]) => y <= kuppe && y >= klar);
  return n ? begrenzt((n[1] - y) / (n[1] - n[2])) : 1;
}
