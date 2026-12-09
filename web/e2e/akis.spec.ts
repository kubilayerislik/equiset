import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { test, expect, htmlYolu } from './yardimci';

const buDizin = path.dirname(fileURLToPath(import.meta.url));
const testdata = (ad: string) => path.resolve(buDizin, '..', '..', 'testdata', ad);

const KUCUK_BASLIKLAR = ['Kimlik', 'Yaş', 'Cinsiyet', 'Öğrenim düzeyi', 'İl', 'Şube'];
const TURKCE_BASLIKLAR = [
  'Kimlik',
  'Yaş (yıl)',
  'Öğrenim düzeyi',
  'İlçe/İl',
  'Çalışma şubesi',
  'Ğ ı İ ş ç ö ü',
];

async function hazirAc(page: import('@playwright/test').Page) {
  await page.goto(htmlYolu);
  await expect(page.getByTestId('wasm-durum')).toHaveText('WASM: hazır');
}

test('küçük dosya okunur, indirilir ve indirilen geri okunur', async ({ page }, info) => {
  await hazirAc(page);
  await expect(page.getByTestId('indir-dugmesi')).toBeDisabled();
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('sayfa-baslik')).toHaveText([
    'Sayfa: Katılımcılar (26 satır × 6 sütun)',
  ]);
  await expect(page.getByTestId('tablo').locator('th')).toHaveText(KUCUK_BASLIKLAR);
  await expect(page.getByTestId('tablo-baslik')).toHaveText('Sayfa: Katılımcılar');
  await expect(page.getByTestId('indir-notu')).toContainText('ilk sayfasından');
  const [dl] = await Promise.all([
    page.waitForEvent('download'),
    page.getByTestId('indir-dugmesi').click(),
  ]);
  expect(dl.suggestedFilename()).toBe('equiset-onizleme-ornek-kucuk.xlsx');
  const yol = info.outputPath('indirilen.xlsx');
  await dl.saveAs(yol);
  await page.getByTestId('dosya-girdi').setInputFiles(yol);
  await expect(page.getByTestId('sayfa-baslik')).toHaveText([
    /^Sayfa: Önizleme \(20 satır × 6 sütun\)$/,
    /^Sayfa: Parametreler /,
  ]);
  await expect(page.getByTestId('tablo').locator('th')).toHaveText(KUCUK_BASLIKLAR);
});

test('Excel olmayan dosya OKUNAMADI, ardından geçerli dosya çalışır', async ({ page }) => {
  await hazirAc(page);
  await page.getByTestId('dosya-girdi').setInputFiles({
    name: 'not.xlsx',
    mimeType: 'application/octet-stream',
    buffer: Buffer.from('bu bir excel dosyası değil'),
  });
  await expect(page.getByTestId('hata-alani')).toContainText('OKUNAMADI');
  await expect(page.getByTestId('hata-alani')).toContainText('Dosya okunamadı');
  // Ayrıntı Rust'ın "dosya okunamadı: " önekini yinelememeli.
  await expect(page.getByTestId('hata-alani')).not.toContainText('dosya okunamadı:');
  await expect(page.getByTestId('indir-dugmesi')).toBeDisabled();
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('hata-alani')).toBeHidden();
  await expect(page.getByTestId('tablo')).toBeVisible();
});

test('sıfır baytlık dosya BOS_DOSYA', async ({ page }) => {
  await hazirAc(page);
  await page.getByTestId('dosya-girdi').setInputFiles({
    name: 'bos.xlsx',
    mimeType: 'application/octet-stream',
    buffer: Buffer.alloc(0),
  });
  await expect(page.getByTestId('hata-alani')).toContainText('BOS_DOSYA');
});

test('ilk sayfası boş dosya iki sayfayı gösterir ve dışa aktarılır', async ({ page }) => {
  await hazirAc(page);
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('cok-sayfali.xlsx'));
  await expect(page.getByTestId('sayfa-baslik')).toHaveText([
    'Sayfa: Boş (0 satır × 0 sütun)',
    /^Sayfa: Veri /,
  ]);
  // Tablo önizlemesi olan ilk sayfayı gösterir ve adını açıkça yazar.
  await expect(page.getByTestId('tablo-baslik')).toHaveText('Sayfa: Veri');
  const [dl] = await Promise.all([
    page.waitForEvent('download'),
    page.getByTestId('indir-dugmesi').click(),
  ]);
  expect(dl.suggestedFilename()).toBe('equiset-onizleme-cok-sayfali.xlsx');
});

test('Türkçe ve boşluklu dosya adı indirme adında korunur', async ({ page }, info) => {
  await hazirAc(page);
  const { readFileSync } = await import('node:fs');
  await page.getByTestId('dosya-girdi').setInputFiles({
    name: 'Öğrenci listesi ş.xlsx',
    mimeType: 'application/octet-stream',
    buffer: readFileSync(testdata('ornek-kucuk.xlsx')),
  });
  await expect(page.getByTestId('tablo')).toBeVisible();
  const [dl] = await Promise.all([
    page.waitForEvent('download'),
    page.getByTestId('indir-dugmesi').click(),
  ]);
  const beklenen = 'equiset-onizleme-Öğrenci listesi ş.xlsx';
  const alinan = dl.suggestedFilename();
  if (info.project.name === 'webkit') {
    // WebKit: macOS adı NFD yapar, WebKitGTK/Linux boşlukları '_' yapar; iki yanı da
    // normalleştiririz, Türkçe karakterler yine birebir denetlenir. Uygulama adı unit testte sabit.
    const norm = (t: string) => t.normalize('NFC').replaceAll(' ', '_');
    expect(norm(alinan)).toBe(norm(beklenen));
  } else {
    expect(alinan).toBe(beklenen);
  }
});

test('ikinci dosya ilk dosyanın tablosunu değiştirir', async ({ page }) => {
  await hazirAc(page);
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('tablo').locator('th')).toHaveText(KUCUK_BASLIKLAR);
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('turkce-basliklar.xlsx'));
  await expect(page.getByTestId('tablo').locator('th')).toHaveText(TURKCE_BASLIKLAR);
  await expect(page.getByTestId('tablo')).toHaveCount(1);
});
