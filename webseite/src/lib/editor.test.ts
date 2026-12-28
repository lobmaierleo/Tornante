import { expect, test } from 'vitest';
import { hoehe, spanne, wattBei, zieheDauer, zieheWatt, zone, type Block } from './editor.ts';

const B: Block = { watt: 230, dauer: 360 };
test('Watt rasten auf 5 und bleiben zwischen 50 und 400', () => {
  expect(zieheWatt(B, 243).watt).toBe(245);
  expect(zieheWatt(B, 3).watt).toBe(50);
  expect(zieheWatt(B, 999).watt).toBe(400);
});
test('die Dauer rastet auf 30 s und bleibt zwischen 30 s und 20 min', () => {
  expect(zieheDauer(B, 400).dauer).toBe(390);
  expect(zieheDauer(B, -5).dauer).toBe(30);
  expect(zieheDauer(B, 9999).dauer).toBe(1200);
});
test('Ziehen verändert den alten Block nicht', () => {
  zieheWatt(B, 300); zieheDauer(B, 60);
  expect(B).toEqual({ watt: 230, dauer: 360 });
});
test('Zonen wechseln an den Grenzen der App bei 200 W FTP', () => {
  expect([110, 150, 180, 210, 240, 300, 305].map(zone)).toEqual([1, 2, 3, 4, 5, 6, 7]);
  expect([115, 155, 185, 215, 245].map(zone)).toEqual([2, 3, 4, 5, 6]);
});
test('Höhe und Watt sind Umkehrungen, 400 W passen noch ins Bild', () => {
  for (const w of [50, 230, 400]) expect(wattBei(hoehe(w))).toBeCloseTo(w);
  expect(hoehe(400)).toBeLessThan(1);
});
test('Zeiten stehen da, wie man sie sagt', () => {
  expect([30, 60, 90, 360].map(spanne)).toEqual(['30 s', '1 min', '1:30 min', '6 min']);
});
