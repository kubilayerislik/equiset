// Dil seçimi (v040 istekleri §1; spec §2.2): ilk açılışta tarayıcı dili, seçim `localStorage`'da
// (`equiset.dil`) hatırlanır, depolama yoksa tarayıcı diline dönülür; `<html lang>` seçilen dildir.
// Beklenen metinler metin kümelerinden okunur (İngilizce metinler taslak; Görev 12'de kesinleşir).
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { deepStrictEqual } from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { inflateRawSync } from 'node:zlib';
import type { Page, TestInfo } from '@playwright/test';
import { en } from '../src/metin/en';
import { tr } from '../src/metin/tr';
import type { AllocationConfig } from '../src/tipler/cekirdek/AllocationConfig.ts';
import { test, expect, htmlYolu } from './yardimci';
import { xlsxDosyasi, xlsxUret, type Hucre } from './xlsx-uret.ts';

const KOK = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const ornekKucuk = path.resolve(KOK, 'testdata', 'ornek-kucuk.xlsx');
/** Türkçe şablon: grup adları "Deney" / "Kontrol" (v0.3.0). */
const TR_SABLON = path.resolve(KOK, 'testdata', 'surumler', 'v0.3.0-sablon.json');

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

// Görev 11 (spec §4.1, §11, §12/4): varsayılan grup adları ve sonuç dosyasının dili.
const sha256 = (yol: string) => createHash('sha256').update(readFileSync(yol)).digest('hex');
const adKutusu = (page: Page, m: typeof tr, sira: 0 | 1) =>
  page.getByRole('textbox', { name: m.gruplar.grupAdiEtiketi(sira), exact: true });

/** Şablonu (varsa) ve dosyayı okur, Bilgiler'i olduğu gibi geçer; Gruplar'da durur. */
async function gruplaraGec(page: Page, sablon?: string | { name: string; mimeType: string; buffer: Buffer }) {
  await page.goto(htmlYolu);
  if (sablon) {
    await page.getByTestId('sablon-girdi').setInputFiles(sablon);
    await expect(page.getByTestId('sablon-durumu')).toBeVisible();
  }
  await page.getByTestId('dosya-girdi').setInputFiles(ornekKucuk);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
}

async function adlarGorunur(page: Page, m: typeof tr, adlar: [string, string]) {
  await expect(adKutusu(page, m, 0)).toHaveValue(adlar[0]);
  await expect(adKutusu(page, m, 1)).toHaveValue(adlar[1]);
}

test.describe('grup adları (İngilizce arayüz)', () => {
  test.use({ locale: 'en-US' });
  const TR_CIFT: [string, string] = [tr.grup.varsayilanDeney, tr.grup.varsayilanKontrol];
  const EN_CIFT: [string, string] = [en.grup.varsayilanDeney, en.grup.varsayilanKontrol];

  test('varsayılan adlar dile uyar; Türkçe şablonun varsayılan çifti İngilizceye döner', async ({ page }) => {
    await gruplaraGec(page, TR_SABLON);
    await adlarGorunur(page, en, EN_CIFT);
    await dugme(page, 'Türkçe').click();
    await adlarGorunur(page, tr, TR_CIFT);
    await dugme(page, 'English').click();
    await adlarGorunur(page, en, EN_CIFT);
  });

  test('özel adlı Türkçe şablonun adları olduğu gibi kalır', async ({ page }) => {
    const sablon = JSON.parse(readFileSync(TR_SABLON, 'utf8')) as { grup_etiketleri: [string, string] };
    sablon.grup_etiketleri = ['Deney', 'Grup B'];
    await gruplaraGec(page, {
      name: 'ozel-adlar.json',
      mimeType: 'application/json',
      buffer: Buffer.from(JSON.stringify(sablon)),
    });
    await adlarGorunur(page, en, ['Deney', 'Grup B']);
    await dugme(page, 'Türkçe').click();
    await adlarGorunur(page, tr, ['Deney', 'Grup B']);
  });
});

/** Sonuç fikstürünün makine JSON'u: zip girdileri, ortak metinler, `yapilandirma_json_1…` sırasıyla. */
function makineJson(yol: string): { config: { group_labels: [string, string] } } {
  const b = readFileSync(yol);
  const son = b.lastIndexOf(Buffer.from([0x50, 0x4b, 0x05, 0x06]));
  const girdiler = new Map<string, string>();
  for (let i = b.readUInt32LE(son + 16), n = b.readUInt16LE(son + 10); n > 0; n--) {
    const adBoyu = b.readUInt16LE(i + 28);
    const yerel = b.readUInt32LE(i + 42);
    const bas = yerel + 30 + b.readUInt16LE(yerel + 26) + b.readUInt16LE(yerel + 28);
    const veri = b.subarray(bas, bas + b.readUInt32LE(i + 20));
    const ad = b.toString('utf8', i + 46, i + 46 + adBoyu);
    girdiler.set(ad, (b.readUInt16LE(i + 10) === 8 ? inflateRawSync(veri) : veri).toString('utf8'));
    i += 46 + adBoyu + b.readUInt16LE(i + 30) + b.readUInt16LE(i + 32);
  }
  const coz = (s: string) =>
    s.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&apos;/g, "'").replace(/&amp;/g, '&');
  const metinler = [...girdiler.get('xl/sharedStrings.xml')!.matchAll(/<si>(.*?)<\/si>/gs)].map((s) =>
    coz([...s[1]!.matchAll(/<t[^>]*>(.*?)<\/t>/gs)].map((t) => t[1]).join('')),
  );
  const parcalar: string[] = [];
  for (const [ad, xml] of girdiler) {
    if (!ad.startsWith('xl/worksheets/')) continue;
    for (const satir of xml.matchAll(/<row [^>]*>(.*?)<\/row>/gs)) {
      const hucreler = [...satir[1]!.matchAll(/<c r="([A-Z]+)\d+"[^>]*t="s"[^>]*><v>(\d+)<\/v>/g)];
      const h = new Map(hucreler.map((c) => [c[1], metinler[Number(c[2])]!]));
      const no = h.get('A')?.match(/^yapilandirma_json_(\d+)$/)?.[1];
      if (no) parcalar[Number(no) - 1] = h.get('C')!;
    }
  }
  return JSON.parse(parcalar.join(''));
}

/** Fikstür sonuç dosyasının, birinci grup adı `ad` yapılmış sentetik kopyası (yalnız Parametreler). */
function sonucSablonu(fikstur: string, ad: string) {
  const json = makineJson(path.resolve(KOK, 'testdata', 'surumler', fikstur));
  json.config.group_labels[0] = ad;
  const satirlar: Hucre[][] = [['bicim_surumu'], ['yapilandirma_json_1', null, JSON.stringify(json)]];
  return {
    name: 'sonuc-sablonu.xlsx',
    mimeType: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    buffer: xlsxUret(satirlar, 'Parametreler'),
  };
}

// Proje sahibi, 28 Aralık 2026: yasaklı grup adlı şablon (JSON ya da sonuç Excel'i) yüklenir;
// grup adı alanı hatayı gösterir, ad değişmeden gruplar oluşturulamaz.
test.describe('yasaklı grup adlı şablon', () => {
  const jsonSablonu = (ad: string) => {
    const s = JSON.parse(readFileSync(TR_SABLON, 'utf8')) as { grup_etiketleri: [string, string] };
    s.grup_etiketleri[0] = ad;
    return { name: 'yasakli.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(s)) };
  };
  const KAYNAKLAR = [
    ['JSON şablonu, "Atanmadı"', 'Atanmadı', () => jsonSablonu('Atanmadı')],
    ['JSON şablonu, "Not assigned"', 'Not assigned', () => jsonSablonu('Not assigned')],
    [
      'sürüm 2 sonuç dosyası, "Not assigned"',
      'Not assigned',
      () => sonucSablonu('v0.3.1-ornek-kucuk-sonuc.xlsx', 'Not assigned'),
    ],
    [
      'sürüm 3 sonuç dosyası, "Atanmadı"',
      'Atanmadı',
      () => sonucSablonu('bicim3-ornek-kucuk-sonuc.xlsx', 'Atanmadı'),
    ],
  ] as const;

  for (const [dilAdi, locale, m] of [
    ['Türkçe', 'tr-TR', tr],
    ['İngilizce', 'en-US', en],
  ] as const) {
    test.describe(`${dilAdi} arayüz`, () => {
      test.use({ locale });

      for (const [kaynak, ad, sablon] of KAYNAKLAR) {
        test(`${kaynak}: ayarlar yüklenir, alan hatası, ad değişince oluşturulur`, async ({ page }) => {
          await page.goto(htmlYolu);
          await page.getByTestId('sablon-girdi').setInputFiles(sablon());
          await expect(page.getByTestId('sablon-durumu')).toBeVisible();
          await expect(page.getByTestId('sablon-hatasi')).toHaveCount(0);
          await page.getByTestId('dosya-girdi').setInputFiles(ornekKucuk);
          await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
          await page.getByTestId('devam').click();
          await expect(page).toHaveURL(/#adim-2$/);
          await page.getByTestId('devam').click();
          await expect(page).toHaveURL(/#adim-3$/);
          await adlarGorunur(page, m, [ad, 'Kontrol']);
          await expect(page.getByTestId('ad-hatasi')).toHaveText(m.denetim.adYasak(ad));
          await expect(adKutusu(page, m, 0)).toHaveAttribute('aria-invalid', 'true');
          await expect(page.getByTestId('devam')).toHaveText(m.gruplar.olustur);
          await expect(page.getByTestId('devam')).toBeDisabled();
          await adKutusu(page, m, 0).fill('Grup A');
          await expect(page.getByTestId('ad-hatasi')).toHaveCount(0);
          await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
          await page.getByTestId('devam').click();
          await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
        });
      }
    });
  }
});

/** Gruplar'daki "ayarları kaydet" bağlantısına basar; inen şablonun baytları. */
async function sablonKaydet(page: Page, m: typeof tr) {
  const indirme = page.waitForEvent('download');
  await page.getByRole('button', { name: m.gruplar.sablonKaydet }).click();
  const d = await indirme;
  await expect(page.getByTestId('sablon-hatasi')).toHaveCount(0);
  return { name: d.suggestedFilename(), mimeType: 'application/json', buffer: readFileSync(await d.path()) };
}

/** Şablonu ve `ornekKucuk`'u okur, Bilgiler'i olduğu gibi geçer (Gruplar'da Devam kapalı olabilir). */
async function sablonlaGruplara(page: Page, sablon: Awaited<ReturnType<typeof sablonKaydet>>) {
  await page.goto('about:blank');
  await page.goto(htmlYolu);
  await page.getByTestId('sablon-girdi').setInputFiles(sablon);
  await expect(page.getByTestId('sablon-durumu')).toBeVisible();
  await page.getByTestId('dosya-girdi').setInputFiles(ornekKucuk);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
}

// Proje sahibi, 28 Aralık 2026: yasaklı ad alandayken de ayarlar kaydedilir; kaydedilebilen her
// şablon yeniden yüklenebilmeli.
test.describe('şablon kaydet ve yeniden yükle', () => {
  for (const [dilAdi, locale, m, ad] of [
    ['Türkçe', 'tr-TR', tr, 'Atanmadı'],
    ['İngilizce', 'en-US', en, 'Not assigned'],
  ] as const) {
    test.describe(`${dilAdi} arayüz`, () => {
      test.use({ locale });

      test(`"${ad}" alandayken kaydedilir; yüklenince alan hatası, gruplar oluşturulamaz`, async ({ page }) => {
        await gruplaraGec(page);
        await adKutusu(page, m, 0).fill(ad);
        await expect(page.getByTestId('devam')).toBeDisabled();
        // Kaydetme bağlantısı "Gelişmiş" bölümündedir.
        await page.locator('summary', { hasText: m.gruplar.gelismis }).click();
        const kayit = await sablonKaydet(page, m);
        const json = JSON.parse(kayit.buffer.toString('utf8')) as { grup_etiketleri: string[] };
        deepStrictEqual(json.grup_etiketleri, [ad, m.grup.varsayilanKontrol]);

        await sablonlaGruplara(page, kayit);
        await adlarGorunur(page, m, [ad, m.grup.varsayilanKontrol]);
        await expect(page.getByTestId('ad-hatasi')).toHaveText(m.denetim.adYasak(ad));
        await expect(page.getByTestId('devam')).toBeDisabled();
      });
    });
  }

  test('kaydedilen şablon yüklenince ayarlar aynı gelir', async ({ page }) => {
    const anahtar = () => page.getByRole('switch', { name: 'Cinsiyet dengelensin' });
    const hassasiyet = () => page.getByRole('group', { name: tr.gruplar.hassasiyetEtiketi });
    const eksik = () => page.getByRole('group', { name: tr.gruplar.eksikBasligi });
    const gelismis = () => page.locator('summary', { hasText: tr.gruplar.gelismis }).click();

    await page.goto(htmlYolu);
    await page.getByTestId('dosya-girdi').setInputFiles(ornekKucuk);
    await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
    await page.getByTestId('devam').click();
    await expect(anahtar()).toHaveAttribute('aria-checked', 'true');
    await anahtar().click();
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-3$/);
    await adKutusu(page, tr, 0).fill('Grup A');
    await adKutusu(page, tr, 1).fill('Grup B');
    await gelismis();
    await hassasiyet().getByRole('button').last().click();
    await eksik().getByRole('button').last().click();
    const ilk = await sablonKaydet(page, tr);

    await page.goto('about:blank');
    await page.goto(htmlYolu);
    await page.getByTestId('sablon-girdi').setInputFiles(ilk);
    await expect(page.getByTestId('sablon-durumu')).toBeVisible();
    await page.getByTestId('dosya-girdi').setInputFiles(ornekKucuk);
    await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
    await page.getByTestId('devam').click();
    await expect(anahtar()).toHaveAttribute('aria-checked', 'false');
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-3$/);
    await adlarGorunur(page, tr, ['Grup A', 'Grup B']);
    await gelismis();
    await expect(hassasiyet().getByRole('button').last()).toHaveAttribute('aria-pressed', 'true');
    await expect(eksik().getByRole('button').last()).toHaveAttribute('aria-pressed', 'true');
    // Şablonun taşıdığı bütün alanlar: yeniden kaydedilen dosya ilkiyle bayt bayt aynı.
    const ikinci = await sablonKaydet(page, tr);
    deepStrictEqual(ikinci.buffer.toString('utf8'), ilk.buffer.toString('utf8'));
  });
});

test.describe('APA tablosunda varsayılan grup adları (Görev 13b)', () => {
  test.use({ locale: 'tr-TR' });

  // Proje sahibi, 27 Aralık 2026: grup adları varsayılan çiftse her APA tablosu arayüzün dilinden
  // bağımsız olarak kendi dilinin çiftini kullanır; önizleme ve "Tabloyu kopyala" aynı kurala uyar.
  test('önizleme ve kopyalanan tablo iki arayüz dilinde tablonun dilinin çiftini kullanır', async ({
    page,
    context,
  }, info) => {
    const chromium = info.project.name === 'chromium';
    if (chromium) await context.grantPermissions(['clipboard-read', 'clipboard-write']);
    await gruplaraGec(page);
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
    const rapor = (m: typeof tr) => page.locator('summary', { hasText: m.sonuc.ayrintiliRapor });
    // Üst başlık satırının hücreleri (boş sol üst köşe td, grup sütunları th).
    const ustBaslik = page.locator('#apa-tablosu thead tr').first().locator('> *');
    const ileti = page.getByTestId('kopyala-iletisi');
    const TR_BASLIK = 'Deney ve Kontrol Gruplarının Başlangıç Özellikleri';
    const EN_BASLIK = 'Baseline Characteristics of the Treatment and Control Groups';

    for (const m of [tr, en]) {
      if (m === en) await dugme(page, 'English').click();
      await rapor(m).click();
      const tabloDili = (ad: string) =>
        page.getByRole('group', { name: m.apaTablosu.dilGrubu }).getByRole('button', { name: ad, exact: true });
      for (const [ad, baslik, cift] of [
        [m.apaTablosu.trVirgul, TR_BASLIK, ['Deney', 'Kontrol']],
        [m.apaTablosu.trNokta, TR_BASLIK, ['Deney', 'Kontrol']],
        [m.apaTablosu.en, EN_BASLIK, ['Treatment', 'Control']],
      ] as const) {
        await tabloDili(ad).click();
        await expect(page.locator('#apa-tablosu')).toContainText(baslik);
        await expect(ustBaslik.nth(1)).toHaveText(cift[0]);
        await expect(ustBaslik.nth(2)).toHaveText(cift[1]);
        await page.getByRole('button', { name: m.apaTablosu.kopyala, exact: true }).click();
        await expect(ileti).not.toHaveText('');
        if (chromium) {
          const metin = await page.evaluate(() => navigator.clipboard.readText());
          expect(metin).toContain(baslik);
        }
      }
      // Arayüz dilinin düğmesi APA tablosunun "English" düğmesiyle karışmasın: rapor kapanır.
      await rapor(m).click();
    }
  });
});

// Görev 15a (proje sahibi, 27 Aralık 2026): Sonuç'taki grafik ve ayrıntılı tablo değerleri arayüzün
// dilinde. İngilizce: İngilizce APA biçimi ("33.3%", "0.250", p ".457"); Türkçe: "%33,3", "0,250", ",457".
test.describe('Sonuç grafik ve tablo sayıları dile göre (İngilizce arayüz)', () => {
  test.use({ locale: 'en-US' });

  test('İngilizce biçimle açılır; dil değişince Türkçe biçime döner', async ({ page }) => {
    await gruplaraGec(page);
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
    await page.locator('summary', { hasText: en.sonuc.ayrintiliRapor }).click();
    await page.locator('summary', { hasText: en.grafik.ayrintiliGrafik }).click();
    const farklar = page.getByTestId('love-fark');
    const tablo = page.getByTestId('rapor-tablosu');
    await expect(farklar.first()).toBeVisible();
    const denetle = async (ingilizce: boolean) => {
      const fark = ingilizce ? /^(▲ )?\d\.\d{3}$/ : /^(▲ )?\d,\d{3}$/;
      for (const f of await farklar.allTextContents()) if (f !== '—') expect(f).toMatch(fark);
      const hucreler = await tablo.locator('tbody td').allTextContents();
      const yuzdeler = hucreler.filter((h) => h.includes('%'));
      const pler = hucreler.filter((h) => /^(< )?[.,]\d{3}$/.test(h));
      const ortalamalar = hucreler.filter((h) => /^\d+[.,]\d{2} \(\d+[.,]\d{2}\)$/.test(h));
      expect(yuzdeler.length).toBeGreaterThan(0);
      expect(pler.length).toBeGreaterThan(0);
      expect(ortalamalar.length).toBeGreaterThan(0);
      for (const y of yuzdeler) expect(y).toMatch(ingilizce ? /^\d+\.\d%$/ : /^%\d+,\d$/);
      for (const p of pler) expect(p).toMatch(ingilizce ? /^(< )?\.\d{3}$/ : /^(< )?,\d{3}$/);
      for (const o of ortalamalar) expect(o).toMatch(ingilizce ? /^\d+\.\d{2} \(\d+\.\d{2}\)$/ : /^\d+,\d{2} \(\d+,\d{2}\)$/);
    };
    // Arayüz dili düğmesi, APA tablosunun "English" düğmesiyle karışmasın diye kendi grubundan.
    const arayuzDili = (m: typeof tr, ad: 'Türkçe' | 'English') =>
      page.getByRole('group', { name: m.kabuk.dil, exact: true }).getByRole('button', { name: ad, exact: true });
    await denetle(true);
    await arayuzDili(en, 'Türkçe').click();
    await expect(page.locator('html')).toHaveAttribute('lang', 'tr');
    await denetle(false);
    await arayuzDili(tr, 'English').click();
    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
    await denetle(true);
  });

  // Görev 15 gözden geçirmesi: grafik özetinin cümlesi de dilin biçiminde. 20 kişi, tek sayıdaki
  // "Evet" gruplara eşit bölünemez; 0,05 ve sabit başlangıç sayısıyla küçük fark (kontrast.spec.ts ile aynı).
  test('grafik özetinin cümlesi dilin biçiminde', async ({ page }) => {
    const satirlar: Hucre[][] = [['Kimlik', 'Sigara', 'S1', 'S2', 'S3', 'S4', 'S5']];
    for (let i = 0; i < 20; i++)
      satirlar.push([
        `K${String(i + 1).padStart(2, '0')}`,
        i % 4 === 0 ? 'Evet' : 'Hayır',
        ...[0, 1, 2, 3, 4].map((j) => ((i + 1) * (7 + 4 * j) + 3 * j) % 23),
      ]);
    await page.goto(htmlYolu);
    await page.getByTestId('dosya-girdi').setInputFiles(xlsxDosyasi('kucuk-fark.xlsx', satirlar));
    await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-2$/);
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-3$/);
    await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
    await page.locator('summary', { hasText: en.gruplar.gelismis }).click();
    await page
      .getByRole('group', { name: en.gruplar.hassasiyetEtiketi })
      .getByRole('button', { name: en.gruplar.hassasiyetler['0.05'].ad, exact: true })
      .click();
    await page.getByRole('textbox', { name: en.gruplar.tohumBasligi }).fill('20261211');
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
    await page.locator('summary', { hasText: en.sonuc.ayrintiliRapor }).click();
    const cumleler = page.getByTestId('ozet-cumlesi');
    await expect(cumleler.first()).toBeVisible();
    const ad = en.grup;
    const enDegerler = new RegExp(
      `\\(${ad.varsayilanDeney} \\d+(\\.\\d+)?%? · ${ad.varsayilanKontrol} \\d+(\\.\\d+)?%?\\)$`,
    );
    const enListe = await cumleler.allTextContents();
    for (const c of enListe) expect(c).toMatch(enDegerler);
    // En az bir cümlede yüzde var ("33.3%"); Türkçe biçim ("%33,3", "0,25") yok.
    expect(enListe.some((c) => /\d+\.\d%/.test(c))).toBe(true);
    for (const c of enListe) expect(c).not.toMatch(/%\d|\d,\d/);

    await page.getByRole('group', { name: en.kabuk.dil, exact: true }).getByRole('button', { name: 'Türkçe', exact: true }).click();
    await expect(page.locator('html')).toHaveAttribute('lang', 'tr');
    const trDegerler = new RegExp(`\\(${tr.grup.varsayilanDeney} %?\\d+(,\\d+)? · ${tr.grup.varsayilanKontrol} %?\\d+(,\\d+)?\\)$`);
    const trListe = await cumleler.allTextContents();
    expect(trListe.length).toBe(enListe.length);
    for (const c of trListe) expect(c).toMatch(trDegerler);
    expect(trListe.some((c) => /%\d+,\d/.test(c))).toBe(true);
  });
});

test.describe('sonuç dosyasının dili (Türkçe arayüz)', () => {
  test.use({ locale: 'tr-TR' });
  const ORNEK = ['run', '-q', '--locked', '--release', '-p', 'equiset-core', '--example', 'yeniden_uret', '--'];

  // Yerel çekirdeğin yeniden üretim programı (bayt-esitligi.spec.ts ile aynı) bir kez derlenir.
  test.beforeAll(() => {
    test.setTimeout(600_000);
    execFileSync('cargo', ['build', '-q', '--locked', '--release', '-p', 'equiset-core', '--example', 'yeniden_uret'], {
      cwd: KOK,
      stdio: 'inherit',
    });
  });

  async function indir(page: Page, info: TestInfo, m: typeof tr, ad: string) {
    const indirme = page.waitForEvent('download', { timeout: 30_000 });
    await page.getByRole('button', { name: m.sonuc.excelIndir, exact: true }).click();
    const yol = info.outputPath(ad);
    await (await indirme).saveAs(yol);
    return yol;
  }

  /** Dosyayı yerel çekirdekle yeniden üretir; dosyadaki yapılandırmayı döner. */
  function yenidenUret(info: TestInfo, sonuc: string): AllocationConfig {
    const dokum = info.outputPath(`${path.basename(sonuc)}.json`);
    const r = spawnSync('cargo', [...ORNEK, ornekKucuk, sonuc, '--yapilandirma-yaz', dokum], {
      cwd: KOK,
      encoding: 'utf8',
      timeout: 300_000,
    });
    const cikti = `${r.stdout}${r.stderr}`.trim();
    expect(r.status, cikti).toBe(0);
    expect(cikti).toBe(`ayni ${sha256(sonuc)}`);
    return (JSON.parse(readFileSync(dokum, 'utf8')) as { config: AllocationConfig }).config;
  }

  test("Sonuç'ta dil değişince indirilen dosyanın dili değişir, atama aynı kalır", async ({ page }, info) => {
    test.setTimeout(300_000);
    await gruplaraGec(page);
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
    // Varsayılan grup adları atamadan sonra da dile uyar: Sonuç'ta ve dosyada (spec §12/4, seçenek (b)).
    const sayilar = page.getByTestId('grup-sayilari');
    await expect(sayilar).toContainText(tr.sonuc.grupSayilari('Deney', 12, 'Kontrol', 12));
    const trDosyasi = await indir(page, info, tr, 'sonuc-tr.xlsx');
    await dugme(page, 'English').click();
    await expect(sayilar).toContainText(en.sonuc.grupSayilari(en.grup.varsayilanDeney, 12, en.grup.varsayilanKontrol, 12));
    const enDosyasi = await indir(page, info, en, 'sonuc-en.xlsx');
    await dugme(page, 'Türkçe').click();
    await expect(sayilar).toContainText(tr.sonuc.grupSayilari('Deney', 12, 'Kontrol', 12));
    const trYeniden = await indir(page, info, tr, 'sonuc-tr-2.xlsx');

    expect(sha256(enDosyasi)).not.toBe(sha256(trDosyasi));
    expect(sha256(trYeniden)).toBe(sha256(trDosyasi));
    // İki dosya da aynı girdi ve dosyadaki yapılandırmayla yerel çekirdeğin yazdığıyla bayt bayt
    // aynı; yapılandırmalar yalnızca `dil`de ve varsayılan grup adlarında ayrılır. Atama ne dile ne
    // grup adlarına bağlıdır (crates/wasm/tests/dil.rs `atama`yı bayt bayt karşılaştırır); iki
    // dosyada atama aynıdır.
    const cTr = yenidenUret(info, trDosyasi);
    const cEn = yenidenUret(info, enDosyasi);
    expect(cTr.dil).toBe('tr');
    expect(cEn.dil).toBe('en');
    expect(cTr.group_labels).toEqual(['Deney', 'Kontrol']);
    expect(cEn.group_labels).toEqual([en.grup.varsayilanDeney, en.grup.varsayilanKontrol]);
    deepStrictEqual({ ...cEn, dil: 'tr', group_labels: cTr.group_labels }, cTr);
  });
});
