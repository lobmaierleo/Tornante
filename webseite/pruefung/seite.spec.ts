import { expect, test, type Page } from '@playwright/test';
import pass from '../src/lib/pass.json' with { type: 'json' };

const TITEL = ['Bau dir dein Training.', 'Steuern mit dem Zwift Click.', 'Blöder Song? Drück Z.', 'Das ist erst der Anfang.', 'Laden und losfahren.'];
const bereit = async (s: Page) => { await s.goto('/'); await s.waitForLoadState('networkidle'); };

test.describe('ohne JavaScript', () => {
  test.use({ javaScriptEnabled: false });
  test('sind alle Texte und der Download da', async ({ page }) => {
    await page.goto('/');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Aufsteigen. Losfahren.');
    for (const t of TITEL) await expect(page.getByRole('heading', { level: 2, name: t })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Für den Mac laden' }).first()).toHaveAttribute('href', /releases\/download\/v[\d.]+\/Tornante-[\d.]+-mac\.zip$/);
    await expect(page.getByRole('link', { name: 'Für Windows laden' }).first()).toHaveAttribute('href', /releases\/download\/v[\d.]+\/Tornante-[\d.]+-windows\.exe$/);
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

test('am Handy steht keine Tafel hinter dem Text', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 }); await bereit(page);
  for (const id of ['editor', 'click', 'musik', 'plan']) for (const block of ['start', 'center'] as const) {
    await page.locator(`#${id}`).evaluate((e, block) => e.scrollIntoView({ block }), block); await page.waitForTimeout(150);
    const hinter = await page.evaluate((id) => {
      const t = [...document.querySelectorAll('.tafel rect')].map((e) => e.getBoundingClientRect());
      return [...document.querySelectorAll(`#${id} .kopf > *`)].filter((e) => { const r = e.getBoundingClientRect(); return t.some((k) => k.top < r.bottom && k.bottom > r.top && k.left < r.right && k.right > r.left); }).length;
    }, id);
    expect(hinter, `${id} ${block}`).toBe(0);
  }
});

for (const breite of [320, 375, 768, 1440]) test(`nichts ragt bei ${breite} px über den Rand`, async ({ page }) => {
  await page.setViewportSize({ width: breite, height: 812 });
  for (const wo of ['/', '/en']) {
    await page.goto(wo); await page.waitForLoadState('networkidle');
    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), wo).toBeLessThanOrEqual(0);
  }
});
