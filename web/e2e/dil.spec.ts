// Dil seçimi (v040 istekleri §1; spec §2.2): ilk açılışta tarayıcı dili, seçim `localStorage`'da
// (`equiset.dil`) hatırlanır, depolama yoksa tarayıcı diline dönülür; `<html lang>` seçilen dildir.
// Beklenen metinler metin kümelerinden okunur (İngilizce metinler taslak; Görev 12'de kesinleşir).
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Page } from '@playwright/test';
import { en } from '../src/metin/en';
import { tr } from '../src/metin/tr';
import { test, expect, htmlYolu } from './yardimci';

const ornekKucuk = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  '..',
  '..',
  'testdata',
  'ornek-kucuk.xlsx',
);

const dugme = (page: Page, ad: 'Türkçe' | 'English') => page.getByRole('button', { name: ad, exact: true });

async function ingilizceGorunur(page: Page) {
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(en.dosya.baslik);
  await expect(page.getByTestId('adim-gostergesi')).toContainText(en.kabuk.adim(1, 5));
  await expect(dugme(page, 'English')).toHaveAttribute('aria-pressed', 'true');
  await expect(dugme(page, 'Türkçe')).toHaveAttribute('aria-pressed', 'false');
}

async function turkceGorunur(page: Page) {
  await expect(page.locator('html')).toHaveAttribute('lang', 'tr');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(tr.dosya.baslik);
  await expect(page.getByTestId('adim-gostergesi')).toContainText(tr.kabuk.adim(1, 5));
  await expect(dugme(page, 'Türkçe')).toHaveAttribute('aria-pressed', 'true');
  await expect(dugme(page, 'English')).toHaveAttribute('aria-pressed', 'false');
}

test.describe('tarayıcı dili İngilizce (en-US)', () => {
  test.use({ locale: 'en-US' });

  test('ilk açılış İngilizce ve <html lang="en">', async ({ page }) => {
    await page.goto(htmlYolu);
    expect(await page.evaluate(() => navigator.language)).toBe('en-US');
    await ingilizceGorunur(page);
    await expect(page.getByRole('group', { name: en.kabuk.dil })).toBeVisible();
  });

  test('seçim yeniden yüklemede korunur', async ({ page }) => {
    await page.goto(htmlYolu);
    await ingilizceGorunur(page);
    await dugme(page, 'Türkçe').click();
    await turkceGorunur(page);
    expect(await page.evaluate(() => localStorage.getItem('equiset.dil'))).toBe('tr');
    await page.reload();
    await turkceGorunur(page);
    await dugme(page, 'English').click();
    await ingilizceGorunur(page);
    await page.reload();
    await ingilizceGorunur(page);
  });

  test('dil değişince ekrandaki durum kalır', async ({ page }) => {
    await page.goto(htmlYolu);
    await page.getByTestId('dosya-girdi').setInputFiles(ornekKucuk);
    const kart = page.getByTestId('dosya-karti');
    await expect(kart).toContainText(en.dosya.ozet(25, 6));
    await dugme(page, 'Türkçe').click();
    await expect(kart).toContainText(tr.dosya.ozet(25, 6));
    await expect(kart).toContainText('ornek-kucuk.xlsx');
    await dugme(page, 'English').click();
    await expect(kart).toContainText(en.dosya.ozet(25, 6));
  });

  test('localStorage erişilemezse tarayıcı diline döner; sayfa hatasız açılır', async ({ page }) => {
    await page.addInitScript(() => {
      const engel = () => {
        throw new DOMException('Depolama kapalı', 'SecurityError');
      };
      Storage.prototype.getItem = engel;
      Storage.prototype.setItem = engel;
    });
    await page.goto(htmlYolu);
    await ingilizceGorunur(page);
    // Seçim yalnız bu oturumda geçerli: tıklama çalışır, yeniden yüklemede tarayıcı diline dönülür.
    await dugme(page, 'Türkçe').click();
    await turkceGorunur(page);
    await page.reload();
    await ingilizceGorunur(page);
    // Sayfa hatası olmadığını yardimci.ts fikstürü sökülmede denetler.
  });
});

test.describe('tarayıcı dili Türkçe (tr-TR)', () => {
  test.use({ locale: 'tr-TR' });

  test('ilk açılış Türkçe ve <html lang="tr">', async ({ page }) => {
    await page.goto(htmlYolu);
    await turkceGorunur(page);
    await expect(page.getByRole('group', { name: tr.kabuk.dil })).toBeVisible();
  });
});

test.describe('tarayıcı dili ne Türkçe ne İngilizce (de-DE)', () => {
  test.use({ locale: 'de-DE' });

  test('ilk açılış İngilizce', async ({ page }) => {
    await page.goto(htmlYolu);
    await ingilizceGorunur(page);
  });
});
