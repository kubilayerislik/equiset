// Kontrast denetimi (tasarım §7–§8): axe-core `color-contrast` (WCAG 2 AA), iki temada, hata ve
// uyarı kutusu olan her ekranda ve ayarlar paneli açıkken. Koyu tema iki yoldan: ayarlar panelindeki tema
// seçimi ve sistem ayarıyla ilk açılış.
// İhlal testi kırar (düğüm seçicisi, ön/arka plan rengi ve oranla). `incomplete` (axe'nin karar
// veremediği düğümler) kırmaz; sayılıp `test-results/olcumler/kontrast-<motor>.json`a yazılır.
// Görev 15: aynı yol Türkçe ve İngilizce arayüzde (İngilizce: `en-US` tarayıcı); kullanılan metinler
// metin kümelerinden okunur. Fikstür dosyalarının başlıkları ve değerleri (kullanıcı verisi) değişmez.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { en } from '../src/metin/en';
import { tr } from '../src/metin/tr';
import type { Metinler } from '../src/metin/tipler';
import { test, expect, htmlYolu, ayarlariAc, ayarlariKapat, ayarlarPaneli, dilSec } from './yardimci';
import { belirsizDosya, kimlikDosyasi } from './fikstur/bilgiler.ts';
import { xlsxDosyasi, type Hucre } from './xlsx-uret.ts';

const buDizin = path.dirname(fileURLToPath(import.meta.url));
const testdata = (ad: string) => path.resolve(buDizin, '..', '..', 'testdata', ad);
const TABAKALI = testdata('tabakali-600.xlsx');
const SURUM_SONUCU = testdata('surumler/v0.1.0-ornek-kucuk-sonuc.xlsx');

type Tema = 'acik' | 'koyu';
type Durum = { ekran: string; tema: Tema; ihlal: number; belirsiz: number; belirsiz_dugumler: string[] };

/** Her kipin kayıtları ayrı tutulur: yeniden denemede çiftlenmez (kip başına test başında sıfırlanır). */
const kayitlar = new Map<string, Durum[]>();
const BEKLENEN_DURUM = 21;
/** Temaya göre gövde arka planı: iki temanın gerçekten farklı boyandığı kanıtlanır. */
const govdeRenkleri: Partial<Record<Tema, string>> = {};
const ihlalMetinleri: string[] = [];

function kaydet(motor: string, rootDir: string) {
  const dizin = path.resolve(rootDir, '..', 'test-results', 'olcumler');
  fs.mkdirSync(dizin, { recursive: true });
  fs.writeFileSync(
    path.join(dizin, `kontrast-${motor}.json`),
    JSON.stringify({ motor, durumlar: [...kayitlar.values()].flat() }, null, 2) + '\n',
  );
}

/** Sayfada o an görünen her şeyi denetler; ihlal ve belirsizleri kaydeder. */
async function denetle(page: Page, kip: string, ekran: string, tema: Tema) {
  // Sayfanın gerçekten istenen temada olduğundan emin ol (yanlış temada "geçmek" değersiz).
  await expect(page.locator('html')).toHaveAttribute('data-tema', tema);
  // Geçişler (transition) bitsin: gövde arka planı iki okumada aynı ve saydam değil.
  await expect
    .poll(async () => {
      const oku = () => page.evaluate(() => getComputedStyle(document.body).backgroundColor);
      const a = await oku();
      await page.evaluate(() => new Promise((c) => requestAnimationFrame(() => requestAnimationFrame(c))));
      return (await oku()) === a && a !== 'rgba(0, 0, 0, 0)' ? a : null;
    })
    .not.toBeNull();
  const bg = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
  govdeRenkleri[tema] ??= bg;
  expect(bg, 'aynı temada gövde rengi değişmemeli').toBe(govdeRenkleri[tema]);
  const sonuc = await new AxeBuilder({ page }).withRules(['color-contrast']).analyze();
  const dugum = (n: { target: unknown[] }) => n.target.map(String).join(' ');
  kayitlar.get(kip)!.push({
    ekran,
    tema,
    ihlal: sonuc.violations.reduce((t, v) => t + v.nodes.length, 0),
    belirsiz: sonuc.incomplete.reduce((t, v) => t + v.nodes.length, 0),
    belirsiz_dugumler: sonuc.incomplete.flatMap((v) => v.nodes.map(dugum)),
  });
  for (const v of sonuc.violations)
    for (const n of v.nodes) {
      const veri = (n.any[0]?.data ?? {}) as Record<string, unknown>;
      ihlalMetinleri.push(
        `[${ekran} / ${tema}] ${dugum(n)}: ön plan ${veri.fgColor}, arka plan ${veri.bgColor}, oran ${veri.contrastRatio} (gerekli ${veri.expectedContrastRatio}); ${n.html.slice(0, 160)}`,
      );
    }
}

type Kip = { ad: string; tema: Tema; sistemKoyu: boolean; dugme: boolean };
const KIPLER: Kip[] = [
  { ad: 'açık tema', tema: 'acik', sistemKoyu: false, dugme: false },
  { ad: 'koyu tema, tema düğmesiyle', tema: 'koyu', sistemKoyu: false, dugme: true },
  { ad: 'koyu tema, sistem ayarıyla ilk açılış', tema: 'koyu', sistemKoyu: true, dugme: false },
];

async function temayiKur(page: Page, kip: Kip, m: Metinler) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.emulateMedia({ colorScheme: kip.sistemKoyu ? 'dark' : 'light', reducedMotion: 'reduce' });
  await page.goto(htmlYolu);
  await expect(page.getByTestId('birakma-alani')).toBeVisible();
  // Dil ayarlar panelinin dil listesinden seçilir; seçim `localStorage`'da kalır, testin sonraki açılışları da o dilde.
  if (m === en) await dilSec(page, 'en');
  await expect(page.locator('html')).toHaveAttribute('lang', m === en ? 'en' : 'tr');
  if (kip.dugme) {
    const bgOnce = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    await ayarlariAc(page);
    await ayarlarPaneli(page).getByRole('button', { name: m.kabuk.koyu, exact: true }).click();
    await ayarlariKapat(page);
    await expect
      .poll(() => page.evaluate(() => getComputedStyle(document.body).backgroundColor))
      .not.toBe(bgOnce);
  }
}

const adim = async (page: Page, n: number) => expect(page).toHaveURL(new RegExp(`#adim-${n}$`));
const devam = (page: Page) => page.getByTestId('devam');

async function dosyaOku(page: Page, dosya: string | ReturnType<typeof xlsxDosyasi>, sure = 30_000) {
  await page.getByTestId('dosya-girdi').setInputFiles(dosya);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: sure });
}

async function olustur(page: Page) {
  await expect(devam(page)).toBeEnabled({ timeout: 60_000 });
  await devam(page).click();
  await adim(page, 5);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(/^(●|▲) /, { timeout: 60_000 });
}

/** 20 kişi, tek sayıdaki "Evet" gruplara eşit bölünemez: Sonuç'ta küçük fark (sonuc.spec.ts ile aynı). */
function kucukFarkDosyasi() {
  const satirlar: Hucre[][] = [['Kimlik', 'Sigara', 'S1', 'S2', 'S3', 'S4', 'S5']];
  for (let i = 0; i < 20; i++)
    satirlar.push([
      `K${String(i + 1).padStart(2, '0')}`,
      i % 4 === 0 ? 'Evet' : 'Hayır',
      ...[0, 1, 2, 3, 4].map((j) => ((i + 1) * (7 + 4 * j) + 3 * j) % 23),
    ]);
  return xlsxDosyasi('kucuk-fark.xlsx', satirlar);
}

async function yeniDosyayaGec(page: Page, m: Metinler) {
  await page.getByRole('button', { name: m.sonuc.yeniDosya }).click();
  await page.getByTestId('yeni-dosya-onayi').getByRole('button', { name: m.yeniDosyaOnayi.gec }).click();
  await adim(page, 1);
  await expect(page.getByTestId('birakma-alani')).toBeVisible();
}

/** Worker yapıcısı istisna atar: `WORKER_ACILAMADI` hata sınıfıdır, kutuda "Hata kodu" satırı var (hatalar.spec.ts). */
async function workerAcilamaz(page: Page) {
  await page.addInitScript(() => {
    (window as unknown as { Worker: unknown }).Worker = function Engelli() {
      throw new Error('Worker engellendi (test)');
    };
  });
}

const kacis = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
/** "▲ Bir bilgide küçük fark var" ya da "▲ N bilgide küçük fark var" (dilin metniyle). */
const kucukFarkHukmu = (m: Metinler) =>
  new RegExp(`^(${kacis(m.sonuc.birFark)}|${kacis(m.sonuc.cokFark(9)).replace('9', '\\d+')})$`);

const DURUMLAR = [tr, en].flatMap((m) => KIPLER.map((kip) => ({ m, kip })));

for (const { m, kip } of DURUMLAR) {
  const ingilizce = m === en;
  const kipAdi = ingilizce ? `${kip.ad}, English` : kip.ad;
  test(`kontrast: bütün kutulu ekranlar, ${kipAdi}`, async ({ page }, info) => {
    test.setTimeout(480_000);
    const t = kip.tema;
    const d = (a: string) => denetle(page, kipAdi, `${a} — ${kipAdi}`, t);
    const gelismis = () => page.locator('summary', { hasText: m.gruplar.gelismis }).click();
    const hassasiyet = (p: '0.05' | '0.001') =>
      page
        .getByRole('group', { name: m.gruplar.hassasiyetEtiketi })
        .getByRole('button', { name: m.gruplar.hassasiyetler[p].ad, exact: true })
        .click();
    const tohum = () => page.getByRole('textbox', { name: m.gruplar.tohumBasligi });
    const esitDagit = (baslik: string) =>
      page
        .locator(`[data-testid="bilgi-satiri"][data-baslik="${baslik}"]`)
        .getByRole('checkbox', { name: m.bilgiler.esitDagitEtiketi })
        .check();
    ihlalMetinleri.length = 0;
    kayitlar.set(kipAdi, []);
    try {
      await temayiKur(page, kip, m);

      // 1. Dosya
      await d('Dosya: boş ekran');
      // Ayarlar paneli açık (Görev 19c): tema düğmeleri, dil listesi.
      await ayarlariAc(page);
      await d('Dosya: ayarlar paneli açık');
      await ayarlariKapat(page);
      await page.getByTestId('dosya-girdi').setInputFiles({
        name: 'notlar.txt',
        mimeType: 'text/plain',
        buffer: Buffer.from('bu bir Excel dosyası değil'),
      });
      // OKUNAMADI yönlendirmedir (spec §7): kod satırı yok.
      await expect(page.getByTestId('dosya-hatasi')).toContainText(m.hata.metinler.OKUNAMADI);
      await d('Dosya: OKUNAMADI hata kutusu');

      await dosyaOku(page, belirsizDosya());
      await d('Dosya: dosya okunmuş kart');
      // 2. Bilgiler: ondalık sorusu (warning) ve çelişki (danger).
      await devam(page).click();
      await adim(page, 2);
      await expect(page.getByTestId('ayirici-sorusu')).toBeVisible();
      const celiski = page.getByTestId('hata-kutusu').filter({ hasText: m.hata.ondalikCeliski('Puan') });
      await expect(celiski).toBeVisible();
      await expect(celiski).toHaveClass(/bg-danger-bg/);
      await d('Bilgiler: ondalık ayırıcı sorusu (warning) ve çelişki (danger)');

      // İkinci düğme ondalık okunuştur ("12,5" / "12.5").
      await page.getByTestId('ayirici-sorusu').getByRole('button').nth(1).click();
      await page.getByRole('switch', { name: m.bilgiler.dengelensinEtiketi('Puan') }).click();
      await expect(devam(page)).toBeEnabled();
      await devam(page).click();
      await adim(page, 3);

      // 3. Gruplar: geçersiz ad (danger), Gelişmiş açık.
      await expect(devam(page)).toBeEnabled({ timeout: 30_000 });
      const birinciAd = page.getByRole('textbox', { name: m.gruplar.grupAdiEtiketi(0), exact: true });
      await birinciAd.fill(m.deger.atanmadi);
      await expect(page.getByTestId('ad-hatasi')).toBeVisible();
      await d('Gruplar: geçersiz grup adı (danger)');
      await birinciAd.fill(m.grup.varsayilanDeney);
      await gelismis();
      await expect(page.getByRole('group', { name: m.gruplar.eksikBasligi })).toBeVisible();
      await d('Gruplar: Gelişmiş açık');

      // 5. Sonuç: dengeli, rapor, tekrar uyarısı, yeni dosya onayı.
      await page.getByRole('button', { name: m.ortak.geri, exact: true }).click();
      await adim(page, 2);
      await page.getByRole('button', { name: m.ortak.geri, exact: true }).click();
      await adim(page, 1);
      await dosyaOku(page, TABAKALI);
      await devam(page).click();
      await adim(page, 2);
      await esitDagit('İl');
      await devam(page).click();
      await adim(page, 3);
      await gelismis();
      await tohum().fill('20261211');
      await olustur(page);
      await expect(page.getByRole('heading', { level: 1 })).toHaveText(m.sonuc.gruplarDengeli);
      await d('Sonuç: dengeli');
      await page.locator('summary', { hasText: m.sonuc.ayrintiliRapor }).click();
      await page.locator('summary', { hasText: m.grafik.ayrintiliGrafik }).click();
      await expect(page.getByTestId('love-satiri').first()).toBeVisible();
      await expect(page.getByTestId('rapor-tablosu')).toBeVisible();
      await d('Sonuç: ayrıntılı rapor açık (Love grafiği, tablo)');
      const apa = page.locator('#apa-tablosu');
      await apa.scrollIntoViewIfNeeded();
      await expect(apa.locator('#apa-tablosu-baslik')).toBeVisible();
      await expect(page.getByTestId('apa-tablo').locator('tbody tr').first()).toBeVisible();
      await expect(page.getByTestId('love-grafigi')).toBeVisible();
      await d('Sonuç: ayrıntılı rapor açık, APA tablosu');

      await page.getByRole('button', { name: m.sonuc.ayarlaraDon }).click();
      await adim(page, 3);
      await gelismis();
      await page.getByRole('button', { name: m.gruplar.yeniSayi }).click();
      await tohum().fill('20261213');
      await expect(page.getByTestId('tekrar-uyarisi')).toBeVisible();
      await d('Gruplar: tekrar uyarısı (warning)');
      await olustur(page);

      await page.getByRole('button', { name: m.sonuc.yeniDosya }).click();
      await expect(page.getByTestId('yeni-dosya-onayi')).toBeVisible();
      await d('Sonuç: yeni dosya onayı');
      await page.getByTestId('yeni-dosya-onayi').getByRole('button', { name: m.yeniDosyaOnayi.gec }).click();
      await adim(page, 1);

      // Küçük fark (warning rozetleri).
      await dosyaOku(page, kucukFarkDosyasi());
      await devam(page).click();
      await adim(page, 2);
      await devam(page).click();
      await adim(page, 3);
      await gelismis();
      await hassasiyet('0.05');
      await tohum().fill('20261211');
      await olustur(page);
      await expect(page.getByRole('heading', { level: 1 })).toHaveText(kucukFarkHukmu(m));
      await d('Sonuç: küçük fark (warning rozetleri)');
      await page.locator('summary', { hasText: m.sonuc.ayrintiliRapor }).click();
      await expect(page.getByTestId('ozet-satiri').first()).toBeVisible();
      await d('Sonuç: küçük fark, ayrıntılı rapor açık, grafik özeti');
      await page.locator('summary', { hasText: m.grafik.ayrintiliGrafik }).click();
      await expect(page.getByTestId('love-satiri').first()).toBeVisible();
      await d('Sonuç: küçük fark, ayrıntılı rapor açık');

      // Uyarı listesi kodlarıyla (TABAKALAMA_KAPALI): her seçenekte yalnız 2 kişi.
      await yeniDosyayaGec(page, m);
      const kod: Hucre[][] = [['Kimlik', 'Yaş', 'Kod']];
      for (let k = 0; k < 20; k++) kod.push([`K${String(k + 1).padStart(3, '0')}`, 20 + ((k * 7) % 30), `S${Math.floor(k / 2)}`]);
      await dosyaOku(page, xlsxDosyasi('tabakalama-kapali.xlsx', kod));
      await devam(page).click();
      await adim(page, 2);
      await esitDagit('Kod');
      await devam(page).click();
      await adim(page, 3);
      await expect(devam(page)).toBeEnabled({ timeout: 30_000 });
      await page.getByRole('spinbutton', { name: m.gruplar.grupSayisiEtiketi(0) }).fill('5');
      await page.getByRole('spinbutton', { name: m.gruplar.grupSayisiEtiketi(1) }).fill('5');
      await gelismis();
      await hassasiyet('0.05');
      await tohum().fill('20261212');
      await olustur(page);
      const kodSatiri = page.locator('[data-testid="durum-satiri"][data-baslik="Kod"]');
      const uyariRozeti = kodSatiri.getByText(m.sonuc.orantiliDagitilamadi);
      await expect(uyariRozeti).toBeVisible();
      await expect(uyariRozeti).toHaveClass(/bg-warning-bg/);
      await expect(uyariRozeti).toHaveClass(/text-warning/);
      await d('Sonuç: uyarı (warning) durum satırı');
      await page.locator('summary', { hasText: m.sonuc.ayrintiliRapor }).click();
      await expect(page.getByTestId('uyari-listesi')).toContainText('TABAKALAMA_KAPALI');
      await d('Sonuç: ayrıntılı rapor açık, uyarı listesi kodlarıyla');

      // Şablonla kimlik çakışması: şablon bandı (info) ve kimlik sorusu (warning).
      await page.goto(htmlYolu);
      await expect(page.getByTestId('birakma-alani')).toBeVisible();
      await page.getByTestId('sablon-girdi').setInputFiles(SURUM_SONUCU);
      await expect(page.getByTestId('sablon-durumu')).toBeVisible();
      await dosyaOku(page, kimlikDosyasi(true));
      await d('Dosya: dosya okunmuş kart (şablonlu)');
      await devam(page).click();
      await adim(page, 2);
      await expect(page.getByTestId('kimlik-sorusu')).toBeVisible();
      await expect(page.getByTestId('sablon-bandi')).toBeVisible();
      await d('Bilgiler: şablon bandı (info) ve kimlik sorusu (warning)');

      // 4. Oluşturuluyor: kurulum aşaması (büyük girdi; globalSetup üretir).
      await page.goto(htmlYolu);
      await expect(page.getByTestId('birakma-alani')).toBeVisible();
      const yol = process.env.EQUISET_IPTAL_YOL;
      const iptalTohumu = process.env.EQUISET_IPTAL_TOHUM;
      expect(yol && iptalTohumu, 'globalSetup iptal girdisini üretmeli').toBeTruthy();
      await dosyaOku(page, yol!, 120_000);
      await devam(page).click();
      await adim(page, 2);
      await devam(page).click();
      await adim(page, 3);
      await expect(devam(page)).toBeEnabled({ timeout: 120_000 });
      await gelismis();
      await hassasiyet('0.001');
      await tohum().fill(iptalTohumu!);
      await devam(page).click();
      await adim(page, 4);
      await expect(page.getByTestId('asama')).toHaveText(m.olusturuluyor.hazirlaniyor);
      await d('Oluşturuluyor: kurulum aşaması');
      await page.getByRole('button', { name: m.ortak.iptal, exact: true }).click();
      await adim(page, 3);

      // Hata sınıfı kutu "Hata kodu" satırıyla (Görev 9 m4): kod satırı da kutunun renginde denetlenir.
      // Worker engeli bu sayfada kalıcıdır; testin son adımıdır.
      await workerAcilamaz(page);
      await page.goto(htmlYolu);
      const hataKutusu = page.getByTestId('hata-kutusu').filter({ hasText: m.hata.metinler.WORKER_ACILAMADI });
      await expect(hataKutusu.getByTestId('hata-kodu')).toHaveText(m.hataKutusu.hataKodu('WORKER_ACILAMADI'));
      await d('Dosya: hata sınıfı kutu, Hata kodu satırı (WORKER_ACILAMADI)');
    } finally {
      kaydet(info.project.name, info.config.rootDir);
    }
    expect(kayitlar.get(kipAdi), `${kipAdi}: denetlenen durum sayısı`).toHaveLength(BEKLENEN_DURUM);
    if (govdeRenkleri.acik && govdeRenkleri.koyu)
      expect(govdeRenkleri.acik, 'açık ve koyu gövde arka planı farklı olmalı').not.toBe(govdeRenkleri.koyu);
    expect(ihlalMetinleri, 'color-contrast ihlali olmamalı').toEqual([]);
  });
}
