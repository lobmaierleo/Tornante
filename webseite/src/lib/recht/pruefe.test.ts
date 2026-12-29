import { expect, test } from 'vitest';
import { pruefe } from './pruefe.ts';
const VOLL = { name: 'Vorname Nachname', anschrift: 'Weg 1|12345 Ort', telefon: '+43 1 234', email: 'post@tornante.test' };
test('teilt die Anschrift in Zeilen', () => { expect(pruefe(VOLL, 'production').anschrift).toEqual(['Weg 1', '12345 Ort']); });
test('in der Vorschau stehen Platzhalter', () => { expect(pruefe({}, 'preview').name).toBe('[Name fehlt noch]'); });
test('Telefon oder E-Mail genügt', () => { for (const k of ['telefon', 'email']) pruefe({ ...VOLL, [k]: undefined }, 'production'); });
test('ohne Angaben gibt es keine Veröffentlichung', () => {
  for (const ohne of [{ name: undefined }, { anschrift: undefined }, { telefon: undefined, email: undefined }]) expect(() => pruefe({ ...VOLL, ...ohne }, 'production')).toThrow(/Impressum/);
});
