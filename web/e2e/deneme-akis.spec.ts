// 2a deneme ekranının (#deneme) akış testleri; Task 12'de yeni akis.spec.ts yeşil olunca silinir.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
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
  await page.goto(htmlYolu + '#deneme');
  await expect(page.getByTestId('wasm-durum')).toHaveText('WASM: hazır');
}

test('küçük dosya okunur ve tablo gösterilir; atama için dosya gerekir', async ({ page }) => {
  await hazirAc(page);
  await expect(page.getByTestId('ornek-atama')).toBeDisabled();
  await expect(page.getByTestId('p-a')).toHaveValue('0.01');
  await expect(page.getByTestId('tohum')).toHaveValue('1');
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('sayfa-baslik')).toHaveText([
    'Sayfa: Katılımcılar (26 satır × 6 sütun)',
  ]);
  await expect(page.getByTestId('tablo').locator('th')).toHaveText(KUCUK_BASLIKLAR);
  await expect(page.getByTestId('tablo-baslik')).toHaveText('Sayfa: Katılımcılar');
  await expect(page.getByTestId('ornek-atama')).toBeEnabled();
});

test("küçük dosyada örnek atama sonuç xlsx'ini indirir", async ({ page }, info) => {
  await hazirAc(page);
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('tablo')).toBeVisible();
  const [dl] = await Promise.all([
    page.waitForEvent('download'),
    page.getByTestId('ornek-atama').click(),
  ]);
  expect(dl.suggestedFilename()).toBe('equiset-sonuc-ornek-kucuk.xlsx');
  await expect(page.getByTestId('atama-durum')).toHaveText(/^Atama tamamlandı \(\d+ çekim\)$/);
  await expect(page.getByTestId('ornek-atama')).toBeEnabled();
  const yol = info.outputPath('sonuc.xlsx');
  await dl.saveAs(yol);
  await page.getByTestId('dosya-girdi').setInputFiles(yol);
  await expect(page.getByTestId('sayfa-baslik')).toHaveText([
    /^Sayfa: Atama /,
    /^Sayfa: Denge raporu /,
    /^Sayfa: Parametreler /,
  ]);
});

test('aynı girdi aynı tohum aynı bayt (aynı sayfada iki koşu)', async ({ page }, info) => {
  await hazirAc(page);
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('tablo')).toBeVisible();
  // Yapılandırmadaki created_at_unix_ms Date.now()'dan gelir; saat sabitlenince iki koşu aynıdır.
  await page.clock.setFixedTime(1_700_000_000_000);
  const ozetler: string[] = [];
  for (const no of [1, 2]) {
    const [dl] = await Promise.all([
      page.waitForEvent('download'),
      page.getByTestId('ornek-atama').click(),
    ]);
    const yol = info.outputPath(`kosu-${no}.xlsx`);
    await dl.saveAs(yol);
    ozetler.push(createHash('sha256').update(readFileSync(yol)).digest('hex'));
    await expect(page.getByTestId('atama-durum')).toHaveText(/^Atama tamamlandı/);
  }
  expect(ozetler[0]).toBe(ozetler[1]);
});

test('uzun atama birkaç yüz ms içinde iptal edilir; yeniden koşu aynı sonucu verir', async ({ page }, info) => {
  test.setTimeout(480_000);
  const yol = process.env.EQUISET_IPTAL_YOL;
  const tohum = process.env.EQUISET_IPTAL_TOHUM;
  const cekim = process.env.EQUISET_IPTAL_CEKIM;
  expect(yol && tohum && cekim, 'globalSetup iptal girdisini üretmeli').toBeTruthy();
  await hazirAc(page);
  // created_at_unix_ms Date.now()'dan gelir; sabit saat, sonucu 2c'de yerel koşuyla
  // karşılaştırılabilir kılar.
  await page.clock.setFixedTime(1_700_000_000_000);
  await page.getByTestId('dosya-girdi').setInputFiles(yol!);
  await expect(page.getByTestId('tablo')).toBeVisible({ timeout: 120_000 });
  await page.getByTestId('p-a').selectOption('0.001');
  await page.getByTestId('tohum').fill(tohum!);
  await page.getByTestId('ornek-atama').click();
  await expect(page.getByTestId('ornek-atama')).toBeDisabled();
  await expect(page.getByTestId('ilerleme')).toHaveText(/^Çekim: [1-9]\d*$/, { timeout: 120_000 });
  await expect(page.getByTestId('ornek-atama')).toBeDisabled();
  const iptal = page.getByTestId('iptal');
  await expect(iptal).toBeEnabled();
  // Gecikme sayfanın içinde ölçülür: tıklama olayından durum metninin değiştiği ana kadar
  // (kullanıcının yaşadığı süre). Dışarıdan `expect` yoklamasıyla ölçülmez: Firefox'ta
  // Playwright'ın sayfaya yaptığı her yoklama ana iş parçacığını ~260 ms kilitler ve
  // ölçümü bozar (faz2a tanı koşuları: yoklamasız 12–25 ms, yoklamayla 270–590 ms).
  await page.evaluate(() => {
    const w = window as unknown as { __iptalOlcum: { tik?: number; durum?: number } };
    w.__iptalOlcum = {};
    document.addEventListener(
      'click',
      (e) => {
        if ((e.target as HTMLElement).closest('[data-testid="iptal"]')) w.__iptalOlcum.tik ??= performance.now();
      },
      { capture: true },
    );
    const hedef = document.querySelector('[data-testid="atama-durum"]')!;
    new MutationObserver(() => {
      if (hedef.textContent === 'Atama iptal edildi') w.__iptalOlcum.durum ??= performance.now();
    }).observe(hedef, { childList: true, characterData: true, subtree: true });
  });
  await iptal.click();
  // Ölçüm penceresinde sayfaya dokunma (yoklama yok); sınır 500 ms, bekleme ondan uzun.
  await new Promise((coz) => setTimeout(coz, 1_000));
  await expect(page.getByTestId('atama-durum')).toHaveText('Atama iptal edildi', { timeout: 10_000 });
  const olcum = await page.evaluate(
    () => (window as unknown as { __iptalOlcum: { tik?: number; durum?: number } }).__iptalOlcum,
  );
  expect(olcum.tik, 'iptal tıklaması sayfada görülmeli').toBeDefined();
  expect(olcum.durum, 'durum metni değişmeli').toBeDefined();
  const gecikme = olcum.durum! - olcum.tik!;
  info.annotations.push({ type: 'iptal-gecikmesi-ms', description: gecikme.toFixed(1) });
  console.log(`[${info.project.name}] iptal gecikmesi (sayfa içi): ${gecikme.toFixed(1)} ms`);
  expect(gecikme).toBeLessThanOrEqual(500);
  await expect(page.getByTestId('ilerleme')).toBeHidden();
  await expect(page.getByTestId('ornek-atama')).toBeEnabled();

  // İptalden sonra aynı girdi ve yapılandırma baştan çalışır ve yerel çekirdekle aynı
  // çekimde (IPTAL_CEKIM) kabul edilir: iptal, Worker/WASM durumunda iz bırakmaz.
  await expect(page.getByTestId('p-a')).toHaveValue('0.001');
  await expect(page.getByTestId('tohum')).toHaveValue(tohum!);
  const [dl] = await Promise.all([
    page.waitForEvent('download', { timeout: 420_000 }),
    page.getByTestId('ornek-atama').click(),
  ]);
  expect(dl.suggestedFilename()).toBe('equiset-sonuc-iptal-uzun.xlsx');
  await expect(page.getByTestId('atama-durum')).toHaveText(`Atama tamamlandı (${cekim} çekim)`);
  const sonuc = info.outputPath('iptal-sonrasi.xlsx');
  await dl.saveAs(sonuc);
  const ozet = createHash('sha256').update(readFileSync(sonuc)).digest('hex');
  // 2c bu özeti yerel çekirdeğin aynı yapılandırmayla ürettiği dosyayla karşılaştıracak.
  info.annotations.push({ type: 'iptal-sonrasi-sha256', description: ozet });
  console.log(`[${info.project.name}] iptal sonrası sonuç SHA-256: ${ozet}`);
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
  await expect(page.getByTestId('ornek-atama')).toBeDisabled();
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

test('ilk sayfası boş dosya iki sayfayı gösterir ve tabloyu ilk veri sayfasından kurar', async ({ page }) => {
  await hazirAc(page);
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('cok-sayfali.xlsx'));
  await expect(page.getByTestId('sayfa-baslik')).toHaveText([
    'Sayfa: Boş (0 satır × 0 sütun)',
    /^Sayfa: Veri /,
  ]);
  // Tablo önizlemesi olan ilk sayfayı gösterir ve adını açıkça yazar.
  await expect(page.getByTestId('tablo-baslik')).toHaveText('Sayfa: Veri');
  await expect(page.getByTestId('ornek-atama')).toBeEnabled();
});

test('Türkçe ve boşluklu dosya adı indirme adında korunur', async ({ page }, info) => {
  await hazirAc(page);
  await page.getByTestId('dosya-girdi').setInputFiles({
    name: 'Öğrenci listesi ş.xlsx',
    mimeType: 'application/octet-stream',
    buffer: readFileSync(testdata('ornek-kucuk.xlsx')),
  });
  await expect(page.getByTestId('tablo')).toBeVisible();
  const [dl] = await Promise.all([
    page.waitForEvent('download'),
    page.getByTestId('ornek-atama').click(),
  ]);
  const beklenen = 'equiset-sonuc-Öğrenci listesi ş.xlsx';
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
