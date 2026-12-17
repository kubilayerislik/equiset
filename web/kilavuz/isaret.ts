// Kılavuz görsellerindeki numaralı işaretler (tasarım §7.2): yalnız görüntü alınırken sayfaya eklenen
// mutlak konumlu daireler. Uygulama kodu değişmez. CSP satır içi `<style>` bloklarını engellediği için
// biçim yalnız CSSOM (`element.style`) ile verilir.
import type { Page } from '@playwright/test';

/**
 * `secici`: Playwright seçicisi (CSS ya da `role=`, `:has-text`, `>> nth=` vb.); tam bir öğeyle
 * eşleşmelidir, değilse hata (sessizce ilki seçilmez).
 * `yer`: dairenin öğeye göre yeri; varsayılan `sol-ust` (merkez öğenin sol üst köşesinde). `sol` ve
 * `sag` öğenin yanında, dikeyde ortada; `ust` öğenin sol başının hemen üstünde. Bunlar öğeyle örtüşmez.
 */
export type Isaret = { secici: string; numara: number; yer?: 'sol-ust' | 'sol' | 'sag' | 'ust' };

const CAP = 24;
/**
 * Kart sınırına kırpılan görüntülerde daire (`enSol`): kartın sol dolgusu (22 px) içine sığması için
 * 20 px; böylece dairenin sağ kenarı karttaki metne değmez.
 */
const KART_CAP = 20;

/**
 * `enSol`: verilirse daire hiçbir zaman bu belge x'inin soluna taşmaz (kart sınırına kırpılan
 * görüntülerde dairenin kartın içinde kalması için); gerekirse daire öğeye doğru kayar.
 */
export async function isaretKoy(page: Page, isaretler: Isaret[], enSol?: number): Promise<void> {
  for (const i of isaretler) {
    const hedef = page.locator(i.secici);
    const adet = await hedef.count();
    if (adet !== 1) {
      throw new Error(`işaret ${i.numara}: seçici tam bir öğe bulmalı, ${adet} buldu: ${i.secici}`);
    }
    const kutu = await hedef.boundingBox();
    if (!kutu) throw new Error(`işaret ${i.numara}: öğe görünür değil: ${i.secici}`);
    let x: number;
    let y: number;
    switch (i.yer ?? 'sol-ust') {
      case 'sol':
        x = kutu.x - CAP / 2 - 4;
        y = kutu.y + kutu.height / 2;
        break;
      case 'sag':
        x = kutu.x + kutu.width + CAP / 2 + 6;
        y = kutu.y + kutu.height / 2;
        break;
      case 'ust':
        x = kutu.x + CAP / 2;
        y = kutu.y - CAP / 2 - 4;
        break;
      default:
        x = kutu.x;
        y = kutu.y;
    }
    if (enSol !== undefined) {
      const kayma = await page.evaluate(() => window.scrollX);
      x = Math.max(x, enSol - kayma + KART_CAP / 2);
    }
    const cap = enSol !== undefined ? KART_CAP : CAP;
    await page.evaluate(
      ({ numara, x, y, cap }) => {
        const d = document.createElement('div');
        d.setAttribute('data-kilavuz-isaret', String(numara));
        d.setAttribute('aria-hidden', 'true');
        d.textContent = String(numara);
        const renk = getComputedStyle(document.documentElement).getPropertyValue('--accent').trim();
        const s = d.style;
        s.position = 'absolute';
        s.left = `${x + window.scrollX - cap / 2}px`;
        s.top = `${y + window.scrollY - cap / 2}px`;
        s.width = `${cap}px`;
        s.height = `${cap}px`;
        s.borderRadius = '50%';
        s.background = renk;
        s.color = '#FFFFFF';
        s.boxShadow = '0 0 0 2px #FFFFFF';
        s.font = `700 ${cap < 24 ? 12 : 13}px/${cap}px -apple-system, system-ui, sans-serif`;
        s.textAlign = 'center';
        s.pointerEvents = 'none';
        s.zIndex = '2147483647';
        s.margin = '0';
        s.padding = '0';
        s.boxSizing = 'border-box';
        document.body.appendChild(d);
      },
      { numara: i.numara, x, y, cap },
    );
  }
}

export async function isaretleriKaldir(page: Page): Promise<void> {
  await page.evaluate(() => {
    for (const d of document.querySelectorAll('[data-kilavuz-isaret]')) d.remove();
  });
}
