import { expect, test, type Page } from '@playwright/test';
import pass from '../src/lib/pass.json' with { type: 'json' };

const TITEL = ['Zieh dir dein Workout.', 'Schalten, ohne Zwift.', 'Deine Musik, am Lenker.', 'Und wenn etwas schiefgeht?', 'Laden und losfahren.'];
const bereit = async (s: Page) => { await s.goto('/'); await s.waitForLoadState('networkidle'); };

test.describe('ohne JavaScript', () => {
  test.use({ javaScriptEnabled: false });
  test('sind alle Texte und der Download da', async ({ page }) => {
    await page.goto('/');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Aufsteigen. Losfahren.');
    for (const t of TITEL) await expect(page.getByRole('heading', { level: 2, name: t })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Für den Mac laden' }).first()).toHaveAttribute('href', /releases\/download\/v[\d.]+\/Tornante-[\d.]+-mac\.zip$/);
  });
});

/** Oberer Rand des Passbilds und seine Höhe im Fenster */
const lage = (s: Page) => s.locator('[data-pruef=pass]').evaluate((e) => { const r = e.getBoundingClientRect(); return { oben: r.top, unten: r.bottom - innerHeight }; });
const GESAMT = pass.strasse.reduce((s, p, i, a) => s + (i ? Math.hypot(p[0] - a[i - 1][0], p[1] - a[i - 1][1]) : 0), 0);
const gefahren = (s: Page) => s.locator('[data-pruef=spur]').evaluate((e: SVGPathElement) => e.getTotalLength()).then((l) => l / GESAMT);

test('die Fahrt beginnt im Tal und endet über dem Pass', async ({ page }) => {
  await bereit(page);
  await expect.poll(async () => Math.abs((await lage(page)).unten)).toBeLessThan(3);
  expect(await gefahren(page)).toBeLessThan(0.1);
  await page.evaluate(() => { const s = document.querySelector('[data-pruef=pass]')!.parentElement!.parentElement!; scrollTo(0, s.offsetTop + s.clientHeight - innerHeight); });
  await expect.poll(async () => Math.abs((await lage(page)).oben)).toBeLessThan(3);
  expect(await gefahren(page)).toBeGreaterThan(0.99);
});

test('die Linie endet am Punkt', async ({ page }) => {
  await bereit(page);
  await page.locator('#editor').evaluate((e) => e.scrollIntoView({ block: 'center' }));
  // Gezeichnet wird nur bis zum Punkt: Eine lange Strichelung stellt WebKit falsch dar.
  await expect.poll(() => page.locator('[data-pruef=spur]').evaluate((e: SVGPathElement) => {
    const q = e.getPointAtLength(e.getTotalLength()), c = e.parentElement!.querySelector('circle')!;
    return Math.hypot(q.x - Number(c.getAttribute('cx')), q.y - Number(c.getAttribute('cy')));
  })).toBeLessThan(1);
});

test('bei weniger Bewegung ist die Linie ganz gezeichnet', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await bereit(page);
  await expect.poll(() => gefahren(page)).toBeGreaterThan(0.99);
  await page.evaluate(() => scrollTo(0, 900));
  await expect.poll(() => gefahren(page)).toBeGreaterThan(0.99);
});

for (const breite of [320, 375, 768, 1440]) test(`nichts ragt bei ${breite} px über den Rand`, async ({ page }) => {
  await page.setViewportSize({ width: breite, height: 812 });
  await bereit(page);
  expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
});
