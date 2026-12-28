import { BREVO_LISTE, BREVO_SCHLUESSEL, BREVO_VORLAGE, VERCEL_ENV, VERCEL_PROJECT_PRODUCTION_URL } from '$app/env/private';
import { PUBLIC_ANMELDUNG } from '$app/env/public';
import { pruefeEinrichtung } from '#lib/anmeldung.server.ts';

export const load = () => {
  pruefeEinrichtung(PUBLIC_ANMELDUNG, { schluessel: BREVO_SCHLUESSEL, liste: BREVO_LISTE, vorlage: BREVO_VORLAGE }, VERCEL_ENV);
  // Vorschaubilder brauchen eine volle Adresse. Ohne Vercel fehlt sie, dann lässt die Seite sie weg.
  return { adresse: VERCEL_PROJECT_PRODUCTION_URL && `https://${VERCEL_PROJECT_PRODUCTION_URL}` };
};
