// Worker'ın hazır olma süresi: her motorda sayfa 5 kez açılır, ortanca kaydedilir. Eşik yok.
import fs from 'node:fs';
import path from 'node:path';
import { test, expect, htmlYolu } from './yardimci';

const OLCUM_SAYISI = 5;

test('Worker hazır olma süresi ölçülür ve kaydedilir', async ({ page }, testInfo) => {
  const sureler: number[] = [];
  for (let i = 0; i < OLCUM_SAYISI; i++) {
    await page.goto(htmlYolu);
    await page.waitForFunction(() => performance.getEntriesByName('equiset-wasm-hazir').length === 1);
    const ms = await page.evaluate(() => {
      const b = performance.getEntriesByName('equiset-baslangic');
      const h = performance.getEntriesByName('equiset-wasm-hazir');
      return b.length === 1 && h.length === 1 ? h[0].startTime - b[0].startTime : NaN;
    });
    expect(Number.isFinite(ms)).toBe(true);
    expect(ms).toBeGreaterThan(0);
    sureler.push(ms);
  }
  const sirali = [...sureler].sort((a, b) => a - b);
  const ortanca = sirali[Math.floor(sirali.length / 2)];
  const motor = testInfo.project.name;
  const dizin = path.resolve(testInfo.config.rootDir, '..', 'test-results', 'olcumler');
  fs.mkdirSync(dizin, { recursive: true });
  const kayit = { motor, ms: ortanca, olcum_sayisi: OLCUM_SAYISI, ortanca_ms: ortanca };
  fs.writeFileSync(path.join(dizin, `hazir-${motor}.json`), JSON.stringify(kayit, null, 2) + '\n');
});
