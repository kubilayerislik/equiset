// Beş ekranlı arayüzde uçtan uca akışlar: kaldırılan 2a deneme ekranının güvenceleri (iptal gecikmesi,
// iptalden sonra aynı sonuç, bayt eşitliği, dosya hataları, Türkçe dosya adı) ve yeni akışlar
// (geçmiş, hareketi azalt, yalnız klavyeyle tam akış). Ağ yasağı ve CSP denetimi fikstürde.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Locator, Page, TestInfo } from '@playwright/test';
import { en } from '../src/metin/en';
import { tr } from '../src/metin/tr';
import type { Metinler } from '../src/metin/tipler';
import { test, expect, htmlYolu, ingilizceEkranDenetle } from './yardimci';

const buDizin = path.dirname(fileURLToPath(import.meta.url));
const testdata = (ad: string) => path.resolve(buDizin, '..', '..', 'testdata', ad);
const ORNEK_KUCUK = testdata('ornek-kucuk.xlsx');

const IPTAL_BILDIRIMI = 'İptal edildi. Ayarları değiştirip yeniden deneyebilirsiniz.';
const HUKUMLER = /^(● Gruplar dengeli|▲ Bir bilgide küçük fark var|▲ \d+ bilgide küçük fark var|● Gruplar oluşturuldu)$/;
/** 2a'nın sabit saati: sonuç dosyası 2c'de yerel çekirdeğin çıktısıyla karşılaştırılabilir kalır. */
const SABIT_SAAT = 1_700_000_000_000;

type Dosya = string | { name: string; mimeType: string; buffer: Buffer };

const sha256 = (yol: string) => createHash('sha256').update(readFileSync(yol)).digest('hex');
const iki = (n: number) => String(n).padStart(2, '0');
/** `ms` anının (test süreciyle aynı saat diliminde) yerel günü: YYYY-AA-GG. */
function yerelGun(ms: number): string {
  const t = new Date(ms);
  return `${t.getFullYear()}-${iki(t.getMonth() + 1)}-${iki(t.getDate())}`;
}

/** Dosyayı okur, Bilgiler'i olduğu gibi geçer ve Gruplar'da Devam etkin olana dek bekler. */
async function gruplaraGec(page: Page, dosya: Dosya, okumaSuresi = 30_000) {
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles(dosya);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: okumaSuresi });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: okumaSuresi });
}

/** Gruplar'dan atamayı başlatır ve Sonuç'u bekler. */
async function olustur(page: Page, sure = 60_000) {
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: sure });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-5$/, { timeout: sure });
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(HUKUMLER);
}

/** Sonuç'ta Excel'i indirir, kaydeder; indirme adı ve SHA-256 döner. */
async function excelIndir(page: Page, info: TestInfo, ad: string, sure = 30_000) {
  const indirme = page.waitForEvent('download', { timeout: sure });
  await page.getByRole('button', { name: "Excel'i indir" }).click();
  const d = await indirme;
  const yol = info.outputPath(ad);
  await d.saveAs(yol);
  return { ad: d.suggestedFilename(), ozet: sha256(yol), yol };
}

/** Gelişmiş'te 0,001 hassasiyet ve verilen başlangıç sayısı. */
async function gelismisAyarla(page: Page, tohum: string) {
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await page.getByRole('group', { name: 'Denge hassasiyeti' }).getByRole('button', { name: '0,001', exact: true }).click();
  await page.getByRole('textbox', { name: 'Başlangıç sayısı' }).fill(tohum);
}

/**
 * Oluşturuluyor'daki İptal'e basar ve gecikmeyi sayfanın içinde ölçer: tıklama olayından
 * Gruplar'daki iptal bildiriminin göründüğü ana kadar (kullanıcının yaşadığı süre). Dışarıdan
 * `expect` yoklamasıyla ölçülmez: Firefox'ta Playwright'ın sayfaya yaptığı her yoklama ana iş
 * parçacığını ~260 ms kilitler ve ölçümü bozar (faz2a tanı koşuları: yoklamasız 12–25 ms,
 * yoklamayla 270–590 ms). Ölçüm penceresinde sayfaya dokunulmaz; bekleme sınırdan uzundur.
 */
async function iptalEtVeOlc(page: Page, info: TestInfo, tur: string, sinirMs: number, beklenenAsama: string) {
  await page.evaluate((bildirim) => {
    const w = window as unknown as { __iptalOlcum: { tik?: number; durum?: number; asama?: string } };
    w.__iptalOlcum = {};
    document.addEventListener(
      'click',
      (e) => {
        const d = (e.target as HTMLElement).closest('button');
        if (d?.textContent === 'İptal' && d.closest('[data-adim="4"]') && w.__iptalOlcum.tik === undefined) {
          w.__iptalOlcum.tik = performance.now();
          // Tıklama anındaki aşama (kurulum mu çekim mi) burada okunur.
          w.__iptalOlcum.asama = document.querySelector('[data-testid="asama"]')?.textContent ?? '';
        }
      },
      { capture: true },
    );
    new MutationObserver(() => {
      if (w.__iptalOlcum.durum !== undefined) return;
      const ust = document.querySelector('[data-testid="ust-hatalar"]');
      if (ust?.textContent?.includes(bildirim)) w.__iptalOlcum.durum = performance.now();
    }).observe(document.body, { childList: true, characterData: true, subtree: true });
  }, IPTAL_BILDIRIMI);
  await page.getByRole('button', { name: 'İptal' }).click();
  await new Promise((coz) => setTimeout(coz, sinirMs + 500));
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('ust-hatalar')).toContainText(IPTAL_BILDIRIMI, { timeout: 10_000 });
  // Yönlendirme (spec §7): kod satırı yok.
  await expect(page.getByTestId('ust-hatalar').locator('code')).toHaveCount(0);
  const olcum = await page.evaluate(
    () => (window as unknown as { __iptalOlcum: { tik?: number; durum?: number; asama?: string } }).__iptalOlcum,
  );
  expect(olcum.tik, 'iptal tıklaması sayfada görülmeli').toBeDefined();
  expect(olcum.asama, 'tıklama anındaki aşama').toBe(beklenenAsama);
  expect(olcum.durum, 'iptal bildirimi görünmeli').toBeDefined();
  const gecikme = olcum.durum! - olcum.tik!;
  info.annotations.push({ type: `${tur}-iptal-gecikmesi-ms`, description: gecikme.toFixed(1) });
  console.log(`[${info.project.name}] ${tur} aşamasında iptal gecikmesi (sayfa içi): ${gecikme.toFixed(1)} ms`);
  expect(gecikme).toBeLessThanOrEqual(sinirMs);
}

function iptalGirdisi() {
  const yol = process.env.EQUISET_IPTAL_YOL;
  const tohum = process.env.EQUISET_IPTAL_TOHUM;
  const cekim = process.env.EQUISET_IPTAL_CEKIM;
  expect(yol && tohum && cekim, 'globalSetup iptal girdisini üretmeli').toBeTruthy();
  return { yol: yol!, tohum: tohum!, cekim: Number(cekim) };
}

test('çekim aşamasında iptal ≤ 500 ms (sayfa içi); aynı ayarlarla yeniden koşu IPTAL_CEKIM çekiminde biter ve aynı SHA\'yı verir', async ({ page }, info) => {
  test.setTimeout(600_000);
  const { yol, tohum, cekim } = iptalGirdisi();
  // created_at_unix_ms Date.now()'dan gelir; sabit saat iki koşuyu ve 2c karşılaştırmasını mümkün kılar.
  await page.clock.setFixedTime(SABIT_SAAT);
  await gruplaraGec(page, yol, 120_000);
  await gelismisAyarla(page, tohum);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-4$/);
  await expect(page.getByTestId('asama')).toHaveText('Dengeli gruplar oluşturuluyor…', { timeout: 120_000 });
  await page.locator('summary', { hasText: 'Ayrıntılar' }).click();
  await expect(page.getByTestId('ayrintilar')).toHaveText(/^[1-9][\d.]* deneme yapıldı/, { timeout: 60_000 });

  await iptalEtVeOlc(page, info, 'çekim', 500, 'Dengeli gruplar oluşturuluyor…');

  // İptalden sonra aynı ayarlar korunur ve atama baştan çalışır; yerel çekirdekle aynı çekimde
  // (IPTAL_CEKIM) kabul edilir: iptal, Worker/WASM durumunda iz bırakmaz.
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await expect(
    page.getByRole('group', { name: 'Denge hassasiyeti' }).getByRole('button', { name: '0,001', exact: true }),
  ).toHaveAttribute('aria-pressed', 'true');
  await expect(page.getByRole('textbox', { name: 'Başlangıç sayısı' })).toHaveValue(tohum);
  const teknik = page.getByTestId('teknik-ozet');
  const cekimMetni = `${cekim.toLocaleString('tr-TR')} çekim`;
  await olustur(page, 420_000);
  await expect(teknik).toContainText(cekimMetni);
  await expect(teknik).toContainText(`başlangıç sayısı ${tohum}`);
  const ilk = await excelIndir(page, info, 'iptal-sonrasi.xlsx');
  expect(ilk.ad).toBe(`equiset-sonuc-iptal-uzun-${yerelGun(SABIT_SAAT)}.xlsx`);

  // Kesintisiz ikinci koşu (aynı sayfa, aynı ayarlar) bayt bayt aynı dosyayı verir.
  await page.getByRole('button', { name: 'Ayarlara dön' }).click();
  await expect(page).toHaveURL(/#adim-3$/);
  await olustur(page, 420_000);
  await expect(teknik).toContainText(cekimMetni);
  const ikinci = await excelIndir(page, info, 'kesintisiz.xlsx');
  expect(ikinci.ozet).toBe(ilk.ozet);
  // 2c bu özeti yerel çekirdeğin aynı yapılandırmayla ürettiği dosyayla karşılaştıracak.
  info.annotations.push({ type: 'iptal-sonrasi-sha256', description: ilk.ozet });
  console.log(`[${info.project.name}] iptal sonrası sonuç SHA-256: ${ilk.ozet}`);
});

test('kurulum aşamasında iptal ≤ 1 sn içinde Gruplar\'a döner; ardından küçük dosyayla atama tamamlanır', async ({ page }, info) => {
  test.setTimeout(300_000);
  const { yol, tohum } = iptalGirdisi();
  await gruplaraGec(page, yol, 120_000);
  await gelismisAyarla(page, tohum);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-4$/);
  await expect(page.getByTestId('asama')).toHaveText('Dosya hazırlanıyor…');

  await iptalEtVeOlc(page, info, 'kurulum', 1_000, 'Dosya hazırlanıyor…');

  // Kurulumda iptal Worker'ı yeniden açar: yeni Worker'da küçük dosya okunur ve atanır.
  await page.getByRole('button', { name: 'Geri' }).click();
  await expect(page).toHaveURL(/#adim-2$/);
  await page.getByRole('button', { name: 'Geri' }).click();
  await expect(page).toHaveURL(/#adim-1$/);
  await page.getByTestId('dosya-girdi').setInputFiles(ORNEK_KUCUK);
  await expect(page.getByTestId('dosya-karti')).toContainText('ornek-kucuk.xlsx', { timeout: 30_000 });
  await expect(page.getByTestId('dosya-karti')).toContainText('25 kişi');
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await olustur(page);
  await expect(page.getByTestId('grup-sayilari')).toHaveText('Deney 12 kişi · Kontrol 12 kişi · gruba alınmayan 1');
});

test('aynı girdi ve aynı başlangıç sayısı: aynı sayfada iki koşu bayt bayt aynı xlsx', async ({ page }, info) => {
  await page.clock.setFixedTime(SABIT_SAAT);
  await gruplaraGec(page, ORNEK_KUCUK);
  await olustur(page);
  const ilk = await excelIndir(page, info, 'kosu-1.xlsx');
  await page.getByRole('button', { name: 'Ayarlara dön' }).click();
  await expect(page).toHaveURL(/#adim-3$/);
  await olustur(page);
  const ikinci = await excelIndir(page, info, 'kosu-2.xlsx');
  expect(ikinci.ad).toBe(ilk.ad);
  expect(ikinci.ozet).toBe(ilk.ozet);

  // İndirilen sonuç dosyası uygulamada yeniden okunur: beş sayfa (v0.3.0: APA Tablo ve APA Table sonda).
  await page.getByRole('button', { name: 'Yeni dosyayla başla' }).click();
  await expect(page).toHaveURL(/#adim-1$/);
  await page.getByTestId('dosya-girdi').setInputFiles(ilk.yol);
  const kart = page.getByTestId('dosya-karti');
  await expect(kart).toContainText('Sayfa: Atama');
  await expect(page.getByTestId('dosya-hatasi')).toHaveCount(0);
  await kart.getByRole('button', { name: 'Sayfa değiştir' }).click();
  await expect(kart.getByTestId('sayfa-secimi').locator('option')).toHaveText([
    'Atama',
    'Denge raporu',
    'Parametreler',
    'APA Tablo',
    'APA Table',
  ]);
  await expect(page.getByTestId('devam')).toBeEnabled();
});

test('dosya hataları: OKUNAMADI ve BOS_DOSYA sonrasında geçerli dosya okunur; ilk sayfası boş dosyada veri sayfası seçilir', async ({ page }) => {
  await page.goto(htmlYolu);
  const hata = page.getByTestId('dosya-hatasi');
  await page.getByTestId('dosya-girdi').setInputFiles({
    name: 'not.xlsx',
    mimeType: 'application/octet-stream',
    buffer: Buffer.from('bu bir excel dosyası değil'),
  });
  await expect(hata).toContainText('Dosya okunamadı.');
  // Yönlendirme (spec §7): kod satırı yok.
  await expect(hata.locator('code')).toHaveCount(0);
  // Teknik ayrıntı Rust'ın "dosya okunamadı: " önekini yinelemez.
  await expect(hata).not.toContainText('dosya okunamadı:');
  await expect(page.getByTestId('devam')).toBeDisabled();

  await page.getByTestId('dosya-girdi').setInputFiles({
    name: 'bos.xlsx',
    mimeType: 'application/octet-stream',
    buffer: Buffer.alloc(0),
  });
  await expect(hata).toContainText('Dosya boş.');
  await expect(hata.locator('code')).toHaveCount(0);
  await expect(page.getByTestId('devam')).toBeDisabled();

  await page.getByTestId('dosya-girdi').setInputFiles(testdata('cok-sayfali.xlsx'));
  const kart = page.getByTestId('dosya-karti');
  await expect(kart).toContainText('Sayfa: Veri');
  await expect(hata).toHaveCount(0);

  // İkinci dosya ilkinin yerini alır ve atama tamamlanır.
  await page.getByTestId('dosya-girdi').setInputFiles(ORNEK_KUCUK);
  await expect(kart).toContainText('ornek-kucuk.xlsx');
  await expect(kart).toContainText('25 kişi');
  await page.getByTestId('devam').click();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await olustur(page);
});

test('Türkçe ve boşluklu dosya adı indirme adında temizleme kuralıyla korunur', async ({ page }, info) => {
  await page.clock.setFixedTime(new Date(2026, 11, 11, 12, 0, 0));
  await gruplaraGec(page, {
    name: 'Öğrenci listesi ş.xlsx',
    mimeType: 'application/octet-stream',
    buffer: readFileSync(ORNEK_KUCUK),
  });
  await olustur(page);
  const { ad } = await excelIndir(page, info, 'turkce.xlsx');
  const beklenen = 'equiset-sonuc-Öğrenci listesi ş-2026-12-11.xlsx';
  if (info.project.name === 'webkit') {
    // WebKit: macOS adı NFD yapar, WebKitGTK/Linux boşlukları '_' yapar; iki yanı da
    // normalleştiririz, Türkçe karakterler yine birebir denetlenir. Uygulama adı birim testte sabit.
    const norm = (t: string) => t.normalize('NFC').replaceAll(' ', '_');
    expect(norm(ad)).toBe(norm(beklenen));
  } else {
    expect(ad).toBe(beklenen);
  }
});

test('geçmiş: 1→2→3→5; "Ayarlara dön" sonra ekrandaki Geri → 2; tarayıcı geri/ileri; adresle #adim-5 → izin verilen en ileri adım', async ({ page }) => {
  // Henüz dosya yokken adresle #adim-5 → Dosya.
  await page.goto(htmlYolu + '#adim-5');
  await expect(page).toHaveURL(/#adim-1$/);
  await expect(page.getByTestId('adim-gostergesi')).toContainText('Adım 1 / 5');

  await page.getByTestId('dosya-girdi').setInputFiles(ORNEK_KUCUK);
  await expect(page.getByTestId('dosya-karti')).toBeVisible();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);

  // Sonuç yokken Gruplar'da adrese #adim-5 yazılır → Gruplar'da kalınır, geçmişte yinelenen
  // Gruplar kaydı kalmaz: tarayıcı geri de ekrandaki Geri de Bilgiler'e gider.
  const adreseYaz = (h: string) =>
    page.evaluate((x) => {
      location.hash = x;
    }, h);
  await adreseYaz('#adim-5');
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('adim-gostergesi')).toContainText('Adım 3 / 5');
  await page.goBack();
  await expect(page).toHaveURL(/#adim-2$/);
  await expect(page.getByTestId('adim-gostergesi')).toContainText('Adım 2 / 5');
  await page.goForward();
  await expect(page).toHaveURL(/#adim-3$/);
  await adreseYaz('#adim-5');
  await expect(page).toHaveURL(/#adim-3$/);
  await page.getByRole('button', { name: 'Geri' }).click();
  await expect(page).toHaveURL(/#adim-2$/);
  await expect(page.getByTestId('adim-gostergesi')).toContainText('Adım 2 / 5');
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);

  await olustur(page);
  await page.getByRole('button', { name: 'Ayarlara dön' }).click();
  await expect(page).toHaveURL(/#adim-3$/);
  await page.getByRole('button', { name: 'Geri' }).click();
  await expect(page).toHaveURL(/#adim-2$/);
  await expect(page.getByTestId('adim-gostergesi')).toContainText('Adım 2 / 5');

  // Tarayıcı geri/ileri: geçmiş 1, 2, 3, 5 (Oluşturuluyor yer değiştirdi).
  await page.goBack();
  await expect(page).toHaveURL(/#adim-1$/);
  for (const n of [2, 3, 5]) {
    await page.goForward();
    await expect(page).toHaveURL(new RegExp(`#adim-${n}$`));
    await expect(page.getByTestId('adim-gostergesi')).toContainText(`Adım ${n} / 5`);
  }
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(HUKUMLER);
  await page.goBack();
  await expect(page).toHaveURL(/#adim-3$/);

  // Sonuç varken adresle #adim-5 açılır; Oluşturuluyor (#adim-4) iş sürmezken en ileri adıma yönlenir.
  await page.evaluate(() => {
    location.hash = '#adim-5';
  });
  await expect(page).toHaveURL(/#adim-5$/);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(HUKUMLER);
  await page.evaluate(() => {
    location.hash = '#adim-4';
  });
  await expect(page).toHaveURL(/#adim-5$/);
  await expect(page.getByTestId('adim-gostergesi')).toContainText('Adım 5 / 5');
});

test('α gidiş-dönüşü: 0,001 ile indirilen sonuç dosyası şablon olarak yüklenince Sonuç\'ta α 0,001 seçili gelir', async ({ page }, info) => {
  const alfa = (ad: string) =>
    page.getByRole('group', { name: 'Anlamlılık düzeyi (α)' }).getByRole('button', { name: ad, exact: true });
  const raporuAc = () => page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  await gruplaraGec(page, ORNEK_KUCUK);
  await olustur(page);
  await raporuAc();
  await expect(alfa('0,05')).toHaveAttribute('aria-pressed', 'true');
  await alfa('0,001').click();
  const { yol } = await excelIndir(page, info, 'alfa-0001.xlsx');

  await page.getByRole('button', { name: 'Yeni dosyayla başla' }).click();
  await expect(page).toHaveURL(/#adim-1$/);
  await page.getByTestId('sablon-girdi').setInputFiles(yol);
  await expect(page.getByTestId('sablon-durumu')).toBeVisible();
  await page.getByTestId('dosya-girdi').setInputFiles(ORNEK_KUCUK);
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await olustur(page);
  await raporuAc();
  await expect(alfa('0,001')).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('#apa-tablosu thead')).toContainText('Karar (α = ,001)');
});

test.describe('hareketi azalt', () => {
  test.use({ reducedMotion: 'reduce' });

  test('beş adımda geçiş sınıfı ve animasyon yok; anahtar ve dönen gösterge durağan', async ({ page }) => {
    test.setTimeout(180_000);
    const { yol, tohum } = iptalGirdisi();
    const animasyonlar = () => page.evaluate(() => document.getAnimations().length);
    await page.goto(htmlYolu);
    // Ekran kökünün aldığı bütün sınıflar kaydedilir.
    await page.evaluate(() => {
      const w = window as unknown as { __ekranSiniflari: string[] };
      w.__ekranSiniflari = [];
      new MutationObserver(() => {
        const ekran = document.querySelector('[data-testid="ekran"]');
        if (ekran) w.__ekranSiniflari.push(ekran.className);
      }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['class'] });
    });
    const siniflar = () =>
      page.evaluate(() => (window as unknown as { __ekranSiniflari: string[] }).__ekranSiniflari.join(' | '));

    await page.getByTestId('dosya-girdi').setInputFiles(ORNEK_KUCUK);
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-2$/);
    await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
    const yas = page.getByRole('switch', { name: 'Yaş dengelensin' });
    await yas.click();
    await expect(yas).toHaveAttribute('aria-checked', 'false');
    expect(await animasyonlar()).toBe(0);
    await yas.click();
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-3$/);
    await olustur(page);
    expect(await animasyonlar()).toBe(0);
    expect(await siniflar()).not.toContain('ekran-gecis');

    // Oluşturuluyor: uzun girdinin kurulum aşamasında dönen gösterge durağandır.
    await page.goto('about:blank');
    await gruplaraGec(page, yol, 120_000);
    await gelismisAyarla(page, tohum);
    await page.getByTestId('devam').click();
    await expect(page.getByTestId('asama')).toHaveText('Dosya hazırlanıyor…');
    const gosterge = page.getByTestId('donen-gosterge');
    expect(await gosterge.evaluate((el) => getComputedStyle(el).animationName)).toBe('none');
    expect(await animasyonlar()).toBe(0);
    await page.getByRole('button', { name: 'İptal' }).click();
    await expect(page).toHaveURL(/#adim-3$/);
  });
});

/**
 * Yalnız Tab'a basarak `hedef`e odaklanır (en çok `enCok` kez). macOS'ta WebKit (Safari
 * varsayılanı) Tab ile yalnız metin alanlarını gezer; düğmeler dahil tam gezinti Option+Tab'dır.
 */
async function tablaOdaklan(page: Page, info: TestInfo, hedef: Locator, enCok = 120) {
  const tus = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await expect(hedef).toBeVisible();
  for (let i = 0; i < enCok; i++) {
    await page.keyboard.press(tus);
    if (await hedef.evaluate((el) => el === document.activeElement)) return;
  }
  throw new Error(`Tab ile odaklanılamadı: ${hedef}`);
}

test('klavyeyle tam akış: yalnız Tab, Enter ve Boşluk ile 1→5 ve indirme', async ({ page }, info) => {
  await page.clock.setFixedTime(new Date(2026, 11, 11, 12, 0, 0));
  await page.goto(htmlYolu);
  // Dosya: bırakma alanında Enter dosya seçme penceresini açar.
  await tablaOdaklan(page, info, page.getByTestId('birakma-alani'));
  const [secici] = await Promise.all([page.waitForEvent('filechooser'), page.keyboard.press('Enter')]);
  await secici.setFiles(ORNEK_KUCUK);
  await expect(page.getByTestId('dosya-karti')).toContainText('25 kişi');
  await tablaOdaklan(page, info, page.getByTestId('devam'));
  await page.keyboard.press('Enter');
  await expect(page).toHaveURL(/#adim-2$/);

  // Bilgiler: bir anahtar Boşluk'la kapatılıp açılır.
  const yas = page.getByRole('switch', { name: 'Yaş dengelensin' });
  await tablaOdaklan(page, info, yas);
  await page.keyboard.press('Space');
  await expect(yas).toHaveAttribute('aria-checked', 'false');
  await page.keyboard.press('Space');
  await expect(yas).toHaveAttribute('aria-checked', 'true');
  await tablaOdaklan(page, info, page.getByTestId('devam'));
  await page.keyboard.press('Enter');
  await expect(page).toHaveURL(/#adim-3$/);

  // Gruplar: Boşluk ile Grupları oluştur.
  await expect(page.getByTestId('devam')).toBeEnabled();
  await tablaOdaklan(page, info, page.getByTestId('devam'));
  await page.keyboard.press('Space');
  await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(HUKUMLER);

  // Sonuç: Enter ile indirme.
  await tablaOdaklan(page, info, page.getByRole('button', { name: "Excel'i indir" }));
  const [d] = await Promise.all([page.waitForEvent('download'), page.keyboard.press('Enter')]);
  expect(d.suggestedFilename()).toBe('equiset-sonuc-ornek-kucuk-2026-12-11.xlsx');
  await d.saveAs(info.outputPath('klavye.xlsx'));
  await expect(page.getByText('İndirildi.')).toBeVisible();
});

// Görev 15: ana akış iki dilde. Her dil kendi örnek dosyasıyla; İngilizce akışta her ekranda
// Türkçe harf ve Türkçe sayı biçimi aranır (`ingilizceEkranDenetle`; İngilizce örnek dosyada
// Türkçe kullanıcı verisi yok). Türkçe arayüz bir kez de İngilizce tarayıcıda koşar (Görev 7a M1):
// sayılar tarayıcının değil arayüzün dilinde biçimlenir ("20.000 kişi").
type DilDurumu = { ad: string; locale: string; m: Metinler; dosya: string; turkceSec?: true };
const DIL_DURUMLARI: DilDurumu[] = [
  { ad: 'Türkçe', locale: 'tr-TR', m: tr, dosya: testdata('equiset-ornek.xlsx') },
  { ad: 'English', locale: 'en-US', m: en, dosya: testdata('equiset-sample.xlsx') },
  { ad: 'Türkçe arayüz, İngilizce tarayıcı', locale: 'en-US', m: tr, dosya: testdata('equiset-ornek.xlsx'), turkceSec: true },
];

const kacis = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const hukumler = (m: Metinler) =>
  new RegExp(
    `^(${[m.sonuc.gruplarDengeli, m.sonuc.birFark, m.sonuc.olusturuldu].map(kacis).join('|')}|${kacis(m.sonuc.cokFark(9)).replace('9', '\\d+')})$`,
  );

for (const d of DIL_DURUMLARI) {
  test.describe(`iki dilde ana akış: ${d.ad}`, () => {
    test.use({ locale: d.locale });

    test('1→5, rapor ve indirme; Oluşturuluyor iki aşamasıyla çizilir', async ({ page }, info) => {
      test.setTimeout(300_000);
      const { m } = d;
      const ingilizce = m === en;
      const ekran = async (ad: string) => {
        if (ingilizce) await ingilizceEkranDenetle(page, ad);
      };
      const devam = page.getByTestId('devam');
      const baslik = page.getByRole('heading', { level: 1 });

      await page.goto(htmlYolu);
      if (d.turkceSec) {
        expect(await page.evaluate(() => navigator.language)).toBe('en-US');
        await page.getByRole('button', { name: 'Türkçe', exact: true }).click();
        await page.reload();
      }
      await expect(page.locator('html')).toHaveAttribute('lang', ingilizce ? 'en' : 'tr');
      await expect(baslik).toHaveText(m.dosya.baslik);
      await ekran('Dosya: boş');

      await page.getByTestId('dosya-girdi').setInputFiles(d.dosya);
      await expect(page.getByTestId('dosya-karti')).toContainText(m.dosya.ozet(55, 5), { timeout: 30_000 });
      await ekran('Dosya: dosya okunmuş kart');

      await devam.click();
      await expect(page).toHaveURL(/#adim-2$/);
      await expect(baslik).toHaveText(m.bilgiler.baslik);
      await ekran('Bilgiler');

      await devam.click();
      await expect(page).toHaveURL(/#adim-3$/);
      await expect(baslik).toHaveText(m.gruplar.baslik);
      await expect(devam).toBeEnabled({ timeout: 30_000 });
      await expect(devam).toHaveText(m.gruplar.olustur);
      await ekran('Gruplar');
      await page.locator('summary', { hasText: m.gruplar.gelismis }).click();
      await expect(page.getByRole('textbox', { name: m.gruplar.tohumBasligi })).toBeVisible();
      await ekran('Gruplar: Gelişmiş açık');

      await devam.click();
      await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
      await expect(baslik).toHaveText(hukumler(m));
      await ekran('Sonuç');
      await page.locator('summary', { hasText: m.sonuc.ayrintiliRapor }).click();
      await page.locator('summary', { hasText: m.grafik.ayrintiliGrafik }).click();
      await expect(page.getByTestId('rapor-tablosu')).toBeVisible();
      await expect(page.getByTestId('love-satiri').first()).toBeVisible();
      await expect(page.getByTestId('apa-tablo').locator('tbody tr').first()).toBeVisible();
      await ekran('Sonuç: ayrıntılı rapor, grafik ve APA tablosu açık');
      const indirme = page.waitForEvent('download', { timeout: 30_000 });
      await page.getByRole('button', { name: m.sonuc.excelIndir, exact: true }).click();
      await (await indirme).saveAs(info.outputPath(`sonuc-${m === en ? 'en' : 'tr'}.xlsx`));
      await expect(page.getByText(m.sonuc.indirildi)).toBeVisible();
      await ekran('Sonuç: indirildi');

      // Oluşturuluyor: uzun girdi (20.000 kişi, globalSetup) kurulum ve çekim aşamasında çizilir.
      const { yol, tohum } = iptalGirdisi();
      await page.goto(htmlYolu);
      await expect(page.locator('html')).toHaveAttribute('lang', ingilizce ? 'en' : 'tr');
      await page.getByTestId('dosya-girdi').setInputFiles(yol);
      await expect(page.getByTestId('dosya-karti')).toContainText(m.dosya.ozet(20_000, 101), { timeout: 120_000 });
      await devam.click();
      await expect(page).toHaveURL(/#adim-2$/);
      await devam.click();
      await expect(page).toHaveURL(/#adim-3$/);
      await expect(devam).toBeEnabled({ timeout: 120_000 });
      await page.locator('summary', { hasText: m.gruplar.gelismis }).click();
      await page
        .getByRole('group', { name: m.gruplar.hassasiyetEtiketi })
        .getByRole('button', { name: m.gruplar.hassasiyetler['0.001'].ad, exact: true })
        .click();
      await page.getByRole('textbox', { name: m.gruplar.tohumBasligi }).fill(tohum);
      await devam.click();
      await expect(page).toHaveURL(/#adim-4$/);
      const asama = page.getByTestId('asama');
      await expect(asama).toHaveText(m.olusturuluyor.hazirlaniyor);
      await ekran('Oluşturuluyor: kurulum');
      await expect(asama).toHaveText(m.olusturuluyor.olusturuluyor, { timeout: 120_000 });
      await page.locator('summary', { hasText: m.olusturuluyor.ayrintilar }).click();
      // Deneme sayısı ve en iyi değer arayüzün dilinde (İngilizce: 1,234 ve 0.12; Türkçe: 1.234 ve 0,12).
      await expect(page.getByTestId('ayrintilar')).toHaveText(
        ingilizce
          ? /^[1-9][\d,]* attempts? made · best value \d+\.\d{2}$/
          : /^[1-9][\d.]* deneme yapıldı · en iyi değer \d+,\d{2}$/,
        { timeout: 60_000 },
      );
      await ekran('Oluşturuluyor: çekim, Ayrıntılar açık');
      await page.getByRole('button', { name: m.ortak.iptal, exact: true }).click();
      await expect(page).toHaveURL(/#adim-3$/);
    });
  });
}
