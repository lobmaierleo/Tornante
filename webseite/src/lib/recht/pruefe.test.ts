import { expect, test } from 'vitest';
import { pruefe } from './pruefe.ts';
const VOLL = { name: 'Vorname Nachname', anschrift: 'Weg 1|12345 Ort', email: 'post@tornante.test' };
test('teilt die Anschrift in Zeilen', () => { expect(pruefe(VOLL, 'production').anschrift).toEqual(['Weg 1', '12345 Ort']); });
test('in der Vorschau stehen Platzhalter', () => { expect(pruefe({}, 'preview').name).toBe('[Name fehlt noch]'); });
test('ohne Angaben gibt es keine Veröffentlichung', () => {
  for (const k of ['name', 'anschrift', 'email']) expect(() => pruefe({ ...VOLL, [k]: undefined }, 'production')).toThrow(/Impressum/);
});
