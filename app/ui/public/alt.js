// Zu alte Browser-Fassung: Dann läuft die Oberfläche gar nicht erst an, und statt einer leeren Seite steht hier, was hilft.
// Bewusst in altem JavaScript und ohne die Texte der Oberfläche, die in diesem Fall nicht laden.
(function () {
  if (window.CSS && CSS.supports && CSS.supports('height', '1dvh') && CSS.supports('selector(:has(a))') && [].findLast) return;
  var texte = {
    de: 'Die Browser-Komponente dieses Geräts ist zu alt für Tornante. Auf Android hilft ein Update von „Android System WebView“ oder „Chrome“ im Play Store, sonst ein Update des Systems oder des Browsers.',
    en: 'The browser component on this device is too old for Tornante. On Android, update “Android System WebView” or “Chrome” in the Play Store. Otherwise update the system or the browser.',
    fr: 'Le composant de navigateur de cet appareil est trop ancien pour Tornante. Sur Android, mettez à jour « Android System WebView » ou « Chrome » dans le Play Store. Sinon, mettez à jour le système ou le navigateur.',
    it: 'Il componente browser di questo dispositivo è troppo vecchio per Tornante. Su Android aggiorna “Android System WebView” o “Chrome” nel Play Store. Altrimenti aggiorna il sistema o il browser.',
    es: 'El componente de navegador de este dispositivo es demasiado antiguo para Tornante. En Android, actualiza «Android System WebView» o «Chrome» en Play Store. Si no, actualiza el sistema o el navegador.'
  };
  var p = document.createElement('p');
  p.id = 'zu-alt';
  p.style.cssText = 'position:fixed;top:0;left:0;right:0;bottom:0;z-index:9;margin:0;padding:15vh 8vw;font:22px/1.5 sans-serif;background:#F3F7F7;color:#0F171B';
  p.textContent = texte[(navigator.language || '').slice(0, 2)] || texte.en;
  document.body.appendChild(p);
})();
