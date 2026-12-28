// "Lisanslar" penceresi (tasarım §12). Ağ isteği, CSP ihlali ve sayfa hatası olmadığını her testte
// fikstür denetler.
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { betikDizesi } from '../lisanslar/bildirim.ts';
import { test, expect, htmlYolu, genisYaziTipi, tasmaOlc } from './yardimci';

const KOK = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const HTML = fileURLToPath(htmlYolu);
const METIN = HTML.replace(/\.html$/, '-ucuncu-taraf-lisanslari.txt');

const baglanti = (page: Page) => page.getByRole('button', { name: 'Lisanslar', exact: true });
const pencere = (page: Page) => page.getByRole('dialog', { name: 'Üçüncü taraf lisansları' });
const metin = (page: Page) => page.getByTestId('lisans-metni');
/** Bütün boşluklarıyla metin (`textContent`), düğüm türleri ve içindeki öğe sayısı. */
const metniOku = (page: Page) =>
  metin(page).evaluate((e) => ({ metin: e.textContent, dugumler: [...e.childNodes].map((d) => d.nodeName) }));

/** Verilen adımda pencereyi açıp kapatır; adım değişmez ve odak bağlantıya döner. */
async function acKapat(page: Page, adim: number) {
  const adres = new RegExp(`#adim-${adim}$`);
  await expect(page).toHaveURL(adres);
  await baglanti(page).click();
  await expect(metin(page)).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(pencere(page)).toHaveCount(0);
  await expect(baglanti(page)).toBeFocused();
  await expect(page).toHaveURL(adres);
}

async function dosyaYukle(page: Page, yol: string, sure = 30_000) {
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles(yol);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: sure });
}

async function devam(page: Page, adim: number, sure = 60_000) {
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: sure });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(new RegExp(`#adim-${adim}$`), { timeout: sure });
}

test('penceredeki metin ayrı dosyayla aynıdır; adresler düz metindir', async ({ page }) => {
  await page.goto(htmlYolu);
  await baglanti(page).click();
  const dosya = readFileSync(METIN, 'utf8');
  expect(await metniOku(page)).toEqual({ metin: dosya, dugumler: ['#text'] });
  // Açıklama cümlesi pencerenin erişilebilir açıklamasıdır.
  await expect(pencere(page)).toHaveAccessibleDescription(
    'Equiset’in içinde yer alan üçüncü taraf yazılımların telif bildirimleri ve lisans metinleri. Lisans metinleri özgün dilindedir.',
  );
  // Pencere, bağlantının ortalanmış satırının hizasını devralmaz.
  await expect(metin(page)).toHaveCSS('text-align', 'start');
  expect(dosya).toContain('https://');
  await expect(pencere(page).locator('a, [href]')).toHaveCount(0);

  for (const ad of ['react', 'calamine', 'tailwindcss']) expect(dosya).toMatch(new RegExp(`^- ${ad} \\d`, 'm'));
  for (const ad of ['axe-core', 'nalgebra']) expect(dosya).not.toContain(ad);
});

test('İngilizce penceredeki metin İngilizce ayrı dosyayla aynıdır', async ({ page }) => {
  await page.goto(htmlYolu);
  await page.getByRole('button', { name: 'English', exact: true }).click();
  await page.getByRole('button', { name: 'Licenses', exact: true }).click();
  const dosya = readFileSync(HTML.replace(/\.html$/, '-third-party-licenses.txt'), 'utf8');
  expect(await metniOku(page)).toEqual({ metin: dosya, dugumler: ['#text'] });
});

test('klavyeyle açılır, kaydırılır ve kapanır; odak bağlantıya döner', async ({ page }) => {
  await page.goto(htmlYolu);
  await baglanti(page).focus();
  await page.keyboard.press('Enter');
  const kapat = pencere(page).getByRole('button', { name: 'Kapat' });
  await expect(metin(page)).toBeFocused();
  await page.keyboard.press('PageDown');
  await expect.poll(() => metin(page).evaluate((e) => e.scrollTop)).toBeGreaterThan(0);
  await kapat.focus();
  await page.keyboard.press('Enter');
  await expect(pencere(page)).toHaveCount(0);
  await expect(baglanti(page)).toBeFocused();

  // WebKit tıklanan düğmeye odak vermez; fareyle açılıp kapatılınca da odak bağlantıda olmalı.
  await baglanti(page).click();
  await kapat.click();
  await expect(pencere(page)).toHaveCount(0);
  await expect(baglanti(page)).toBeFocused();
});

for (const [ad, colorScheme] of [['açık', 'light'], ['koyu', 'dark']] as const) {
  test(`axe denetiminden geçer ve dar ekranda taşmaz (${ad} tema)`, async ({ page }) => {
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width: 360, height: 640 });
    await page.goto(htmlYolu);
    await genisYaziTipi(page);
    await baglanti(page).click();
    await expect(metin(page)).toBeVisible();
    expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
    const tasma = await tasmaOlc(page);
    expect(tasma.tasanlar).toEqual([]);
    expect(tasma.sayfa).toBeLessThanOrEqual(tasma.pencere);
    // Kaydıran yalnız metindir; kapatma düğmesi hep görünür.
    await expect(pencere(page).getByRole('button', { name: 'Kapat' })).toBeInViewport({ ratio: 1 });
  });
}

test('Dosya, Bilgiler, Gruplar ve Sonuç ekranlarında açılır; seçimler kaybolmaz', async ({ page }) => {
  await dosyaYukle(page, path.join(KOK, 'testdata', 'tabakali-600.xlsx'));
  await acKapat(page, 1);
  await expect(page.getByTestId('dosya-karti')).toBeVisible();

  await devam(page, 2);
  const esit = page
    .locator('[data-testid="bilgi-satiri"][data-baslik="İl"]')
    .getByRole('checkbox', { name: 'Her seçeneği gruplara orantılı dağıt' });
  await esit.check();
  await acKapat(page, 2);
  await expect(esit).toBeChecked();

  await devam(page, 3);
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  const tohum = page.getByRole('textbox', { name: 'Başlangıç sayısı' });
  await tohum.fill('20261217');
  await acKapat(page, 3);
  await expect(tohum).toHaveValue('20261217');

  await devam(page, 5);
  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  const alfa = page.getByRole('button', { name: '0,01', exact: true });
  await alfa.click();
  await acKapat(page, 5);
  await expect(alfa).toHaveAttribute('aria-pressed', 'true');
});

test('Oluşturuluyor ekranında açılır; atama sürer', async ({ page }) => {
  test.setTimeout(300_000);
  const girdi = process.env.EQUISET_IPTAL_YOL;
  const baslangic = process.env.EQUISET_IPTAL_TOHUM;
  expect(girdi && baslangic, 'globalSetup iptal girdisini üretmeli').toBeTruthy();
  await dosyaYukle(page, girdi!, 120_000);
  await devam(page, 2);
  await devam(page, 3);
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await page.getByRole('group', { name: 'Denge hassasiyeti' }).getByRole('button', { name: '0,001', exact: true }).click();
  await page.getByRole('textbox', { name: 'Başlangıç sayısı' }).fill(baslangic!);
  await devam(page, 4, 120_000);
  await acKapat(page, 4);
  await expect(page.getByTestId('asama')).toBeVisible();
  await page.getByRole('button', { name: 'İptal' }).click();
  await expect(page).toHaveURL(/#adim-3$/);
});

test('HTML etiketi içeren lisans metni sayfada aynen görünür ve check-dist denetiminden geçer', async ({ page }, bilgi) => {
  const zor =
    'A</script><script>window.__sizdi = 1</script>\n<link rel="stylesheet" href="https://ornek.invalid/a.css">\n' +
    '<style>@import "https://ornek.invalid/b.css";</style> <!-- <script src="https://ornek.invalid/c.js"></script>\n' +
    'https://ornek.invalid/ $& \\ `${x}` "\'';
  // Yayımlanan HTML'de metin, eklentinin yazdığı tek bir betik dizesidir; yerine zor metin konur.
  const parcalar = readFileSync(HTML, 'utf8').split(betikDizesi(readFileSync(METIN, 'utf8')));
  expect(parcalar).toHaveLength(2);

  // check-dist.mjs değiştirilmeden, beklediği klasör düzeninin geçici bir kopyasında çalışır.
  const kopya = bilgi.outputPath('depo');
  for (const dosya of ['scripts/check-dist.mjs', 'scripts/olcum-ozeti.mjs', 'crates/core/Cargo.toml']) {
    mkdirSync(path.dirname(path.join(kopya, dosya)), { recursive: true });
    copyFileSync(path.join(KOK, dosya), path.join(kopya, dosya));
  }
  const dist = path.join(kopya, 'web', 'dist');
  mkdirSync(dist, { recursive: true });
  writeFileSync(path.join(dist, 'index.html'), parcalar.join(betikDizesi(zor)));
  // Denetim kalırsa çıkış kodu 1'dir ve execFileSync hata verir.
  const cikti = execFileSync(process.execPath, [path.join(kopya, 'scripts', 'check-dist.mjs')], { encoding: 'utf8' });
  expect(cikti).toContain('Dış kaynak yok');

  await page.goto('file://' + path.join(dist, path.basename(HTML)));
  await baglanti(page).click();
  expect(await metniOku(page)).toEqual({ metin: zor, dugumler: ['#text'] });
  expect(await page.evaluate(() => '__sizdi' in window)).toBe(false);
  await expect(page.locator('link')).toHaveCount(0);
});
