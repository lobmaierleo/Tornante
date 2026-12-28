import { describe, expect, test, vi } from 'vitest';
import { FRIST, melde, pruefeEinrichtung } from './anmeldung.server.ts';

const UMGEBUNG = { schluessel: 'pruef', liste: '3', vorlage: '7', ziel: 'https://tornante.test/anmelden/bestaetigt' };
const antwort = (status: number, koerper: unknown = {}) => vi.fn<typeof fetch>(async () => new Response(JSON.stringify(koerper), { status }));

test('schickt genau die Adresse an die doppelte Bestätigung', async () => {
  const hole = antwort(201);
  expect(await melde({ email: ' rad@tornante.test ', falle: '' }, UMGEBUNG, hole)).toEqual({ status: 200, text: 'Schau in dein Postfach und bestätige deine Adresse.' });
  const [url, was] = hole.mock.calls[0];
  expect(url).toBe('https://api.brevo.com/v3/contacts/doubleOptinConfirmation');
  expect(new Headers(was!.headers).get('api-key')).toBe('pruef');
  expect(JSON.parse(String(was!.body))).toEqual({ email: 'rad@tornante.test', includeListIds: [3], templateId: 7, redirectionUrl: UMGEBUNG.ziel });
});
test.each(['', 'rad', 'rad@', '@tornante.test', 'a b@tornante.test', 'rad@tornante', `${'x'.repeat(250)}@tornante.test`])('weist „%s“ ab, ohne Brevo zu fragen', async (email) => {
  const hole = antwort(201);
  expect((await melde({ email, falle: '' }, UMGEBUNG, hole)).status).toBe(400);
  expect(hole).not.toHaveBeenCalled();
});
test('ein Bot im Fallenfeld bekommt eine freundliche Antwort und sonst nichts', async () => {
  const hole = antwort(201);
  expect((await melde({ email: 'bot@tornante.test', falle: 'x' }, UMGEBUNG, hole)).status).toBe(200);
  expect(hole).not.toHaveBeenCalled();
});
test('ohne eingerichteten Dienst 503', async () => {
  expect((await melde({ email: 'rad@tornante.test', falle: '' }, { ziel: UMGEBUNG.ziel }, antwort(201))).status).toBe(503);
});
test('schon eingetragen klingt wie neu, damit niemand Adressen ausforschen kann', async () => {
  const neu = await melde({ email: 'rad@tornante.test', falle: '' }, UMGEBUNG, antwort(201));
  for (const code of ['duplicate_parameter', 'duplicate_request']) expect(await melde({ email: 'rad@tornante.test', falle: '' }, UMGEBUNG, antwort(400, { code, message: 'exists' }))).toEqual(neu);
});
describe('wenn Brevo ausfällt', () => {
  test.each([400, 401, 500])('Status %i ergibt 502', async (status) => {
    expect((await melde({ email: 'rad@tornante.test', falle: '' }, UMGEBUNG, antwort(status, { code: 'unauthorized' }))).status).toBe(502);
  });
  test('kein Netz ergibt 502', async () => {
    expect((await melde({ email: 'rad@tornante.test', falle: '' }, UMGEBUNG, async () => { throw new TypeError('kein Netz'); })).status).toBe(502);
  });
  test('nach acht Sekunden wird abgebrochen', async () => {
    expect(FRIST).toBe(8000);
    const hole = antwort(201);
    await melde({ email: 'rad@tornante.test', falle: '' }, UMGEBUNG, hole);
    expect(hole.mock.calls[0][1]!.signal).toBeInstanceOf(AbortSignal);
  });
});

describe('Einrichtung', () => {
  const VOLL = { schluessel: 'pruef', liste: '3', vorlage: '7' };
  test('ohne Brevo-Angaben wird kein Anmeldefeld veröffentlicht', () => {
    for (const k of ['schluessel', 'liste', 'vorlage']) expect(() => pruefeEinrichtung(true, { ...VOLL, [k]: undefined }, 'production')).toThrow(/BREVO/);
    expect(() => pruefeEinrichtung(true, { ...VOLL, liste: 'Online' }, 'production')).toThrow(/BREVO/);
  });
  test('vollständig, ohne Feld oder in der Vorschau geht der Bau durch', () => {
    pruefeEinrichtung(true, VOLL, 'production'); pruefeEinrichtung(false, {}, 'production'); pruefeEinrichtung(true, {}, 'preview');
  });
});
