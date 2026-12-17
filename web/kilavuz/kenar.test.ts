import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { deflateSync } from 'node:zlib';
import { DEPO_KOKU } from './html.ts';
import { kenarDenetle, kenarZeminSayilari, pngCoz, renkOku, type Renk } from './kenar.ts';

const BG: Renk = [0xf5, 0xf5, 0xf7];
const BEYAZ: Renk = [255, 255, 255];

/** Süzgeçsiz (0) RGB PNG üretir; `renk(x, y)` her pikselin rengini verir. CRC okuyucuda denetlenmez. */
function pngYaz(g: number, h: number, renk: (x: number, y: number) => Renk): Buffer {
  const satirlar: number[] = [];
  for (let y = 0; y < h; y++) {
    satirlar.push(0);
    for (let x = 0; x < g; x++) satirlar.push(...renk(x, y));
  }
  const parca = (tur: string, govde: Buffer) => {
    const u = Buffer.alloc(4);
    u.writeUInt32BE(govde.length);
    return Buffer.concat([u, Buffer.from(tur, 'latin1'), govde, Buffer.alloc(4)]);
  };
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(g, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8;
  ihdr[9] = 2;
  return Buffer.concat([
    Buffer.from('89504e470d0a1a0a', 'hex'),
    parca('IHDR', ihdr),
    parca('IDAT', deflateSync(Buffer.from(satirlar))),
    parca('IEND', Buffer.alloc(0)),
  ]);
}

test('renkOku: #rgb, #rrggbb ve rgb() biçimleri', () => {
  assert.deepEqual(renkOku('#F5F5F7'), BG);
  assert.deepEqual(renkOku('#fff'), BEYAZ);
  assert.deepEqual(renkOku('rgb(245, 245, 247)'), BG);
  assert.deepEqual(renkOku('rgba(245 245 247 / 1)'), BG);
  assert.throws(() => renkOku('mavi'));
});

test('kenar denetimi: sol kenarda zemin şeridi olan görüntü reddedilir (olumsuz sınama)', () => {
  const seritli = pngCoz(pngYaz(40, 20, (x) => (x < 3 ? BG : BEYAZ)));
  assert.equal(kenarZeminSayilari(seritli, BG).sol, 20);
  assert.throws(() => kenarDenetle('seritli', seritli, BG, 0), /sol: 20 px/);
});

test('kenar denetimi: kart yüzeyiyle çevrili görüntü ve zemine yakın (±3) renk', () => {
  const temiz = pngCoz(pngYaz(40, 20, () => BEYAZ));
  assert.deepEqual(kenarDenetle('temiz', temiz, BG, 0), { ust: 0, alt: 0, sol: 0, sag: 0 });
  const yakin = pngCoz(pngYaz(40, 20, (x) => (x === 0 ? [243, 247, 249] : BEYAZ)));
  assert.equal(kenarZeminSayilari(yakin, BG).sol, 20);
});

test('kenar denetimi: köşe bölgesindeki zemin (yuvarlak kart) sayılmaz', () => {
  const kose = pngCoz(pngYaz(40, 20, (x, y) => (x < 4 && y < 4 ? BG : BEYAZ)));
  assert.equal(kenarZeminSayilari(kose, BG, 3, 0).ust, 4);
  assert.deepEqual(kenarDenetle('kose', kose, BG, 6), { ust: 0, alt: 0, sol: 0, sag: 0 });
});

// Kart sınırından kırpılan öğe görüntüleri (gorseller.gorsel.ts: SATIR_PAYI ve DAR_PAY kullananlar).
const ELEMAN_GORSELLERI = [
  'dosya-ornek-karti',
  'bilgiler-esit-dagit',
  'gruplar-gelismis',
  'sonuc-grafik',
  'sonuc-apa',
  'sonuc-teknik-ozet',
  // varyant-kimlik yok: bant sayfa zemininde, soru kartta duran bir sayfa bileşimidir (`sayfa: true`).
  'varyant-tur-once',
  'varyant-tur-sonra',
  'varyant-ondalik',
  'varyant-diger',
  'varyant-sabit',
];

for (const ad of ELEMAN_GORSELLERI) {
  test(`kenar: ${ad}.png kenarında sayfa zemini yok`, () => {
    const yol = path.join(DEPO_KOKU, 'docs', 'kullanim-kilavuzu', 'gorseller', `${ad}.png`);
    // Yuvarlak kart köşeleri için 24 css px x ölçek 2 = 48 px köşe payı atlanır.
    kenarDenetle(ad, pngCoz(readFileSync(yol)), BG, 48);
  });
}
