// Dosya ekranı (tasarım §5.1): okuma, hatalar, sayfa seçimi, şablon içe aktarma, okuma iptali,
// örnek tablo ve gömülü örnek dosya (v0.3.0).
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { en } from '../src/metin/en';
import { tr } from '../src/metin/tr';
import { test, expect, htmlYolu } from './yardimci';

const buDizin = path.dirname(fileURLToPath(import.meta.url));
const testdata = (ad: string) => path.resolve(buDizin, '..', '..', 'testdata', ad);
const SURUM_SONUCU = testdata('surumler/v0.1.0-ornek-kucuk-sonuc.xlsx');
const sha256 = (yol: string) => createHash('sha256').update(readFileSync(yol)).digest('hex');

async function ac(page: import('@playwright/test').Page) {
  await page.goto(htmlYolu);
  await expect(page.getByTestId('birakma-alani')).toBeVisible();
}

test('örnek kart dosya seçilmeden görünür: başlık, beş sütun, üç satır ve "…", üç kural', async ({ page }) => {
  await ac(page);
  const kart = page.getByTestId('ornek-karti');
  await expect(kart).toBeVisible();
  await expect(kart.getByRole('heading', { name: 'Dosyanız şöyle görünmeli' })).toBeVisible();
  // Tablo, testdata-gen'in yazdığı satırlarla (örnek dosyanın ilk üç veri satırı) aynı.
  const ornek = JSON.parse(readFileSync(testdata('equiset-ornek-satirlar.json'), 'utf8')) as {
    basliklar: string[];
    satirlar: string[][];
  };
  expect(ornek.basliklar).toEqual(['Kimlik', 'Yaş', 'Cinsiyet', 'Öğrenim', 'İl']);
  const tablo = kart.getByRole('table');
  await expect(tablo.getByRole('columnheader')).toHaveText(ornek.basliklar);
  const satirlar = tablo.locator('tbody tr');
  await expect(satirlar).toHaveCount(4);
  for (let i = 0; i < 3; i++) await expect(satirlar.nth(i).locator('td')).toHaveText(ornek.satirlar[i]!);
  await expect(satirlar.nth(3)).toHaveText('…');
  await expect(kart.getByRole('listitem')).toHaveText([
    'İlk satırda başlıklar',
    'Her satırda bir kişi',
    'Her sütunda bir bilgi',
  ]);
  await expect(kart.getByRole('button', { name: 'Örnek dosyayı indir' })).toBeVisible();
});

test('örnek kart dosya yüklenince kaybolur', async ({ page }) => {
  await ac(page);
  await expect(page.getByTestId('ornek-karti')).toBeVisible();
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('dosya-karti')).toContainText('25 kişi');
  await expect(page.getByTestId('ornek-karti')).toHaveCount(0);
});

test('"Örnek dosyayı indir" gömülü dosyayı indirir; inen dosya önerilen ayarlarla Sonuç\'a kadar gider', async ({
  page,
}, info) => {
  await ac(page);
  const indirme = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Örnek dosyayı indir' }).click();
  const d = await indirme;
  expect(d.suggestedFilename()).toBe('equiset-ornek.xlsx');
  const yol = info.outputPath('equiset-ornek.xlsx');
  await d.saveAs(yol);
  expect(sha256(yol)).toBe(sha256(testdata('equiset-ornek.xlsx')));

  await page.getByTestId('dosya-girdi').setInputFiles(yol);
  const kart = page.getByTestId('dosya-karti');
  await expect(kart).toContainText('equiset-ornek.xlsx');
  await expect(kart).toContainText('55 kişi');
  await expect(kart).toContainText('5 bilgi');
  await expect(page.getByTestId('dosya-hatasi')).toHaveCount(0);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
  await expect(page.getByRole('button', { name: "Excel'i indir" })).toBeVisible();
  await expect(page.getByTestId('hata-kutusu')).toHaveCount(0);
});

/** Arayüz diline göre örnek tablo ve gömülü örnek dosya (v0.4.0, Görev 14). */
function ornekTablosu(ad: string) {
  return JSON.parse(readFileSync(testdata(ad), 'utf8')) as { basliklar: string[]; satirlar: string[][] };
}

async function ornekKartiniDogrula(
  page: import('@playwright/test').Page,
  tablo: { basliklar: string[]; satirlar: string[][] },
) {
  const t = page.getByTestId('ornek-karti').getByRole('table');
  await expect(t.getByRole('columnheader')).toHaveText(tablo.basliklar);
  const satirlar = t.locator('tbody tr');
  await expect(satirlar).toHaveCount(4);
  for (let i = 0; i < 3; i++) await expect(satirlar.nth(i).locator('td')).toHaveText(tablo.satirlar[i]!);
}

/** Karttaki bağlantıyla indirir; ad ve baytlar depodaki dosyayla aynı olmalı. */
async function ornekIndir(
  page: import('@playwright/test').Page,
  info: import('@playwright/test').TestInfo,
  dugme: string,
  ad: string,
) {
  const indirme = page.waitForEvent('download');
  await page.getByRole('button', { name: dugme }).click();
  const d = await indirme;
  expect(d.suggestedFilename()).toBe(ad);
  const yol = info.outputPath(ad);
  await d.saveAs(yol);
  expect(sha256(yol)).toBe(sha256(testdata(ad)));
  return yol;
}

test.describe('İngilizce arayüzde örnek dosya', () => {
  test.use({ locale: 'en-US' });

  test('örnek tablo İngilizce; dil değişince tablo ve indirilen dosya da değişir', async ({ page }, info) => {
    await ac(page);
    const en_ = ornekTablosu('equiset-sample-satirlar.json');
    expect(en_.basliklar).toEqual(['ID', 'Age', 'Gender', 'Education', 'City']);
    await ornekKartiniDogrula(page, en_);
    await ornekIndir(page, info, en.ornek.indir, 'equiset-sample.xlsx');

    await page.getByRole('button', { name: 'Türkçe', exact: true }).click();
    await ornekKartiniDogrula(page, ornekTablosu('equiset-ornek-satirlar.json'));
    await ornekIndir(page, info, tr.ornek.indir, 'equiset-ornek.xlsx');

    await page.getByRole('button', { name: 'English', exact: true }).click();
    await ornekKartiniDogrula(page, en_);
  });

  test('"Download the sample file" ile inen dosya önerilen ayarlarla Sonuç\'a kadar gider', async ({ page }, info) => {
    await ac(page);
    const yol = await ornekIndir(page, info, en.ornek.indir, 'equiset-sample.xlsx');
    await page.getByTestId('dosya-girdi').setInputFiles(yol);
    const kart = page.getByTestId('dosya-karti');
    await expect(kart).toContainText('equiset-sample.xlsx');
    await expect(kart).toContainText(en.dosya.ozet(55, 5));
    await expect(kart).toContainText(en.dosya.sayfa('Participants'));
    await expect(page.getByTestId('dosya-hatasi')).toHaveCount(0);
    for (const n of [2, 3, 5]) {
      await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
      await page.getByTestId('devam').click();
      await expect(page).toHaveURL(new RegExp(`#adim-${n}$`), { timeout: 60_000 });
    }
    await expect(page.getByRole('button', { name: en.sonuc.excelIndir })).toBeVisible();
    await expect(page.getByTestId('hata-kutusu')).toHaveCount(0);
  });
});

test('küçük dosya okunur: kart kişi ve bilgi sayısını gösterir, Devam etkinleşir', async ({ page }) => {
  await ac(page);
  await expect(page.getByText('Dosya bilgisayarınızdan çıkmaz.')).toBeVisible();
  await expect(page.getByTestId('devam')).toBeDisabled();
  await expect(page.getByTestId('devam-nedeni')).toHaveText('Önce bir dosya seçin.');
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  const kart = page.getByTestId('dosya-karti');
  await expect(kart).toContainText('ornek-kucuk.xlsx');
  await expect(kart).toContainText('25 kişi');
  await expect(kart).toContainText('6 bilgi');
  await expect(kart).toContainText('Sayfa: Katılımcılar');
  await expect(kart).toContainText('Başlık satırı: 1');
  await expect(page.getByTestId('devam')).toBeEnabled();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
});

test('bırakma alanı tıklama ve klavyeyle dosya seçme penceresini açar; sürükle-bırak okur', async ({ page }) => {
  await ac(page);
  const alan = page.getByTestId('birakma-alani');
  await expect(alan).toContainText('Dosyayı buraya bırakın');
  await expect(alan).toContainText('ya da tıklayıp seçin');
  const [secici] = await Promise.all([page.waitForEvent('filechooser'), alan.click()]);
  expect(secici.isMultiple()).toBe(false);
  await alan.focus();
  const [secici2] = await Promise.all([page.waitForEvent('filechooser'), page.keyboard.press('Enter')]);
  await secici2.setFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('dosya-karti')).toContainText('ornek-kucuk.xlsx');

  await page.goto('about:blank');
  await ac(page);
  const veri = await page.evaluateHandle(() => {
    const dt = new DataTransfer();
    dt.items.add(new File(['merhaba'], 'notlar.txt', { type: 'text/plain' }));
    return dt;
  });
  await page.getByTestId('birakma-alani').dispatchEvent('drop', { dataTransfer: veri });
  await expect(page.getByTestId('dosya-hatasi')).toContainText('Dosya okunamadı.');
});

test('Excel olmayan dosya: OKUNAMADI metni; yönlendirme olduğu için kod satırı yok', async ({ page }) => {
  await ac(page);
  await page.getByTestId('dosya-girdi').setInputFiles({
    name: 'notlar.txt',
    mimeType: 'text/plain',
    buffer: Buffer.from('bu bir Excel dosyası değil'),
  });
  const hata = page.getByTestId('dosya-hatasi');
  await expect(hata).toContainText('Dosya okunamadı.');
  // Spec §7: yönlendirmede kod satırı DOM'da yok. Kodun rengi ve yazı tipi hata sınıfında
  // sınanır (hatalar.spec.ts).
  await expect(hata.locator('code')).toHaveCount(0);
  await expect(page.getByTestId('birakma-alani')).toBeVisible();
  await expect(page.getByTestId('devam')).toBeDisabled();
});

test('boş dosya: BOS_DOSYA', async ({ page }) => {
  await ac(page);
  await page.getByTestId('dosya-girdi').setInputFiles({
    name: 'bos.xlsx',
    mimeType: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    buffer: Buffer.alloc(0),
  });
  const hata = page.getByTestId('dosya-hatasi');
  await expect(hata).toContainText('Dosya boş.');
  await expect(hata.locator('code')).toHaveCount(0);
});

test('birden çok veri sayfası: sayfa seçimi yeniden okur; başlık satırı değiştirilebilir', async ({ page }) => {
  await ac(page);
  // Sürüm fikstürü üç veri sayfası taşır: Atama, Denge raporu, Parametreler.
  await page.getByTestId('dosya-girdi').setInputFiles(SURUM_SONUCU);
  const kart = page.getByTestId('dosya-karti');
  await expect(kart).toContainText('Sayfa: Atama');
  await expect(kart).toContainText('25 kişi');
  await kart.getByRole('button', { name: 'Sayfa değiştir' }).click();
  const secim = kart.getByTestId('sayfa-secimi');
  await expect(secim.locator('option')).toHaveText(['Atama', 'Denge raporu', 'Parametreler']);
  await secim.selectOption('Parametreler');
  await expect(kart).toContainText('Sayfa: Parametreler');
  await expect(kart).not.toContainText('25 kişi');
  await expect(page.getByTestId('devam')).toBeEnabled();

  // Tek veri sayfalı dosyada (ilk sayfası boş) seçim yok; veri içeren ilk sayfa seçilir.
  await expect(kart.getByRole('button', { name: 'Başka dosya' })).toBeVisible();
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('cok-sayfali.xlsx'));
  await expect(kart).toContainText('Sayfa: Veri');
  await expect(kart).toContainText('10 kişi');
  await expect(kart.getByRole('button', { name: 'Sayfa değiştir' })).toHaveCount(0);

  await kart.getByRole('button', { name: 'Başlık satırı değiştir' }).click();
  const satir = kart.getByTestId('baslik-satiri');
  await satir.fill('2');
  await satir.press('Enter');
  await expect(kart).toContainText('Başlık satırı: 2');
  await expect(kart).toContainText('9 kişi');
});

test('önceki sonuç dosyası şablon olarak yüklenir; dosya okununca eşleştirilir; Vazgeç kaldırır', async ({ page }) => {
  await ac(page);
  const bag = page.getByRole('button', { name: 'Önceki bir çalışmanın ayarlarını kullan' });
  const [secici] = await Promise.all([page.waitForEvent('filechooser'), bag.click()]);
  await secici.setFiles(SURUM_SONUCU);
  const sablon = page.getByTestId('sablon-durumu');
  await expect(sablon).toContainText(
    '✓ Önceki çalışmanın ayarları kullanılacak (v0.1.0-ornek-kucuk-sonuc.xlsx)',
  );
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('dosya-karti')).toContainText('25 kişi');
  await expect(sablon).toContainText('v0.1.0-ornek-kucuk-sonuc.xlsx');
  await expect(page.getByTestId('devam')).toBeEnabled();
  await sablon.getByRole('button', { name: 'Vazgeç' }).click();
  await expect(page.getByTestId('sablon-durumu')).toHaveCount(0);
  await expect(bag).toBeVisible();

  // Dosya okunduktan sonra yüklenen şablon da eşleştirilir.
  await page.getByTestId('sablon-girdi').setInputFiles(SURUM_SONUCU);
  await expect(page.getByTestId('sablon-durumu')).toContainText('v0.1.0-ornek-kucuk-sonuc.xlsx');
  await expect(page.getByTestId('sablon-hatasi')).toHaveCount(0);
});

test('bozuk JSON şablon: SABLON_OKUNAMADI ve katlı Ayrıntı en altta', async ({ page }) => {
  await ac(page);
  await page.getByTestId('sablon-girdi').setInputFiles({
    name: 'bozuk.json',
    mimeType: 'application/json',
    buffer: Buffer.from('{"sablon_surumu": 1,'),
  });
  const hata = page.getByTestId('sablon-hatasi');
  await expect(hata).toContainText('Bu dosya bir Equiset ayar dosyası ya da sonuç dosyası olarak okunamadı.');
  // (b) DOM sırası: metin, katlı Ayrıntı; yönlendirmede kod satırı yok (spec §7).
  const sira = await hata.getByTestId('hata-kutusu').evaluate((kutu) => Array.from(kutu.children).map((c) => c.tagName));
  expect(sira).toEqual(['P', 'DETAILS']);
  const ayrinti = hata.getByTestId('hata-ayrinti');
  await expect(ayrinti).not.toHaveAttribute('open', '');
  await ayrinti.locator('summary').click();
  await expect(ayrinti).toHaveAttribute('open', '');
  await expect(hata.getByTestId('hata-teknik')).toBeVisible();
  await expect(hata.getByTestId('hata-teknik')).not.toHaveText('');
  await expect(page.getByTestId('sablon-durumu')).toHaveCount(0);
});

test('büyük dosyada okuma İptal ile 1 sn içinde bırakılır; ardından küçük dosya normal okunur', async ({ page }, info) => {
  const yol = process.env.EQUISET_IPTAL_YOL;
  expect(yol, 'globalSetup iptal girdisini üretmeli').toBeTruthy();
  await ac(page);
  await page.getByTestId('dosya-girdi').setInputFiles(yol!);
  const okuma = page.getByTestId('okuma-karti');
  await expect(okuma).toContainText('Dosya okunuyor…');
  await expect(okuma.getByRole('progressbar')).toBeVisible();
  await expect(page.getByTestId('devam')).toBeDisabled();
  // Okuma Worker'da sürerken (en az 1 sn geçmiş) iptal edilir; geçen süre gösterilir.
  await expect(okuma).toContainText(/\b[1-9]\d* sn/, { timeout: 5000 });
  // Ekran okuyucu yalnız aşama metnini duyurur; her saniye değişen sayaç canlı bölgenin dışında.
  await expect(okuma.locator('[aria-live]')).toHaveText('Dosya okunuyor…');
  const t0 = Date.now();
  await okuma.getByRole('button', { name: 'İptal' }).click();
  await expect(page.getByTestId('birakma-alani')).toBeVisible({ timeout: 1000 });
  const gecikme = Date.now() - t0;
  info.annotations.push({ type: 'okuma-iptal-gecikmesi-ms', description: String(gecikme) });
  expect(gecikme).toBeLessThanOrEqual(1000);
  await expect(page.getByTestId('okuma-karti')).toHaveCount(0);
  await expect(page.getByTestId('bildirim').locator('p').first()).toHaveText('İptal edildi.');
  await expect(page.getByTestId('bildirim').locator('code')).toHaveCount(0);
  // İptal düğmesi kalkınca odak bırakma alanına geçer (sayfa gövdesine düşmez).
  await expect(page.getByTestId('birakma-alani')).toBeFocused();
  await expect(page.getByTestId('devam')).toBeDisabled();

  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('dosya-karti')).toContainText('25 kişi', { timeout: 15_000 });
  await expect(page.getByTestId('bildirim')).toHaveCount(0);
  await expect(page.getByTestId('devam')).toBeEnabled();
});

/**
 * Worker'a giden `sablonEslestir` iletilerini denetler: `tut` iken bekletir (`__eslestirmeyiBirak`
 * ile gönderilir), `boz` iken şablon metnini bozar (çekirdek eşleştirmeyi reddeder).
 */
async function eslestirmeDenetimi(page: import('@playwright/test').Page) {
  await page.addInitScript(() => {
    type W = Window & { __eslestirme?: 'tut' | 'boz'; __eslestirmeyiBirak?: () => void };
    const w = window as W;
    const asil = Worker.prototype.postMessage;
    const bekleyen: [Worker, unknown][] = [];
    w.__eslestirmeyiBirak = () => {
      w.__eslestirme = undefined;
      for (const [isci, m] of bekleyen.splice(0)) asil.call(isci, m);
    };
    Worker.prototype.postMessage = function (this: Worker, m: unknown, ...geri: unknown[]) {
      const ileti = m as { tur?: string; sablon?: string };
      if (ileti?.tur === 'sablonEslestir' && w.__eslestirme === 'tut') {
        bekleyen.push([this, m]);
        return;
      }
      if (ileti?.tur === 'sablonEslestir' && w.__eslestirme === 'boz') {
        return asil.call(this, { ...ileti, sablon: '{"bozuk":' });
      }
      return (asil as (...a: unknown[]) => void).call(this, m, ...geri);
    } as typeof Worker.prototype.postMessage;
  });
}

test('dosyadan sonra yüklenen şablon eşleşene kadar Devam pasif', async ({ page }) => {
  await eslestirmeDenetimi(page);
  await ac(page);
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('devam')).toBeEnabled();
  await page.evaluate(() => ((window as Window & { __eslestirme?: string }).__eslestirme = 'tut'));
  await page.getByTestId('sablon-girdi').setInputFiles(SURUM_SONUCU);
  await expect(page.getByTestId('sablon-durumu')).toBeVisible();
  await expect(page.getByTestId('devam-nedeni')).toHaveText('Ayarlar eşleştiriliyor…');
  await expect(page.getByTestId('devam')).toBeDisabled();
  await page.evaluate(() => (window as Window & { __eslestirmeyiBirak?: () => void }).__eslestirmeyiBirak!());
  await expect(page.getByTestId('devam')).toBeEnabled();
  await expect(page.getByTestId('sablon-durumu')).toBeVisible();
});

test('eşleştirme başarısızsa hata gösterilir ve şablon bırakılır', async ({ page }) => {
  await eslestirmeDenetimi(page);
  await ac(page);
  await page.evaluate(() => ((window as Window & { __eslestirme?: string }).__eslestirme = 'boz'));
  // Şablon önce, dosya sonra (okuma sırasında eşleştirme).
  await page.getByTestId('sablon-girdi').setInputFiles(SURUM_SONUCU);
  await expect(page.getByTestId('sablon-durumu')).toBeVisible();
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('dosya-karti')).toContainText('25 kişi');
  await expect(page.getByTestId('sablon-hatasi').getByTestId('hata-kutusu')).not.toBeEmpty();
  await expect(page.getByTestId('sablon-durumu')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Önceki bir çalışmanın ayarlarını kullan' })).toBeVisible();
  await expect(page.getByTestId('devam')).toBeEnabled();

  // Dosyadan sonra yüklenen şablonda da aynı.
  await page.getByTestId('sablon-girdi').setInputFiles(SURUM_SONUCU);
  await expect(page.getByTestId('sablon-hatasi').getByTestId('hata-kutusu')).not.toBeEmpty();
  await expect(page.getByTestId('sablon-durumu')).toHaveCount(0);
  await expect(page.getByTestId('devam')).toBeEnabled();
});

test('alan dışına bırakılan dosyayı tarayıcı açmaz; kartın üstüne bırakılan dosya okunur', async ({ page }) => {
  await ac(page);
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('dosya-karti')).toContainText('25 kişi');
  const adres = page.url();
  // Varsayılan davranış (dosyayı açıp sayfadan ayrılmak) engellenmeli: dispatchEvent false döner.
  const engellendi = await page.evaluate(() => {
    const dt = new DataTransfer();
    dt.items.add(new File(['x'], 'baska.xlsx'));
    const olay = (tur: string) => new DragEvent(tur, { bubbles: true, cancelable: true, dataTransfer: dt });
    return {
      dragover: !document.body.dispatchEvent(olay('dragover')),
      drop: !document.body.dispatchEvent(olay('drop')),
    };
  });
  expect(engellendi).toEqual({ dragover: true, drop: true });
  // Metin sürüklemesi (ör. bir alana metin bırakmak) engellenmez: yalnız dosya taşıyanlar.
  const metinEngellendi = await page.evaluate(() => {
    const dt = new DataTransfer();
    dt.setData('text/plain', 'merhaba');
    const olay = (tur: string) => new DragEvent(tur, { bubbles: true, cancelable: true, dataTransfer: dt });
    return {
      dragover: !document.body.dispatchEvent(olay('dragover')),
      drop: !document.body.dispatchEvent(olay('drop')),
    };
  });
  expect(metinEngellendi).toEqual({ dragover: false, drop: false });
  expect(page.url()).toBe(adres);
  await expect(page.getByTestId('dosya-karti')).toContainText('ornek-kucuk.xlsx');

  const veri = await page.evaluateHandle(() => {
    const dt = new DataTransfer();
    dt.items.add(new File(['merhaba'], 'notlar.txt', { type: 'text/plain' }));
    return dt;
  });
  await page.getByTestId('dosya-karti').dispatchEvent('drop', { dataTransfer: veri });
  await expect(page.getByTestId('dosya-hatasi')).toContainText('Dosya okunamadı.');
  expect(page.url()).toBe(adres);
});

/** Dosyayla önerilen ayarlarda atama yapar, indirmeden tarayıcı geriyle Dosya'ya döner. */
async function indirilmemisSonuclaDosyaya(page: import('@playwright/test').Page, dosya: string) {
  await ac(page);
  await page.getByTestId('dosya-girdi').setInputFiles(dosya);
  for (const n of [2, 3, 5]) {
    await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(new RegExp(`#adim-${n}$`), { timeout: 60_000 });
  }
  for (const n of [3, 2, 1]) {
    await page.goBack();
    await expect(page).toHaveURL(new RegExp(`#adim-${n}$`));
  }
}

test('indirilmemiş sonuç varken başlık satırı Enter ile değişir: soru açık kalır; Vazgeç satırı ve sonucu korur, onay uygular', async ({ page }) => {
  await indirilmemisSonuclaDosyaya(page, testdata('ornek-kucuk.xlsx'));
  const kart = page.getByTestId('dosya-karti');
  const onay = page.getByTestId('yeni-dosya-onayi');
  const vazgec = onay.getByRole('button', { name: 'Vazgeç' });
  const satirDegistir = kart.getByRole('button', { name: 'Başlık satırı değiştir' });
  const enterIle2 = async () => {
    await satirDegistir.click();
    await kart.getByTestId('baslik-satiri').fill('2');
    await page.keyboard.press('Enter');
  };

  // Soruyu açan Enter basışı, odağı alan "Vazgeç"i tetiklemez.
  await enterIle2();
  await expect(vazgec).toBeFocused();
  await expect(onay).toBeVisible();
  await expect(kart).toContainText('Başlık satırı: 1');

  // Vazgeç (yeni bir Enter basışıyla): satır ve sonuç korunur.
  await page.keyboard.press('Enter');
  await expect(onay).toHaveCount(0);
  await expect(satirDegistir).toBeFocused();
  await expect(kart).toContainText('Başlık satırı: 1');
  await expect(kart).toContainText('25 kişi');
  for (const n of [2, 3, 5]) {
    await page.goForward();
    await expect(page).toHaveURL(new RegExp(`#adim-${n}$`));
  }
  await expect(page.getByTestId('grup-sayilari')).toHaveText('Deney 12 kişi · Kontrol 12 kişi · gruba alınmayan 1');
  for (const n of [3, 2, 1]) {
    await page.goBack();
    await expect(page).toHaveURL(new RegExp(`#adim-${n}$`));
  }

  // Onaylanınca yeni satır uygulanır.
  await enterIle2();
  await onay.getByRole('button', { name: 'Yeni dosyaya geç' }).click();
  await expect(onay).toHaveCount(0);
  await expect(kart).toContainText('Başlık satırı: 2');
  await expect(kart).toContainText('24 kişi');
});

test('indirilmemiş sonuç varken soruyu açan öteki tuş basışları da soruyu kapatmaz: sayfa seçimi ve "Başka dosya"', async ({ page }) => {
  await indirilmemisSonuclaDosyaya(page, SURUM_SONUCU);
  const kart = page.getByTestId('dosya-karti');
  const onay = page.getByTestId('yeni-dosya-onayi');
  const vazgec = onay.getByRole('button', { name: 'Vazgeç' });

  // Kapalı listede harf yazmak o harfle başlayan sayfayı ("Denge raporu") seçer.
  await kart.getByRole('button', { name: 'Sayfa değiştir' }).click();
  await kart.getByTestId('sayfa-secimi').focus();
  await page.keyboard.press('d');
  await expect(vazgec).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(onay).toHaveCount(0);
  await expect(kart).toContainText('Sayfa: Atama');

  const baska = kart.getByRole('button', { name: 'Başka dosya' });
  for (const tus of ['Enter', 'Space']) {
    await baska.focus();
    await page.keyboard.press(tus);
    await expect(vazgec).toBeFocused();
    await page.keyboard.press(tus);
    await expect(onay).toHaveCount(0);
    await expect(baska).toBeFocused();
  }
});
