// Nimmt das Vorschaubild für geteilte Links auf: static/vorschau.jpg. Vorher `npm run build` und `npm run preview`.
import { chromium } from '@playwright/test';
const b = await chromium.launch({ channel: 'chrome' });
const s = await b.newPage({ viewport: { width: 1200, height: 630 }, colorScheme: 'light', reducedMotion: 'reduce' });
await s.goto('http://localhost:5190/', { waitUntil: 'networkidle' });
await s.addStyleTag({ content: 'nav, .reihe, .fuss button, .text p { display: none !important } .text { padding-top: 12px !important }' });
await s.screenshot({ path: 'static/vorschau.jpg', type: 'jpeg', quality: 86 });
await b.close();
