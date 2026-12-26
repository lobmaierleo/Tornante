// Was die Tasten am Zwift Click tun. Die Wirkung selbst steht im Kern (`click_druecke` in app.rs).
import type { Knopf } from '../typen';

export const LINKS: [Knopf, string][] = [['minus', 'Leichter'], ['hoch', 'Mehr Steigung oder Watt'], ['runter', 'Weniger Steigung oder Watt'], ['links', 'Pause und Weiter'], ['rechts', 'Überspringen oder neue Runde']];
export const RECHTS: [Knopf, string][] = [['plus', 'Schwerer'], ['b', 'Leichter, wie −'], ['y', 'Zurück auf Mitte'], ['a', 'Pause und Weiter'], ['z', 'Überspringen oder neue Runde']];
export const ZEICHEN: Record<Knopf, string> = { plus: '+', minus: '−', a: 'A', b: 'B', y: 'Y', z: 'Z', links: '←', hoch: '↑', rechts: '→', runter: '↓' };
