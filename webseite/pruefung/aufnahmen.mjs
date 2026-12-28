// Fotografiert jeden Abschnitt: node pruefung/aufnahmen.mjs [hell|dunkel] [breite] [hoehe]. Vorher `npm run build` und `npm run preview`.
import { chromium } from '@playwright/test';
import { mkdirSync } from 'node:fs';
const [thema = 'hell', breite = '1440', hoehe = '900'] = process.argv.slice(2);
mkdirSync('aufnahmen', { recursive: true });
const b = await chromium.launch({ channel: 'chrome' });
const s = await b.newPage({ viewport: { width: +breite, height: +hoehe }, colorScheme: thema === 'dunkel' ? 'dark' : 'light' });
await s.goto('http://localhost:5190/', { waitUntil: 'networkidle' });
for (const id of ['tal', 'editor', 'click', 'musik', 'absicherung', 'laden', 'online']) {
  const e = s.locator(`#${id}`);
  await e.evaluate((x, kurz) => { const r = x.getBoundingClientRect(); scrollTo(0, scrollY + r.top + (kurz ? 0 : (r.height - innerHeight) / 2)); }, id === 'laden');
  await s.waitForTimeout(250);
  await s.screenshot({ path: `aufnahmen/${thema}-${breite}-${id}.png` });
}
await b.close();
