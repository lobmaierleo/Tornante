import { describe, expect, test } from 'vitest';
import { anteilVon, punktBei, stand, type Marke, sicht } from './fahrt.ts';

// Erst 10 lang mit vielen Punkten, dann 30 mit einem: Punktzahl und Weglänge fallen auseinander.
const STRASSE: [number, number][] = [[0, 100], [5, 100], [10, 100], [10, 70]];

describe('punktBei', () => {
  test('Anfang und Ende', () => {
    expect(punktBei(STRASSE, 0)).toMatchObject({ x: 0, y: 100 });
    expect(punktBei(STRASSE, 1)).toMatchObject({ x: 10, y: 70 });
  });
  test('bleibt außerhalb von 0 bis 1 auf der Straße', () => {
    expect(punktBei(STRASSE, -1)).toEqual(punktBei(STRASSE, 0));
    expect(punktBei(STRASSE, 2)).toEqual(punktBei(STRASSE, 1));
  });
  test('misst die Weglänge, nicht die Punktzahl', () => {
    expect(punktBei(STRASSE, 0.5)).toEqual({ x: 10, y: 90, index: 2 });
  });
});
test('anteilVon ist die Umkehrung an den Stützpunkten', () => {
  expect(anteilVon(STRASSE, 2)).toBeCloseTo(0.25);
  expect(anteilVon(STRASSE, 3)).toBe(1);
});
describe('stand', () => {
  const MARKEN: Marke[] = [{ bei: 0, anteil: 0, x: 0, y: 900 }, { bei: 100, anteil: 0.4, x: 10, y: 500 }, { bei: 300, anteil: 1, x: 10, y: 0 }];
  test('trifft jede Marke genau', () => {
    for (const { bei, ...rest } of MARKEN) expect(stand(MARKEN, bei)).toEqual(rest);
  });
  test('hält vor der ersten und nach der letzten Marke still', () => {
    expect(stand(MARKEN, -50).y).toBe(900);
    expect(stand(MARKEN, 999).y).toBe(0);
  });
  test('fährt dazwischen nie zurück', () => {
    let vor = -1;
    for (let s = 0; s <= 300; s += 5) { const a = stand(MARKEN, s).anteil; expect(a).toBeGreaterThanOrEqual(vor); vor = a; }
  });
  test('springt bei weniger Bewegung zur nächsten Marke', () => {
    expect(stand(MARKEN, 49, true).y).toBe(900);
    expect(stand(MARKEN, 51, true).y).toBe(500);
  });
});

test('im Nebel zwischen zwei Hängen verschwindet die Fahrt', () => {
  const nebel = [[1000, 700, 400]];
  expect([1001, 999, 700, 550, 400, 100].map((y) => sicht(nebel, y))).toEqual([1, 0, 0, 0.5, 1, 1]);
});
