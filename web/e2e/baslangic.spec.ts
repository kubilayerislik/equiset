import { test, expect, htmlYolu } from './yardimci';

test('WASM gömülü baytlardan Worker içinde başlar', async ({ page }) => {
  await page.goto(htmlYolu + '#deneme');
  await expect(page.getByTestId('wasm-durum')).toHaveText('WASM: hazır');
  await expect(page.getByTestId('surum')).toHaveText('sürüm 0.1.0');
  await expect(page.getByTestId('hazir-suresi')).toHaveText(/^Hazır olma süresi: \d+ ms$/);
});

test('modül aktarımı deneyi bir sonuç bildirir', async ({ page }, info) => {
  await page.goto(htmlYolu + '#deneme');
  const t = page.getByTestId('modul-deneyi');
  await expect(t).toHaveText(/Modül aktarımı \(deney\): (destekleniyor|desteklenmiyor)/);
  const metin = await t.innerText();
  info.annotations.push({ type: 'modul-deneyi', description: metin });
  console.log(`[${info.project.name}] ${metin}`);
});
