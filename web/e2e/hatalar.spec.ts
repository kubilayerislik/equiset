// B3: hata ve yönlendirme (spec §7; plan Görev 9). Hata sınıfındaki kodda kutu "Hata kodu: X" /
// "Error code: X" satırını gösterir; yönlendirmede kod satırı DOM'da yoktur. Beklenen metinler metin
// kümelerinden okunur (yeni metinler taslak; kesin metinler Görev 12).
import type { Page } from '@playwright/test';
import { en } from '../src/metin/en';
import { tr } from '../src/metin/tr';
import { test, expect, htmlYolu } from './yardimci';
import { xlsxSayfalarUret } from './xlsx-uret';

const dugme = (page: Page, ad: 'Türkçe' | 'English') => page.getByRole('button', { name: ad, exact: true });

/** Worker yapıcısı istisna atar: istemci `WORKER_ACILAMADI` ile açılamaz (hata sınıfı). */
async function workerAcilamaz(page: Page) {
  await page.addInitScript(() => {
    (window as unknown as { Worker: unknown }).Worker = function Engelli() {
      throw new Error('Worker engellendi (test)');
    };
  });
}

test('hata sınıfı: kutu kodu "Hata kodu: X" etiketiyle, kutunun renginde ve tek aralıklı gösterir; dil değişince "Error code: X"', async ({
  page,
}) => {
  await workerAcilamaz(page);
  await page.goto(htmlYolu);
  const kutu = page.getByTestId('hata-kutusu').filter({ hasText: tr.hata.metinler.WORKER_ACILAMADI });
  await expect(kutu).toBeVisible();
  const kod = kutu.getByTestId('hata-kodu');
  await expect(kod).toHaveText('Hata kodu: WORKER_ACILAMADI');
  await expect(kod).toHaveCSS('font-family', /mono|Menlo|Consolas|Courier/i);
  const renkler = await kutu.evaluate((k) => ({
    metin: getComputedStyle(k.querySelector('p')!).color,
    kod: getComputedStyle(k.querySelector('code')!).color,
    kutu: getComputedStyle(k).color,
  }));
  expect(renkler.kod).toBe(renkler.metin);
  expect(renkler.kod).toBe(renkler.kutu);

  await dugme(page, 'English').click();
  const kutuEn = page.getByTestId('hata-kutusu').filter({ hasText: en.hata.metinler.WORKER_ACILAMADI });
  await expect(kutuEn.getByTestId('hata-kodu')).toHaveText('Error code: WORKER_ACILAMADI');
});

test('yönlendirme: kod satırı DOM\'da yok (iki dilde)', async ({ page }) => {
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles({
    name: 'notlar.txt',
    mimeType: 'text/plain',
    buffer: Buffer.from('bu bir Excel dosyası değil'),
  });
  const hata = page.getByTestId('dosya-hatasi');
  await expect(hata).toContainText(tr.hata.metinler.OKUNAMADI);
  await expect(hata.getByTestId('hata-kodu')).toHaveCount(0);
  await expect(hata.locator('code')).toHaveCount(0);
  await expect(hata).not.toContainText('OKUNAMADI');
  await dugme(page, 'English').click();
  await expect(hata).toContainText(en.hata.metinler.OKUNAMADI);
  await expect(hata.locator('code')).toHaveCount(0);
});

/**
 * İki sayfası da Parametreler ölçütünü sağlayan (A sütununda `bicim_surumu` ve
 * `yapilandirma_json_1`), hiçbiri varsayılan adlı olmayan kitap (proje sahibi, 25 Aralık 2026).
 */
function ikiParametreli(): Buffer {
  const isaretler = [['bicim_surumu', null, 3], ['yapilandirma_json_1', null, '{}']];
  return xlsxSayfalarUret([
    { ad: 'Veri', satirlar: [['Kod', 'Yaş'], ...isaretler] },
    { ad: 'Ayarlar', satirlar: [['Anahtar', 'Ayar', 'Değer'], ...isaretler] },
  ]);
}

test('birden çok Parametreler sayfası: yönlendirme, iki sayfanın adı ve birini silme önerisi', async ({ page }) => {
  await page.goto(htmlYolu);
  await page.getByTestId('sablon-girdi').setInputFiles({
    name: 'iki-parametreler.xlsx',
    mimeType: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    buffer: ikiParametreli(),
  });
  const hata = page.getByTestId('sablon-hatasi');
  await expect(hata).toContainText(tr.hata.parametrelerBirdenCok('“Veri” ve “Ayarlar”'));
  await expect(hata.locator('code')).toHaveCount(0);
  await expect(hata.getByTestId('hata-ayrinti')).toHaveCount(0);
  await dugme(page, 'English').click();
  await expect(hata).toContainText(en.hata.parametrelerBirdenCok('“Veri” and “Ayarlar”'));
});
