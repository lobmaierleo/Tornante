// Misst den Kontrast kleiner Texte gegen das, was wirklich dahinter liegt. Lighthouse kann das bei Bildern nicht.
import { expect, test } from '@playwright/test';

for (const farbe of ['light', 'dark'] as const) for (const [b, h] of [[390, 844], [1440, 900]]) test.describe(`${farbe} ${b}`, () => {
  test.use({ colorScheme: farbe, viewport: { width: b, height: h }, reducedMotion: 'reduce' });
  test('kleiner Text hebt sich überall vom Bild ab', async ({ page }) => {
    await page.goto('/'); await page.waitForLoadState('networkidle');
    const schlecht: string[] = [];
    for (const id of ['tal', 'editor', 'click', 'musik', 'plan', 'online']) for (const block of ['start', 'center'] as const) {
      await page.locator(`#${id}`).evaluate((e, block) => e.scrollIntoView({ block }), block);
      await page.waitForTimeout(120);
      const texte = await page.locator(`#${id}`).evaluate((s) => [...s.querySelectorAll('.text p, .kopf p, .danach a, .online p, .herkunft span, .schritte span, .plan li, form .klein, form label:not(.falle), .online label:not(.falle), footer p, footer a, .jetzt span, .fuss span, .fuss button')].flatMap((e) => {
        const w = document.createRange(); w.selectNodeContents(e);
        return [...w.getClientRects()].filter((r) => r.width > 4 && r.top >= 0 && r.bottom <= innerHeight).map((r) => ({ x: r.x, y: r.y, w: r.width, h: r.height, farbe: getComputedStyle(e).color, text: e.textContent!.trim().slice(0, 28) }));
      }));
      const stil = await page.addStyleTag({ content: '.text *, .herkunft, .schritte *, .plan li, .kopf *, .danach *, .online *, footer *, .jetzt *, .fuss * { color: transparent !important; text-decoration-color: transparent !important; }  .knopf { transition: none !important }' });
      await page.waitForTimeout(60);
      const bild = (await page.screenshot({ scale: 'css' })).toString('base64');
      await stil.evaluate((e) => (e as HTMLElement).remove());
      schlecht.push(...await page.evaluate(async ({ bild, texte, wo }) => {
        const i = new Image(); i.src = `data:image/png;base64,${bild}`; await i.decode();
        const c = new OffscreenCanvas(i.width, i.height).getContext('2d')!; c.drawImage(i, 0, 0);
        const hell = (r: number, g: number, b: number) => [r, g, b].map((v) => (v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4).reduce((s, v, k) => s + v * [0.2126, 0.7152, 0.0722][k], 0);
        return texte.flatMap((t) => {
          const [r, g, b] = t.farbe.match(/[\d.]+/g)!.map(Number), vorn = hell(r, g, b), d = c.getImageData(t.x, t.y, t.w, t.h).data;
          let zu = 0;
          for (let k = 0; k < d.length; k += 4) { const hinten = hell(d[k], d[k + 1], d[k + 2]); if ((Math.max(vorn, hinten) + 0.05) / (Math.min(vorn, hinten) + 0.05) < 4.5) zu++; }
          const anteil = Math.round((zu / (d.length / 4)) * 100);
          return anteil >= 1 ? [`${wo}: „${t.text}“ ${anteil} %`] : [];
        });
      }, { bild, texte, wo: `${id} ${block}` }));
    }
    expect([...new Set(schlecht)]).toEqual([]);
  });
});
