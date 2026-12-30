import { z } from '../zustand.svelte';

/** Was gerade vorn liegt: Dialog, Menü oder die Seite. */
export const oberste = (): Element => [...document.querySelectorAll('dialog[open]')].pop() ?? document.querySelector('[role=menu]') ?? document.getElementById('app')!;

/** Ein Schritt zurück, für den Zwift Click, die Zurück-Geste von Android und die Fernbedienung. False, wenn es keinen gibt. */
export function zurueck(): boolean {
  const w = oberste(), escape = () => window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }));
  if (w instanceof HTMLDialogElement) w.dispatchEvent(new Event('cancel', { cancelable: true }));
  // Beim Fahren öffnet es die Rückfrage zum Beenden, im Editor verwirft es wie dort „Abbrechen“.
  else if (w.matches('[role=menu]') || z.a?.fahrt || z.seite === 'editor') escape();
  else if (z.seite === 'einheit') document.querySelector<HTMLElement>('.fuss .haupt')?.click();
  else if (z.seite !== 'start') z.seite = 'start';
  else return false;
  return true;
}
