import { describe, expect, test } from 'vitest';
import { ANFANG, druck, type Taste } from './click.ts';

const folge = (tasten: Taste[]) => tasten.reduce(druck, ANFANG);
describe('Schalten', () => {
  test('beginnt in Gang 11, + schwerer, − leichter', () => {
    expect(ANFANG.gang).toBe(11);
    expect(folge(['plus']).gang).toBe(12);
    expect(folge(['minus']).gang).toBe(10);
  });
  test('bleibt zwischen 1 und 21', () => {
    expect(folge(Array(30).fill('plus')).gang).toBe(21);
    expect(folge(Array(30).fill('minus')).gang).toBe(1);
  });
});
describe('Musik', () => {
  test('Y hält an und spielt weiter', () => {
    expect(folge(['y']).laeuft).toBe(false);
    expect(folge(['y', 'y']).laeuft).toBe(true);
  });
  test('Z springt zum nächsten Titel und spielt ihn', () => {
    expect(folge(['y', 'z'])).toEqual({ ...ANFANG, titel: 1, zuletzt: 'z' });
    expect(folge(['z', 'z', 'z']).titel).toBe(0);
  });
  test('+ schaltet auch nach Y den Gang', () => { expect(folge(['y', 'plus'])).toMatchObject({ gang: 12, laeuft: false }); });
});
test('die übrigen Tasten ändern weder Gang noch Musik', () => { expect(folge(['a', 'b', 'hoch', 'runter', 'links', 'rechts'])).toEqual({ ...ANFANG, zuletzt: 'rechts' }); });
