import { devices, expect, test, type Page } from '@playwright/test';

const bereit = async (s: Page, wo = '/') => { await s.goto(wo); await s.waitForLoadState('networkidle'); };
const watt = (s: Page, n: number) => s.getByRole('slider', { name: `Leistung Block ${n}` });
const dauer = (s: Page, n: number) => s.getByRole('slider', { name: `Dauer Block ${n}` });

test.describe('Editor', () => {
  test('ein Block lässt sich mit der Maus hoch- und breitziehen', async ({ page }) => {
    await bereit(page);
    await watt(page, 1).scrollIntoViewIfNeeded();
    await expect(watt(page, 1)).toHaveAttribute('aria-valuetext', '120 W');
    let k = (await watt(page, 1).boundingBox())!;
    await page.mouse.move(k.x + k.width / 2, k.y + k.height / 2); await page.mouse.down(); await page.mouse.move(k.x + k.width / 2, k.y - 60, { steps: 4 }); await page.mouse.up();
    expect(Number(await watt(page, 1).getAttribute('aria-valuenow'))).toBeGreaterThan(150);
    k = (await dauer(page, 1).boundingBox())!;
    await page.mouse.move(k.x + k.width / 2, k.y + k.height / 2); await page.mouse.down(); await page.mouse.move(k.x + 80, k.y + k.height / 2, { steps: 4 }); await page.mouse.up();
    expect(Number(await dauer(page, 1).getAttribute('aria-valuenow'))).toBeGreaterThan(330);
    // Der Griff bleibt unter der Maus.
    expect(Math.abs((await dauer(page, 1).boundingBox())!.x + k.width / 2 - (k.x + 80))).toBeLessThan(30);
  });
  test('die Dauer folgt der Maus auch, wenn das Workout länger wird, und bleibt ohne Bewegung stehen', async ({ page }) => {
    await bereit(page);
    await page.locator('.zeichnung').evaluate((e) => e.scrollIntoView({ block: 'center' }));
    const breite = (await page.locator('.zeichnung').boundingBox())!.width, k = (await dauer(page, 2).boundingBox())!, x = k.x + k.width / 2, y = k.y + k.height / 2;
    const wert = async () => Number(await dauer(page, 2).getAttribute('aria-valuenow'));
    await page.mouse.move(x, y); await page.mouse.down(); await page.mouse.move(x + breite / 4, y, { steps: 20 });
    // Ein Viertel der Achse von 27 Minuten sind 405 s.
    expect(Math.abs(await wert() - 765)).toBeLessThanOrEqual(30);
    for (let i = 0; i < 10; i++) await page.mouse.move(x + breite / 4 + (i % 2), y);
    expect(Math.abs(await wert() - 765)).toBeLessThanOrEqual(30);
    await page.mouse.up();
    const letzter = (await dauer(page, 5).boundingBox())!, f = (await page.locator('.zeichnung').boundingBox())!;
    expect(letzter.x + letzter.width / 2).toBeLessThanOrEqual(f.x + f.width + 2);
  });
  test('Pfeiltasten ändern um einen Schritt', async ({ page }) => {
    await bereit(page);
    await watt(page, 2).focus(); await page.keyboard.press('ArrowUp');
    await expect(watt(page, 2)).toHaveAttribute('aria-valuetext', '235 W');
    await dauer(page, 2).focus(); await page.keyboard.press('ArrowLeft');
    await expect(dauer(page, 2)).toHaveAttribute('aria-valuetext', '5:30 min');
    await expect(page.getByText('24:30 min')).toBeVisible();
  });
});

test.describe('Click', () => {
  test('+ schaltet in Gang 12, − zurück', async ({ page }) => {
    await bereit(page);
    const k = page.locator('#click');
    await k.getByRole('button', { name: 'Plus' }).click();
    await expect(k.getByText('Gang 12', { exact: true })).toBeVisible();
    await k.getByRole('button', { name: 'Minus' }).click();
    await expect(k.getByText('Gang 11', { exact: true })).toBeVisible();
  });
  test('jede Taste sagt, was sie macht', async ({ page }) => {
    await bereit(page);
    const k = page.locator('#click');
    for (const [taste, tut] of [['Pfeil hoch', 'Betriebsart wechseln'], ['Pfeil runter', 'Mehr Werte zeigen'], ['Pfeil links', 'Doch nicht überspringen'], ['Pfeil rechts', 'Abschnitt überspringen'], ['Y', 'Musik an und aus'], ['Z', 'Nächster Titel'], ['A', 'Pause und weiter'], ['B', 'Fahrt beenden']]) {
      await k.getByRole('button', { name: taste, exact: true }).click();
      await expect(k.locator('.tut')).toContainText(tut);
    }
  });
  test('Plus und Minus liegen unter den anderen Tasten', async ({ page }) => {
    await bereit(page);
    const y = async (n: string) => (await page.locator('#click').getByRole('button', { name: n, exact: true }).boundingBox())!.y;
    expect(await y('Minus')).toBeGreaterThan(await y('Pfeil runter')); expect(await y('Plus')).toBeGreaterThan(await y('B'));
  });
  test('Y hält die Musik an, Z holt den nächsten Titel', async ({ page }) => {
    await bereit(page);
    const m = page.locator('#musik'), taste = (n: string) => m.getByRole('button', { name: n, exact: true });
    await taste('Y').focus(); await page.keyboard.press('Enter');
    await expect(m.getByRole('status')).toHaveText('Musik angehalten');
    await taste('Z').click(); await expect(m.getByText('Letzte Rampe')).toBeVisible();
    await expect(m.getByRole('status')).toHaveText('Wiedergabe läuft');
  });
});

test('die Fahrt im Tal läuft und lässt sich anhalten', async ({ page }) => {
  await bereit(page);
  const zeit = page.locator('[data-pruef=zeit]'), vor = await zeit.textContent();
  await expect.poll(() => zeit.textContent()).not.toBe(vor);
  await page.getByRole('button', { name: 'Pause' }).click();
  const steht = await zeit.textContent(); await page.waitForTimeout(700);
  expect(await zeit.textContent()).toBe(steht);
});

test('Anmeldung, Download und GitHub stehen am ersten Bildschirm', async ({ page }) => {
  await bereit(page);
  const tal = page.locator('#tal'), da = [tal.getByRole('button', { name: 'Eintragen' }), tal.getByRole('link', { name: 'Quellcode auf GitHub' }), tal.getByText('Gemacht in Österreich')];
  for (const e of [...da, tal.getByRole('link', { name: 'Für den Mac laden' })]) await expect(e).toBeInViewport({ ratio: 1 });
  await page.setViewportSize({ width: 390, height: 844 });
  for (const e of da.slice(0, 2)) await expect(e).toBeInViewport({ ratio: 1 });
});

test('zwischen Deutsch und Englisch lässt sich wechseln', async ({ page }) => {
  await bereit(page);
  await expect(page.locator('html')).toHaveAttribute('lang', 'de');
  await page.getByRole('link', { name: 'English' }).click();
  await expect(page).toHaveURL(/\/en$/); await expect(page.getByRole('heading', { level: 1 })).toHaveText('Get on. Ride.');
  await page.reload(); await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  await page.getByRole('link', { name: 'Deutsch' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Aufsteigen. Losfahren.');
});

test('Tasten und Griffe sind am Handy groß genug und liegen im Bild', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 812 }); await bereit(page);
  const alle = await page.locator('#click [role=button], #musik [role=button], [role=slider]').all();
  expect(alle).toHaveLength(10 + 2 + 10);
  for (const e of alle) {
    const k = (await e.boundingBox())!;
    expect(Math.min(k.width, k.height)).toBeGreaterThanOrEqual(24);
    expect(k.x).toBeGreaterThanOrEqual(0); expect(k.x + k.width).toBeLessThanOrEqual(376);
  }
});

test('auch der kleinste Block lässt sich am Handy greifen', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 812 }); await bereit(page);
  await page.locator('.zeichnung').evaluate((e) => e.scrollIntoView({ block: 'center' }));
  for (const n of [1, 3, 5]) for (const griff of [watt(page, n), dauer(page, n)]) { await griff.focus(); await page.keyboard.press('Home'); }
  for (const n of [1, 3, 5]) {
    await watt(page, n).focus(); await page.keyboard.press('Home');
    for (const griff of [watt(page, n), dauer(page, n)]) {
      const k = (await griff.boundingBox())!;
      expect(Math.min(k.width, k.height)).toBeGreaterThanOrEqual(24);
      expect(await griff.evaluate((e) => { const r = e.getBoundingClientRect(); return e.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)); })).toBe(true);
    }
  }
});

test.describe('mit dem Finger', () => {
  test.use({ viewport: devices['Pixel 7'].viewport, hasTouch: true, isMobile: true });
  test.skip(({ browserName }) => browserName !== 'chromium', 'Wischen lässt sich nur in Chrome nachstellen.');
  test('neben den Griffen scrollt die Seite, am Griff ändert sich der Block', async ({ page }) => {
    await bereit(page);
    const cdp = await page.context().newCDPSession(page);
    const wische = async (x: number, y: number, um: number) => {
      const p = (d: number) => [{ x, y: y + d }];
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: p(0) });
      for (let i = 1; i <= 8; i++) await cdp.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: p((um * i) / 8) });
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
      await page.waitForTimeout(300);
    };
    await page.locator('.zeichnung').scrollIntoViewIfNeeded();
    await page.locator('.zeichnung').evaluate((e) => e.scrollIntoView({ block: 'center' })); await page.waitForTimeout(200);
    const griff = (await watt(page, 2).boundingBox())!, vor = await page.evaluate(() => scrollY);
    await wische(griff.x + griff.width / 2, griff.y + griff.height / 2, -50);
    expect(await page.evaluate(() => scrollY)).toBe(vor);
    expect(Number(await watt(page, 2).getAttribute('aria-valuenow'))).toBeGreaterThan(240);
    const flaeche = (await page.locator('.zeichnung').boundingBox())!, wert = await watt(page, 1).getAttribute('aria-valuenow');
    await wische(flaeche.x + 25, flaeche.y + flaeche.height - 30, -200);
    expect(await page.evaluate(() => scrollY)).toBeGreaterThan(vor + 80);
    expect(await watt(page, 1).getAttribute('aria-valuenow')).toBe(wert);
  });
});
