import type { Handle } from '@sveltejs/kit/hooks';
export const handle: Handle = ({ event, resolve }) => resolve(event, { transformPageChunk: ({ html }) => html.replace('%sprache%', /^\/en(\/|$)/.test(event.url.pathname) ? 'en' : 'de') });
