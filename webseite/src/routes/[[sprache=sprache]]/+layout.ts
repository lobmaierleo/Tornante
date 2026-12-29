import type { Sprache } from '#lib/texte.ts';
import type { LayoutLoad } from './$types';
export const load: LayoutLoad = ({ params }) => ({ s: (params.sprache ?? 'de') as Sprache });
