// Nimmt die Vorschaubilder für geteilte Links auf: static/vorschau.jpg und vorschau-en.jpg. Vorher `npm run build` und `npm run preview`.
import { chromium } from '@playwright/test';
const b = await chromium.launch({ channel: 'chrome' });
for (const [pfad, bild] of [['', 'vorschau'], ['en', 'vorschau-en']]) {
  const s = await b.newPage({ viewport: { width: 1200, height: 630 }, colorScheme: 'light', reducedMotion: 'reduce' });
  await s.goto(`http://localhost:5190/${pfad}`, { waitUntil: 'networkidle' });
  await s.addStyleTag({ content: 'nav, .tun, .schritte, .fuss button { display: none !important }' });
  await s.screenshot({ path: `static/${bild}.jpg`, type: 'jpeg', quality: 86 });
}
await b.close();
