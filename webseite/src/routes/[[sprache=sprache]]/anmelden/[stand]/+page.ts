import { error } from '@sveltejs/kit';
import { TEXTE } from '#lib/texte.ts';
import type { EntryGenerator, PageLoad } from './$types';
export const entries: EntryGenerator = () => Object.keys(TEXTE.de.stand).flatMap((stand) => [{ stand }, { sprache: 'en', stand }]);
export const load: PageLoad = ({ params }) => {
  const t = TEXTE[params.sprache ?? 'de'].stand[params.stand];
  if (!t) error(404);
  return { titel: t[0], text: t[1] };
};
