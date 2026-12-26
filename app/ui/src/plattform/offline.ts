// Offline-Betrieb. Eine neue Version lädt im Hintergrund und wartet; sie übernimmt nur hier, beim Start der App und
// bevor der Kern läuft. Eine laufende Fahrt kann ein Update deshalb nie unterbrechen.

/** Liefert true, wenn eine wartende Version übernommen hat und die Seite neu lädt. */
export async function aktualisiere(): Promise<boolean> {
  if (!import.meta.env.PROD || !('serviceWorker' in navigator)) return false;
  try {
    const wartet = (await navigator.serviceWorker.getRegistration())?.waiting;
    if (wartet) {
      const fertig = new Promise<boolean>((ok) => {
        wartet.addEventListener('statechange', () => wartet.state === 'activated' && ok(true));
        setTimeout(() => ok(false), 3000);
      });
      wartet.postMessage('uebernimm');
      if (await fertig) {
        location.reload();
        return true;
      }
    }
    void navigator.serviceWorker.register('./sw.js', { updateViaCache: 'none' }).catch(() => {});
  } catch { /* ohne Offline-Betrieb geht es genauso */ }
  return false;
}
