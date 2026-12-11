// Negatif denetim: ağ yasağı gerçekten bir isteği yakalıyor mu?
// Fikstür bu dosyada yalnız connect-src ihlaline izin verir; diğer testlerde izin yoktur.
import { test, expect, htmlYolu } from './yardimci';

test.use({ beklenenCspIhlali: 'connect-src' });

test('sayfadan yapılan fetch engellenir ve connect-src ihlali kaydedilir', async ({ page }) => {
  await page.goto(htmlYolu + '#deneme');
  await expect(page.getByTestId('wasm-durum')).toHaveText('WASM: hazır');
  const sonuc = await page.evaluate(async () => {
    try {
      await fetch('https://example.invalid/');
      return 'basarili';
    } catch (h) {
      return `engellendi: ${String(h)}`;
    }
  });
  expect(sonuc).toMatch(/^engellendi: /);
  await expect
    .poll(() => page.evaluate(() => (window.__cspIhlalleri ?? []).map((i) => i.yonerge)))
    .toContainEqual(expect.stringMatching(/^connect-src\b/));
});
