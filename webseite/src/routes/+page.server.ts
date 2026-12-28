import { VERCEL_PROJECT_PRODUCTION_URL } from '$app/env/private';
/** Vorschaubilder brauchen eine volle Adresse. Ohne Vercel fehlt sie, dann lässt die Seite sie weg. */
export const load = () => ({ adresse: VERCEL_PROJECT_PRODUCTION_URL && `https://${VERCEL_PROJECT_PRODUCTION_URL}` });
