// Ayarlar düğmesi (Görev 19c; proje sahibi, 30 Aralık 2026): dil ve tema, üst çubuğun sağındaki tek
// bir çark düğmesinin açtığı panelde. Düğmenin adı ve `title`'ı arayüzün dilinde; `aria-expanded`,
// `aria-controls`; Enter ya da Boşluk açar, Escape kapatır ve odağı düğmeye verir, dışarı tıklamak
// kapatır, Tab panelin içinde gezer; dar ekranda panel pencereye sığar. Dil açılır listeden seçilir
// (diller kendi adlarıyla, dil tablosundan); seçim ve tema hatırlanır, akışın ortasında dil değişince
// durum kalır. Beklenen metinler metin kümelerinden okunur.
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Page, TestInfo } from '@playwright/test';
import { DILLER } from '../src/metin/dil';
import { en } from '../src/metin/en';
import { tr } from '../src/metin/tr';
import type { Metinler } from '../src/metin/tipler';
import { ayarlarDugmesi, ayarlarPaneli, ayarlariAc, expect, htmlYolu, tasmaOlc, test } from './yardimci';

const ornekKucuk = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..', 'testdata', 'ornek-kucuk.xlsx');

/** macOS'ta WebKit Tab ile yalnız metin alanlarını gezer; düğmeler dahil tam gezinti Option+Tab'dır (akis.spec.ts). */
const tabTusu = (info: TestInfo) => (info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');

const temaGrubu = (page: Page, m: Metinler) => ayarlarPaneli(page).getByRole('group', { name: m.kabuk.tema, exact: true });
const temaDugmesi = (page: Page, m: Metinler, t: 'acik' | 'koyu') =>
  temaGrubu(page, m).getByRole('button', { name: t === 'acik' ? m.kabuk.acik : m.kabuk.koyu, exact: true });
const dilListesi = (page: Page, m: Metinler) => ayarlarPaneli(page).getByRole('combobox', { name: m.kabuk.dil, exact: true });

/**
 * Çark düğmesinin adı ve `title`'ı (proje sahibi, 30 Aralık 2026: "Ayarlar" çalışma ayarları için de geçtiğinden
 * "Tema ve dil" / "Theme and language"); harfiyen.
 */
const DUGME_ADI = new Map<Metinler, string>([
  [tr, 'Tema ve dil'],
  [en, 'Theme and language'],
]);

async function dugmeDilde(page: Page, m: Metinler) {
  expect(m.kabuk.temaVeDil).toBe(DUGME_ADI.get(m));
  await expect(ayarlarDugmesi(page)).toHaveAccessibleName(DUGME_ADI.get(m)!);
  await expect(ayarlarDugmesi(page)).toHaveAttribute('title', DUGME_ADI.get(m)!);
}

test('çark düğmesi: ad ve title arayüzün dilinde; tıklama paneli açar ve kapatır (aria-expanded, aria-controls)', async ({ page }) => {
  await page.goto(htmlYolu);
  const dugme = ayarlarDugmesi(page);
  await dugmeDilde(page, tr);
  await expect(dugme).toHaveAttribute('aria-expanded', 'false');
  const kimlik = await dugme.getAttribute('aria-controls');
  expect(kimlik, 'aria-controls').toBeTruthy();
  const panel = page.locator(`[id="${kimlik}"]`);
  await expect(panel).toHaveCount(1);
  await expect(panel).toBeHidden();

  await dugme.click();
  await expect(dugme).toHaveAttribute('aria-expanded', 'true');
  await expect(panel).toBeVisible();
  await expect(panel).toHaveAttribute('data-testid', 'ayarlar-paneli');
  // Tema: Açık / Koyu; Dil: açılır liste, diller kendi adlarıyla ve kendi `lang`'ıyla; satırın yanında dünya simgesi.
  await expect(temaGrubu(page, tr)).toBeVisible();
  await expect(temaDugmesi(page, tr, 'acik')).toBeVisible();
  await expect(temaDugmesi(page, tr, 'koyu')).toBeVisible();
  const liste = dilListesi(page, tr);
  await expect(liste).toHaveValue('tr');
  const secenekler = liste.locator('option');
  await expect(secenekler).toHaveText(DILLER.map((d) => d.ad));
  for (const [i, d] of DILLER.entries()) {
    await expect(secenekler.nth(i)).toHaveAttribute('value', d.kod);
    await expect(secenekler.nth(i)).toHaveAttribute('lang', d.kod);
  }
  await expect(panel.getByTestId('dunya-simgesi')).toBeVisible();

  await dugme.click();
  await expect(dugme).toHaveAttribute('aria-expanded', 'false');
  await expect(panel).toBeHidden();
});

test('klavye: Enter ve Boşluk açar, Tab panelin içinde gezer, Escape kapatır ve odağı çark düğmesine verir', async ({ page }, info) => {
  await page.goto(htmlYolu);
  const dugme = ayarlarDugmesi(page);
  const tus = tabTusu(info);

  await dugme.focus();
  await page.keyboard.press('Enter');
  await expect(dugme).toHaveAttribute('aria-expanded', 'true');
  await expect(ayarlarPaneli(page)).toBeVisible();
  await page.keyboard.press(tus);
  await expect(temaDugmesi(page, tr, 'acik')).toBeFocused();
  await page.keyboard.press(tus);
  await expect(temaDugmesi(page, tr, 'koyu')).toBeFocused();
  await page.keyboard.press(tus);
  await expect(dilListesi(page, tr)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(dugme).toHaveAttribute('aria-expanded', 'false');
  await expect(ayarlarPaneli(page)).toBeHidden();
  await expect(dugme).toBeFocused();

  await page.keyboard.press(' ');
  await expect(dugme).toHaveAttribute('aria-expanded', 'true');
  await expect(ayarlarPaneli(page)).toBeVisible();
  // Panelin içindeyken de Escape kapatır ve odak düğmeye döner.
  await page.keyboard.press(tus);
  await expect(temaDugmesi(page, tr, 'acik')).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(ayarlarPaneli(page)).toBeHidden();
  await expect(dugme).toBeFocused();
});

// Düzeltme turu kararı 2 (proje sahibi, 30 Aralık 2026): odak panelden çıkınca panel kapanır; panelin içinde dili
// ya da temayı değiştirmek kapatmaz, dil değişince odak listede kalır.
test('odak: dil değişince panel açık ve odak listede; tema değişince panel açık; Tab ile panelden çıkınca kapanır', async ({ page }, info) => {
  await page.goto(htmlYolu);
  const tus = tabTusu(info);
  const dugme = ayarlarDugmesi(page);
  await dugme.focus();
  await page.keyboard.press('Enter');
  await expect(ayarlarPaneli(page)).toBeVisible();

  // Tema klavyeyle ve tıklamayla: panel açık kalır.
  await page.keyboard.press(tus);
  await page.keyboard.press(tus);
  await expect(temaDugmesi(page, tr, 'koyu')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('html')).toHaveAttribute('data-tema', 'koyu');
  await expect(ayarlarPaneli(page)).toBeVisible();
  await temaDugmesi(page, tr, 'acik').click();
  await expect(page.locator('html')).toHaveAttribute('data-tema', 'acik');
  await expect(ayarlarPaneli(page)).toBeVisible();
  await expect(dugme).toHaveAttribute('aria-expanded', 'true');

  // Dil: panel açık kalır, odak aynı listede.
  await dilListesi(page, tr).focus();
  await dilListesi(page, tr).selectOption('en');
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  await expect(ayarlarPaneli(page)).toBeVisible();
  await expect(dilListesi(page, en)).toBeFocused();
  await dilListesi(page, en).selectOption('tr');
  await expect(page.locator('html')).toHaveAttribute('lang', 'tr');
  await expect(ayarlarPaneli(page)).toBeVisible();
  await expect(dilListesi(page, tr)).toBeFocused();

  // Listeden sonra Tab: odak panelden çıkar, panel kapanır.
  await page.keyboard.press(tus);
  await expect(dugme).toHaveAttribute('aria-expanded', 'false');
  await expect(ayarlarPaneli(page)).toBeHidden();
  expect(await page.evaluate(() => !!document.activeElement?.closest('[data-testid="ayarlar-paneli"]'))).toBe(false);
});

// Düzeltme turu kararı 4: dil listesi ve Açık/Koyu düğmeleri aynı genişlikte.
for (const genislik of [1280, 375]) {
  test(`dil listesi ve tema düğmeleri aynı genişlikte (${genislik} px, iki dil)`, async ({ page }) => {
    await page.setViewportSize({ width: genislik, height: 800 });
    for (const [kod, m] of [['tr', tr], ['en', en]] as const) {
      await page.goto(htmlYolu);
      await page.evaluate((k) => localStorage.setItem('equiset.dil', k), kod);
      await page.reload();
      await ayarlariAc(page);
      const liste = await dilListesi(page, m).boundingBox();
      const tema = await temaGrubu(page, m).boundingBox();
      expect(Math.abs(liste!.width - tema!.width), `${kod}: liste ${liste!.width}, tema ${tema!.width}`).toBeLessThanOrEqual(0.5);
      expect(Math.abs(liste!.x + liste!.width - (tema!.x + tema!.width)), `${kod}: sağ kenarlar`).toBeLessThanOrEqual(0.5);
    }
  });
}

test('panelin dışına tıklamak kapatır; panelin içine tıklamak kapatmaz', async ({ page }) => {
  await page.goto(htmlYolu);
  await ayarlariAc(page);
  await ayarlarPaneli(page).getByText(tr.kabuk.tema, { exact: true }).click();
  await expect(ayarlarPaneli(page)).toBeVisible();
  await page.getByRole('heading', { level: 1 }).click();
  await expect(ayarlarDugmesi(page)).toHaveAttribute('aria-expanded', 'false');
  await expect(ayarlarPaneli(page)).toBeHidden();
});

test('tema: Açık / Koyu html[data-tema]yı değiştirir, kaydedilir; panel açık kalır', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto(htmlYolu);
  const html = page.locator('html');
  await expect(html).toHaveAttribute('data-tema', 'acik');
  await ayarlariAc(page);
  await expect(temaDugmesi(page, tr, 'acik')).toHaveAttribute('aria-pressed', 'true');
  await expect(temaDugmesi(page, tr, 'koyu')).toHaveAttribute('aria-pressed', 'false');
  await temaDugmesi(page, tr, 'koyu').click();
  await expect(html).toHaveAttribute('data-tema', 'koyu');
  await expect(temaDugmesi(page, tr, 'koyu')).toHaveAttribute('aria-pressed', 'true');
  await expect(ayarlarPaneli(page)).toBeVisible();
  expect(await page.evaluate(() => localStorage.getItem('equiset-tema'))).toBe('koyu');
  await temaDugmesi(page, tr, 'acik').click();
  await expect(html).toHaveAttribute('data-tema', 'acik');
  expect(await page.evaluate(() => localStorage.getItem('equiset-tema'))).toBe('acik');
});

test.describe('tarayıcı dili İngilizce (en-US)', () => {
  test.use({ locale: 'en-US' });

  test('dil açılır listeden değişir: ekran, çark düğmesinin adı ve panel yeni dilde; panel açık kalır', async ({ page }) => {
    await page.goto(htmlYolu);
    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
    await dugmeDilde(page, en);
    await ayarlariAc(page);
    await expect(dilListesi(page, en)).toHaveValue('en');
    await dilListesi(page, en).selectOption('tr');
    await expect(page.locator('html')).toHaveAttribute('lang', 'tr');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(tr.dosya.baslik);
    await dugmeDilde(page, tr);
    await expect(ayarlarPaneli(page)).toBeVisible();
    await expect(temaGrubu(page, tr)).toBeVisible();
    await expect(dilListesi(page, tr)).toHaveValue('tr');
    expect(await page.evaluate(() => localStorage.getItem('equiset.dil'))).toBe('tr');
    await dilListesi(page, tr).selectOption('en');
    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(en.dosya.baslik);
    await dugmeDilde(page, en);
  });

  test('tema ve dil yeniden yüklemede hatırlanır', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'light' });
    await page.goto(htmlYolu);
    await ayarlariAc(page);
    await temaDugmesi(page, en, 'koyu').click();
    await dilListesi(page, en).selectOption('tr');
    await expect(page.locator('html')).toHaveAttribute('lang', 'tr');
    await page.reload();
    await expect(page.locator('html')).toHaveAttribute('lang', 'tr');
    await expect(page.locator('html')).toHaveAttribute('data-tema', 'koyu');
    await dugmeDilde(page, tr);
    await ayarlariAc(page);
    await expect(dilListesi(page, tr)).toHaveValue('tr');
    await expect(temaDugmesi(page, tr, 'koyu')).toHaveAttribute('aria-pressed', 'true');
    await temaDugmesi(page, tr, 'acik').click();
    await dilListesi(page, tr).selectOption('en');
    await page.reload();
    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
    await expect(page.locator('html')).toHaveAttribute('data-tema', 'acik');
    await ayarlariAc(page);
    await expect(dilListesi(page, en)).toHaveValue('en');
    await expect(temaDugmesi(page, en, 'acik')).toHaveAttribute('aria-pressed', 'true');
  });

  test('akışın ortasında dil değişince adım ve girilen değerler kalır', async ({ page }) => {
    await page.goto(htmlYolu);
    await page.getByTestId('dosya-girdi').setInputFiles(ornekKucuk);
    await expect(page.getByTestId('dosya-karti')).toContainText(en.dosya.ozet(25, 6), { timeout: 30_000 });
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-2$/);
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-3$/);
    await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
    await page.locator('summary', { hasText: en.gruplar.gelismis }).click();
    await page.getByRole('textbox', { name: en.gruplar.tohumBasligi }).fill('424242');

    await ayarlariAc(page);
    await dilListesi(page, en).selectOption('tr');
    await expect(page.locator('html')).toHaveAttribute('lang', 'tr');
    await expect(page).toHaveURL(/#adim-3$/);
    await expect(page.getByTestId('adim-gostergesi')).toContainText(tr.kabuk.adim(3, 5));
    await expect(page.getByRole('textbox', { name: tr.gruplar.tohumBasligi })).toHaveValue('424242');
    await page.keyboard.press('Escape');
    await expect(ayarlarPaneli(page)).toBeHidden();
    // Akış yeni dilde sürer.
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
    await expect(page.getByTestId('grup-sayilari')).toContainText(tr.sonuc.grupSayilari('Deney', 12, 'Kontrol', 12));
  });
});

for (const genislik of [800, 375]) {
  test(`dar ekran (${genislik} px): panel pencereye sığar, çark sağ üstte, sayfa yatay taşmaz`, async ({ page }) => {
    await page.setViewportSize({ width: genislik, height: 700 });
    for (const kod of ['tr', 'en'] as const) {
      await page.goto(htmlYolu);
      await page.evaluate((k) => localStorage.setItem('equiset.dil', k), kod);
      await page.reload();
      await expect(page.locator('html')).toHaveAttribute('lang', kod);
      await ayarlariAc(page);
      const kutu = await ayarlarPaneli(page).boundingBox();
      expect(kutu, 'panel kutusu').not.toBeNull();
      expect(kutu!.x, `${kod}: panelin sol kenarı`).toBeGreaterThanOrEqual(0);
      expect(kutu!.x + kutu!.width, `${kod}: panelin sağ kenarı`).toBeLessThanOrEqual(genislik);
      expect(kutu!.y + kutu!.height, `${kod}: panelin alt kenarı`).toBeLessThanOrEqual(700);
      // Panelin içindekiler de sığar (dil listesi ve tema düğmeleri kırpılmaz).
      for (const el of [dilListesi(page, kod === 'tr' ? tr : en), temaGrubu(page, kod === 'tr' ? tr : en)]) {
        const k = await el.boundingBox();
        expect(k!.x).toBeGreaterThanOrEqual(kutu!.x);
        expect(k!.x + k!.width).toBeLessThanOrEqual(kutu!.x + kutu!.width + 0.5);
      }
      const dugme = await ayarlarDugmesi(page).boundingBox();
      const urun = await page.getByText('Equiset', { exact: true }).boundingBox();
      // Çark ürün adıyla aynı satırda (sağ üst) ve pencerenin sağ kenarına yakın.
      expect(Math.abs(dugme!.y + dugme!.height / 2 - (urun!.y + urun!.height / 2)), `${kod}: çark üst satırda`).toBeLessThan(4);
      expect(genislik - (dugme!.x + dugme!.width), `${kod}: çarkın sağ boşluğu`).toBeLessThanOrEqual(56);
      const olcum = await tasmaOlc(page);
      expect(olcum.sayfa, `${kod}: sayfa genişliği; taşanlar: ${olcum.tasanlar.join('; ')}`).toBeLessThanOrEqual(genislik);
    }
  });
}

test('çark düğmesi her ekranda aynı yerde (geniş ve dar pencere)', async ({ page }) => {
  for (const genislik of [1280, 375]) {
    await page.setViewportSize({ width: genislik, height: 800 });
    await page.goto(htmlYolu);
    const yerler: string[] = [];
    const olc = async () => {
      const k = await ayarlarDugmesi(page).boundingBox();
      yerler.push(`${k!.x.toFixed(1)},${k!.y.toFixed(1)},${k!.width.toFixed(1)}x${k!.height.toFixed(1)}`);
    };
    await olc();
    await page.getByTestId('dosya-girdi').setInputFiles(ornekKucuk);
    await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-2$/);
    await olc();
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-3$/);
    await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
    await olc();
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(/^(●|▲) /, { timeout: 60_000 });
    await olc();
    expect(new Set(yerler).size, `${genislik} px: ${yerler.join(' | ')}`).toBe(1);
  }
});
