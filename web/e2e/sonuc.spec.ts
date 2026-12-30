// Oluşturuluyor ve Sonuç ekranları (tasarım §5.4, §5.5, §5.5.1): hüküm, indirme adı, tabaka
// satırı, Ayrıntılı denge raporu, ayrılma uyarısı, "Yeni dosyayla başla" onayı, tekrar uyarısı,
// Oluşturuluyor'da İptal ve tarayıcı geri.
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Dialog, Page } from '@playwright/test';
import { test, expect, htmlYolu, genisYaziTipi, tasmaOlc, sabitTohum } from './yardimci';
import { xlsxDosyasi, type Hucre } from './xlsx-uret.ts';

const buDizin = path.dirname(fileURLToPath(import.meta.url));
const testdata = (ad: string) => path.resolve(buDizin, '..', '..', 'testdata', ad);
const TABAKALI = testdata('tabakali-600.xlsx');

const TEKRAR_UYARISI =
  'Bu dosya için bu oturumda daha önce de gruplar oluşturdunuz. Her çalışma için tek bir sonuç kullanın; beğenileni seçmek sonuçları yanıltabilir.';
const P_NOTU =
  "p-değerleri yalnızca betimleyicidir: bu yöntem dengeli atamaları seçtiği için büyük çıkma eğilimindedir ve tabakalamayı hesaba katmaz. Dengeyi SMD'ye bakarak değerlendirin.";
const IPTAL_BILDIRIMI = 'İptal edildi. Ayarları değiştirip yeniden deneyebilirsiniz.';
const HUKUMLER = /^(● Gruplar dengeli|▲ Bir bilgide küçük fark var|▲ \d+ bilgide küçük fark var|● Gruplar oluşturuldu)$/;

const satir = (page: Page, baslik: string) =>
  page.locator(`[data-testid="bilgi-satiri"][data-baslik="${baslik}"]`);

/** Dosyayı okur, Bilgiler'den (isteğe bağlı İl tabakasıyla) Gruplar'a geçer. */
async function gruplaraGec(page: Page, dosya: string | ReturnType<typeof xlsxDosyasi>, ilTabaka: boolean, okumaSuresi = 30_000) {
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles(dosya);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: okumaSuresi });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  if (ilTabaka)
    await satir(page, 'İl').getByRole('checkbox', { name: 'Her seçeneği gruplara orantılı dağıt' }).check();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: okumaSuresi });
}

/** Ayrıntılı denge raporunu ve içindeki kapalı "Ayrıntılı grafik" bölümünü açar. */
async function grafigiAc(page: Page) {
  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  await page.locator('summary', { hasText: 'Ayrıntılı grafik' }).click();
  await expect(page.getByTestId('love-grafigi')).toBeVisible();
}

async function olustur(page: Page) {
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 60_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(HUKUMLER);
}

/**
 * `page.close({ runBeforeUnload: true })` bir ayrılma diyaloğu üretiyor mu: diyalog gelirse
 * reddedilir (sayfa açık kalır) ve true; sayfa kapanır ya da 3 sn içinde diyalog gelmezse false.
 * (WebKit, Playwright yönlendiricisi kuruluyken `runBeforeUnload` ile kapatılan sayfayı diyalog
 * yoksa kapatmıyor; bu yüzden kapanma değil diyaloğun gelmemesi denetlenir.)
 */
async function ayrilmaDiyalogu(page: Page): Promise<boolean> {
  const sonuc = Promise.race([
    page.waitForEvent('dialog', { timeout: 3_000 }).catch(() => null),
    page.waitForEvent('close', { timeout: 3_000 }).then(
      () => null,
      () => null,
    ),
  ]);
  await page.close({ runBeforeUnload: true });
  const d: Dialog | null = await sonuc;
  if (!d) return false;
  expect(d.type()).toBe('beforeunload');
  await d.dismiss();
  return true;
}

/** Sayfanın `beforeunload` dinleyicisi ayrılmayı engelliyor mu (yapay olayla). */
const ayrilmaEngelli = (page: Page) =>
  page.evaluate(() => {
    const e = new Event('beforeunload', { cancelable: true });
    window.dispatchEvent(e);
    return e.defaultPrevented;
  });

test('mutlu yol: hüküm, kişi sayıları, tabaka satırı, rapor, indirme adı ve ayrılma uyarısı', async ({ page }) => {
  // Yerel saatle 11 Aralık 2026 öğlen: dosya adı tarihi yerel gündür.
  await page.clock.setFixedTime(new Date(2026, 11, 11, 12, 0, 0));
  await gruplaraGec(page, TABAKALI, true);
  await sabitTohum(page);
  await olustur(page);

  await expect(page.getByTestId('grup-sayilari')).toHaveText('Deney 300 kişi · Kontrol 300 kişi');
  const il = page.locator('[data-testid="durum-satiri"][data-baslik="İl"]');
  await expect(il).toContainText('orantılı dağıtıldı');
  await expect(page.getByTestId('tekrar-uyarisi')).toHaveCount(0);
  // İstatistik terimleri yalnız katlı raporun içinde.
  await expect(page.getByText(/SMD|p-değer/).filter({ visible: true })).toHaveCount(0);
  const indir = page.getByRole('button', { name: "Excel'i indir" });
  await expect(indir).toHaveClass(/bg-accent/);
  await expect(page.locator('main .bg-accent')).toHaveCount(1);

  // Ayrıntılı denge raporu.
  await grafigiAc(page);
  await expect(page.getByTestId('love-satiri').first()).toBeVisible();
  expect(await page.getByTestId('love-satiri').count()).toBeGreaterThan(0);
  await expect(
    page.getByTestId('love-okunan').filter({
      hasText:
        /^Yaş: (küçük fark; )?fark \d,\d{3}; (Deney grubunda daha fazla|Kontrol grubunda daha fazla|iki grupta aynı) \(Deney \d+,\d{2}, Kontrol \d+,\d{2}\)\.$/,
    }),
  ).toHaveCount(1);
  // Ayrıntılı tablo: SMD ve p üç ondalık, p baştaki sıfırsız (çekirdeğin metni).
  const yasSatiri = page.getByTestId('rapor-tablosu').locator('tbody tr').filter({ has: page.locator('td:first-child', { hasText: /^Yaş$/ }) });
  await expect(yasSatiri.locator('td').nth(2)).toHaveText(/^\d+,\d{2} \(\d+,\d{2}\)$/);
  await expect(yasSatiri.locator('td').nth(4)).toHaveText(/^(▲ )?−?\d,\d{3}$/);
  await expect(yasSatiri.locator('td').nth(5)).toHaveText(/^(< ,001|1,000|,\d{3})$/);
  await expect(page.getByTestId('p-notu')).toHaveText(P_NOTU);
  await expect(page.getByTestId('teknik-ozet')).toContainText('başlangıç sayısı');
  await expect(page.getByTestId('rapor-tablosu').locator('tbody tr').first()).toBeVisible();

  // İndirmeden önce ayrılma uyarısı çıkar (reddedilince sayfa açık kalır).
  expect(await ayrilmaEngelli(page)).toBe(true);
  expect(await ayrilmaDiyalogu(page)).toBe(true);
  await expect(page).toHaveURL(/#adim-5$/);

  const indirme = page.waitForEvent('download');
  await indir.click();
  const d = await indirme;
  expect(d.suggestedFilename()).toBe('equiset-sonuc-tabakali-600-2026-12-11.xlsx');

  // İndirdikten sonra uyarı yok. (Sökülme denetimleri kapanmış sayfada CSP kaydını okuyamaz;
  // burada okunur.)
  await expect.poll(() => ayrilmaEngelli(page)).toBe(false);
  const ihlaller = await page.evaluate(() => window.__cspIhlalleri ?? []);
  expect(ihlaller).toEqual([]);
  expect(await ayrilmaDiyalogu(page)).toBe(false);
});

test('α: değişince tekrar uyarısı çıkmaz, indirilmeyen α için ayrılma uyarısı yeniden çıkar; şablon ve yeniden atama seçili α\'yı taşır', async ({ page }) => {
  await gruplaraGec(page, TABAKALI, false);
  await olustur(page);
  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  const alfa = (ad: string) =>
    page.getByRole('group', { name: 'Anlamlılık düzeyi (α)' }).getByRole('button', { name: ad, exact: true });
  const indir = async () => {
    const indirme = page.waitForEvent('download');
    await page.getByRole('button', { name: "Excel'i indir" }).click();
    return readFileSync(await (await indirme).path());
  };
  const sablonAlfasi = async (dugme: string) => {
    const indirme = page.waitForEvent('download');
    await page.getByRole('button', { name: dugme }).click();
    return (JSON.parse(readFileSync(await (await indirme).path(), 'utf8')) as { alfa: string }).alfa;
  };
  const bildirim = page.getByText('İndirildi.', { exact: true });

  expect(await ayrilmaEngelli(page)).toBe(true);
  const dosya05 = await indir();
  await expect(bildirim).toBeVisible();
  await expect.poll(() => ayrilmaEngelli(page)).toBe(false);

  // 0,01'in dosyası indirilmedi: uyarı yeniden çıkar; gruplar yeniden oluşturulmaz.
  await alfa('0,01').click();
  await expect(page).toHaveURL(/#adim-5$/);
  await expect(page.getByTestId('tekrar-uyarisi')).toHaveCount(0);
  await expect(bildirim).toHaveCount(0);
  await expect.poll(() => ayrilmaEngelli(page)).toBe(true);
  // İndirilmiş α'ya dönünce uyarı yok.
  await alfa('0,05').click();
  await expect.poll(() => ayrilmaEngelli(page)).toBe(false);
  await alfa('0,01').click();
  const dosya01 = await indir();
  expect(dosya01.equals(dosya05)).toBe(false);
  await expect.poll(() => ayrilmaEngelli(page)).toBe(false);

  // Şablon: Sonuç'ta ve Gruplar'a dönünce seçili α.
  expect(await sablonAlfasi('Bu ayarları sonraki çalışma için kaydet')).toBe('0.01');
  await page.getByRole('button', { name: 'Ayarlara dön' }).click();
  await expect(page).toHaveURL(/#adim-3$/);
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  expect(await sablonAlfasi('Ayarları şablon olarak kaydet')).toBe('0.01');
  // α değişimi yeni bir atama sayılmaz (Gruplar'da da tekrar uyarısı yok).
  await expect(page.getByText(TEKRAR_UYARISI)).toHaveCount(0);

  // Yeniden atama son seçilen α ile başlar; onun dosyası henüz indirilmedi.
  await olustur(page);
  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  await expect(alfa('0,01')).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('#apa-tablosu thead')).toContainText('Karar (α = ,01)');
  await expect.poll(() => ayrilmaEngelli(page)).toBe(true);
});

test('α 0,05 değilse indirme düğmesinin yanında yazılı; başka α indirildiyse yeni dosya onayı seçili α\'yı anar', async ({ page }) => {
  await gruplaraGec(page, TABAKALI, false);
  await olustur(page);
  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  const alfa = (ad: string) =>
    page.getByRole('group', { name: 'Anlamlılık düzeyi (α)' }).getByRole('button', { name: ad, exact: true });
  const indirDugmesi = page.getByRole('button', { name: "Excel'i indir" });
  const not = page.getByTestId('alfa-indirme-notu');
  await expect(not).toHaveCount(0);
  await expect(indirDugmesi).toHaveAccessibleDescription('');
  const indirme = page.waitForEvent('download');
  await indirDugmesi.click();
  await indirme;

  for (const ad of ['0,01', '0,001']) {
    await alfa(ad).click();
    await expect(not).toHaveText(`APA sayfaları α = ${ad} ile yazılır.`);
    await expect(not).toBeVisible();
    await expect(indirDugmesi).toHaveAccessibleDescription(`APA sayfaları α = ${ad} ile yazılır.`);
  }

  // 0,05'in dosyası indirildi, 0,001'inki indirilmedi: soru seçili α'yı söyler.
  const yeni = page.getByRole('button', { name: 'Yeni dosyayla başla' });
  await yeni.click();
  const onay = page.getByTestId('yeni-dosya-onayi');
  await expect(onay).toContainText("α = 0,001 ile yazılan Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi?");

  // Soru açıkken dosya indirilince soru kapanır.
  const ikinciIndirme = page.waitForEvent('download');
  await indirDugmesi.click();
  await ikinciIndirme;
  await expect(onay).toHaveCount(0);
  // İndirilmemiş 0,01'de soru yeniden açılır.
  await alfa('0,01').click();
  await yeni.click();
  await expect(onay).toContainText('α = 0,01 ile yazılan');

  // İndirilmiş α'ya dönünce açık soru ve not kalkar; yeni dosyaya sorulmadan geçilir.
  await alfa('0,05').click();
  await expect(onay).toHaveCount(0);
  await expect(not).toHaveCount(0);
  await yeni.click();
  await expect(page).toHaveURL(/#adim-1$/);
});

test('α dosya adı: 0,05\'te eksiz, 0,01 ve 0,001\'de noktalı ek; 0,05\'e dönünce ek kalkar; ekli adla inen dosya ayar kaynağı olur ve α\'sı gelir', async ({ page }, info) => {
  // Spec §6.1 "Dosya adı". Yerel saatle 11 Aralık 2026 öğlen: dosya adı tarihi yerel gündür.
  await page.clock.setFixedTime(new Date(2026, 11, 11, 12, 0, 0));
  const ORNEK = testdata('ornek-kucuk.xlsx');
  await gruplaraGec(page, ORNEK, false);
  await olustur(page);
  const raporuAc = () => page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  await raporuAc();
  const alfa = (ad: string) =>
    page.getByRole('group', { name: 'Anlamlılık düzeyi (α)' }).getByRole('button', { name: ad, exact: true });
  const indir = async () => {
    const indirme = page.waitForEvent('download');
    await page.getByRole('button', { name: "Excel'i indir" }).click();
    return indirme;
  };
  const GOVDE = 'equiset-sonuc-ornek-kucuk-2026-12-11';

  expect((await indir()).suggestedFilename()).toBe(`${GOVDE}.xlsx`);
  await alfa('0,01').click();
  const d01 = await indir();
  expect(d01.suggestedFilename()).toBe(`${GOVDE}-alfa-0.01.xlsx`);
  await alfa('0,001').click();
  expect((await indir()).suggestedFilename()).toBe(`${GOVDE}-alfa-0.001.xlsx`);
  // 0,01'den 0,05'e dönünce ek yok.
  await alfa('0,01').click();
  await alfa('0,05').click();
  expect((await indir()).suggestedFilename()).toBe(`${GOVDE}.xlsx`);

  // Ekli adla inen dosya, adıyla birlikte önceki çalışmanın ayarları olarak yüklenir.
  const ad01 = d01.suggestedFilename();
  const yol = info.outputPath(ad01);
  await d01.saveAs(yol);
  await page.getByRole('button', { name: 'Yeni dosyayla başla' }).click();
  await expect(page).toHaveURL(/#adim-1$/);
  await page.getByTestId('sablon-girdi').setInputFiles(yol);
  await expect(page.getByTestId('sablon-durumu')).toContainText(`✓ Önceki çalışmanın ayarları kullanılacak (${ad01})`);
  await page.getByTestId('dosya-girdi').setInputFiles(ORNEK);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await olustur(page);
  await raporuAc();
  await expect(alfa('0,01')).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('#apa-tablosu thead')).toContainText('Karar (α = ,01)');
  expect((await indir()).suggestedFilename()).toBe(`${GOVDE}-alfa-0.01.xlsx`);
});

test('tekrar uyarısı: aynı dosyayla ikinci atama; "Yeni dosyayla başla" indirilmemişse onay ister', async ({ page }) => {
  await gruplaraGec(page, TABAKALI, false);
  await olustur(page);
  await expect(page.getByTestId('tekrar-uyarisi')).toHaveCount(0);

  await page.getByRole('button', { name: 'Ayarlara dön' }).click();
  await expect(page).toHaveURL(/#adim-3$/);
  await olustur(page);
  const uyari = page.getByTestId('tekrar-uyarisi');
  await expect(uyari).toHaveText(TEKRAR_UYARISI);
  await expect(uyari).toHaveClass(/bg-warning-bg/);

  // Sonuç'tan tarayıcı geri → Gruplar (Oluşturuluyor geçmişte yer değiştirdi).
  await page.goBack();
  await expect(page).toHaveURL(/#adim-3$/);
  await page.goForward();
  await expect(page).toHaveURL(/#adim-5$/);

  await page.getByRole('button', { name: 'Yeni dosyayla başla' }).click();
  const onay = page.getByTestId('yeni-dosya-onayi');
  await expect(onay).toContainText("Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi?");
  await onay.getByRole('button', { name: 'Vazgeç' }).click();
  await expect(onay).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Yeni dosyayla başla' })).toBeFocused();
  await expect(page).toHaveURL(/#adim-5$/);

  await page.getByRole('button', { name: 'Yeni dosyayla başla' }).click();
  await page.getByTestId('yeni-dosya-onayi').getByRole('button', { name: 'Yeni dosyaya geç' }).click();
  await expect(page).toHaveURL(/#adim-1$/);
  await expect(page.getByTestId('birakma-alani')).toBeVisible();
  await expect(page.getByTestId('devam')).toBeDisabled();
  // Sonuç yokken ayrılma uyarısı yok.
  expect(await ayrilmaEngelli(page)).toBe(false);
});

test('Oluşturuluyor: İptal ve tarayıcı geri Gruplar\'a döner, iş durur; sonraki atama tamamlanır', async ({ page }) => {
  test.setTimeout(480_000);
  const yol = process.env.EQUISET_IPTAL_YOL;
  const tohum = process.env.EQUISET_IPTAL_TOHUM;
  expect(yol && tohum, 'globalSetup iptal girdisini üretmeli').toBeTruthy();
  await gruplaraGec(page, yol!, false, 120_000);
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await page.getByRole('group', { name: 'Denge hassasiyeti' }).getByRole('button', { name: '0,001', exact: true }).click();
  await page.getByRole('textbox', { name: 'Başlangıç sayısı' }).fill(tohum!);

  // 1) Kurulum aşamasında İptal düğmesi.
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-4$/);
  await expect(page.getByTestId('asama')).toHaveText('Dosya hazırlanıyor…');
  await page.getByRole('button', { name: 'İptal' }).click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('ust-hatalar')).toContainText(IPTAL_BILDIRIMI);
  await expect(page.getByTestId('ust-hatalar').locator('code')).toHaveCount(0);

  // 2) Çekim aşamasında tarayıcı geri = İptal.
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 60_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-4$/);
  await expect(page.getByTestId('ust-hatalar')).toHaveCount(0);
  await expect(page.getByTestId('asama')).toHaveText('Dengeli gruplar oluşturuluyor…', { timeout: 120_000 });
  await page.locator('summary', { hasText: 'Ayrıntılar' }).click();
  await expect(page.getByTestId('ayrintilar')).toHaveText(/^[1-9][\d.]* deneme yapıldı · en iyi değer (—|\d[\d.]*,\d{2})$/, {
    timeout: 60_000,
  });
  await page.goBack();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('ust-hatalar')).toContainText(IPTAL_BILDIRIMI);
  // Adresle ileri gidilemez: Oluşturuluyor yalnız iş sürerken açıktır.
  await page.goForward();
  await expect(page).toHaveURL(/#adim-3$/);

  // 3) İş durdu: 0,05 hassasiyetle yeni atama tamamlanır.
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await page.getByRole('group', { name: 'Denge hassasiyeti' }).getByRole('button', { name: '0,05', exact: true }).click();
  await olustur(page);
});

/** 10 seçenekli "Bölüm" (her biri 20 kişi), sentetik. */
function onSecenekliDosya() {
  const satirlar: Hucre[][] = [['Kimlik', 'Bölüm', 'Yaş']];
  for (let i = 0; i < 200; i++) satirlar.push([`K${String(i + 1).padStart(3, '0')}`, `B${(i % 10) + 1}`, 20 + ((i * 7) % 30)]);
  return xlsxDosyasi('on-secenek.xlsx', satirlar);
}

test('Love grafiği: 8\'den fazla seçenekli bilgi klavyeyle katlanır ve açılır (aria-expanded, aria-controls)', async ({ page }) => {
  await gruplaraGec(page, onSecenekliDosya(), false);
  await sabitTohum(page);
  await olustur(page);
  await grafigiAc(page);
  const dugme = page.getByRole('button', { name: /^Bölüm · 10 seçenek$/ });
  await expect(dugme).toBeVisible();
  const hedef = page.locator(`[id="${await dugme.getAttribute('aria-controls')}"]`);
  await expect(hedef).toHaveCount(1);
  // Sabit başlangıç sayısıyla (Görev 29): B1 ▲ (fark 0,134), B3 ▲'sız (fark 0,067). ▲ satırı olan
  // bilgi açık başlar; katlanınca başlık satırı en büyük farkı (B1) taşır.
  const satiri = (ad: string) => page.getByTestId('love-satiri').filter({ hasText: `${ad}:` });
  const isaretli = satiri('Bölüm, B1');
  const isaretsiz = satiri('Bölüm, B3');
  const katli = satiri('Bölüm');
  await expect(dugme).toHaveAttribute('aria-expanded', 'true');

  for (const [tus, beklenen] of [['Enter', false], [' ', true], ['Enter', false]] as const) {
    await dugme.focus();
    await page.keyboard.press(tus === ' ' ? 'Space' : tus);
    await expect(dugme).toHaveAttribute('aria-expanded', String(beklenen));
    await expect(dugme).toBeFocused();
    if (beklenen) {
      await expect(hedef).toBeVisible();
      await expect(katli).toHaveCount(0);
      // ▲ olan satır.
      await expect(isaretli.getByTestId('love-okunan')).toHaveText(
        'Bölüm, B1: küçük fark; fark 0,134; Kontrol grubunda daha fazla (Deney %8,0, Kontrol %12,0).',
      );
      await expect(isaretli.getByTestId('love-fark')).toHaveText('▲ 0,134');
      await expect(isaretli.getByTestId('love-isaret')).toHaveText('▲');
      // ▲ olmayan satır.
      await expect(isaretsiz.getByTestId('love-okunan')).toHaveText(
        'Bölüm, B3: fark 0,067; Deney grubunda daha fazla (Deney %11,0, Kontrol %9,0).',
      );
      await expect(isaretsiz.getByTestId('love-fark')).toHaveText('0,067');
      await expect(isaretsiz.getByTestId('love-isaret')).toHaveText('');
    } else {
      await expect(hedef).toBeHidden();
      await expect(katli.getByTestId('love-okunan')).toHaveText('Bölüm: küçük fark; fark 0,134; Kontrol grubunda daha fazla.');
      await expect(katli.getByTestId('love-fark')).toHaveText('▲ 0,134');
    }
  }
});

test('Love grafiği: eksen etiketleri 390 ve 1280 px genişlikte çakışmaz, merkezler en az 40 px arayla', async ({ page }) => {
  await gruplaraGec(page, onSecenekliDosya(), false);
  await sabitTohum(page);
  await olustur(page);
  await grafigiAc(page);
  const etiketler = page.getByTestId('love-etiketi');
  await expect(etiketler.first()).toBeVisible();
  const olc = () =>
    page.getByTestId('love-ekseni').evaluate((eksen) => {
      const k = [...eksen.querySelectorAll('[data-testid="love-etiketi"]')].map((e) => e.getBoundingClientRect());
      let bosluk = Infinity;
      let merkez = Infinity;
      for (let i = 1; i < k.length; i++) {
        bosluk = Math.min(bosluk, k[i].left - k[i - 1].right);
        merkez = Math.min(merkez, (k[i].left + k[i].right) / 2 - (k[i - 1].left + k[i - 1].right) / 2);
      }
      return { eksen: eksen.getBoundingClientRect().width, sayi: k.length, bosluk, merkez };
    });
  const sonuc: Record<number, Awaited<ReturnType<typeof olc>>> = {};
  for (const genislik of [390, 1280]) {
    await page.setViewportSize({ width: genislik, height: 900 });
    // Yeniden ölçüm sonrası bekle: komşu kutular ayrık ve merkezler en az 40 px arayla.
    await expect
      .poll(async () => {
        const o = await olc();
        sonuc[genislik] = o;
        return o.sayi >= 3 && o.bosluk >= 0 && o.merkez >= 39.5;
      })
      .toBe(true);
  }
  expect(sonuc[390].eksen).toBeLessThan(sonuc[1280].eksen);
  expect(sonuc[390].sayi).toBeLessThanOrEqual(sonuc[1280].sayi);
  // Aynalı eksen (Görev 27): etiketler işaretsiz ve sıfırın iki yanında simetrik (aynı metinler).
  const metinler = await etiketler.allTextContents();
  for (const m of metinler) expect(m).not.toMatch(/[−-]/);
  expect(metinler).toEqual([...metinler].reverse());
});

/**
 * 20 kişi, "Sigara" 5 Evet / 15 Hayır ve beş sayı sütunu (sentetik). İki grup 10'ar kişi
 * olduğunda tek sayıdaki "Evet" iki gruba eşit bölünemez: en dengeli bölünme 3 / 2'dir
 * (%30 / %20), bu da başlangıç sayısından ve hassasiyetten bağımsız olarak Sigara'da
 * |SMD| ≥ 0,1 verir. Sayı sütunları kabul eşiğini genişletir (tek bilgiyle eşik, 3 / 2
 * bölünmenin bile altında kalır ve atama hiç kabul edilmez). 0,05 hassasiyet aramayı kısa
 * tutar. Başlangıç sayısı sabittir: hangi grubun fazla aldığı her çalışmada aynıdır.
 */
function kucukFarkDosyasi(ad = 'kucuk-fark.xlsx') {
  const satirlar: Hucre[][] = [['Kimlik', 'Sigara', 'S1', 'S2', 'S3', 'S4', 'S5']];
  for (let i = 0; i < 20; i++)
    satirlar.push([
      `K${String(i + 1).padStart(2, '0')}`,
      i % 4 === 0 ? 'Evet' : 'Hayır',
      ...[0, 1, 2, 3, 4].map((j) => ((i + 1) * (7 + 4 * j) + 3 * j) % 23),
    ]);
  return xlsxDosyasi(ad, satirlar);
}

const KUCUK_FARK_TOHUMU = '20261211';

/** Gruplar'da 0,05 hassasiyet ve sabit başlangıç sayısı. */
async function normalVeSabitTohum(page: Page) {
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await page.getByRole('group', { name: 'Denge hassasiyeti' }).getByRole('button', { name: '0,05', exact: true }).click();
  await page.getByRole('textbox', { name: 'Başlangıç sayısı' }).fill(KUCUK_FARK_TOHUMU);
}

test('küçük fark: açıklama cümlesi ve öneri Sonuç ekranında görünür (katlı raporun dışında)', async ({ page }) => {
  await gruplaraGec(page, kucukFarkDosyasi(), false);
  await normalVeSabitTohum(page);
  await olustur(page);

  await expect(page.getByRole('heading', { level: 1 })).toHaveText(/küçük fark var$/);
  const sigara = page.locator('[data-testid="durum-satiri"][data-baslik="Sigara"]');
  await expect(sigara).toContainText('▲ Küçük fark');
  const cumle = sigara.locator('p').first();
  await expect(cumle).toBeVisible();
  // Sabit başlangıç sayısıyla Deney 2 Evet / 8 Hayır, Kontrol 3 Evet / 7 Hayır alır.
  await expect(cumle).toHaveText(
    '“Hayır” seçeneği Deney grubunda biraz daha fazla (%80 / %70). Bu küçük fark çoğu çalışma için sorun değildir. Bu bilgi sizin için çok önemliyse, sonraki çalışmada “Her seçeneği gruplara orantılı dağıt” seçeneğini kullanın.',
  );
});

const UZUN_DENEY = 'İleri Düzey Müdahale Grubu';
const UZUN_KONTROL = 'Bekleme Listesi ığüşöç';

/** Grafiğin ölçüleri: sıfır çizgisi, satır işaretleri (SMD ile), şerit, gövde, yön yazıları. */
const grafikOlc = (page: Page) =>
  page.getByTestId('love-grafigi').evaluate((g) => {
    const kutu = (e: Element | null) => {
      const b = e!.getBoundingClientRect();
      return { sol: b.left, sag: b.right, ust: b.top, alt: b.bottom, orta: (b.left + b.right) / 2 };
    };
    const satirlar = [...g.querySelectorAll('[data-testid="love-satiri"]')].filter(
      (s) => (s as HTMLElement).offsetParent !== null,
    );
    return {
      sifir: kutu(g.querySelector('[data-testid="love-sifir"]')),
      serit: kutu(g.querySelector('[data-testid="love-serit"]')),
      seritSayisi: g.querySelectorAll('[data-testid="love-serit"]').length,
      svgSayisi: g.querySelectorAll('svg, rect').length,
      ilkSatir: kutu(satirlar[0]),
      sonSatir: kutu(satirlar[satirlar.length - 1]),
      isaretler: [...g.querySelectorAll('[data-testid="love-isaret"]')]
        .filter((e) => (e as HTMLElement).getClientRects().length > 0)
        .map((e) => ({ smd: Number(e.getAttribute('data-smd')), x: kutu(e).orta })),
      yonSol: kutu(g.querySelector('[data-testid="love-yon-sol"]')),
      yonSag: kutu(g.querySelector('[data-testid="love-yon-sag"]')),
      metin: (g as HTMLElement).innerText,
    };
  });

test('denge grafiği: başlık cümlesi, aynalı çizim, işaretsiz eksen, yön yazıları, sütunlar ve tek şerit', async ({ page }) => {
  await gruplaraGec(page, kucukFarkDosyasi(), false);
  await page.getByRole('textbox', { name: 'Birinci grubun adı' }).fill(UZUN_DENEY);
  await page.getByRole('textbox', { name: 'İkinci grubun adı' }).fill(UZUN_KONTROL);
  await normalVeSabitTohum(page);
  await olustur(page);
  const h1 = await page.getByRole('heading', { level: 1 }).textContent();
  await grafigiAc(page);

  // Başlık cümlesi kartla aynı bilgiyi söyler ve grafiğin erişilebilir açıklamasıdır.
  const baslik = page.getByTestId('grafik-basligi');
  await expect(baslik).toBeVisible();
  // Sabit başlangıç sayısıyla Sigara ve üç sayı sütunu farklı: kartta 4, başlıkta 4 bilgi.
  expect(h1).toBe('▲ 4 bilgide küçük fark var');
  await expect(baslik).toHaveText('4 bilgide gruplar arasında küçük fark var; ayrıntı aşağıda.');
  const grafik = page.getByTestId('love-grafigi');
  await expect(grafik).toHaveAttribute('aria-describedby', (await baslik.getAttribute('id'))!);
  await expect(page.getByTestId('grafik-yonergesi')).toHaveText(
    'Nokta ortadaki çizgiye ne kadar yakınsa iki grup o bilgide o kadar benzer. Gölgeli alan: ihmal edilebilir fark.',
  );
  await expect(page.getByTestId('love-serit-etiketi')).toHaveText('ihmal edilebilir fark (±0,1)');
  await expect(page.getByTestId('love-eksen-adi')).toHaveText('Standartlaştırılmış ortalama farkı');

  // Yön yazıları kullanıcının etiketleriyle, oksuz: solda deney, sağda kontrol (aynalı, Görev 27).
  await expect(page.getByTestId('love-yon-sol')).toHaveText(`${UZUN_DENEY} grubunda daha fazla`);
  await expect(page.getByTestId('love-yon-sag')).toHaveText(`${UZUN_KONTROL} grubunda daha fazla`);
  // Sütun başlıkları: Fark, deney, kontrol (oksuz).
  await expect(page.getByTestId('love-sutun-basligi')).toHaveText(['Fark', UZUN_DENEY, UZUN_KONTROL]);

  // Eksen etiketleri işaretsiz.
  const etiketler = await page.getByTestId('love-etiketi').allTextContents();
  expect(etiketler.length).toBeGreaterThanOrEqual(3);
  for (const e of etiketler) expect(e).not.toMatch(/[−-]/);
  expect(etiketler).toContain('0');

  const o = await grafikOlc(page);
  expect(o.metin).not.toMatch(/[←→]/);
  // Sıfır çizgisi grafik sütununun ortasında (yön yazıları sütunu ikiye böler).
  expect(Math.abs(o.sifir.orta - (o.yonSol.sol + o.yonSag.sag) / 2)).toBeLessThan(1);
  expect(o.yonSol.orta).toBeLessThan(o.sifir.orta);
  expect(o.yonSag.orta).toBeGreaterThan(o.sifir.orta);
  // Tek şerit bütün satırları keser; satır başına gri çubuk (svg/rect) yok.
  expect(o.seritSayisi).toBe(1);
  expect(o.svgSayisi).toBe(0);
  expect(o.serit.ust).toBeLessThanOrEqual(o.ilkSatir.ust + 0.5);
  expect(o.serit.alt).toBeGreaterThanOrEqual(o.sonSatir.alt - 0.5);
  expect(o.serit.sol).toBeLessThan(o.sifir.orta);
  expect(o.serit.sag).toBeGreaterThan(o.sifir.orta);

  // Aynalı çizim: pozitif SMD (deney − kontrol) sıfırın solunda, negatif sağında.
  const pozitif = o.isaretler.filter((i) => i.smd > 0);
  const negatif = o.isaretler.filter((i) => i.smd < 0);
  expect(pozitif.length, JSON.stringify(o.isaretler)).toBeGreaterThan(0);
  expect(negatif.length, JSON.stringify(o.isaretler)).toBeGreaterThan(0);
  for (const i of pozitif) expect(i.x, `SMD ${i.smd}`).toBeLessThan(o.sifir.orta - 1);
  for (const i of negatif) expect(i.x, `SMD ${i.smd}`).toBeGreaterThan(o.sifir.orta + 1);

  // Sigara satırı: ▲ uyarı renginde; Fark metni çekirdeğin değerinin mutlak değeri (Görev 27);
  // APA tablosundaki işaretli SMD değişmez. Ekran okuyucu metni işaretsiz Fark ve yönü sözle verir.
  const sigara = page.getByTestId('love-satiri').filter({ hasText: 'Sigara · Hayır' });
  const fark = sigara.getByTestId('love-fark');
  await expect(fark).toHaveText(/^▲ \d,\d{3}$/);
  await expect(fark).toHaveClass(/text-warning/);
  await expect(sigara.getByTestId('love-isaret')).toHaveText('▲');
  const farkMetni = (await fark.textContent())!.replace('▲ ', '');
  const apaSatiri = page.getByTestId('apa-tablo').locator('tbody tr', { hasText: 'Hayır' });
  const apaFark = apaSatiri.locator('td').filter({ hasText: new RegExp(`^−?${farkMetni}$`) });
  await expect(apaFark).toHaveCount(1);
  const isaretliFark = (await apaFark.textContent())!;
  const smd = Number(await sigara.getByTestId('love-isaret').getAttribute('data-smd'));
  expect(isaretliFark.startsWith('−'), `APA ${isaretliFark}, SMD ${smd}`).toBe(smd < 0);
  await expect(sigara.getByTestId('love-okunan')).toHaveText(
    new RegExp(
      `^Sigara · Hayır: küçük fark; fark ${farkMetni}; ${smd > 0 ? UZUN_DENEY : UZUN_KONTROL} grubunda daha fazla \\(${UZUN_DENEY} %\\d+,\\d, ${UZUN_KONTROL} %\\d+,\\d\\)\\.$`,
    ),
  );

  // Tabloya bağlantı adresi değiştirmez, tabloyu gösterir.
  await page.getByRole('link', { name: 'Aynı bilgiler aşağıdaki tabloda' }).click();
  await expect(page).toHaveURL(/#adim-5$/);
  await expect(page.locator('#apa-tablosu')).toBeInViewport();
  await expect(page.locator('#apa-tablosu-baslik')).toBeFocused();

  // 390 px: yatay kaydırma yok, deney/kontrol sütunları gizli, Fark görünür.
  await page.setViewportSize({ width: 390, height: 900 });
  await expect(page.getByTestId('love-sutun-basligi').nth(1)).toBeHidden();
  await expect(page.getByTestId('love-sutun-basligi').first()).toBeVisible();
  // Linux CI'daki geniş yedek yazı tiplerini emüle et; taşan öğeler hata iletisinde listelenir.
  await genisYaziTipi(page);
  await expect
    .poll(async () => {
      const t = await tasmaOlc(page);
      return t.sayfa <= t.pencere ? 'taşma yok' : `sayfa ${t.sayfa} > ${t.pencere}; taşanlar:\n${t.tasanlar.join('\n')}`;
    })
    .toBe('taşma yok');
  // Fark değeri kendi sütununa sığar (sütun taşarsa sayfa genişliği hemen etkilenmese de komşuya biner).
  const farkTasmasi = await page.getByTestId('love-fark').evaluateAll((l) =>
    l.map((e) => ({ metin: e.textContent, icerik: e.scrollWidth, sutun: e.clientWidth })).filter((x) => x.icerik > x.sutun),
  );
  expect(farkTasmasi, 'Fark sütunu içeriğe sığmalı').toEqual([]);
  const dar = await grafikOlc(page);
  const darPozitif = dar.isaretler.filter((x) => x.smd > 0);
  const darNegatif = dar.isaretler.filter((x) => x.smd < 0);
  expect(darPozitif.length, JSON.stringify(dar.isaretler)).toBeGreaterThan(0);
  expect(darNegatif.length, JSON.stringify(dar.isaretler)).toBeGreaterThan(0);
  for (const i of darPozitif) expect(i.x, `SMD ${i.smd}`).toBeLessThan(dar.sifir.orta - 1);
  for (const i of darNegatif) expect(i.x, `SMD ${i.smd}`).toBeGreaterThan(dar.sifir.orta + 1);
});

const ORNEK_DOSYA = testdata('equiset-ornek.xlsx');

/** Örnek dosya, kılavuzdaki akışla: Cinsiyet orantılı dağıtılır, 0,01 hassasiyet, başlangıç sayısı 20261216. */
async function ornekSonucu(page: Page) {
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles(ORNEK_DOSYA);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await satir(page, 'Cinsiyet').getByRole('checkbox', { name: 'Her seçeneği gruplara orantılı dağıt' }).check();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await page.getByRole('group', { name: 'Denge hassasiyeti' }).getByRole('button', { name: '0,01', exact: true }).click();
  await page.getByRole('textbox', { name: 'Başlangıç sayısı' }).fill('20261216');
  await olustur(page);
}

/** Bir satırın yönü: değeri büyük olan grubun yanı ya da noktanın sıfıra göre yeri. */
type Yon = 'sol' | 'sıfır' | 'sağ';

/** Çekirdeğin değer metni ("%22,2", "34,56", "1.234,5") sayıya; "—" → NaN. */
const degerSayisi = (m: string) => Number(m.replace('%', '').replace(/\./g, '').replace(',', '.'));

test('denge grafiği: nokta değeri büyük grubun yanında; Fark sütunu işaretsiz ve noktanın merkeze uzaklığıyla tutarlı (Görev 27)', async ({ page }) => {
  await ornekSonucu(page);
  await grafigiAc(page);
  await expect(page.getByTestId('love-satiri').first()).toBeVisible();
  // Aynalı eksen: deney solda, kontrol sağda (kullanıcının etiketleriyle).
  await expect.soft(page.getByTestId('love-yon-sol')).toHaveText('Deney grubunda daha fazla');
  await expect.soft(page.getByTestId('love-yon-sag')).toHaveText('Kontrol grubunda daha fazla');
  // Ekran okuyucu metni (proje sahibi kararı): işaretsiz Fark ve yön sözle; üç durum.
  const okunan = page.getByTestId('love-okunan');
  await expect.soft(okunan.filter({ hasText: /^İl, Bursa:/ })).toHaveText(
    'İl, Bursa: küçük fark; fark 0,210; Deney grubunda daha fazla (Deney %18,5, Kontrol %11,1).',
  );
  await expect.soft(okunan.filter({ hasText: /^İl, İstanbul:/ })).toHaveText(
    'İl, İstanbul: küçük fark; fark 0,170; Kontrol grubunda daha fazla (Deney %22,2, Kontrol %29,6).',
  );
  await expect.soft(okunan.filter({ hasText: /^Öğrenim, Lisans:/ })).toHaveText(
    'Öğrenim, Lisans: fark 0,000; iki grupta aynı (Deney %25,9, Kontrol %25,9).',
  );
  await expect.soft(okunan.filter({ hasText: /^İl, Ankara:/ })).toHaveText(
    'İl, Ankara: fark 0,092; Deney grubunda daha fazla (Deney %22,2, Kontrol %18,5).',
  );
  for (const genislik of [940, 390]) {
    await page.setViewportSize({ width: genislik, height: 900 });
    const olcum = await page.getByTestId('love-grafigi').evaluate((g) => {
      const orta = (e: Element) => {
        const b = e.getBoundingClientRect();
        return (b.left + b.right) / 2;
      };
      const sifir = orta(g.querySelector('[data-testid="love-sifir"]')!);
      return {
        etiketler: [...g.querySelectorAll('[data-testid="love-etiketi"]')].map((e) => ({
          metin: e.textContent ?? '',
          x: orta(e) - sifir,
        })),
        satirlar: [...g.querySelectorAll('[data-testid="love-satiri"]')].map((s) => {
          const isaret = s.querySelector('[data-testid="love-isaret"]');
          return {
            okunan: s.querySelector('[data-testid="love-okunan"]')?.textContent ?? '',
            fark: s.querySelector('[data-testid="love-fark"]')?.textContent ?? '',
            deney: s.querySelector('[data-testid="love-deney"]')?.textContent ?? '',
            kontrol: s.querySelector('[data-testid="love-kontrol"]')?.textContent ?? '',
            x: isaret ? orta(isaret) - sifir : null,
          };
        }),
      };
    });
    // Piksel/birim ölçeği eksen etiketlerinden: etiket metni sıfırdan uzaklıktır (işaretsiz).
    const enUzak = olcum.etiketler.reduce((a, b) => (Math.abs(b.x) > Math.abs(a.x) ? b : a));
    const olcek = Math.abs(enUzak.x) / Math.abs(Number(enUzak.metin.replace('−', '-').replace(',', '.')));
    expect(olcek, JSON.stringify(olcum.etiketler)).toBeGreaterThan(0);
    // Örnekte bütün satırlar açık ve deney/kontrol değerleri var; iki yönde de satır var.
    expect(olcum.satirlar.length).toBeGreaterThanOrEqual(10);
    const beklenen: string[] = [];
    const gercek: string[] = [];
    for (const s of olcum.satirlar) {
      const d = degerSayisi(s.deney);
      const k = degerSayisi(s.kontrol);
      expect(Number.isFinite(d) && Number.isFinite(k), `${s.okunan}: ${s.deney} / ${s.kontrol}`).toBe(true);
      expect(s.x, s.okunan).not.toBeNull();
      const x = s.x!;
      const metin = s.fark.replace('▲ ', '');
      // Büyük grubun yanı: deney solda, kontrol sağda. Değerler eşit yazılmışsa nokta sıfırda.
      const buyuk: Yon = d > k ? 'sol' : d < k ? 'sağ' : 'sıfır';
      const nokta: Yon = Math.abs(x) < 0.5 ? 'sıfır' : x < 0 ? 'sol' : 'sağ';
      // Fark işaretsiz; noktanın merkeze uzaklığı |Fark| × ölçek (metin 3 ondalık: ±0,0005 ve 1 px pay).
      const farkSayisi = Math.abs(Number(metin.replace('−', '-').replace(',', '.')));
      const uzaklikTutarli = Math.abs(Math.abs(x) - farkSayisi * olcek) <= 0.0005 * olcek + 1;
      beklenen.push(`${s.okunan} → ${buyuk}; Fark işaretsiz; uzaklık tutarlı`);
      gercek.push(
        `${s.okunan} → ${nokta}; Fark ${/^\d,\d{3}$/.test(metin) ? 'işaretsiz' : `"${metin}"`}; uzaklık ${
          uzaklikTutarli ? 'tutarlı' : `${Math.abs(x).toFixed(1)} px ≠ ${(farkSayisi * olcek).toFixed(1)} px`
        }`,
      );
    }
    expect.soft(gercek, `${genislik} px`).toEqual(beklenen);
    expect(beklenen.some((b) => b.includes('→ sol;'))).toBe(true);
    expect(beklenen.some((b) => b.includes('→ sağ;'))).toBe(true);
  }
});

test('denge grafiği özeti: küçük farklı satırlar cümleyle, grafikle aynı sırada; grafik kapalı "Ayrıntılı grafik" bölümünde', async ({ page }) => {
  await ornekSonucu(page);
  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  const baslik = page.getByTestId('grafik-basligi');
  await expect(baslik).toHaveText('3 bilgide gruplar arasında küçük fark var; ayrıntı aşağıda.');
  const satirlar = page.getByTestId('ozet-satiri');
  // Cümle; satır başındaki ▲ ekran okuyucudan gizli bir işarettir.
  await expect(satirlar.getByTestId('ozet-cumlesi')).toHaveText([
    'İl · İstanbul: Kontrol grubunda daha fazla (Deney %22,2 · Kontrol %29,6)',
    'İl · İzmir: Kontrol grubunda daha fazla (Deney %22,2 · Kontrol %29,6)',
    'İl · Bursa: Deney grubunda daha fazla (Deney %18,5 · Kontrol %11,1)',
    'İl · Antalya: Deney grubunda daha fazla (Deney %14,8 · Kontrol %11,1)',
    'Öğrenim · Doktora: Deney grubunda daha fazla (Deney %25,9 · Kontrol %18,5)',
    'Öğrenim · Lise: Kontrol grubunda daha fazla (Deney %14,8 · Kontrol %22,2)',
    'Yaş: Deney grubunda daha fazla (Deney 44,08 · Kontrol 41,96)',
    '“Yaş” bilgisi boş olanlar: Kontrol grubunda daha fazla (Deney %3,7 · Kontrol %7,4)',
  ]);
  await expect(page.getByTestId('ozet-yakin')).toHaveText('Grafikteki diğer 5 satırda iki grup birbirine çok yakın.');
  await expect(page.getByTestId('ozet-kalan')).toHaveCount(0);
  // Liste gerçek bir <ul>; ekran okuyucu grafikten önce okur.
  await expect(page.getByRole('list').filter({ has: satirlar.first() })).toHaveCount(1);
  // `list-none` listesi WebKit/VoiceOver'da liste anlamını yitirmesin (Görev 24c).
  await expect(page.getByTestId('grafik-ozeti')).toHaveAttribute('role', 'list');
  await expect(page.getByTestId('ozet-orantili')).toHaveCount(0);

  // Grafik kapalı başlar; tablo bağlantısı bölümün dışında görünür.
  const bolum = page.getByTestId('ayrintili-grafik');
  await expect(bolum).not.toHaveAttribute('open');
  await expect(page.getByTestId('love-grafigi')).toBeHidden();
  await expect(page.getByTestId('grafik-yonergesi')).toBeHidden();
  await expect(page.getByRole('link', { name: 'Aynı bilgiler aşağıdaki tabloda' })).toBeVisible();

  // Klavyeyle açılır: yönerge, ▲ açıklaması ve grafik; grafiğin açıklaması başlık cümlesi.
  const ozetBasligi = page.locator('summary', { hasText: 'Ayrıntılı grafik' });
  await ozetBasligi.focus();
  await page.keyboard.press('Enter');
  await expect(bolum).toHaveAttribute('open');
  await expect(page.getByTestId('grafik-isaret-aciklamasi')).toHaveText('▲ küçük fark (|fark| ≥ 0,1)');
  await expect(page.getByTestId('grafik-yonergesi')).toBeVisible();
  const grafik = page.getByTestId('love-grafigi');
  await expect(grafik).toBeVisible();
  await expect(grafik).toHaveAttribute('aria-describedby', (await baslik.getAttribute('id'))!);

  // Sıra grafikteki ▲ satırlarının sırasıyla aynı (grafikte seçenek adı bilgi başlığının altında).
  const grafikteki = await grafik.getByTestId('love-satiri').evaluateAll((l) =>
    l
      .filter((s) => s.querySelector('[data-testid="love-fark"]')?.textContent?.startsWith('▲'))
      .map((s) => s.querySelector('[data-testid="love-okunan"]')!.textContent!.split(':')[0]),
  );
  expect(grafikteki).toEqual(['İl, İstanbul', 'İl, İzmir', 'İl, Bursa', 'İl, Antalya', 'Öğrenim, Doktora', 'Öğrenim, Lise', 'Yaş', 'Yaş · eksik']);
  // Orantılı dağıtılan bilgiler grafikte kalır.
  await expect(grafik).toContainText('Orantılı dağıtılan bilgiler');
});

test('denge grafiği özeti: küçük fark yoksa yalnız başlık cümlesi; grafik yine kapalı bölümde', async ({ page }) => {
  await gruplaraGec(page, TABAKALI, true);
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await page.getByRole('textbox', { name: 'Başlangıç sayısı' }).fill('20261211');
  await olustur(page);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('● Gruplar dengeli');
  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  await expect(page.getByTestId('grafik-basligi')).toHaveText('Bütün bilgilerde iki grup birbirine çok yakın.');
  await expect(page.getByTestId('grafik-ozeti')).toHaveCount(0);
  await expect(page.getByTestId('ozet-yakin')).toHaveCount(0);
  await expect(page.getByTestId('ozet-orantili')).toHaveCount(0);
  await expect(page.getByTestId('ayrintili-grafik')).toBeVisible();
  await expect(page.getByTestId('love-grafigi')).toBeHidden();
});

// Görev 24c: orantılı dağıtılan bilgilerin ▲ satırları özete girmez; grafikte kendi başlıkları
// altında kalır ve özetin sonunda tek gri satır yazılır. 20 kişi (sentetik), "Sigara" 5 Evet / 15
// Hayır ve bir sayı sütunu: tek sayıdaki "Evet" orantılı dağıtılsa da 3 / 2 bölünür; Sigara'da ▲
// kalır, Puan dengelenir.
const GRI_SATIR =
  'Orantılı dağıtılan bilgilerde, kişiler tam bölünemediği için kaçınılmaz küçük farklar kaldı; ayrıntılı grafikte görebilirsiniz.';

/** 20 kişi, Sigara orantılı dağıtılır (3 / 2 bölünür, ▲ kalır), Puan dengelenir; Sonuç'ta rapor açık. */
async function tabakaKucukFarkSonucu(page: Page) {
  await page.goto(htmlYolu);
  const satirlar: Hucre[][] = [['Kimlik', 'Sigara', 'Puan']];
  for (let i = 0; i < 20; i++) satirlar.push([`K${String(i + 1).padStart(2, '0')}`, i % 4 === 0 ? 'Evet' : 'Hayır', i + 1]);
  await page.getByTestId('dosya-girdi').setInputFiles(xlsxDosyasi('tabaka-kucuk-fark.xlsx', satirlar));
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await satir(page, 'Sigara').getByRole('checkbox', { name: 'Her seçeneği gruplara orantılı dağıt' }).check();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await page.getByRole('group', { name: 'Denge hassasiyeti' }).getByRole('button', { name: '0,01', exact: true }).click();
  await page.getByRole('textbox', { name: 'Başlangıç sayısı' }).fill(KUCUK_FARK_TOHUMU);
  await olustur(page);
  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
}

// Görev 24c düzeltmesi (proje sahibi, 20 Aralık 2026): liste boşken de gri satır gösterilir.
test('denge grafiği özeti: liste boş, başlık “Bütün bilgilerde…”; altında yalnızca gri satır', async ({ page }) => {
  await tabakaKucukFarkSonucu(page);
  const baslik = page.getByTestId('grafik-basligi');
  await expect(baslik).toHaveText('Bütün bilgilerde iki grup birbirine çok yakın.');
  await expect(page.getByTestId('grafik-ozeti')).toHaveCount(0);
  await expect(page.getByTestId('ozet-orantili')).toHaveText(GRI_SATIR);
  // Başlık ile "Ayrıntılı grafik" bölümü arasında yalnızca gri satırı taşıyan özet var.
  const arada = await baslik.evaluate((b) => {
    const ogeler: string[] = [];
    for (let e = b.nextElementSibling; e && e.getAttribute('data-testid') !== 'ayrintili-grafik'; e = e.nextElementSibling)
      ogeler.push((e as HTMLElement).innerText.trim());
    return ogeler;
  });
  expect(arada).toEqual([GRI_SATIR]);
});

test('denge grafiği özeti: orantılı dağıtılan bilgilerin ▲ satırları özete girmez; başlık “Bütün bilgilerde…” derken ▲ satırı yok, gri satır var', async ({ page }) => {
  await tabakaKucukFarkSonucu(page);
  await expect(page.getByTestId('grafik-basligi')).toHaveText('Bütün bilgilerde iki grup birbirine çok yakın.');
  await expect(page.getByTestId('ozet-satiri')).toHaveCount(0);
  await expect(page.getByTestId('grafik-ozeti')).toHaveCount(0);
  await expect(page.getByTestId('ozet-yakin')).toHaveCount(0);
  await expect(page.getByTestId('ozet-orantili')).toHaveText(GRI_SATIR);
  // Ayrıntılı grafikte Sigara ▲ ile "Orantılı dağıtılan bilgiler" başlığı altında kalır.
  await page.locator('summary', { hasText: 'Ayrıntılı grafik' }).click();
  const grafik = page.getByTestId('love-grafigi');
  await expect(grafik).toBeVisible();
  await expect(grafik).toContainText('Orantılı dağıtılan bilgiler');
  const isaretliler = await grafik.getByTestId('love-satiri').evaluateAll((l) =>
    l
      .filter((s) => s.querySelector('[data-testid="love-fark"]')?.textContent?.startsWith('▲'))
      .map((s) => s.querySelector('[data-testid="love-okunan"]')!.textContent!.split(':')[0]),
  );
  expect(isaretliler.length).toBeGreaterThan(0);
  expect(isaretliler.every((o) => o.startsWith('Sigara'))).toBe(true);
});

// v0.4.0 B2(b): ayrıntılı grafikte 20'den fazla seçenekli bilgi, küçük farkı olsa da kapalı başlar.
test('ayrıntılı grafikte 20\'den fazla seçenekli bilgi kapalı başlar ve açılabilir', async ({ page }) => {
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('el-denetimi.xlsx'));
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await satir(page, 'Yaş').getByRole('button', { name: 'türü değiştir: Yaş' }).click();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
  await sabitTohum(page);
  await olustur(page);
  await grafigiAc(page);

  const grafik = page.getByTestId('love-grafigi');
  // 34 değer ve boş hücrelerin seçeneği.
  const dugme = grafik.getByRole('button', { name: /Yaş · 35 seçenek/ });
  await expect(dugme).toHaveAttribute('aria-expanded', 'false');
  const satirlar = page.locator(`[id="${await dugme.getAttribute('aria-controls')}"]`);
  await expect(satirlar).toBeHidden();
  // Kapalı bilginin satırında en büyük fark kalır (bu sonuçta küçük farklı).
  const baslikSatiri = grafik.getByTestId('love-satiri').filter({ has: page.getByRole('button', { name: /Yaş · 35 seçenek/ }) });
  await expect(baslikSatiri.getByTestId('love-fark')).toHaveText(/^▲/);
  await dugme.click();
  await expect(dugme).toHaveAttribute('aria-expanded', 'true');
  await expect(satirlar).toBeVisible();
  await expect(satirlar.getByTestId('love-satiri')).toHaveCount(35);
});

test('α: aynı dosyanın başlık satırı değişince korunur; yeni dosyada (seçme, bırakma, "Yeni dosyayla başla") 0,05\'e döner', async ({ page }) => {
  const alfa01 = page.getByRole('group', { name: 'Anlamlılık düzeyi (α)' }).getByRole('button', { name: '0,01', exact: true });
  const kart = page.getByTestId('dosya-karti');
  const gec = () => page.getByTestId('yeni-dosya-onayi').getByRole('button', { name: 'Yeni dosyaya geç' }).click();
  /** Dosya'dan Gruplar'a geçip kaydedilen şablonun α'sı. */
  const gruplarAlfasi = async () => {
    await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-2$/);
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-3$/);
    await page.locator('summary', { hasText: 'Gelişmiş' }).click();
    const indirme = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Ayarları şablon olarak kaydet' }).click();
    return (JSON.parse(readFileSync(await (await indirme).path(), 'utf8')) as { alfa: string }).alfa;
  };
  const yollar: Record<string, { beklenen: string; degistir: () => Promise<void> }> = {
    'başlık satırı': {
      beklenen: '0.01',
      degistir: async () => {
        await kart.getByRole('button', { name: 'Başlık satırı değiştir' }).click();
        await kart.getByTestId('baslik-satiri').fill('2');
        await page.keyboard.press('Enter');
        await gec();
        await expect(kart).toContainText('Başlık satırı: 2');
      },
    },
    seçme: {
      beklenen: '0.05',
      degistir: async () => {
        await kart.getByRole('button', { name: 'Başka dosya' }).click();
        const secici = page.waitForEvent('filechooser');
        await gec();
        await (await secici).setFiles(kucukFarkDosyasi('ikinci.xlsx'));
        await expect(kart).toContainText('ikinci.xlsx');
      },
    },
    bırakma: {
      beklenen: '0.05',
      degistir: async () => {
        const b64 = kucukFarkDosyasi().buffer.toString('base64');
        const veri = await page.evaluateHandle((b) => {
          const dt = new DataTransfer();
          dt.items.add(new File([Uint8Array.from(atob(b), (c) => c.charCodeAt(0))], 'birakilan.xlsx'));
          return dt;
        }, b64);
        await kart.dispatchEvent('drop', { dataTransfer: veri });
        await gec();
        await expect(kart).toContainText('birakilan.xlsx');
      },
    },
    'Yeni dosyayla başla': {
      beklenen: '0.05',
      degistir: async () => {
        for (const n of [2, 3, 5]) {
          await page.goForward();
          await expect(page).toHaveURL(new RegExp(`#adim-${n}$`));
        }
        await page.getByRole('button', { name: 'Yeni dosyayla başla' }).click();
        await gec();
        await expect(page).toHaveURL(/#adim-1$/);
        await page.getByTestId('dosya-girdi').setInputFiles(kucukFarkDosyasi('ucuncu.xlsx'));
        await expect(kart).toContainText('ucuncu.xlsx');
      },
    },
  };
  for (const [ad, { beklenen, degistir }] of Object.entries(yollar)) {
    await test.step(ad, async () => {
      await page.goto('about:blank');
      await gruplaraGec(page, kucukFarkDosyasi(), false);
      await normalVeSabitTohum(page);
      await olustur(page);
      await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
      await alfa01.click();
      for (const n of [3, 2, 1]) {
        await page.goBack();
        await expect(page).toHaveURL(new RegExp(`#adim-${n}$`));
      }
      await degistir();
      expect(await gruplarAlfasi()).toBe(beklenen);
    });
  }
});

test('Dosya ekranında indirilmemiş sonuç varken başka dosyaya geçmek onay ister', async ({ page }) => {
  await gruplaraGec(page, kucukFarkDosyasi(), false);
  await normalVeSabitTohum(page);
  await olustur(page);
  // Sonuç'tan tarayıcı geriyle Dosya ekranına (Gruplar → Bilgiler → Dosya).
  for (const n of [3, 2, 1]) {
    await page.goBack();
    await expect(page).toHaveURL(new RegExp(`#adim-${n}$`));
  }
  const kart = page.getByTestId('dosya-karti');
  const baska = kart.getByRole('button', { name: 'Başka dosya' });
  const onay = page.getByTestId('yeni-dosya-onayi');

  // "Başka dosya": önce sorulur; Vazgeç sonucu korur ve odağı düğmeye döndürür.
  await baska.click();
  await expect(onay).toContainText("Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi?");
  await expect(onay.getByRole('button', { name: 'Vazgeç' })).toBeFocused();
  await onay.getByRole('button', { name: 'Vazgeç' }).click();
  await expect(onay).toHaveCount(0);
  await expect(baska).toBeFocused();
  await expect(kart).toContainText('kucuk-fark.xlsx');

  // Kartın üstüne bırakılan dosya da sorulur; Vazgeç'te okunmaz.
  const veri = await page.evaluateHandle(() => {
    const dt = new DataTransfer();
    dt.items.add(new File(['merhaba'], 'notlar.txt', { type: 'text/plain' }));
    return dt;
  });
  await kart.dispatchEvent('drop', { dataTransfer: veri });
  await expect(onay).toBeVisible();
  await onay.getByRole('button', { name: 'Vazgeç' }).click();
  await expect(onay).toHaveCount(0);
  await expect(page.getByTestId('dosya-hatasi')).toHaveCount(0);

  // Sonuç korundu: ileri gidilince aynı sonuç görünür.
  for (const n of [2, 3, 5]) {
    await page.goForward();
    await expect(page).toHaveURL(new RegExp(`#adim-${n}$`));
  }
  await expect(page.getByTestId('grup-sayilari')).toHaveText('Deney 10 kişi · Kontrol 10 kişi');
  for (const n of [3, 2, 1]) {
    await page.goBack();
    await expect(page).toHaveURL(new RegExp(`#adim-${n}$`));
  }

  // Onaylanınca dosya seçme penceresi açılır ve yeni dosya okunur; sonuç bırakılır.
  await baska.click();
  const secici = page.waitForEvent('filechooser');
  await onay.getByRole('button', { name: 'Yeni dosyaya geç' }).click();
  await (await secici).setFiles(kucukFarkDosyasi('ikinci.xlsx'));
  await expect(kart).toContainText('ikinci.xlsx');
  await expect(onay).toHaveCount(0);
  expect(await ayrilmaEngelli(page)).toBe(false);
});

// --- Görev 32: eksik veri yüzünden dışarıda kalanlar satırı ---

/**
 * 60 satır: Kimlik, Cinsiyet (boşsuz), Yaş (sayı; 24–26. kişiler boş), Burs (Evet/Hayır; ilk 24 kişi
 * boş). 24. kişide hem Yaş hem Burs boş: "gruplara alma" ile 24 + 3 − 1 = 26 kişi dışarıda, 34 kişi kalır.
 */
function eksikDokumDosyasi() {
  const satirlar: Hucre[][] = [['Kimlik', 'Cinsiyet', 'Yaş', 'Burs']];
  for (let i = 0; i < 60; i++)
    satirlar.push([
      `K${String(i + 1).padStart(3, '0')}`,
      i % 2 === 0 ? 'Kadın' : 'Erkek',
      i >= 23 && i <= 25 ? null : 20 + ((i * 7) % 23),
      i < 24 ? null : (i * 5) % 7 < 3 ? 'Evet' : 'Hayır',
    ]);
  return xlsxDosyasi('eksik-dokum.xlsx', satirlar);
}

const EKSIK_DOKUMU_17 =
  "Eksik bilgi yüzünden 26 kişi (listenin %43'ü) gruplara alınmadı: Burs 24, Yaş 3. Bir kişi birden fazla bilgide eksik olabilir.";

/** 0,05 hassasiyet ve sabit başlangıç sayısıyla "Bilgisi eksik kişiler: Gruplara alma" seçer; isteğe bağlı grup sayıları. */
async function gruplaraAlma(page: Page, n?: number) {
  await normalVeSabitTohum(page);
  await page.getByRole('group', { name: 'Bilgisi eksik kişiler' }).getByRole('button', { name: 'Gruplara alma' }).click();
  await expect(page.getByTestId('kisi-sayisi')).toHaveText(
    '34 kişi gruplara ayrılabilir. (Bilgisi eksik 26 kişi gruplara alınmayacak.)',
  );
  if (n !== undefined)
    for (const ad of ['Birinci grubun kişi sayısı', 'İkinci grubun kişi sayısı'])
      await page.getByRole('spinbutton', { name: ad }).fill(String(n));
}

test('eksik veri dökümü 17/17: "gruba alınmayan 26"nın hemen altında, sütunlar azalan sırada; rastgele cümlesi yok', async ({ page }) => {
  await gruplaraGec(page, eksikDokumDosyasi(), false);
  await gruplaraAlma(page);
  await olustur(page);
  await expect(page.getByTestId('grup-sayilari')).toHaveText('Deney 17 kişi · Kontrol 17 kişi · gruba alınmayan 26');
  // Ayrıntılı rapor kapalıyken görünür ve "gruba alınmayan" satırının hemen ardından gelir.
  const dokum = page.locator('[data-testid="grup-sayilari"] + [data-testid="eksik-dokumu"]');
  await expect(dokum).toBeVisible();
  await expect(dokum).toHaveText(EKSIK_DOKUMU_17);
});

test('eksik veri dökümü 12/12: iki neden birlikte, rastgele cümlesi aynı satırın sonunda', async ({ page }) => {
  await gruplaraGec(page, eksikDokumDosyasi(), false);
  await gruplaraAlma(page, 12);
  await olustur(page);
  await expect(page.getByTestId('grup-sayilari')).toHaveText('Deney 12 kişi · Kontrol 12 kişi · gruba alınmayan 36');
  await expect(page.getByTestId('eksik-dokumu')).toHaveText(
    `${EKSIK_DOKUMU_17} Öteki 10 kişi, grupların toplamı gruplara alınabilecek kişi sayısından az olduğu için rastgele seçimle dışarıda kaldı.`,
  );
});

test('eksik veri dökümü yok: başka eksik veri yönteminde (yalnızca rastgele dışarıda kalanlar)', async ({ page }) => {
  // Varsayılan yöntem: boş hücreli dosyada da herkes gruplara alınabilir; satır yok.
  await gruplaraGec(page, eksikDokumDosyasi(), false);
  await normalVeSabitTohum(page);
  await page.getByRole('spinbutton', { name: 'Birinci grubun kişi sayısı' }).fill('25');
  await page.getByRole('spinbutton', { name: 'İkinci grubun kişi sayısı' }).fill('25');
  await olustur(page);
  await expect(page.getByTestId('grup-sayilari')).toHaveText('Deney 25 kişi · Kontrol 25 kişi · gruba alınmayan 10');
  await expect(page.getByTestId('eksik-dokumu')).toHaveCount(0);
});

/**
 * "Fark tanımsız" (Görev 29), sentetik: 30 kişi, gruplar 12 / 12 (m < N; 6 kişi "Atanmadı").
 * Renk: Yeşil / Mavi dönüşümlü, yalnız K30 "Kırmızı". Sabit başlangıç sayısıyla K30 atanmaz:
 * atananlarda "Kırmızı" göstergesinin standart sapması sıfırdır, fark tanımsız çıkar. Renk
 * listenin tamamında değişken olduğu için Bilgiler'de kilitlenmez; atananlarda iki seçenek
 * görüldüğü için Sonuç'ta "herkeste aynı" da sayılmaz, grafikte kalır.
 * (Önerilen biçim, yani yalnız K30'da farklı olan bir sütun, Sonuç'ta "— Herkeste aynı" olur ve
 * grafikten düşer: `sabitAtananlar`, web/src/model/sonuc.ts. Bu yüzden fark seçenek satırındadır.)
 */
function farkTanimsizDosyasi() {
  const satirlar: Hucre[][] = [['Kimlik', 'Renk', 'Yaş']];
  for (let i = 0; i < 30; i++)
    satirlar.push([`K${String(i + 1).padStart(2, '0')}`, i === 29 ? 'Kırmızı' : i % 2 ? 'Mavi' : 'Yeşil', 20 + ((i * 7) % 23)]);
  return xlsxDosyasi('fark-tanimsiz.xlsx', satirlar);
}

test('fark tanımsız: yalnız atanmayan kişide görülen seçenek "fark hesaplanamadı" okunur, yön yok', async ({ page }) => {
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles(farkTanimsizDosyasi());
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  // Renk kilitli değil ve dengelenir.
  const renk = page.getByRole('switch', { name: 'Renk dengelensin' });
  await expect(renk).toBeEnabled();
  await expect(renk).toHaveAttribute('aria-checked', 'true');
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
  for (const ad of ['Birinci grubun kişi sayısı', 'İkinci grubun kişi sayısı'])
    await page.getByRole('spinbutton', { name: ad }).fill('12');
  await sabitTohum(page);
  await olustur(page);
  await expect(page.getByTestId('grup-sayilari')).toHaveText('Deney 12 kişi · Kontrol 12 kişi · gruba alınmayan 6');
  await expect(page.locator('[data-testid="durum-satiri"][data-baslik="Renk"]')).toContainText('● Dengeli');

  await grafigiAc(page);
  const kirmizi = page.getByTestId('love-satiri').filter({ hasText: 'Renk, Kırmızı:' });
  await expect(kirmizi).toHaveCount(1);
  // Ekran okuyucu metni: "fark hesaplanamadı", yön yok; Kırmızı atananlarda hiç yok (%0,0 / %0,0).
  await expect(kirmizi.getByTestId('love-okunan')).toHaveText('Renk, Kırmızı: fark hesaplanamadı (Deney %0,0, Kontrol %0,0).');
  await expect(kirmizi.getByTestId('love-okunan')).not.toContainText('grubunda daha fazla');
  await expect(kirmizi.getByTestId('love-fark')).toHaveText('—');
  await expect(kirmizi.getByTestId('love-isaret')).toHaveCount(0);
});

test('eksik veri dökümü yok: "Gruplara alma" ile eksik yüzünden kimse dışarıda değilken', async ({ page }) => {
  await gruplaraGec(page, kucukFarkDosyasi(), false);
  await normalVeSabitTohum(page);
  await page.getByRole('group', { name: 'Bilgisi eksik kişiler' }).getByRole('button', { name: 'Gruplara alma' }).click();
  await olustur(page);
  await expect(page.getByTestId('eksik-dokumu')).toHaveCount(0);
});
