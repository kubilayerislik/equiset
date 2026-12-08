// Ortak e2e fikstürü: ağ yasağı (yönlendirici), CSP ihlalleri ve sayfa hataları.
// Denetimler fikstürün sökülme aşamasında her test için çalışır; testler atlayamaz.
import { test as temel, expect } from '@playwright/test';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

declare global {
  interface Window {
    __cspIhlalleri?: { yonerge: string; engellenen: string }[];
  }
}

const buDizin = path.dirname(fileURLToPath(import.meta.url));
export const htmlYolu =
  'file://' + path.resolve(buDizin, '..', 'dist', 'equiset-v0.0.1.html');

const IZINLI = ['file:', 'blob:', 'data:'];

type Denetim = { istekler: string[]; hatalar: string[] };

export const test = temel.extend<{ denetim: Denetim }>({
  denetim: [
    async ({ context, page }, use) => {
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
      const ihlaller = await page.evaluate(() => window.__cspIhlalleri ?? []);
      expect(ihlaller, 'CSP ihlali olmamalı').toEqual([]);
      expect(hatalar, 'sayfa hatası olmamalı').toEqual([]);
    },
    { auto: true },
  ],
});

export { expect };
