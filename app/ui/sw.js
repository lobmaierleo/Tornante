// Service Worker. DATEIEN und VERSION setzt der Build ein (vite.config.ts).
const DATEIEN = __DATEIEN__;
const CACHE = 'tornante-__VERSION__';

// Alles oder nichts: Fehlt eine Datei, bleibt die alte Version aktiv.
addEventListener('install', (e) => e.waitUntil(caches.open(CACHE).then((c) => c.addAll(DATEIEN.map((d) => new Request(d, { cache: 'reload' }))))));
addEventListener('activate', (e) => e.waitUntil(caches.keys().then((k) => Promise.all(k.filter((x) => /^(tornante|indoor-cycling)-/.test(x) && x !== CACHE).map((x) => caches.delete(x))))));
// Kein skipWaiting von selbst: Die Seite entscheidet, wann gewechselt wird.
addEventListener('message', (e) => { if (e.data === 'uebernimm') skipWaiting(); });
addEventListener('fetch', (e) => {
  const u = new URL(e.request.url);
  if (e.request.method !== 'GET' || u.origin !== location.origin) return;
  const ziel = e.request.mode === 'navigate' ? './' : u.pathname;
  e.respondWith(caches.open(CACHE).then((c) => c.match(ziel)).then((r) => r ?? fetch(e.request)));
});
