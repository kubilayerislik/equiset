// Ortak e2e fikstürü: ağ yasağı (yönlendirici), CSP ihlalleri ve sayfa hataları.
// Denetimler fikstürün sökülme aşamasında her test için çalışır; testler atlayamaz.
import { test as temel, expect } from '@playwright/test';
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
