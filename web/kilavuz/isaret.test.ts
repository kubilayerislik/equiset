// Görsellerdeki işaret dairelerinin ölçü hesabı ve denetimleri (isaret.ts'in tarayıcısız kısmı).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ISARET_CAPI, caplariDenetle, daireCapi, isaretOlculeri, ortulenMetinler } from './isaret.ts';
import type { Png, Renk } from './kenar.ts';

const MAVI: Renk = [0x00, 0x71, 0xe3];

test('isaret_olculeri: baskıdaki çap her ölçekte aynı; rakam en az 6 punto; hale ve boşluklar çapla ölçeklenir', () => {
  // (görselin baskı genişliği pt, kırpımın genişliği css px): geniş, dar ve en küçük ölçekli şekil.
  const olculer = ([[428.2, 900], [269, 527], [428.2, 1024]] as const).map(([pt, px]) => {
    const o = isaretOlculeri(pt, px);
    const olcek = pt / px;
    assert.ok(Math.abs(o.cap * olcek - ISARET_CAPI) < 1e-9, `${px}: ${o.cap * olcek} pt`);
    assert.ok(o.yazi * olcek >= 6, `${px}: rakam ${o.yazi * olcek} pt`);
    return o;
  });
  const [a, ...digerleri] = olculer;
  for (const b of digerleri) {
    for (const ad of ['hale', 'yazi', 'solBosluk', 'sagBosluk'] as const) {
      assert.ok(Math.abs(a![ad] / a!.cap - b[ad] / b.cap) < 1e-9, ad);
      assert.ok(b[ad] > 0, ad);
    }
  }
  assert.throws(() => isaretOlculeri(0, 900), /genişlik/);
  assert.throws(() => isaretOlculeri(428, Number.NaN), /genişlik/);
});

/** Gri zeminde beyaz halkalı mavi daire; kenarlar kapsama oranıyla yumuşatılır, ortada beyaz bir rakam lekesi var. */
function dairePng(cx: number, cy: number, r: number, hale: number): Png {
  const [genislik, yukseklik, kanal] = [80, 60, 3];
  const veri = new Uint8Array(genislik * yukseklik * kanal);
  const ic = (u: number, yaricap: number): number => Math.min(1, Math.max(0, yaricap - u + 0.5));
  for (let y = 0; y < yukseklik; y++) {
    for (let x = 0; x < genislik; x++) {
      const u = Math.hypot(x + 0.5 - cx, y + 0.5 - cy);
      const leke = Math.abs(x + 0.5 - cx) < 3 && Math.abs(y + 0.5 - cy) < 6;
      for (let k = 0; k < 3; k++) {
        const zemin = 245 + ic(u, r + hale) * (255 - 245);
        const renk = leke ? 255 : zemin + ic(u, r) * ((MAVI[k] as number) - zemin);
        veri[(y * genislik + x) * kanal + k] = Math.round(renk);
      }
    }
  }
  return { genislik, yukseklik, kanal, veri };
}

test('daire_capi: PNG\'deki dairenin çapı pikselin kesriyle ölçülür; rakam ve hale ölçümü bozmaz', () => {
  for (const [cx, cy, r] of [[40, 30, 18], [40.3, 29.7, 18.4], [37.5, 30.25, 21.15]] as const) {
    const olculen = daireCapi(dairePng(cx, cy, r, 4), { x: cx, y: cy }, r + 3, MAVI);
    assert.ok(Math.abs(olculen - 2 * r) < 0.25, `${2 * r} px beklenirken ${olculen}`);
  }
  assert.throws(() => daireCapi(dairePng(40, 30, 10, 2), { x: 70, y: 10 }, 8, MAVI), /daire bulunamadı/);
});

test('caplari_denetle: baskıdaki çap sabitten %2\'den çok saparsa görseli ve işareti söyleyen hata; işaretsiz görsel hatadır', () => {
  const cap = (numara: number, oran: number) => ({ numara, basilan: ISARET_CAPI * oran });
  caplariDenetle('x', [cap(1, 1.019), cap(2, 0.981)]);
  assert.throws(() => caplariDenetle('sonuc-apa', [cap(1, 1), cap(3, 1.021)]), /sonuc-apa.*işaret 3/);
  assert.throws(() => caplariDenetle('sonuc-apa', [cap(3, 0.979)]), /sonuc-apa.*işaret 3/);
  assert.throws(() => caplariDenetle('sonuc-apa', []), /sonuc-apa.*işaret yok/);
});

test('ortulen_metinler: daireye giren metin bulunur; yanından ya da köşesinden geçen bulunmaz', () => {
  const d = { x: 50, y: 50, r: 10 };
  const kutu = (metin: string, x1: number, y1: number, x2: number, y2: number) => ({ metin, x1, y1, x2, y2 });
  assert.deepEqual(
    ortulenMetinler(d, [
      kutu('üstünde', 55, 45, 90, 55),
      kutu('içinde', 48, 48, 52, 52),
      kutu('bitişik', 60, 45, 90, 55),
      // Çevreleyen kareyle kesişir, daireyle kesişmez.
      kutu('köşede', 58, 58, 90, 70),
      kutu('uzakta', 100, 45, 120, 55),
    ]),
    ['üstünde', 'içinde'],
  );
  // Hiç metin toplanmadıysa denetim bir şey ölçmemiştir.
  assert.throws(() => ortulenMetinler(d, []), /metin kutusu yok/);
});
