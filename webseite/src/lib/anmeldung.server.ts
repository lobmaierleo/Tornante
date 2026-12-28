// Gibt eine Adresse an Brevo weiter, das die Bestätigungsmail schickt. Adressen werden hier weder gespeichert noch protokolliert.
export type Umgebung = { schluessel?: string; liste?: string; vorlage?: string; ziel: string };
export type Ergebnis = { status: 200 | 400 | 502 | 503; text: string };
export const FRIST = 8000;
const FERTIG: Ergebnis = { status: 200, text: 'Schau in dein Postfach und bestätige deine Adresse.' };
const AUSFALL: Ergebnis = { status: 502, text: 'Das hat gerade nicht geklappt. Versuch es bitte in ein paar Minuten noch einmal.' };
const ADRESSE = /^[^\s@]+@[^\s@]+\.[^\s@.]{2,}$/;

export async function melde({ email, falle }: { email: string; falle: string }, u: Umgebung, hole: typeof fetch): Promise<Ergebnis> {
  email = email.trim();
  if (falle) return FERTIG;
  if (email.length > 254 || !ADRESSE.test(email)) return { status: 400, text: 'Diese E-Mail-Adresse sieht nicht richtig aus.' };
  if (!u.schluessel || !u.liste || !u.vorlage) return { status: 503, text: 'Die Anmeldung ist noch nicht eingerichtet.' };
  try {
    const r = await hole('https://api.brevo.com/v3/contacts/doubleOptinConfirmation', {
      method: 'POST', signal: AbortSignal.timeout(FRIST),
      headers: { 'api-key': u.schluessel, 'content-type': 'application/json', accept: 'application/json' },
      body: JSON.stringify({ email, includeListIds: [Number(u.liste)], templateId: Number(u.vorlage), redirectionUrl: u.ziel }),
    });
    if (r.ok) return FERTIG;
    // Wer schon eingetragen ist, bekommt dieselbe Antwort. Sonst ließe sich ausforschen, wer auf der Liste steht.
    const { code } = (await r.json().catch(() => ({}))) as { code?: string };
    return code?.startsWith('duplicate_') ? FERTIG : AUSFALL;
  } catch { return AUSFALL; }
}

/** Bricht den Bau ab, wenn das Feld öffentlich erscheinen würde, Brevo aber noch nicht eingerichtet ist. */
export function pruefeEinrichtung(sichtbar: boolean, { schluessel, liste, vorlage }: Omit<Umgebung, 'ziel'>, umgebung?: string) {
  if (sichtbar && umgebung === 'production' && !(schluessel && Number(liste) > 0 && Number(vorlage) > 0)) throw new Error('Für die Anmeldung fehlen BREVO_SCHLUESSEL oder die Nummern in BREVO_LISTE und BREVO_VORLAGE.');
}
