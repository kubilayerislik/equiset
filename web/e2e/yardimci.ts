// Ortak e2e fikstürü: ağ yasağı (yönlendirici), CSP ihlalleri ve sayfa hataları.
// Denetimler fikstürün sökülme aşamasında her test için çalışır; testler atlayamaz.
import { test as temel, expect, type Page } from '@playwright/test';
import { fileURLToPath } from 'node:url';
import { readFileSync } from 'node:fs';
import path from 'node:path';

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
