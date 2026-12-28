import { expect, test } from 'vitest';
import { BLOECKE, DAUER, SCHRITT, WERTE, blockBei } from './fahrbild.ts';

test('die Fahrt dauert so lange wie der Plan', () => {
  expect(DAUER).toBe(62);
  expect(WERTE).toHaveLength(DAUER / SCHRITT + 1);
});
test('in den Intervallen liegt die Leistung im Ziel', () => {
  const i = 40 / SCHRITT;
  expect(blockBei(40)).toBe(BLOECKE[7]);
  expect(Math.abs(WERTE[i] - 250)).toBeLessThanOrEqual(10);
});
