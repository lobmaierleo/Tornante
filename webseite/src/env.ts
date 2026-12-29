import { defineEnvVars } from '@sveltejs/kit/env';

const freiwillig = (v: string | undefined) => v || undefined;
export const variables = defineEnvVars({
  PUBLIC_ANMELDUNG: { public: true, static: true, schema: (v) => v === 'an', description: '„an“ zeigt das E-Mail-Feld. Erst setzen, wenn Brevo eingerichtet ist.' },
  BREVO_SCHLUESSEL: { schema: freiwillig, description: 'API-Schlüssel von Brevo' },
  BREVO_LISTE: { schema: freiwillig, description: 'Nummer der Liste für die Online-Version' },
  BREVO_VORLAGE: { schema: freiwillig, description: 'Nummer der Vorlage für die Bestätigungsmail' },
  IMPRESSUM_NAME: { schema: freiwillig, description: 'Name für Impressum und Datenschutz' },
  IMPRESSUM_ANSCHRIFT: { schema: freiwillig, description: 'Anschrift, Zeilen mit | getrennt' },
  IMPRESSUM_TELEFON: { schema: freiwillig, description: 'Telefonnummer mit Ländervorwahl' },
  IMPRESSUM_EMAIL: { schema: freiwillig, description: 'E-Mail-Adresse für Impressum und Datenschutz' },
  VERCEL_PROJECT_PRODUCTION_URL: { schema: freiwillig, description: 'Setzt Vercel selbst: Adresse der Seite, für das Vorschaubild' },
  VERCEL_ENV: { schema: freiwillig, description: 'Setzt Vercel selbst: production, preview oder development' },
});
