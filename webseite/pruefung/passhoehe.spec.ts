// Verlangt einen Bau mit PUBLIC_ANMELDUNG=an, siehe `npm run pruefung`.
import { expect, test, type Page } from '@playwright/test';
const form = (s: Page) => s.locator('#tal form'), feld = (s: Page) => form(s).getByRole('textbox');

for (const breite of [375, 1440, 2560]) test(`das Gipfelbild füllt die ganze Breite bei ${breite} px`, async ({ page }) => {
  await page.setViewportSize({ width: breite, height: 900 }); await page.goto('/');
  const k = (await page.locator('.gipfel .bild').boundingBox())!;
  expect(k.x).toBeLessThanOrEqual(0); expect(k.x + k.width).toBeGreaterThanOrEqual(breite);
});

for (const breite of [768, 1024, 1200, 1280, 1440, 1920, 2560]) test(`die Straße läuft bei ${breite} px nicht durch den Anmeldetext`, async ({ page }) => {
  await page.setViewportSize({ width: breite, height: 1000 }); await page.goto('/'); await page.evaluate(() => document.fonts.ready);
  expect(await page.evaluate(() => {
    const weg = document.querySelector<SVGPathElement>('.gipfel path')!, m = weg.getScreenCTM()!, l = weg.getTotalLength();
    const punkte = Array.from({ length: 1500 }, (_, i) => weg.getPointAtLength((l * i) / 1499).matrixTransform(m));
    return [...document.querySelectorAll('.online :is(h2, p, label:not(.falle), .zeile)')].filter((e) => {
      const b = document.createRange(); b.selectNodeContents(e);
      return [...b.getClientRects()].some((r) => punkte.some((p) => p.x > r.left - 4 && p.x < r.right + 4 && p.y > r.top && p.y < r.bottom));
    }).map((e) => e.textContent!.trim().slice(0, 30));
  })).toEqual([]);
});

test.describe('Anmeldung', () => {
  test('nach dem Eintragen steht da, was jetzt zu tun ist', async ({ page }) => {
    let gesendet = 0;
    await page.route('**/anmelden', async (r) => { gesendet++; await new Promise((f) => setTimeout(f, 300)); await r.fulfill({ json: { text: 'Schau in dein Postfach und bestätige deine Adresse.' } }); });
    await page.goto('/'); await page.waitForLoadState('networkidle');
    await feld(page).fill('rad@tornante.test');
    await form(page).getByRole('button').dblclick();
    await expect(page.getByText('Schau in dein Postfach')).toBeVisible();
    expect(gesendet).toBe(1);
  });
  test('ohne eingerichteten Dienst kommt eine klare Meldung und die Eingabe bleibt', async ({ page }) => {
    await page.goto('/'); await page.waitForLoadState('networkidle');
    await feld(page).fill('rad@tornante.test');
    await form(page).getByRole('button').click();
    await expect(page.getByText('Die Anmeldung ist noch nicht eingerichtet.')).toBeVisible();
    await expect(feld(page)).toHaveValue('rad@tornante.test');
  });
  test('nach einem Fehler bleibt der Tastaturfokus am Knopf', async ({ page }) => {
    await page.route('**/anmelden', async (r) => { await new Promise((f) => setTimeout(f, 200)); await r.fulfill({ status: 502, json: { text: 'Das hat gerade nicht geklappt.' } }); });
    await page.goto('/'); await page.waitForLoadState('networkidle');
    await feld(page).fill('rad@tornante.test');
    await form(page).getByRole('button').focus(); await page.keyboard.press('Enter');
    await expect(page.getByText('Das hat gerade nicht geklappt.')).toBeVisible();
    await expect(form(page).getByRole('button')).toBeFocused();
  });
  test('eine Fehlerseite vom Server heißt nicht „Keine Verbindung“', async ({ page }) => {
    await page.route('**/anmelden', (r) => r.fulfill({ status: 504, contentType: 'text/html', body: '<h1>504</h1>' }));
    await page.goto('/'); await page.waitForLoadState('networkidle');
    await feld(page).fill('rad@tornante.test');
    await form(page).getByRole('button').click();
    await expect(form(page).getByRole('status')).toHaveText('Das hat gerade nicht geklappt. Versuch es bitte in ein paar Minuten noch einmal.');
  });
  test('auf der englischen Seite kommt die Antwort auf Englisch', async ({ page }) => {
    await page.goto('/en'); await page.waitForLoadState('networkidle');
    await feld(page).fill('bike@tornante.test'); await form(page).getByRole('button').click();
    await expect(form(page).getByRole('status')).toHaveText('Sign-up is not set up yet.');
  });
  test.describe('ohne JavaScript', () => {
    test.use({ javaScriptEnabled: false });
    test('führt das Formular auf eine Antwortseite', async ({ page }) => {
      await page.goto('/');
      await feld(page).fill('rad@tornante.test');
      await form(page).getByRole('button').click();
      await expect(page).toHaveURL(/\/anmelden\/fehler$/);
      await expect(page.getByRole('heading', { level: 1 })).toHaveText('Das hat nicht geklappt.');
      await expect(page.getByText('Geh zurück')).toBeVisible();
    });
  });
});

for (const [pfad, titel] of [['impressum', 'Impressum'], ['datenschutz', 'Datenschutz'], ['en/impressum', 'Legal notice'], ['en/datenschutz', 'Privacy']]) test(`${titel} ist erreichbar`, async ({ page }) => {
  await page.goto(pfad.startsWith('en') ? '/en' : '/'); await page.locator('footer').getByRole('link', { name: titel }).click();
  await expect(page).toHaveURL(new RegExp(`/${pfad}$`)); await expect(page.getByRole('heading', { level: 1 })).toHaveText(titel);
});
