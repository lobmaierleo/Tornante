import { verantwortlich } from '#lib/recht/verantwortlich.server.ts';
export const load = () => ({ wer: verantwortlich() });
