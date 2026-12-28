import { IMPRESSUM_ANSCHRIFT, IMPRESSUM_EMAIL, IMPRESSUM_NAME, VERCEL_ENV } from '$app/env/private';
import { pruefe } from './pruefe.ts';
/** Name und Anschrift kommen aus der Umgebung, damit sie nicht im öffentlichen Repo stehen. */
export const verantwortlich = () => pruefe({ name: IMPRESSUM_NAME, anschrift: IMPRESSUM_ANSCHRIFT, email: IMPRESSUM_EMAIL }, VERCEL_ENV);
