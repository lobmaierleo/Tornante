import { error } from '@sveltejs/kit';
import type { EntryGenerator, PageLoad } from './$types';
const TEXTE: Record<string, [titel: string, text: string]> = {
  danke: ['Fast geschafft.', 'Schau in dein Postfach und bestätige deine Adresse.'],
  bestaetigt: ['Du bist dabei.', 'Wir melden uns, sobald die Online-Version startet.'],
  adresse: ['Das hat nicht geklappt.', 'Diese E-Mail-Adresse sieht nicht richtig aus. Geh zurück und versuch es noch einmal.'],
  fehler: ['Das hat nicht geklappt.', 'Geh zurück und versuch es bitte in ein paar Minuten noch einmal.'],
};
export const entries: EntryGenerator = () => Object.keys(TEXTE).map((stand) => ({ stand }));
export const load: PageLoad = ({ params }) => {
  const t = TEXTE[params.stand];
  if (!t) error(404, 'Diese Seite gibt es nicht.');
  return { titel: t[0], text: t[1] };
};
