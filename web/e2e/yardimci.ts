// Ortak e2e fikstürü: ağ yasağı (yönlendirici), CSP ihlalleri ve sayfa hataları.
// Denetimler fikstürün sökülme aşamasında her test için çalışır; testler atlayamaz.
import { test as temel, expect, type Page } from '@playwright/test';
import { fileURLToPath } from 'node:url';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { en } from '../src/metin/en';
import { tr } from '../src/metin/tr';

declare global {
  interface Window {
    __cspIhlalleri?: { yonerge: string; engellenen: string }[];
  }
}

const buDizin = path.dirname(fileURLToPath(import.meta.url));
// Dosya adı derlemeyle aynı tek kaynaktan gelir (crates/core/Cargo.toml [package] version;
// vite.config.ts ve check-dist.mjs de bunu okur); sürüm yükseltilince elle değişmez.
const cekirdekToml = readFileSync(path.resolve(buDizin, '..', '..', 'crates', 'core', 'Cargo.toml'), 'utf8');
const surumEslesme = cekirdekToml.match(/^version\s*=\s*"([^"]+)"/m);
if (!surumEslesme) throw new Error('crates/core/Cargo.toml içinde [package] version bulunamadı');
const surum = surumEslesme[1];
export const htmlYolu =
  'file://' + path.resolve(buDizin, '..', 'dist', `equiset-v${surum}.html`);

const IZINLI = ['file:', 'blob:', 'data:'];

type Denetim = { istekler: string[]; hatalar: string[] };

export const test = temel.extend<{ denetim: Denetim; beklenenCspIhlali: string | null }>({
  // Yalnız ağ yasağının negatif denetimi için: o test `test.use({ beklenenCspIhlali: 'connect-src' })`
  // ile tek bir yönergeyi bildirir. Varsayılan null: diğer tüm testlerde hiçbir ihlale izin yoktur.
  beklenenCspIhlali: [null, { option: true }],
  denetim: [
    async ({ context, page, beklenenCspIhlali }, use) => {
      const istekler: string[] = [];
      const hatalar: string[] = [];

      await context.route('**/*', async (route) => {
        const url = route.request().url();
        if (IZINLI.some((onek) => url.startsWith(onek))) {
          await route.continue();
        } else {
          istekler.push(url);
          await route.abort();
        }
      });
      await context.routeWebSocket('**/*', async (ws) => {
        istekler.push(ws.url());
        await ws.close();
      });
      await context.addInitScript(() => {
        window.__cspIhlalleri = [];
        document.addEventListener('securitypolicyviolation', (e) => {
          window.__cspIhlalleri!.push({
            yonerge: e.violatedDirective,
            engellenen: e.blockedURI,
          });
        });
      });
      page.on('pageerror', (h) => hatalar.push(String(h)));

      await use({ istekler, hatalar });

      // Sökülme: her test için zorunlu denetimler.
      expect(istekler, 'ağ isteği yapılmamalı').toEqual([]);
      // Testin kapattığı sayfanın kaydı okunamaz; o test CSP kaydını kapatmadan önce kendisi denetler.
      const ihlaller = page.isClosed() ? [] : await page.evaluate(() => window.__cspIhlalleri ?? []);
      if (beklenenCspIhlali === null) {
        expect(ihlaller, 'CSP ihlali olmamalı').toEqual([]);
      } else {
        // Bildirilen yönerge en az bir kez ihlal edilmeli; başka hiçbir yönerge ihlal edilmemeli.
        expect(ihlaller.length, `beklenen ${beklenenCspIhlali} ihlali kaydedilmeli`).toBeGreaterThan(0);
        for (const i of ihlaller) {
          expect(i.yonerge, 'yalnız bildirilen yönerge ihlal edilebilir').toMatch(
            new RegExp(`^${beklenenCspIhlali}\\b`),
          );
        }
      }
      expect(hatalar, 'sayfa hatası olmamalı').toEqual([]);
    },
    { auto: true },
  ],
});

export { expect };

/** Üst çubuğun sağındaki ayarlar (çark) düğmesi ve paneli (Görev 19c; proje sahibi, 30 Aralık 2026). */
export const ayarlarDugmesi = (page: Page) => page.getByTestId('ayarlar-dugmesi');
export const ayarlarPaneli = (page: Page) => page.getByTestId('ayarlar-paneli');

/** Ayarlar panelini (kapalıysa) çark düğmesiyle açar. */
export async function ayarlariAc(page: Page) {
  const dugme = ayarlarDugmesi(page);
  if ((await dugme.getAttribute('aria-expanded')) !== 'true') await dugme.click();
  await expect(dugme).toHaveAttribute('aria-expanded', 'true');
  await expect(ayarlarPaneli(page)).toBeVisible();
}

/** Ayarlar panelini Escape ile kapatır. */
export async function ayarlariKapat(page: Page) {
  await page.keyboard.press('Escape');
  await expect(ayarlarDugmesi(page)).toHaveAttribute('aria-expanded', 'false');
  await expect(ayarlarPaneli(page)).toBeHidden();
}

/** Arayüz dilini ayarlar panelindeki açılır listeden seçer; panel sonra kapanır. */
export async function dilSec(page: Page, kod: 'tr' | 'en') {
  await ayarlariAc(page);
  await ayarlarPaneli(page).getByRole('combobox').selectOption(kod);
  await expect(page.locator('html')).toHaveAttribute('lang', kod);
  await ayarlariKapat(page);
}

/** Temayı ayarlar panelinden seçer (ilk düğme Açık, ikincisi Koyu; adlar dile göre); panel sonra kapanır. */
export async function temaSec(page: Page, tema: 'acik' | 'koyu') {
  await ayarlariAc(page);
  const dugme = ayarlarPaneli(page).getByRole('group').getByRole('button').nth(tema === 'acik' ? 0 : 1);
  await dugme.click();
  await expect(dugme).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('html')).toHaveAttribute('data-tema', tema);
  await ayarlariKapat(page);
}

/**
 * Sonucu atamaya bağlı e2e testlerinin sabit başlangıç sayısı (Görev 29). Tohumsuz test her
 * koşuda başka bir atama görür; Görev 27'de bir satırın ▲ alıp almaması koşudan koşuya değişti.
 */
export const SABIT_TOHUM = '20261211';

/** Gruplar'da Gelişmiş'i (kapalıysa) açar ve başlangıç sayısını yazar; başka ayara dokunmaz. */
export async function sabitTohum(page: Page, tohum = SABIT_TOHUM) {
  const gelismis = page.locator('details', { has: page.locator('summary', { hasText: 'Gelişmiş' }) });
  if ((await gelismis.getAttribute('open')) === null) await gelismis.locator('summary').click();
  await page.getByRole('textbox', { name: 'Başlangıç sayısı' }).fill(tohum);
  await expect(page.getByRole('textbox', { name: 'Başlangıç sayısı' })).toHaveValue(tohum);
}

/**
 * Geniş yazı tipi emülasyonu: Linux CI'daki yedek yazı tipleri macOS'tan geniştir; yerelde de
 * taşmayı yakalamak için bütün yazıları geniş bir yazı tipine zorlar.
 */
export async function genisYaziTipi(page: Page) {
  await page.addStyleTag({ content: '*{font-family: Verdana, "DejaVu Sans", sans-serif !important}' });
}

/**
 * Ekranda görünen metinler: görünür metin düğümleri, görünür öğelerin `aria-label`, `title`,
 * `placeholder`, `alt` öznitelikleri, metin kutularının değerleri ve belge başlığı. `lang`'ı
 * sayfanınkinden başka bir dil olan alt ağaçlar (ör. dil düğmesindeki "Türkçe", Türkçe APA
 * önizlemesi) atlanır: o metin bilerek o dildedir.
 */
async function gorunurMetinler(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const sayfaDili = (document.documentElement.lang || '').toLowerCase().slice(0, 2);
    const baskaDilde = (el: Element) =>
      (el.closest('[lang]')?.getAttribute('lang') ?? '').toLowerCase().slice(0, 2) !== sayfaDili;
    const gorunur = (el: Element) => el.checkVisibility({ visibilityProperty: true });
    // Önekler Türkçe harfsiz: denetimin kendisi Türkçe harf aramaktadır.
    const metinler: string[] = [`[document.title] ${document.title}`];
    const gezgin = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    for (let d = gezgin.nextNode(); d; d = gezgin.nextNode()) {
      const metin = d.textContent?.trim();
      const ust = d.parentElement;
      if (!metin || !ust || ust.closest('script, style')) continue;
      if (baskaDilde(ust) || !gorunur(ust)) continue;
      metinler.push(metin);
    }
    for (const el of document.body.querySelectorAll('*')) {
      if (baskaDilde(el) || !gorunur(el)) continue;
      for (const a of ['aria-label', 'title', 'placeholder', 'alt']) {
        const v = el.getAttribute(a)?.trim();
        if (v) metinler.push(`[${a}] ${v}`);
      }
      if ((el instanceof HTMLInputElement && el.type !== 'file') || el instanceof HTMLTextAreaElement) {
        if (el.value.trim()) metinler.push(`[value] ${el.value.trim()}`);
      }
    }
    return metinler;
  });
}

const TURKCE_HARF = /[çğıİöşüÇĞÖŞÜ]/;
/**
 * Türkçe sayı biçimleri: virgüllü ondalık (APA'nın sıfırsız ",045"'i dahil), önde yüzde işareti,
 * "bin"/"milyon", "sn". İngilizce binlik ayırıcı ("1,234") eşleşmez.
 */
const TURKCE_SAYI = [
  /\d,\d{1,2}(?!\d)/,
  /(^|[^\d,.])0,\d/,
  /(^|[\s(=<>])[<>]?,\d/,
  /%\s?\d/,
  /\d (bin|milyon)\b/,
  /\d sn\b/,
];

/** Bir metin kümesinin bütün metinleri: dizeler ve birkaç örnek argümanla çağrılan kalıplar. */
function kumeMetinleri(o: unknown, out: string[] = []): string[] {
  if (typeof o === 'string') out.push(o);
  else if (typeof o === 'function') {
    for (const args of [[], ['X'], ['X', 'Y'], [2], [2, 3], ['X', 2], [2, 'X']]) {
      try {
        const r: unknown = (o as (...a: unknown[]) => unknown)(...args);
        if (typeof r === 'string') out.push(r);
      } catch {
        // Bu argümanlarla çağrılamayan kalıp; öteki denemeler yeter.
      }
    }
  } else if (Array.isArray(o)) o.forEach((x) => kumeMetinleri(x, out));
  else if (o && typeof o === 'object') Object.values(o).forEach((x) => kumeMetinleri(x, out));
  return out;
}

/** Metnin sözcükleri: harf dizileri, en az 4 harf. */
const sozcukler = (s: string) => s.split(/\P{L}+/u).filter((w) => [...w].length >= 4);

/**
 * Türkçe metin kümesine özgü sözcükler (gözden geçirme M5; proje sahibi, 2 Ocak 2027): `tr`'nin
 * bütün metinlerinin sözcüklerinden `en`'de de geçenler çıkarılır. Türkçe harf aramasına dayanmaz:
 * "Bilgiler", "Gruplar", "Sonuç" gibi sözcüklerin ASCII olanları da ("Dosya", "Tabaka") kümededir.
 */
const TURKCEYE_OZGU: ReadonlySet<string> = (() => {
  const ingilizce = new Set(kumeMetinleri(en).flatMap(sozcukler));
  return new Set(kumeMetinleri(tr).flatMap(sozcukler).filter((w) => !ingilizce.has(w)));
})();

/**
 * İngilizce ekranda Türkçe kalıntı denetimi (Görev 15; gözden geçirme M5): görünen hiçbir metinde
 * Türkçe harf, Türkçe sayı biçimi (dil verilmeden çağrılan biçimlendirme işlevlerinin izi; Görev 8
 * M3) ve Türkçe metin kümesine özgü bir sözcük (`TURKCEYE_OZGU`) yoktur. Kullanıcı verisi hariç
 * tutulmaz; çağıran İngilizce başlıklı ve değerli bir dosya kullanır. Donmuş adlar (Missing, Other,
 * …) İngilizce ekranda İngilizce yazılır.
 */
export async function ingilizceEkranDenetle(page: Page, ekran: string) {
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  const metinler = await gorunurMetinler(page);
  const harfli = metinler.filter((t) => TURKCE_HARF.test(t));
  const sayili = metinler.filter((t) => TURKCE_SAYI.some((d) => d.test(t)));
  const sozcuklu = metinler.filter((t) => sozcukler(t).some((w) => TURKCEYE_OZGU.has(w)));
  // Yumuşak: bir koşuda bütün ekranların bulguları birlikte görünür; test yine düşer.
  expect.soft(harfli, `${ekran}: İngilizce ekranda Türkçe harf`).toEqual([]);
  expect.soft(sayili, `${ekran}: İngilizce ekranda Türkçe sayı biçimi`).toEqual([]);
  expect.soft(sozcuklu, `${ekran}: İngilizce ekranda Türkçe metin kümesinin sözcüğü`).toEqual([]);
  expect(metinler.length, `${ekran}: denetlenen metin sayısı`).toBeGreaterThan(5);
}
/** Sayfa genişliği ve sağ kenarı pencereyi aşan öğeler (hata iletisi için). */
export async function tasmaOlc(page: Page) {
  return page.evaluate(() => {
    const pencere = window.innerWidth;
    const tasanlar = [...document.querySelectorAll('body *')]
      .filter((el) => el.getBoundingClientRect().right > pencere + 0.5 && el.getBoundingClientRect().width > 0)
      // Kendi içinde kayan kaplar (overflow-x: auto/scroll) sayfa genişliğini etkilemez.
      .filter((el) => {
        for (let a = el.parentElement; a && a !== document.body; a = a.parentElement) {
          if (/auto|scroll/.test(getComputedStyle(a).overflowX)) return false;
        }
        return true;
      })
      .slice(0, 12)
      .map((el) => {
        const k = el.getBoundingClientRect();
        return `${el.tagName.toLowerCase()}[${el.getAttribute('data-testid') ?? ''}] sağ=${k.right.toFixed(1)} genişlik=${k.width.toFixed(1)} "${(el.textContent ?? '').slice(0, 20)}"`;
      });
    return { sayfa: document.documentElement.scrollWidth, pencere, tasanlar };
  });
}
