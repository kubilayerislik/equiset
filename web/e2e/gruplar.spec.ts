// Gruplar ekranı (tasarım §5.3): canlı kişi sayısı, grup kartları ve doğrulama, Gelişmiş
// (hassasiyet, eksik veri yöntemi, başlangıç sayısı, tekrar uyarısı), şablon kaydetme.
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Page } from '@playwright/test';
import { tr } from '../src/metin/tr';
import { test, expect, htmlYolu } from './yardimci';

const buDizin = path.dirname(fileURLToPath(import.meta.url));
const testdata = (ad: string) => path.resolve(buDizin, '..', '..', 'testdata', ad);
const EKSIK_VERI = testdata('eksik-veri.xlsx');
const ORNEK_KUCUK = testdata('ornek-kucuk.xlsx');

const TEKRAR_UYARISI =
  'Bu dosya için bu oturumda daha önce de gruplar oluşturdunuz. Her çalışma için tek bir sonuç kullanın; beğenileni seçmek sonuçları yanıltabilir.';

async function bilgilereGec(page: Page, dosya: string) {
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles(dosya);
  await expect(page.getByTestId('dosya-karti')).toBeVisible();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
}

async function gruplaraGec(page: Page, dosya: string) {
  await bilgilereGec(page, dosya);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Gruplar');
}

const kisiSayisi = (page: Page) => page.getByTestId('kisi-sayisi');
const ad = (page: Page, i: 0 | 1) => page.getByRole('textbox', { name: i === 0 ? 'Birinci grubun adı' : 'İkinci grubun adı' });
const sayi = (page: Page, i: 0 | 1) =>
  page.getByRole('spinbutton', { name: i === 0 ? 'Birinci grubun kişi sayısı' : 'İkinci grubun kişi sayısı' });
const eksik = (page: Page) => page.getByRole('group', { name: 'Bilgisi eksik kişiler' });
const tohum = (page: Page) => page.getByRole('textbox', { name: 'Başlangıç sayısı' });

async function gelismisAc(page: Page) {
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await expect(eksik(page)).toBeVisible();
}

test('canlı kişi sayısı: "Gruplara alma" seçilince 40 → 29 ve cümle; grup sayıları N/2', async ({ page }) => {
  await gruplaraGec(page, EKSIK_VERI);
  await expect(kisiSayisi(page)).toHaveText('40 kişi gruplara ayrılabilir.');
  await expect(sayi(page, 0)).toHaveValue('20');
  await expect(sayi(page, 1)).toHaveValue('20');
  await expect(page.getByTestId('kalan-cumlesi')).toHaveText('Herkes bir gruba alınacak.');
  await expect(page.getByTestId('devam')).toHaveText('Grupları oluştur');
  await expect(page.getByTestId('devam')).toBeEnabled();

  await gelismisAc(page);
  // Hassasiyet (proje sahibi, 14 Aralık 2026): başlık "Denge hassasiyeti (pₐ)"; seçenekler yalnız
  // sayısal değer; 0,01 ön seçili; açıklama seçilen değere göre.
  await expect(page.getByTestId('hassasiyet-basligi')).toHaveText('Denge hassasiyeti (pₐ)');
  const hassasiyet = page.getByRole('group', { name: 'Denge hassasiyeti' });
  await expect(hassasiyet.getByRole('button')).toHaveText(['0,05', '0,01', '0,001']);
  await expect(hassasiyet.getByRole('button', { name: '0,01', exact: true })).toHaveAttribute('aria-pressed', 'true');
  const aciklama = page.getByTestId('hassasiyet-aciklamasi');
  await expect(aciklama).toHaveText("Rastgele atamaların en dengeli %1'i kadar dengeli bir atama aranır.");
  await hassasiyet.getByRole('button', { name: '0,05', exact: true }).click();
  await expect(aciklama).toHaveText("Rastgele atamaların en dengeli %5'i kadar dengeli bir atama aranır.");
  await hassasiyet.getByRole('button', { name: '0,001', exact: true }).click();
  await expect(aciklama).toHaveText("Rastgele atamaların en dengeli %0,1'i kadar dengeli bir atama aranır.");
  // "Anlamlılık"/"anlamlı" Gruplar ekranında hiç geçmez (p_a tablodaki p değil).
  expect(await page.locator('main').innerText()).not.toMatch(/anlaml/i);
  // 390 px: hassasiyet denetimi taşmaz, sayfa yana kaymaz.
  const eskiBoyut = page.viewportSize();
  await page.setViewportSize({ width: 390, height: 844 });
  await expect
    .poll(() => page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth))
    .toBe(true);
  const kutu = await hassasiyet.boundingBox();
  expect(kutu!.x).toBeGreaterThanOrEqual(0);
  expect(kutu!.x + kutu!.width).toBeLessThanOrEqual(390);
  if (eskiBoyut) await page.setViewportSize(eskiBoyut);

  const alma = eksik(page).getByRole('button', { name: 'Gruplara alma' });
  // Klavyeyle (WebKit tıklamada düğmeye odak vermez).
  await alma.focus();
  await page.keyboard.press('Enter');
  await expect(kisiSayisi(page)).toHaveText(
    '29 kişi gruplara ayrılabilir. (Bilgisi eksik 11 kişi gruplara alınmayacak.)',
  );
  // Odak değişikliği yapan öğede kalır (aynı ekranda yeniden çizim).
  await expect(alma).toBeFocused();
  await expect(sayi(page, 0)).toHaveValue('14');
  await expect(sayi(page, 1)).toHaveValue('14');
  await expect(page.getByTestId('kalan-cumlesi')).toHaveText(
    '1 kişi hiçbir gruba alınmayacak (kim olacağı rastgele belirlenir).',
  );
  await expect(page.getByTestId('eksik-aciklamasi')).toContainText('“Atanmadı”');

  await eksik(page).getByRole('button', { name: 'Gruplara al', exact: true }).click();
  await expect(kisiSayisi(page)).toHaveText('40 kişi gruplara ayrılabilir.');
});

test('doğrulama: "Atanmadı", aynı ad, 1 kişilik grup, toplam aşımı; alanın altında ve Devam pasif', async ({ page }) => {
  await gruplaraGec(page, EKSIK_VERI);
  await expect(kisiSayisi(page)).toHaveText('40 kişi gruplara ayrılabilir.');
  const devam = page.getByTestId('devam');

  await ad(page, 0).fill('Atanmadı');
  await expect(page.getByTestId('ad-hatasi')).toHaveText('Grup adı “Atanmadı” olamaz.');
  await expect(page.getByTestId('ad-hatasi')).toHaveClass(/bg-danger-bg/);
  await expect(devam).toBeDisabled();
  await expect(ad(page, 0)).toBeFocused();
  // Yalnız hatalı alan işaretlenir; metin tek ve ortak.
  await expect(ad(page, 0)).toHaveAttribute('aria-invalid', 'true');
  await expect(ad(page, 0)).toHaveClass(/border-danger/);
  await expect(ad(page, 1)).toHaveAttribute('aria-invalid', 'false');
  await expect(ad(page, 1)).not.toHaveClass(/border-danger/);
  await expect(ad(page, 0)).toHaveAccessibleDescription('Grup adı “Atanmadı” olamaz.');
  await ad(page, 0).fill('Kontrol');
  await expect(ad(page, 0)).toHaveAttribute('aria-invalid', 'true');
  await expect(ad(page, 1)).toHaveAttribute('aria-invalid', 'true');
  await expect(page.getByTestId('ad-hatasi')).toHaveText('İki grubun adı aynı olamaz.');
  await expect(devam).toBeDisabled();
  await ad(page, 0).fill('Deney');
  await expect(page.getByTestId('ad-hatasi')).toHaveCount(0);
  await expect(devam).toBeEnabled();

  await sayi(page, 1).fill('1');
  await expect(page.getByTestId('sayi-hatasi')).toHaveText('Her grupta en az 2 kişi olmalı.');
  await expect(devam).toBeDisabled();
  await expect(sayi(page, 1)).toBeFocused();
  await expect(sayi(page, 1)).toHaveAttribute('aria-invalid', 'true');
  await expect(sayi(page, 0)).toHaveAttribute('aria-invalid', 'false');

  await sayi(page, 1).fill('25');
  await expect(page.getByTestId('sayi-hatasi')).toHaveText('Toplam 40 kişiyi geçemez.');
  await expect(devam).toBeDisabled();
  await expect(page.getByTestId('devam-nedeni')).toHaveText('Toplam 40 kişiyi geçemez.');

  await sayi(page, 1).fill('10');
  await expect(page.getByTestId('sayi-hatasi')).toHaveCount(0);
  await expect(page.getByTestId('kalan-cumlesi')).toHaveText(
    '10 kişi hiçbir gruba alınmayacak (kim olacağı rastgele belirlenir).',
  );
  const esit = page.getByRole('button', { name: 'Eşit böl' });
  await esit.focus();
  await page.keyboard.press('Enter');
  await expect(sayi(page, 1)).toHaveValue('20');
  await expect(esit).toBeFocused();
  await expect(devam).toBeEnabled();

  // Elle girilen sayılar korunur; yöntem değişince yalnız "Eşit böl" yeniden kurar.
  await sayi(page, 0).fill('18');
  await gelismisAc(page);
  await eksik(page).getByRole('button', { name: 'Gruplara alma' }).click();
  await expect(kisiSayisi(page)).toContainText('29 kişi');
  await expect(sayi(page, 0)).toHaveValue('18');
  await expect(page.getByTestId('sayi-hatasi')).toHaveText('Toplam 29 kişiyi geçemez.');
  await esit.click();
  await expect(sayi(page, 0)).toHaveValue('14');

  // Geçersiz başlangıç sayısı alanın altında.
  await tohum(page).fill('01');
  await expect(page.getByTestId('tohum-hatasi')).toHaveText('Başlangıç sayısı geçersiz.');
  await expect(devam).toBeDisabled();
  await tohum(page).fill('12345');
  await expect(page.getByTestId('tohum-hatasi')).toHaveCount(0);
  await expect(devam).toBeEnabled();
});

test('hızlı art arda 10 tıklama: gösterilen N son ayara karşılık gelir (son istek kazanır)', async ({ page }) => {
  await bilgilereGec(page, EKSIK_VERI);
  // Bilgiler'de anahtarlar: son durumda yalnız Yaş açık kalır (eksik olanlardan).
  const anahtar = (b: string) => page.getByRole('switch', { name: `${b} dengelensin` });
  for (const b of ['Yaş', 'Gelir', 'Cinsiyet', 'Yaş', 'Gelir', 'Cinsiyet', 'Yaş', 'Gelir', 'Yaş', 'Cinsiyet'])
    await anahtar(b).click();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await gelismisAc(page);
  // Gruplar'da yöntem 10 kez; gecikmeler debounce süresinin iki yanında, son seçim "Gruplara alma".
  const al = eksik(page).getByRole('button', { name: 'Gruplara al', exact: true });
  const alma = eksik(page).getByRole('button', { name: 'Gruplara alma' });
  for (let i = 0; i < 10; i++) {
    await (i % 2 === 0 ? alma : al).click();
    if (i % 3 === 0) await page.waitForTimeout(200);
  }
  await alma.click();
  // Yalnız Yaş (4 eksik) açık: 36 kişi.
  await expect(kisiSayisi(page)).toHaveText(
    '36 kişi gruplara ayrılabilir. (Bilgisi eksik 4 kişi gruplara alınmayacak.)',
  );
  await page.waitForTimeout(500);
  await expect(kisiSayisi(page)).toHaveText(
    '36 kişi gruplara ayrılabilir. (Bilgisi eksik 4 kişi gruplara alınmayacak.)',
  );
  await expect(sayi(page, 0)).toHaveValue('18');
});

test('"Yeni sayı" atamadan önce uyarı vermez; bir atamadan sonra Gruplar\'a dönülünce alanın altında tekrar uyarısı', async ({ page }) => {
  await gruplaraGec(page, EKSIK_VERI);
  await gelismisAc(page);
  const yeni = page.getByRole('button', { name: 'Yeni sayı' });
  const ilk = await tohum(page).inputValue();
  await expect(tohum(page)).toHaveValue(/^[0-9]+$/);
  await yeni.focus();
  await page.keyboard.press('Enter');
  await expect(tohum(page)).not.toHaveValue(ilk);
  await expect(yeni).toBeFocused();
  await expect(page.getByTestId('tekrar-uyarisi')).toHaveCount(0);

  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-5$/, { timeout: 30_000 });
  // "Ayarlara dön" geçmişte geri sarar (Oluşturuluyor geçmişte yer değiştirdi).
  await page.getByRole('button', { name: 'Ayarlara dön' }).click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('tekrar-uyarisi')).toHaveCount(0);
  await gelismisAc(page);
  await page.getByRole('button', { name: 'Yeni sayı' }).click();
  const uyari = page.getByTestId('tekrar-uyarisi');
  await expect(uyari).toHaveText(TEKRAR_UYARISI);
  await expect(uyari).toHaveClass(/bg-warning-bg/);
  await expect(uyari).toHaveClass(/text-warning/);
});

test('Kopyala: panoya yazar; pano yoksa alanın metni seçilir', async ({ page }) => {
  await page.addInitScript(() => {
    const w = window as unknown as { __pano: string[]; __panoHata: boolean };
    w.__pano = [];
    w.__panoHata = false;
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: {
        writeText: (t: string) => {
          if (w.__panoHata) return Promise.reject(new Error('izin yok'));
          w.__pano.push(t);
          return Promise.resolve();
        },
      },
    });
  });
  await gruplaraGec(page, EKSIK_VERI);
  await gelismisAc(page);
  const deger = await tohum(page).inputValue();
  const kopyala = page.getByRole('button', { name: 'Kopyala' });
  await kopyala.click();
  await expect.poll(() => page.evaluate(() => (window as unknown as { __pano: string[] }).__pano)).toEqual([deger]);

  await page.evaluate(() => ((window as unknown as { __panoHata: boolean }).__panoHata = true));
  await kopyala.click();
  await expect
    .poll(() =>
      page.evaluate(() => {
        const g = document.querySelector<HTMLInputElement>('input[aria-label="Başlangıç sayısı"]')!;
        return [g.selectionStart, g.selectionEnd, document.activeElement === g];
      }),
    )
    .toEqual([0, deger.length, true]);
});

test('şablon kaydet: equiset-ayarlar-ornek-kucuk.json, sablon_surumu 3, başlangıç sayısı yok', async ({ page }) => {
  await gruplaraGec(page, ORNEK_KUCUK);
  await gelismisAc(page);
  const deger = await tohum(page).inputValue();
  const indirme = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Ayarları şablon olarak kaydet' }).click();
  const d = await indirme;
  expect(d.suggestedFilename()).toBe('equiset-ayarlar-ornek-kucuk.json');
  const metin = await readFile(await d.path(), 'utf8');
  const json = JSON.parse(metin) as Record<string, unknown>;
  expect(json.sablon_surumu).toBe(3);
  // Dil şablona yazılmaz (spec §4.1).
  expect(metin).not.toContain('"dil"');
  expect(metin).not.toContain('"seed"');
  expect(metin).not.toContain(deger);
  expect(json.grup_etiketleri).toEqual(['Deney', 'Kontrol']);
});

// Görev 12c: Gruplar, hatayla saklanan hassasiyeti hata gösterimine geçirir. Azami çekim hatası gerçek
// veriyle üretilmez; `atamaBaslat` iletisi Worker'a gitmez, yerine Worker'dan o hata gelmiş sayılır.
test('AZAMI_CEKIM_ASILDI: 0,05 ile yapılan atamanın hatası kısa biçimde; sonra hassasiyet değişse de öyle', async ({
  page,
}) => {
  await page.addInitScript(() => {
    const asil = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (this: Worker, m: unknown, ...geri: unknown[]) {
      const istek = m as { tur?: string; id?: number };
      if (istek.tur !== 'atamaBaslat') return (asil as (...a: unknown[]) => void).call(this, m, ...geri);
      const data = { tur: 'hata', id: istek.id, kod: 'AZAMI_CEKIM_ASILDI', alanlar: {}, ayrinti: { tr: '', en: '' } };
      setTimeout(() => this.dispatchEvent(new MessageEvent('message', { data })));
    } as typeof Worker.prototype.postMessage;
  });
  await gruplaraGec(page, ORNEK_KUCUK);
  await gelismisAc(page);
  const hassasiyet = page.getByRole('group', { name: 'Denge hassasiyeti' });
  await hassasiyet.getByRole('button', { name: '0,05', exact: true }).click();
  await page.getByTestId('devam').click();

  const kutu = page.getByTestId('hata-kutusu');
  await expect(kutu).toContainText(tr.hata.azamiCekim05);
  await expect(page).toHaveURL(/#adim-3$/);
  await gelismisAc(page);
  await hassasiyet.getByRole('button', { name: '0,001', exact: true }).click();
  await expect(hassasiyet.getByRole('button', { name: '0,001', exact: true })).toHaveAttribute('aria-pressed', 'true');
  await expect(kutu).toContainText(tr.hata.azamiCekim05);
});
