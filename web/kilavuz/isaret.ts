// Kılavuz görsellerindeki numaralı işaretler (tasarım §7.2): yalnız görüntü alınırken sayfaya eklenen
// mutlak konumlu daireler (SVG; kenarı tam piksele yuvarlanmaz). Uygulama kodu değişmez. CSP satır içi
// `<style>` bloklarını engellediği için biçim öznitelikle ve CSSOM (`element.style`) ile verilir.
import type { Page } from '@playwright/test';
import type { Png, Renk } from './kenar.ts';

/**
 * `secici`: Playwright seçicisi (CSS ya da `role=`, `:has-text`, `>> nth=` vb.); tam bir öğeyle
 * eşleşmelidir, değilse hata (sessizce ilki seçilmez).
 * `yer`: dairenin öğeye göre yeri; varsayılan `sol-ust` (merkez öğenin sol üst köşesinde). `sol` ve
 * `sag` öğenin yanında, dikeyde ortada; `ust` öğenin sol başının hemen üstünde. Bunlar öğeyle örtüşmez.
 */
export type Isaret = { secici: string; numara: number; yer?: 'sol-ust' | 'sol' | 'sag' | 'ust' };

/**
 * İşaret dairelerinin baskıdaki çapı (pt); bütün görsellerde aynı. Metindeki ①②③ 10,8 puntodur; 9, kartın
 * sol dolgusuna (22 css px) en küçük ölçekli görselde de (sonuc-apa: 0,418 pt/px, 9,2 pt) sığan tam değerdir.
 */
export const ISARET_CAPI = 9;
/** Çapa göre: rakamın yazı boyu (9 puntoda 6,1 punto), beyaz hale ve öğeyle daire arasındaki boşluklar. */
const RAKAM = 0.68;
const HALE = 1 / 12;
const SOL_BOSLUK = 1 / 6;
const SAG_BOSLUK = 1 / 4;
/** Ölçülen çapın sabitten izin verilen sapması. */
const CAP_TOLERANSI = 0.02;

/** Bir görseldeki işaretlerin CSS piksel ölçüleri. */
export type IsaretOlculeri = { cap: number; yazi: number; hale: number; solBosluk: number; sagBosluk: number };

/** `baskiGenisligi` (pt) genişlikte basılacak, `cssGenislik` (px) genişliğinde kırpılan görselin işaret ölçüleri. */
export function isaretOlculeri(baskiGenisligi: number, cssGenislik: number): IsaretOlculeri {
  if (!(baskiGenisligi > 0) || !(cssGenislik > 0)) {
    throw new Error(`işaret ölçüsü: geçersiz genişlik (${baskiGenisligi} pt, ${cssGenislik} px)`);
  }
  const cap = ISARET_CAPI / (baskiGenisligi / cssGenislik);
  return { cap, yazi: cap * RAKAM, hale: cap * HALE, solBosluk: cap * SOL_BOSLUK, sagBosluk: cap * SAG_BOSLUK };
}

/** Görseldeki işaretlerin basılan çapları (pt): biri sabitten %2'den çok saparsa ya da hiç işaret yoksa hata verir. */
export function caplariDenetle(ad: string, caplar: { numara: number; basilan: number }[]): void {
  if (caplar.length === 0) throw new Error(`${ad}: görselde işaret yok; çap ölçülemedi`);
  for (const { numara, basilan } of caplar) {
    if (!(Math.abs(basilan / ISARET_CAPI - 1) <= CAP_TOLERANSI)) {
      throw new Error(`${ad}: işaret ${numara} baskıda ${basilan.toFixed(2)} pt; ${ISARET_CAPI} pt olmalı (±%2)`);
    }
  }
}

/**
 * PNG'de `merkez`deki dairenin yatay çapı (piksel, kesirli). Merkez satırında iki yandan içe doğru ilk
 * dolu piksel aranır; kenar pikselinin `renk`e yakınlığı dairenin o pikseldeki payıdır. Ortadaki beyaz
 * rakam ölçüme girmez. `azami`: aramanın başladığı yarıçap (halenin içi, dairenin dışı).
 */
export function daireCapi(png: Png, merkez: { x: number; y: number }, azami: number, renk: Renk): number {
  const y = Math.floor(merkez.y);
  /** Beyazla `renk` arasında pikselin yeri (0: beyaz, 1: renk). */
  const pay = (x: number): number => {
    let carpim = 0;
    let boy = 0;
    for (let k = 0; k < 3; k++) {
      const yon = (renk[k] as number) - 255;
      carpim += ((png.veri[(y * png.genislik + x) * png.kanal + k] as number) - 255) * yon;
      boy += yon * yon;
    }
    return Math.min(1, Math.max(0, carpim / boy));
  };
  const kenar = (yon: 1 | -1): number => {
    let toplam = 0;
    for (let x = Math.floor(merkez.x - yon * azami); yon * (merkez.x - x) > 0; x += yon) {
      if (x < 0 || x >= png.genislik) continue;
      const p = pay(x);
      if (p > 0.98) return (yon === 1 ? x : x + 1) - yon * toplam;
      // Halenin ve zeminin ton farkı (%5'ten az) sayılmaz.
      toplam = p > 0.05 ? toplam + p : 0;
    }
    throw new Error(`daire bulunamadı: merkez ${merkez.x}, ${merkez.y}`);
  };
  return kenar(-1) - kenar(1);
}

export type MetinKutusu = { metin: string; x1: number; y1: number; x2: number; y2: number };

/** `d` dairesinin üzerine geldiği metinler. Boş `kutular` hatadır: metinler toplanamamış demektir. */
export function ortulenMetinler(d: { x: number; y: number; r: number }, kutular: MetinKutusu[]): string[] {
  if (kutular.length === 0) throw new Error('işaret denetimi: sayfada metin kutusu yok');
  return kutular
    .filter((k) => {
      const dx = Math.max(k.x1 - d.x, 0, d.x - k.x2);
      const dy = Math.max(k.y1 - d.y, 0, d.y - k.y2);
      return Math.hypot(dx, dy) < d.r;
    })
    .map((k) => k.metin);
}

export type IsaretYeri = { numara: number; x: number; y: number };

/**
 * `enSol`: verilirse daire hiçbir zaman bu belge x'inin soluna taşmaz (kart sınırına kırpılan
 * görüntülerde dairenin kartın içinde kalması için); gerekirse daire öğeye doğru kayar.
 * Dairelerin merkezlerini (belge koordinatı, CSS px) döndürür.
 */
export async function isaretKoy(
  page: Page,
  isaretler: Isaret[],
  olcu: IsaretOlculeri,
  enSol?: number,
): Promise<IsaretYeri[]> {
  const { cap, solBosluk, sagBosluk } = olcu;
  const yerler: IsaretYeri[] = [];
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
        x = kutu.x - cap / 2 - solBosluk;
        y = kutu.y + kutu.height / 2;
        break;
      case 'sag':
        x = kutu.x + kutu.width + cap / 2 + sagBosluk;
        y = kutu.y + kutu.height / 2;
        break;
      case 'ust':
        x = kutu.x + cap / 2;
        y = kutu.y - cap / 2 - solBosluk;
        break;
      default:
        x = kutu.x;
        y = kutu.y;
    }
    const kayma = await page.evaluate(() => ({ x: window.scrollX, y: window.scrollY }));
    x += kayma.x;
    y += kayma.y;
    if (enSol !== undefined) x = Math.max(x, enSol + cap / 2);
    yerler.push({ numara: i.numara, x, y });
    await page.evaluate(
      ({ numara, x, y, o }) => {
        const ekle = (ust: Element, ad: string, oz: Record<string, string | number>): SVGElement => {
          const e = document.createElementNS('http://www.w3.org/2000/svg', ad) as SVGElement;
          for (const [k, v] of Object.entries(oz)) e.setAttribute(k, String(v));
          ust.appendChild(e);
          return e;
        };
        const renk = getComputedStyle(document.documentElement).getPropertyValue('--accent').trim();
        const orta = o.cap / 2;
        const svg = ekle(document.body, 'svg', {
          'data-kilavuz-isaret': numara, 'aria-hidden': 'true', width: o.cap, height: o.cap,
        });
        const s = svg.style;
        s.position = 'absolute';
        s.left = `${x - orta}px`;
        s.top = `${y - orta}px`;
        s.overflow = 'visible';
        s.pointerEvents = 'none';
        s.zIndex = '2147483647';
        ekle(svg, 'circle', { cx: orta, cy: orta, r: orta + o.hale, fill: '#FFFFFF' });
        ekle(svg, 'circle', { cx: orta, cy: orta, r: orta, fill: renk });
        const yazi = `700 ${o.yazi}px -apple-system, system-ui, sans-serif`;
        // Rakam, satır kutusuna göre değil kendi yüksekliğine göre ortalanır.
        const c = document.createElement('canvas').getContext('2d') as CanvasRenderingContext2D;
        c.font = yazi;
        const m = c.measureText('0');
        const taban = orta + (m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) / 2;
        const t = ekle(svg, 'text', { x: orta, y: taban, 'text-anchor': 'middle', fill: '#FFFFFF' });
        t.style.font = yazi;
        t.textContent = String(numara);
      },
      { numara: i.numara, x, y, o: olcu },
    );
  }
  return yerler;
}

export async function isaretleriKaldir(page: Page): Promise<void> {
  await page.evaluate(() => {
    for (const d of document.querySelectorAll('[data-kilavuz-isaret]')) d.remove();
  });
}

/**
 * Sayfadaki görünür metin satırlarının ve dolu metin alanlarının belge kutuları (işaretler hariç).
 * Dikeyde satır kutusu değil harflerin mürekkebi sayılır; ekran okuyucu metinleri (1 px'e kırpılmış) sayılmaz.
 */
export async function metinKutulari(page: Page): Promise<MetinKutusu[]> {
  return page.evaluate(() => {
    const sonuc: MetinKutusu[] = [];
    const ekle = (metin: string, x1: number, y1: number, x2: number, y2: number) => {
      const [dx, dy] = [window.scrollX, window.scrollY];
      if (x2 > x1 && y2 > y1) sonuc.push({ metin, x1: x1 + dx, y1: y1 + dy, x2: x2 + dx, y2: y2 + dy });
    };
    const gizli = (p: Element): boolean => {
      for (let a: Element | null = p; a; a = a.parentElement) {
        if (a.getBoundingClientRect().width <= 1 && getComputedStyle(a).overflowX !== 'visible') return true;
      }
      return false;
    };
    const tuval = document.createElement('canvas').getContext('2d') as CanvasRenderingContext2D;
    const r = document.createRange();
    const g = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (g.nextNode()) {
      const p = g.currentNode.parentElement;
      const t = g.currentNode.textContent ?? '';
      if (!p || t.trim() === '' || !p.checkVisibility() || p.closest('[data-kilavuz-isaret]') || gizli(p)) continue;
      r.setStart(g.currentNode, t.length - t.trimStart().length);
      r.setEnd(g.currentNode, t.trimEnd().length);
      tuval.font = getComputedStyle(p).font;
      const m = tuval.measureText(t.trim());
      for (const b of r.getClientRects()) {
        const taban = b.top + m.fontBoundingBoxAscent;
        ekle(t.trim().slice(0, 40), b.left, taban - m.actualBoundingBoxAscent, b.right, taban + m.actualBoundingBoxDescent);
      }
    }
    for (const a of document.querySelectorAll<HTMLInputElement | HTMLSelectElement>('input, select')) {
      // Açılır listede görünen, seçili seçeneğin metnidir (`value` değil).
      const deger = a instanceof HTMLSelectElement ? (a.selectedOptions[0]?.label ?? '') : a.value;
      if (!a.checkVisibility() || deger === '' || a.type === 'checkbox' || a.type === 'file') continue;
      const b = a.getBoundingClientRect();
      const c = getComputedStyle(a);
      ekle(deger, b.left + parseFloat(c.paddingLeft), b.top + parseFloat(c.paddingTop),
        b.right - parseFloat(c.paddingRight), b.bottom - parseFloat(c.paddingBottom));
    }
    return sonuc;
  });
}
