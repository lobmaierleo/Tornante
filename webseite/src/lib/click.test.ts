import { describe, expect, test } from 'vitest';
import { ANFANG, druck, musikAn, type Stand, type Taste } from './click.ts';

const folge = (tasten: Taste[], jetzt = 1000, von: Stand = ANFANG) => tasten.reduce((s, t) => druck(s, t, jetzt), von);
describe('Schalten', () => {
  test('beginnt in Gang 11, + schwerer, − und B leichter', () => {
    expect(ANFANG.gang).toBe(11);
    expect(folge(['plus']).gang).toBe(12);
    expect(folge(['minus']).gang).toBe(10);
    expect(folge(['b']).gang).toBe(10);
  });
  test('bleibt zwischen 1 und 21', () => {
    expect(folge(Array(30).fill('plus')).gang).toBe(21);
    expect(folge(Array(30).fill('minus')).gang).toBe(1);
  });
});
describe('Musik nach Y', () => {
  test('gilt fünf Sekunden', () => {
    const s = druck(ANFANG, 'y', 1000);
    expect(s.musikBis).toBe(6000);
    expect(musikAn(s, 5999)).toBe(true);
    expect(musikAn(s, 6000)).toBe(false);
  });
  test('A hält an, Z und B wechseln den Titel, + und − die Lautstärke, der Gang bleibt', () => {
    expect(folge(['y', 'a']).laeuft).toBe(!ANFANG.laeuft);
    expect(folge(['y', 'z']).titel).toBe(1);
    expect(folge(['y', 'b']).titel).toBe(2);
    expect(folge(['y', 'z', 'z', 'z']).titel).toBe(0);
    expect(folge(['y', 'plus']).laut).toBe(ANFANG.laut + 10);
    expect(folge(['y', ...Array(20).fill('minus')] as Taste[]).laut).toBe(0);
    expect(folge(['y', 'plus', 'minus', 'b', 'z', 'a']).gang).toBe(11);
  });
  test('jeder Druck verlängert um fünf Sekunden', () => {
    expect(druck(druck(ANFANG, 'y', 1000), 'plus', 5000).musikBis).toBe(10_000);
  });
  test('danach schaltet + wieder den Gang', () => {
    const s = druck(druck(ANFANG, 'y', 1000), 'plus', 6000);
    expect(s).toMatchObject({ gang: 12, laut: ANFANG.laut });
  });
  test('ohne Y tun A und Z hier nichts', () => { expect(folge(['a', 'z'])).toEqual(ANFANG); });
});
