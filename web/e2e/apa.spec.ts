// Sonuç ekranında APA tablosu (tasarım v0.3.0 §5.5): dil seçimi, biçimler, "Tabloyu kopyala"
// (pano, Range + execCommand yedeği, seçili bırakıp ileti) ve dar ekranda taşmama.
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Page } from '@playwright/test';
import { en } from '../src/metin/en';
import { tr } from '../src/metin/tr';
import type { Metinler } from '../src/metin/tipler';
import { test, expect, htmlYolu, genisYaziTipi, tasmaOlc, sabitTohum } from './yardimci';

const buDizin = path.dirname(fileURLToPath(import.meta.url));
const TABAKALI = path.resolve(buDizin, '..', '..', 'testdata', 'tabakali-600.xlsx');
const HUKUMLER = /^(● Gruplar dengeli|▲ Bir bilgide küçük fark var|▲ \d+ bilgide küçük fark var|● Gruplar oluşturuldu)$/;

/** Dosyayı okur, İl'i tabaka yapar, sabit başlangıç sayısıyla grupları oluşturur ve Ayrıntılı denge raporunu açar. */
async function sonucaGec(page: Page) {
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles(TABAKALI);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await page
    .locator('[data-testid="bilgi-satiri"][data-baslik="İl"]')
    .getByRole('checkbox', { name: 'Her seçeneği gruplara orantılı dağıt' })
    .check();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await sabitTohum(page);
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 60_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(HUKUMLER);
  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  await expect(page.locator('#apa-tablosu table')).toBeVisible();
}

/** Gövdedeki bir sütunun dolu hücreleri. */
async function sutun(page: Page, i: number): Promise<string[]> {
  const metinler = await page.locator(`#apa-tablosu tbody tr td:nth-child(${i + 1})`).allInnerTexts();
  return metinler.map((m) => m.trim()).filter((m) => m !== '');
}

const dil = (page: Page, ad: string) =>
  page.getByRole('group', { name: 'Tablo dili ve ondalık ayırıcı' }).getByRole('button', { name: ad, exact: true });

test('APA tablosu: varsayılan Türkçe virgül; English ve Türkçe nokta biçimleri', async ({ page }) => {
  await sonucaGec(page);
  const tablo = page.locator('#apa-tablosu');
  await expect(dil(page, 'Türkçe, virgül')).toHaveAttribute('aria-pressed', 'true');
  await expect(tablo.locator('thead')).toContainText('Değişken');
  await expect(tablo).toContainText('Tablo 1');
  await expect(tablo.locator('b, strong')).toHaveText(['Tablo 1']);
  await expect(tablo.locator('thead i').first()).toHaveText('n');
  // Başlık hücreleri: boş sol üst köşe ekran okuyucudan gizli; satır adları satır başlığı.
  await expect(tablo.locator('thead tr').first().locator('> :first-child')).toHaveAttribute('aria-hidden', 'true');
  const satirSayisi = await tablo.locator('tbody tr').count();
  expect(satirSayisi).toBeGreaterThan(0);
  await expect(tablo.locator('tbody tr > th:first-child[scope="row"]')).toHaveCount(satirSayisi);
  await expect(tablo.locator('tbody th')).toHaveCount(satirSayisi);
  await expect(tablo.locator('tbody th').first()).toHaveCSS('font-weight', '400');
  await expect(tablo.locator('tbody th').first()).toHaveCSS('text-align', 'left');
  // Tabaka değişkeni üst simgeli; dipnot altta.
  await expect(tablo.locator('tbody sup')).toHaveText(['a']);
  await expect(tablo).toContainText('Bu değişkenler tabakalama için kullanılmıştır; her tabakada katılımcılar gruplara, grup büyüklükleriyle orantılı olarak dağıtılmıştır (yuvarlama nedeniyle en fazla bir kişilik fark olabilir).');
  // Sütunlar: Değişken, deney, kontrol, Test, Karar, p, SMD.
  const pVirgul = await sutun(page, 5);
  expect(pVirgul.length).toBeGreaterThan(0);
  // p ve SMD üç ondalık (proje sahibinin kararı, 14 Aralık 2026).
  for (const p of pVirgul) expect(p).toMatch(/^(< ,001|1,000|,\d{3}|—)$/);
  const smdVirgul = await sutun(page, 6);
  for (const s of smdVirgul) expect(s).toMatch(/^(−?\d+,\d{3}|—)$/);
  // Ayrıntılı tablo çekirdeğin metinlerini yazar: p ve SMD APA tablosundakilerle aynı.
  const ayrinti = page.getByTestId('rapor-tablosu');
  const ayrintiSmd = (await ayrinti.locator('tbody tr td:nth-child(5)').allInnerTexts()).map((m) => m.replace('▲', '').trim());
  expect(ayrintiSmd).toEqual(smdVirgul);
  // Ayrıntılı tabloda testsiz satırlar (seçenekler, eksik göstergesi) "—"; tanımlı p'ler aynı küme.
  const tanimli = (d: string[]) => [...new Set(d.map((m) => m.trim()).filter((m) => m !== '—'))].sort();
  expect(tanimli(await ayrinti.locator('tbody tr td:nth-child(6)').allInnerTexts())).toEqual(tanimli(pVirgul));

  await dil(page, 'English').click();
  await expect(dil(page, 'English')).toHaveAttribute('aria-pressed', 'true');
  await expect(tablo.locator('thead')).toContainText('Variable');
  await expect(tablo).toContainText('Table 1');
  const pEn = await sutun(page, 5);
  for (const p of pEn) expect(p).toMatch(/^(< \.001|1\.000|\.\d{3}|—)$/);
  for (const s of await sutun(page, 6)) expect(s).toMatch(/^(−?\d+\.\d{3}|—)$/);

  await dil(page, 'Türkçe, nokta').click();
  await expect(tablo.locator('thead')).toContainText('Değişken');
  for (const p of await sutun(page, 5)) expect(p).toMatch(/^(< \.001|1\.000|\.\d{3}|—)$/);
  for (const s of await sutun(page, 6)) expect(s).toMatch(/^(−?\d+\.\d{3}|—)$/);

  // Seçim oturum içinde kalır: rapor kapatılıp açılınca da "Türkçe, nokta".
  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  await expect(dil(page, 'Türkçe, nokta')).toHaveAttribute('aria-pressed', 'true');

  // Ekranda tek vurgu düğmesi; kopyalama düğmesi ikincil.
  await expect(page.getByRole('button', { name: 'Tabloyu kopyala' })).toHaveClass(/bg-surface-2/);
  await expect(page.locator('main .bg-accent')).toHaveCount(1);
});

const alfa = (page: Page, ad: string) =>
  page.getByRole('group', { name: 'Anlamlılık düzeyi (α)' }).getByRole('button', { name: ad, exact: true });

/** Karar sütununun başlığı (Değişken, deney, kontrol, Test, Karar, …). */
const kararBasligi = (page: Page) => page.locator('#apa-tablosu thead tr').nth(1).locator('th').nth(4);

test('α seçimi: Karar başlığı ve kopyalanan tablo değişir; ayrıntılı tablo, grafik ve grup sayıları değişmez', async ({
  page,
  context,
}, testInfo) => {
  const chromium = testInfo.project.name === 'chromium';
  if (chromium) await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await sonucaGec(page);
  await expect(alfa(page, '0,05')).toHaveAttribute('aria-pressed', 'true');
  await expect(kararBasligi(page)).toHaveText('Karar (α = ,05)');
  // Grafik kapalı bölümde: metni karşılaştırılabilsin diye açılır.
  await page.locator('summary', { hasText: 'Ayrıntılı grafik' }).click();
  await expect(page.getByTestId('love-grafigi')).toBeVisible();

  const degismeyen = async () => ({
    sayilar: await page.getByTestId('grup-sayilari').innerText(),
    rapor: await page.getByTestId('rapor-tablosu').innerText(),
    grafik: await page.getByTestId('love-grafigi').innerText(),
    isaretler: await page.getByTestId('love-isaret').evaluateAll((l) => l.map((e) => e.getAttribute('data-smd'))),
    ozet: await page.getByTestId('teknik-ozet').innerText(),
    smd: await sutun(page, 6),
  });
  const once = await degismeyen();
  for (const [ad, yazim] of [
    ['0,01', '01'],
    ['0,001', '001'],
  ]) {
    await alfa(page, ad).click();
    await expect(alfa(page, ad)).toHaveAttribute('aria-pressed', 'true');
    await expect(alfa(page, '0,05')).toHaveAttribute('aria-pressed', 'false');
    await expect(kararBasligi(page)).toHaveText(`Karar (α = ,${yazim})`);
    expect(await degismeyen()).toEqual(once);
  }

  // Dil seçimi α'yı korur; kopyalanan tablo seçili α'nınkidir.
  await alfa(page, '0,01').click();
  await dil(page, 'English').click();
  await expect(kararBasligi(page)).toHaveText('Decision (α = .01)');
  await dil(page, 'Türkçe, virgül').click();
  await page.getByRole('button', { name: 'Tabloyu kopyala' }).click();
  const ileti = page.getByTestId('kopyala-iletisi');
  await expect(ileti).not.toHaveText('');
  if (chromium) {
    const metin = await page.evaluate(() => navigator.clipboard.readText());
    expect(metin).toContain('Karar (α = ,01)');
  }
  // α değişince eski tablonun kopyalama iletisi kalkar.
  await alfa(page, '0,05').click();
  await expect(ileti).toHaveText('');
});

test('Tabloyu kopyala: pano HTML ve düz metin alır (Chromium); diğer motorlarda başarı ya da yedek ileti', async ({
  page,
  context,
}, testInfo) => {
  const chromium = testInfo.project.name === 'chromium';
  if (chromium) await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await sonucaGec(page);
  await page.getByRole('button', { name: 'Tabloyu kopyala' }).click();
  const ileti = page.getByTestId('kopyala-iletisi');
  if (chromium) {
    await expect(ileti).toHaveText('Tablo kopyalandı.');
    const pano = await page.evaluate(async () => {
      const ogeler = await navigator.clipboard.read();
      const oge = ogeler[0];
      return {
        turler: [...oge.types],
        html: await (await oge.getType('text/html')).text(),
        metin: await (await oge.getType('text/plain')).text(),
      };
    });
    expect(pano.turler).toEqual(expect.arrayContaining(['text/html', 'text/plain']));
    expect(pano.html).toContain('<b>Tablo 1</b>');
    expect(pano.html).toContain('border-top:1px solid');
    expect(pano.html).not.toContain('border-left');
    expect(pano.metin.split('\n')[0]).toBe('Tablo 1');
    expect(pano.metin).toContain('Değişken\t');
    expect(pano.metin).toContain('İlᵃ');
  } else {
    await expect(ileti).toHaveText(/^(Tablo kopyalandı\.|Tablo seçildi; (⌘C|Ctrl\+C) ile kopyalayın\.)$/);
  }
});

test('Tabloyu kopyala: pano API\'si yokken execCommand yedeği; o da olmazsa tablo seçili kalır ve kısayol iletisi', async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(Navigator.prototype, 'clipboard', { configurable: true, get: () => undefined });
  });
  await sonucaGec(page);
  expect(await page.evaluate(() => navigator.clipboard === undefined)).toBe(true);
  const kisayol = (await page.evaluate(() => navigator.platform)).match(/Mac|iPhone|iPad/) ? '⌘C' : 'Ctrl+C';
  const ileti = page.getByTestId('kopyala-iletisi');

  // (2) Range + execCommand: motor kopyalarsa başarı, kopyalamazsa seçili bırakıp ileti.
  await page.getByRole('button', { name: 'Tabloyu kopyala' }).click();
  await expect(ileti).toHaveText(new RegExp(`^(Tablo kopyalandı\\.|Tablo seçildi; ${kisayol.replace('+', '\\+')} ile kopyalayın\\.)$`));

  // (3) execCommand da başarısız: tablo seçili kalır ve tek kısayolu gösteren ileti.
  await page.evaluate(() => {
    document.execCommand = () => false;
  });
  await page.getByRole('button', { name: 'Tabloyu kopyala' }).click();
  await expect(ileti).toHaveText(`Tablo seçildi; ${kisayol} ile kopyalayın.`);
  const secili = await page.evaluate(() => window.getSelection()?.toString() ?? '');
  expect(secili).toContain('Değişken');
  expect(secili).toContain('Tablo 1');
});

test('APA tablosu 390 px genişlikte kendi içinde kayar, sayfa yana taşmaz', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await sonucaGec(page);
  await genisYaziTipi(page);
  const tasma = await tasmaOlc(page);
  expect(tasma.sayfa, `taşan öğeler:\n${tasma.tasanlar.join('\n')}`).toBeLessThanOrEqual(tasma.pencere);
  const olcu = await page.evaluate(() => {
    const kap = document.querySelector('#apa-tablosu [data-testid="apa-kaydirma"]') as HTMLElement;
    return {
      sayfa: document.documentElement.scrollWidth,
      pencere: window.innerWidth,
      kapSigar: kap.clientWidth <= window.innerWidth,
      tasma: getComputedStyle(kap).overflowX,
    };
  });
  expect(olcu.sayfa).toBeLessThanOrEqual(olcu.pencere);
  expect(olcu.kapSigar).toBe(true);
  expect(olcu.tasma).toBe('auto');
  // Dil düğmelerinin etiketleri dar ekranda satıra bölünmez ("Türkçe, virgül" tek satır).
  const dugme = page.getByRole('group', { name: 'Tablo dili ve ondalık ayırıcı' }).getByRole('button', { name: 'Türkçe, virgül' });
  const kutu = await dugme.boundingBox();
  expect(kutu!.height).toBeLessThan(40);
});

// Görev 15 (proje sahibi, 27 Aralık 2026): APA önizlemesi arayüzün diliyle açılır; biçim seçilmediyse
// dil değişince önizleme de değişir, seçildiyse seçim kalır. Başlık metin kümesinden ("APA table").
test.describe('APA önizlemesinin başlangıç biçimi (İngilizce arayüz)', () => {
  test.use({ locale: 'en-US' });
  const ORNEK_KUCUK = path.resolve(buDizin, '..', '..', 'testdata', 'ornek-kucuk.xlsx');
  const arayuzDili = (page: Page, m: Metinler, ad: 'Türkçe' | 'English') =>
    page.getByRole('group', { name: m.kabuk.dil, exact: true }).getByRole('button', { name: ad, exact: true });
  const bicim = (page: Page, m: Metinler, ad: string) =>
    page.getByRole('group', { name: m.apaTablosu.dilGrubu }).getByRole('button', { name: ad, exact: true });
  const apaBasligi = (page: Page) => page.locator('#apa-tablosu-baslik');
  const EN_BASLIK = 'Baseline Characteristics of the Treatment and Control Groups';
  const TR_BASLIK = 'Deney ve Kontrol Gruplarının Başlangıç Özellikleri';

  async function ingilizceSonucaGec(page: Page) {
    await page.goto(htmlYolu);
    await page.getByTestId('dosya-girdi').setInputFiles(ORNEK_KUCUK);
    await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-2$/);
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-3$/);
    await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
    await page.locator('summary', { hasText: en.sonuc.ayrintiliRapor }).click();
  }

  test('biçim seçilmediyse önizleme arayüzün diliyle açılır ve dil değişince değişir', async ({ page }) => {
    await ingilizceSonucaGec(page);
    await expect(apaBasligi(page)).toHaveText(en.apaTablosu.baslik);
    await expect(bicim(page, en, en.apaTablosu.en)).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('#apa-tablosu')).toContainText(EN_BASLIK);
    await arayuzDili(page, en, 'Türkçe').click();
    await expect(apaBasligi(page)).toHaveText(tr.apaTablosu.baslik);
    await expect(bicim(page, tr, tr.apaTablosu.trVirgul)).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('#apa-tablosu')).toContainText(TR_BASLIK);
    await arayuzDili(page, tr, 'English').click();
    await expect(bicim(page, en, en.apaTablosu.en)).toHaveAttribute('aria-pressed', 'true');
  });

  test('biçim seçildiyse dil değişince seçim kalır', async ({ page }) => {
    await ingilizceSonucaGec(page);
    await bicim(page, en, en.apaTablosu.trNokta).click();
    await expect(bicim(page, en, en.apaTablosu.trNokta)).toHaveAttribute('aria-pressed', 'true');
    await arayuzDili(page, en, 'Türkçe').click();
    await expect(apaBasligi(page)).toHaveText(tr.apaTablosu.baslik);
    await expect(bicim(page, tr, tr.apaTablosu.trNokta)).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('#apa-tablosu')).toContainText(TR_BASLIK);
    await arayuzDili(page, tr, 'English').click();
    await expect(bicim(page, en, en.apaTablosu.trNokta)).toHaveAttribute('aria-pressed', 'true');
  });
});
