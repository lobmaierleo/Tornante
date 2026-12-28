// Texte der Oberfläche in der Sprache, die der Kern nennt. Der deutsche Text ist der Schlüssel, übersetzt wird in `sprachen/`.
// Eine neue Sprache: Datei dort, Eintrag hier, dazu eine Spalte in kern/src/sprache.rs und ein Wert in `Sprache` (typen.ts).
import { en } from './sprachen/en';
import { es } from './sprachen/es';
import { fr } from './sprachen/fr';
import { it } from './sprachen/it';
import type { Sprache } from './typen';

export type Text = keyof typeof en;
/** Name jeder Sprache in ihr selbst */
export const SPRACHEN: Record<Sprache, string> = { de: 'Deutsch', en: 'English', fr: 'Français', it: 'Italiano', es: 'Español' };
const TEXTE = { en, fr, it, es };

const kurz = navigator.language.slice(0, 2).toLowerCase();
/** Bis der Kern das Profil kennt, zählt das System. */
const s = $state<{ code: Sprache }>({ code: kurz in SPRACHEN ? (kurz as Sprache) : 'en' });
export const sprache = () => s.code;
export function stelleSprache(code: Sprache) {
  s.code = code;
  // Kommt mit jeder Ansicht, also viermal in der Sekunde
  if (document.documentElement.lang !== code) document.documentElement.lang = code;
}
/** Für Zahlen und Datum: die Region des Systems, wenn sie zur Sprache passt. */
export const region = () => (navigator.language.slice(0, 2).toLowerCase() === s.code ? navigator.language : s.code);

export function t(text: Text, werte?: Record<string, string | number>): string {
  const roh = s.code === 'de' ? text.replace(/#.*$/, '') : TEXTE[s.code][text];
  return werte ? roh.replace(/\{(\w+)\}/g, (_, k) => String(werte[k])) : roh;
}
/** Prozentangabe; im Englischen und Italienischen steht das Zeichen ohne Abstand. */
export const pz = (x: string | number) => `${x}${s.code === 'en' || s.code === 'it' ? '' : ' '}%`;
