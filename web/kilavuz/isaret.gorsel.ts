// İşaretlerin metne değme denetiminin tarayıcı isteyen kısmı; `pnpm kilavuz:gorseller` ile çalışır.
import { test, expect } from '@playwright/test';
import { metinKutulari } from './isaret.ts';

test('metin kutuları: metin, dolu alan ve açılır listenin görünen değeri toplanır; gizli seçenekler toplanmaz', async ({ page }) => {
  await page.setContent(
    '<p>Paragraf</p><input value="Alan"><input value=""><select style="display:block">' +
      '<option>Gizli seçenek</option><option selected>Görünen seçenek</option></select>',
  );
  const kutular = await metinKutulari(page);
  expect(kutular.map((k) => k.metin).sort()).toEqual(['Alan', 'Görünen seçenek', 'Paragraf']);
  const liste = await page.locator('select').boundingBox();
  const kutu = kutular.find((k) => k.metin === 'Görünen seçenek');
  if (!liste || !kutu) throw new Error('açılır liste ölçülemedi');
  expect(kutu.x1).toBeGreaterThanOrEqual(liste.x);
  expect(kutu.x2).toBeLessThanOrEqual(liste.x + liste.width);
  expect(kutu.y1).toBeGreaterThanOrEqual(liste.y);
  expect(kutu.y2).toBeLessThanOrEqual(liste.y + liste.height);
});
