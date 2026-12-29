import { defineParams } from '@sveltejs/kit/params';
/** Deutsch liegt unter „/“, Englisch unter „/en“. */
export const params = defineParams({ sprache: (p) => (p === 'en' ? p : undefined) });
