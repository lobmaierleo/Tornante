import { redirect } from '@sveltejs/kit';
import { BREVO_LISTE, BREVO_SCHLUESSEL, BREVO_VORLAGE } from '$app/env/private';
import { melde } from '#lib/anmeldung.server.ts';
import { TEXTE, pfad } from '#lib/texte.ts';
import type { RequestHandler } from './$types';

export const prerender = false;
export const POST: RequestHandler = async ({ request, url, fetch }) => {
  const f = await request.formData().catch(() => new FormData()), feld = (n: string) => { const v = f.get(n); return typeof v === 'string' ? v : ''; };
  const s = feld('sprache') === 'en' ? 'en' : 'de';
  const { status, antwort } = await melde({ email: feld('email'), falle: feld('falle') }, { schluessel: BREVO_SCHLUESSEL, liste: BREVO_LISTE, vorlage: BREVO_VORLAGE, ziel: `${url.origin}${pfad(s, '/anmelden/bestaetigt')}` }, fetch);
  if (request.headers.get('accept')?.includes('application/json')) return Response.json({ text: TEXTE[s].anmeldung.antwort[antwort] }, { status });
  redirect(303, pfad(s, status === 200 ? '/anmelden/danke' : status === 400 ? '/anmelden/adresse' : '/anmelden/fehler'));
};
